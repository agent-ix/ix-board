// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Check Codex's startup hook inventory before consenting in the stock TUI.

use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::fd::OwnedFd,
    os::unix::{ffi::OsStrExt, net::UnixStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use super::{path_arg, runtime, write_once};

const RPC_TIMEOUT: Duration = Duration::from_secs(4);
const MAX_REPLY_BYTES: u64 = 256 * 1024;

pub(in crate::code_lead_eval) struct VerifiedHookTrust {
    file: PathBuf,
    content: Vec<u8>,
    hooks: Vec<ExpectedHook>,
}

struct ExpectedHook {
    id: String,
    event: &'static str,
    command: String,
    matcher: Option<&'static str>,
    timeout: u8,
}

impl VerifiedHookTrust {
    pub(in crate::code_lead_eval) fn for_profile(
        file: &Path,
        content: Vec<u8>,
        configured: &Value,
        declared: bool,
    ) -> Result<Self, String> {
        let legacy = [
            (
                "SessionStart",
                "sessionStart",
                "session_start:0:0",
                0,
                0,
                None,
                7,
            ),
            (
                "UserPromptSubmit",
                "userPromptSubmit",
                "user_prompt_submit:0:0",
                0,
                0,
                None,
                2,
            ),
            (
                "PostToolUse",
                "postToolUse",
                "post_tool_use:0:0",
                0,
                0,
                None,
                2,
            ),
            ("Stop", "stop", "stop:0:0", 0, 0, None, 2),
            ("Stop", "stop", "stop:0:1", 0, 1, None, 8),
        ];
        let child_dispatch = [
            (
                "PreToolUse",
                "preToolUse",
                "pre_tool_use:0:0",
                0,
                0,
                Some("spawn_agent"),
                8,
            ),
            (
                "PostToolUse",
                "postToolUse",
                "post_tool_use:1:0",
                1,
                0,
                Some("spawn_agent"),
                8,
            ),
        ];
        let path = path_arg(file)?;
        let hooks = legacy
            .into_iter()
            .chain(declared.then_some(child_dispatch).into_iter().flatten())
            .map(|(name, event, suffix, group, index, matcher, timeout)| {
                let group = &configured["hooks"][name][group];
                let handler = &group["hooks"][index];
                if group["matcher"] != json!(matcher)
                    || handler["type"] != "command"
                    || handler["timeout"] != timeout
                    || handler["async"] == true
                {
                    return Err(format!(
                        "generated role does not have the approved hook {suffix}"
                    ));
                }
                let command = handler["command"]
                    .as_str()
                    .ok_or("approved hook omitted its command")?;
                Ok(ExpectedHook {
                    id: format!("{path}:{suffix}"),
                    event,
                    command: command.into(),
                    matcher,
                    timeout,
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            file: file.to_owned(),
            content,
            hooks,
        })
    }

    pub(super) fn matches_review_count(&self, terminal: &str) -> bool {
        let expected = format!("{} hooks are new or changed.", self.hooks.len());
        terminal.match_indices(&expected).any(|(index, _)| {
            terminal[..index]
                .chars()
                .next_back()
                .is_none_or(|left| !left.is_ascii_digit())
        })
    }

    pub(super) fn verify_file(&self) -> Result<(), String> {
        if !fs::symlink_metadata(&self.file).is_ok_and(|entry| entry.file_type().is_file())
            || !fs::read(&self.file).is_ok_and(|content| content == self.content)
        {
            return Err("verified role hook file changed before native approval".into());
        }
        Ok(())
    }

    pub(in crate::code_lead_eval) fn verify_loaded(
        &self,
        home: &Path,
        cwd: &Path,
        foreground: &Value,
    ) -> Result<(), String> {
        self.verify_file()?;
        let response = read_native_inventory(home, cwd, foreground)?;
        let raw = serde_json::to_vec_pretty(&response)
            .map_err(|error| format!("encode native startup hook inventory: {error}"))?;
        write_once(&home.join("launch-loaded-hook-inventory.json"), &raw)?;
        self.verify_file()?;
        let loaded = self.verify_inventory_with_status(cwd, &response, "trusted")?;
        let config =
            fs::read_to_string(home.join("config.toml")).map_err(|error| error.to_string())?;
        let config = toml::from_str(&config).map_err(|error| error.to_string())?;
        if !loaded.matches_state(&config) {
            return Err("stock lead does not retain the exact approved active hook hashes".into());
        }
        Ok(())
    }

    pub(in crate::code_lead_eval) fn preapprove_private(
        &self,
        command: &mut Command,
        home: &Path,
        cwd: &Path,
    ) -> Result<(), String> {
        self.verify_file()?;
        if self.file != home.join("hooks.json")
            || command.get_envs().find(|(key, _)| *key == "CODEX_HOME")
                != Some((OsStr::new("CODEX_HOME"), Some(home.as_os_str())))
        {
            return Err("hook approval requires the exact private role home".into());
        }
        let config_path = home.join("config.toml");
        let mut config: toml::Value =
            toml::from_str(&fs::read_to_string(&config_path).map_err(|error| error.to_string())?)
                .map_err(|error| error.to_string())?;
        if config
            .get("hooks")
            .and_then(|hooks| hooks.get("state"))
            .is_some()
        {
            return Err("fresh private role unexpectedly already has a hook trust state".into());
        }
        let response = run_inventory(command, home, cwd)?;
        let approved = self.verify_inventory(cwd, &response)?;
        write_once(
            &home.join("launch-hook-inventory.json"),
            &serde_json::to_vec_pretty(&response).map_err(|error| error.to_string())?,
        )?;
        self.verify_file()?;
        let hashes = approved
            .hashes
            .iter()
            .map(|(key, hash)| {
                (
                    key.clone(),
                    toml::Value::Table(toml::Table::from_iter([(
                        "trusted_hash".into(),
                        toml::Value::String(hash.clone()),
                    )])),
                )
            })
            .collect::<toml::Table>();
        let hooks = config
            .as_table_mut()
            .ok_or("private role config is not a TOML table")?
            .entry("hooks")
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));
        hooks
            .as_table_mut()
            .ok_or("private role hook settings are not a TOML table")?
            .insert("state".into(), toml::Value::Table(hashes));
        fs::write(
            &config_path,
            toml::to_string(&config).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        let stored: toml::Value =
            toml::from_str(&fs::read_to_string(&config_path).map_err(|error| error.to_string())?)
                .map_err(|error| error.to_string())?;
        if !approved.matches_state(&stored) {
            return Err("private role hook trust did not read back the exact native hashes".into());
        }
        self.verify_file()
    }

    pub(super) fn verify_inventory(
        &self,
        cwd: &Path,
        response: &Value,
    ) -> Result<ApprovedInventory, String> {
        self.verify_inventory_with_status(cwd, response, "untrusted")
    }

    fn verify_inventory_with_status(
        &self,
        cwd: &Path,
        response: &Value,
        trust_status: &str,
    ) -> Result<ApprovedInventory, String> {
        let entry = response["result"]["data"]
            .as_array()
            .and_then(|rows| match rows.as_slice() {
                [entry] => Some(entry),
                _ => None,
            })
            .ok_or("native hook inventory did not return exactly one checkout")?;
        let entries = entry["hooks"]
            .as_array()
            .ok_or("native hook inventory omitted its entries")?;
        if entry["cwd"].as_str().map(Path::new) != Some(cwd)
            || !entry["errors"].as_array().is_some_and(Vec::is_empty)
            || !entry["warnings"].as_array().is_some_and(Vec::is_empty)
            || entries.len() != self.hooks.len()
        {
            return Err(
                "native hook inventory disagrees with the approved checkout or hook count".into(),
            );
        }
        let mut hashes = BTreeMap::new();
        for hook in entries {
            let expected = self
                .hooks
                .iter()
                .find(|expected| hook["key"] == expected.id)
                .ok_or("native startup inventory contains a foreign hook key")?;
            if hook["sourcePath"].as_str().map(Path::new) != Some(self.file.as_path())
                || hook["source"] != "user"
                || hook["isManaged"] != false
                || hook["enabled"] != true
                || hook["trustStatus"] != trust_status
                || hook["handlerType"] != "command"
                || hook["eventName"] != expected.event
                || hook["command"] != expected.command
                || hook["matcher"] != json!(expected.matcher)
                || hook["timeoutSec"] != expected.timeout
                || hook["async"] != false
                || !hook["pluginId"].is_null()
                || !hook["environmentId"].is_null()
                || !hook["statusMessage"].is_null()
                || !hook["additionalContextLimit"].is_null()
            {
                return Err(format!(
                    "native startup entry differs from the approved role hook {}",
                    expected.id
                ));
            }
            let hash = hook["currentHash"]
                .as_str()
                .filter(|hash| {
                    hash.strip_prefix("sha256:").is_some_and(|digest| {
                        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
                    })
                })
                .ok_or("native startup hook omitted its current hash")?;
            if hashes
                .insert(expected.id.clone(), hash.to_owned())
                .is_some()
            {
                return Err("native startup hook inventory repeated an approved hook key".into());
            }
        }
        Ok(ApprovedInventory { hashes })
    }
}

pub(super) struct ApprovedInventory {
    hashes: BTreeMap<String, String>,
}

impl ApprovedInventory {
    pub(super) fn matches_state(&self, config: &toml::Value) -> bool {
        config
            .get("hooks")
            .and_then(|hooks| hooks.get("state"))
            .and_then(toml::Value::as_table)
            .is_some_and(|trusted| {
                trusted.len() == self.hashes.len()
                    && self.hashes.iter().all(|(key, hash)| {
                        trusted
                            .get(key)
                            .and_then(|row| row.get("trusted_hash"))
                            .and_then(toml::Value::as_str)
                            == Some(hash.as_str())
                    })
            })
    }
}

fn read_native_inventory(home: &Path, cwd: &Path, foreground: &Value) -> Result<Value, String> {
    let pid = foreground["pid"]
        .as_u64()
        .filter(|pid| *pid > 0)
        .ok_or("native hook inventory has no exact foreground Codex PID")?;
    let environment = fs::read(format!("/proc/{pid}/environ"))
        .map_err(|error| format!("read native hook inventory environment: {error}"))?;
    let variables: Vec<_> = environment
        .split(|byte| *byte == 0)
        .filter_map(|variable| {
            let separator = variable.iter().position(|byte| *byte == b'=')?;
            Some((
                OsStr::from_bytes(&variable[..separator]),
                OsStr::from_bytes(&variable[separator + 1..]),
            ))
        })
        .collect();
    if variables
        .iter()
        .filter(|(key, _)| *key == "CODEX_HOME")
        .map(|(_, value)| Path::new(value))
        .collect::<Vec<_>>()
        != [home]
    {
        return Err("foreground Codex has a different hook inventory home".into());
    }
    let argv = foreground["argv"]
        .as_array()
        .ok_or("native hook inventory has no launch arguments")?;
    // Match the foreground binary, config overrides, environment and exact checkout. The
    // startup TUI uses this same read-only hooks/list request without a thread.
    let mut command = Command::new(format!("/proc/{pid}/exe"));
    command.env_clear().envs(variables);
    for entry in argv.windows(2).filter(|pair| pair[0] == "-c") {
        command.args([
            "-c",
            entry[1]
                .as_str()
                .ok_or("malformed native config override")?,
        ]);
    }
    run_inventory(&mut command, home, cwd)
}

fn run_inventory(command: &mut Command, home: &Path, cwd: &Path) -> Result<Value, String> {
    let (client, server) =
        UnixStream::pair().map_err(|error| format!("open native hook inventory pipe: {error}"))?;
    let stdin = server
        .try_clone()
        .map_err(|error| format!("duplicate native hook inventory input: {error}"))?;
    let mut child = command
        .current_dir(cwd)
        .args(["app-server", "--listen", "stdio://", "--log-dir"])
        .arg(home.join("hook-inventory-logs"))
        .stdin(Stdio::from(OwnedFd::from(stdin)))
        .stdout(Stdio::from(OwnedFd::from(server)))
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("start native hook inventory provider: {error}"))?;
    let readback = inventory_rpc(client, home, cwd);
    let cleanup = runtime::stop_child(&mut child);
    match (readback, cleanup) {
        (result, Ok(())) => result,
        (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(cleanup)) => Err(format!("{error}. {cleanup}")),
    }
}

fn inventory_rpc(stream: UnixStream, home: &Path, cwd: &Path) -> Result<Value, String> {
    let deadline = Instant::now() + RPC_TIMEOUT;
    stream
        .set_write_timeout(Some(RPC_TIMEOUT))
        .map_err(|error| error.to_string())?;
    let mut wire = BufReader::new(stream);
    write_rpc(
        &mut wire,
        &json!({"id":1,"method":"initialize","params":{
            "clientInfo":{"name":"ix-board-lead-eval","version":env!("CARGO_PKG_VERSION")},
            "capabilities":{"experimentalApi":true}
        }}),
    )?;
    let ready = read_reply(&mut wire, deadline, 1)?;
    if ready["result"]["codexHome"].as_str().map(Path::new) != Some(home) {
        return Err("native hook inventory provider opened a different role home".into());
    }
    write_rpc(&mut wire, &json!({"method":"initialized"}))?;
    write_rpc(
        &mut wire,
        &json!({"id":2,"method":"hooks/list","params":{"cwds":[cwd]}}),
    )?;
    read_reply(&mut wire, deadline, 2)
}

fn write_rpc(wire: &mut BufReader<UnixStream>, request: &Value) -> Result<(), String> {
    serde_json::to_writer(wire.get_mut(), request)
        .map_err(|error| format!("write native hook inventory request: {error}"))?;
    wire.get_mut()
        .write_all(b"\n")
        .map_err(|error| format!("send native hook inventory request: {error}"))
}

fn read_reply(
    wire: &mut BufReader<UnixStream>,
    deadline: Instant,
    id: u8,
) -> Result<Value, String> {
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .filter(|time| !time.is_zero())
            .ok_or("native startup hook inventory timed out")?;
        wire.get_ref()
            .set_read_timeout(Some(remaining))
            .map_err(|error| error.to_string())?;
        let mut raw = Vec::new();
        (&mut *wire)
            .take(MAX_REPLY_BYTES)
            .read_until(b'\n', &mut raw)
            .map_err(|error| format!("read native hook inventory reply: {error}"))?;
        if raw.last() != Some(&b'\n') {
            return Err("native hook inventory produced an incomplete or oversized reply".into());
        }
        let response: Value = serde_json::from_slice(&raw)
            .map_err(|error| format!("decode native hook inventory reply: {error}"))?;
        if response["id"] == id {
            if response["result"].is_object() && response["error"].is_null() {
                return Ok(response);
            }
            return Err(format!(
                "native hook inventory provider refused request {id}"
            ));
        }
        if !response["id"].is_null() {
            return Err("native hook inventory provider returned an unexpected reply ID".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_inventory_rpc_reads_one_checkout_without_starting_a_thread_or_writing_trust() {
        let (client, server) = UnixStream::pair().unwrap();
        let provider = std::thread::spawn(move || {
            let mut wire = BufReader::new(server);
            let receive = |wire: &mut BufReader<UnixStream>| {
                let mut raw = String::new();
                wire.read_line(&mut raw).unwrap();
                raw
            };
            let initialize: Value = serde_json::from_str(&receive(&mut wire)).unwrap();
            assert_eq!(initialize["method"], "initialize");
            write_rpc(
                &mut wire,
                &json!({"id":1,"result":{"codexHome":"/private/lead-home"}}),
            )
            .unwrap();
            let read: Value = serde_json::from_str(&receive(&mut wire)).unwrap();
            assert_eq!(read, json!({"method":"initialized"}));
            let read: Value = serde_json::from_str(&receive(&mut wire)).unwrap();
            assert_eq!(
                read,
                json!({"id":2,"method":"hooks/list","params":{"cwds":["/private/checkout"]}})
            );
            write_rpc(&mut wire, &json!({"id":2,"result":{"data":[]}})).unwrap();
            assert!(receive(&mut wire).is_empty());
        });
        let response = inventory_rpc(
            client,
            Path::new("/private/lead-home"),
            Path::new("/private/checkout"),
        )
        .unwrap();
        assert_eq!(response["result"]["data"], json!([]));
        provider.join().unwrap();
    }

    #[test]
    fn same_count_native_hook_inventory_rejects_foreign_or_replaced_entries_before_approval() {
        let file = PathBuf::from("/private/lead-home/hooks.json");
        let cwd = Path::new("/private/checkout");
        let key = "/private/lead-home/hooks.json:post_tool_use:1:0";
        let command = "'/approved/ix-board' lead child-hook --program AIDLC_SW1500_TEST --lane 'titan:swm1500-test:lead'";
        let trust = VerifiedHookTrust {
            file: file.clone(),
            content: Vec::new(),
            hooks: vec![ExpectedHook {
                id: key.into(),
                event: "postToolUse",
                command: command.into(),
                matcher: Some("spawn_agent"),
                timeout: 8,
            }],
        };
        let hash = format!("sha256:{}", "5a".repeat(32));
        let inventory = json!({"id":2,"result":{"data":[{"cwd":cwd,"warnings":[],"errors":[],"hooks":[{
            "key":key,"sourcePath":file,"source":"user","isManaged":false,"enabled":true,
            "eventName":"postToolUse","handlerType":"command","command":command,
            "matcher":"spawn_agent","timeoutSec":8,"async":false,"trustStatus":"untrusted",
            "currentHash":hash
        }]}]}});
        let approved = trust.verify_inventory(cwd, &inventory).unwrap();
        let native_state = |hash: &str| {
            toml::Value::try_from(json!({"hooks":{"state":{key:{"trusted_hash":hash}}}})).unwrap()
        };
        assert!(approved.matches_state(&native_state(&hash)));
        assert!(!approved.matches_state(&native_state(&format!("sha256:{}", "91".repeat(32)))));
        for (field, substituted) in [
            ("key", json!("/foreign/hooks.json:post_tool_use:1:0")),
            ("sourcePath", json!("/foreign/hooks.json")),
            ("source", json!("project")),
            ("command", json!("/foreign/ix-board lead child-hook")),
            ("matcher", json!("read_file")),
        ] {
            let mut foreign = inventory.clone();
            foreign["result"]["data"][0]["hooks"][0][field] = substituted;
            assert!(trust.verify_inventory(cwd, &foreign).is_err(), "{field}");
        }
    }
}
