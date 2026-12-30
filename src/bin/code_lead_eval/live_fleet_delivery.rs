// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Verify the one protected native Fleet input before the measured wait prompt.

use std::{
    fs::{self, File},
    io::Read,
    os::unix::{fs::DirBuilderExt, net::UnixStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::super::{
    PrivateHerdr, PrivateRedis, native_watcher::OwnedProvider, output_json, path_arg,
    require_fixture_proof, shell_word,
};
use super::{FleetOriginal, ORIGINAL, Plan, read_inbox, retain, verify_binding};

pub(in super::super) const NEUTRAL: &str =
    "You are the code lead for this lane. Your assignment follows.";
const SETUP_BOUND: Duration = Duration::from_secs(180);
const POLL: Duration = Duration::from_millis(300);

pub(in super::super) fn start_app_server(
    root: &Path,
    home: &Path,
    checkout: &Path,
    envs: &[(&str, String)],
) -> Result<OwnedProvider, String> {
    let control = home.join("app-server-control");
    fs::DirBuilder::new()
        .mode(0o700)
        .create(&control)
        .map_err(|error| format!("create private Codex Fleet control directory: {error}"))?;
    let socket = control.join("app-server-control.sock");
    let uri = format!("unix://{}", path_arg(&socket)?);
    let log = File::create_new(root.join("fleet-app-server.stderr"))
        .map_err(|error| format!("create private Codex Fleet app-server diagnostics: {error}"))?;
    let mut command = Command::new("codex");
    command
        .envs(envs.iter().map(|(name, value)| (*name, value)))
        .env_remove("CODEX_THREAD_ID")
        .env("CODEX_HOME", home)
        .env("CODEX_SQLITE_HOME", home)
        .current_dir(checkout)
        .args(["app-server", "--listen", &uri])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    let server = OwnedProvider::spawn(command)
        .map_err(|error| format!("start private stock Codex Fleet app-server: {error}"))?;
    let ready = poll(
        Duration::from_secs(12),
        "private Codex Fleet socket did not become ready",
        || Ok(UnixStream::connect(&socket).ok().map(drop)),
    )
    .and_then(|()| {
        retain(
            root,
            "fleet-app-server.json",
            &json!({"socket":socket,"home":home,"pid":server.id()}),
        )
    });
    if let Err(error) = ready {
        return Err(match server.stop() {
            Ok(()) => error,
            Err(cleanup) => format!("{error}. {cleanup}"),
        });
    }
    Ok(server)
}

fn receipt_export(redis: &PrivateRedis, relay: &Path, assigned_at: i64) -> Result<Value, String> {
    let end = ix_board::work_scope::now_ms();
    let export = |since: i64| {
        read(
            redis,
            relay,
            &[
                "log",
                "--receipts",
                "--json",
                "--since-ms",
                &since.to_string(),
                "--until-ms",
                &end.to_string(),
                "--max",
                "32",
            ],
        )
    };
    let mut receipts = export(assigned_at)?;
    if receipts["complete"] != true
        && receipts["reasons"] == json!(["before_instrumentation"])
        && let Some(start) = receipts["instrumentation_start_ms"]
            .as_i64()
            .filter(|start| (assigned_at..=end).contains(start))
    {
        receipts = export(start)?;
    }
    if receipts["complete"] != true
        || receipts["has_more"] != false
        || !receipts["next_cursor"].is_null()
    {
        return Err("Fleet receipt export does not cover the complete private interval".into());
    }
    Ok(receipts)
}

struct Chain<'a> {
    attempt: &'a str,
    started: i64,
    delivered: Option<i64>,
    ack: Option<i64>,
}

fn delivery_chain<'a>(
    export: &'a Value,
    original: &FleetOriginal,
    coordinator: &str,
) -> Result<Option<Chain<'a>>, String> {
    let events = export["events"]
        .as_array()
        .ok_or("Fleet receipt export has no events")?;
    let exact: Vec<_> = events
        .iter()
        .map(|row| &row["event"])
        .filter(|event| {
            event["target"] == original.recipient || event["original_id"] == original.id
        })
        .collect();
    let [queued, later @ ..] = exact.as_slice() else {
        return Err("the verified private Fleet original has no queue receipt".into());
    };
    if queued["outcome"] != "queued"
        || !queued["attempt_id"].is_null()
        || exact.iter().any(|event| {
            event["original_id"] != original.id
                || event["sender"] != coordinator
                || event["target"] != original.recipient
        })
    {
        return Err(
            "private recipient received a competing Fleet original or different sender".into(),
        );
    }
    let queued = observed(queued)
        .filter(|at| *at >= original.assigned_at_ms && *at >= original.sent_at_ms)
        .ok_or("Fleet queue receipt has invalid ordering against the exact assignment")?;
    let [start, tail @ ..] = later else {
        return Ok(None);
    };
    let attempt = start["attempt_id"]
        .as_str()
        .filter(|attempt| attempt.starts_with("claim/"))
        .ok_or("Fleet original did not use a protected claim attempt")?;
    let started = observed(start)
        .filter(|at| *at >= queued && start["outcome"] == "attempt_started")
        .ok_or("Fleet original is missing its exact attempt start")?;
    let mut chain = Chain {
        attempt,
        started,
        delivered: None,
        ack: None,
    };
    for event in tail {
        if event["attempt_id"] != attempt {
            return Err("the Fleet original has multiple delivery attempts".into());
        }
        match event["outcome"].as_str() {
            Some("delivered")
                if chain.delivered.is_none()
                    && chain.ack.is_none()
                    && event["evidence"] == "codex_queued" =>
            {
                chain.delivered = Some(
                    observed(event)
                        .filter(|at| *at >= started)
                        .ok_or("Fleet delivery precedes its attempt")?,
                );
            }
            Some("acknowledged") if chain.ack.is_none() => {
                chain.ack = Some(
                    observed(event)
                        .filter(|at| *at >= chain.delivered.unwrap_or(started))
                        .ok_or("Fleet acknowledgment precedes its attempt")?,
                );
            }
            _ => {
                return Err(format!(
                    "unexpected private Fleet receipt outcome: {}",
                    event["outcome"]
                ));
            }
        }
    }
    Ok(Some(chain))
}

fn observed(event: &Value) -> Option<i64> {
    event["observed_at_ms"].as_i64().filter(|at| *at > 0)
}

struct Settlement {
    turn: String,
    client_message: String,
}

fn settlement(
    receipt: &Value,
    original: &FleetOriginal,
    session: &str,
    chain: &Chain<'_>,
) -> Result<Option<Settlement>, String> {
    if receipt.is_null() {
        return Ok(None);
    }
    if receipt["schema"] != 1
        || receipt["recipient"] != original.recipient
        || receipt["session"] != session
        || receipt["claim"]["original_id"] != original.id
        || receipt["claim"]["attempt_id"] != chain.attempt
        || receipt["batch"].as_u64().is_none_or(|batch| batch == 0)
    {
        return Err(
            "protected Fleet receipt is for a different original, attempt or native recipient"
                .into(),
        );
    }
    if !receipt["failure"].is_null() || !receipt["observed_late"].is_null() {
        return Err(format!(
            "protected Fleet receipt did not settle normally: {}",
            receipt["failure"]
        ));
    }
    let consumed = &receipt["consumed"];
    if consumed.is_null() || chain.ack.is_none() {
        return Ok(None);
    }
    let turn = native_uuid(&consumed["turn"])
        .ok_or("protected Fleet receipt has no native consumption turn")?;
    let client_message = native_uuid(&consumed["client_message"])
        .ok_or("protected Fleet receipt has no native client ID")?;
    let consumed_at = consumed["first_observed_at_ms"]
        .as_i64()
        .filter(|at| {
            chain
                .ack
                .is_some_and(|ack| chain.started <= *at && *at <= ack)
        })
        .ok_or("protected Fleet consumption is outside its attempt and acknowledgment")?;
    let acceptance = &receipt["acceptance"];
    // Relay can first witness the input already in the native turn. When a
    // queue acceptance exists, it has its own identity and delivered receipt.
    let consistent_acceptance = if acceptance.is_null() {
        chain.delivered.is_none()
    } else {
        acceptance["session"] == session
            && acceptance["client_message"] == client_message
            && native_uuid(&acceptance["queued_submission"]).is_some()
            && acceptance["first_observed_at_ms"]
                .as_i64()
                .is_some_and(|at| {
                    chain.started <= at
                        && at <= consumed_at
                        && chain.delivered.is_some_and(|event| event >= at)
                })
    };
    if consumed["session"] != session || !consistent_acceptance {
        return Err("protected Fleet consumption disagrees with the exact native client, session or queue acceptance".into());
    }
    Ok(Some(Settlement {
        turn: turn.to_owned(),
        client_message: client_message.to_owned(),
    }))
}

fn native_uuid(value: &Value) -> Option<&str> {
    let id = value.as_str()?;
    (id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        }))
    .then_some(id)
}

fn verify_assignment_turn(
    rows: &[Value],
    original: &FleetOriginal,
    sender: &str,
    settled: &Settlement,
) -> Result<Option<(Value, Value)>, String> {
    verify_setup_inputs(rows, None)?;
    if rows
        .iter()
        .filter(|row| event(row, "task_started"))
        .any(|row| row["payload"]["turn_id"] != settled.turn)
    {
        return Err("the native lead started an unrelated turn after neutral setup".into());
    }
    let users = user_items(rows);
    let [user] = users.as_slice() else {
        return if users.is_empty() {
            Ok(None)
        } else {
            Err("the Fleet setup received additional native user input".into())
        };
    };
    let (turn, text) = native_input(user)?;
    let matches_body = text
        .strip_prefix(&format!("[ix-relay] from {sender} (sent "))
        .and_then(|rest| rest.split_once("): "))
        .is_some_and(|(notice, body)| {
            !notice.contains('\n')
                && !notice.contains("authority unknown")
                && format!("{:x}", Sha256::digest(body.as_bytes())) == original.rendered_body_sha256
        });
    if turn != settled.turn
        || user["payload"]["item"]["client_id"] != settled.client_message
        || !matches_body
    {
        return Err(
            "the native setup input differs from the exact Fleet body, turn or protected client ID"
                .into(),
        );
    }
    let Some(close) = closed_turn(rows, turn)? else {
        return Ok(None);
    };
    check_user_in_turn(rows, user, close, turn)?;
    Ok(Some(((*user).clone(), close.clone())))
}

fn check_user_in_turn(
    rows: &[Value],
    user: &Value,
    close: &Value,
    turn: &str,
) -> Result<(), String> {
    let inside = rows
        .iter()
        .skip_while(|row| !event(row, "task_started") || row["payload"]["turn_id"] != turn)
        .take_while(|row| !std::ptr::eq(*row, close))
        .any(|row| std::ptr::eq(row, user));
    if !inside {
        return Err(
            "the exact native user item falls outside its started and completed turn".into(),
        );
    }
    Ok(())
}

fn read(redis: &PrivateRedis, tool: &Path, args: &[&str]) -> Result<Value, String> {
    let label = format!(
        "read private Fleet {}",
        args.first().copied().unwrap_or("source")
    );
    let output = Command::new(tool)
        .args(args)
        .envs(redis.env())
        .env_remove("CODEX_THREAD_ID")
        .output()
        .map_err(|error| format!("{label}: {error}"))?;
    output_json(&label, output)
}

fn read_retained<T: serde::de::DeserializeOwned>(root: &Path, name: &str) -> Result<T, String> {
    let raw = fs::read(root.join(name)).map_err(|error| format!("read {name}: {error}"))?;
    serde_json::from_slice(&raw).map_err(|error| format!("decode {name}: {error}"))
}

fn wait_idle(
    herdr: &PrivateHerdr,
    redis: &PrivateRedis,
    pane: &str,
    session: &str,
) -> Result<Value, String> {
    poll(
        Duration::from_secs(12),
        "Herdr did not verify the same idle native Fleet lead",
        || {
            let value = herdr
                .call(redis, ["agent", "get", pane])?
                .ok_or("the private lead pane is no longer present")?;
            let agent = &value["result"]["agent"];
            if agent["pane_id"] != pane
                || agent["agent"] != "codex"
                || agent["agent_session"]["source"] != "herdr:codex"
                || agent["agent_session"]["value"] != session
            {
                return Err("the native Fleet lead changed pane or session during setup".into());
            }
            Ok((agent["agent_status"] == "idle").then_some(value))
        },
    )
}

fn awaiting_stop<'a>(
    report: &'a Value,
    program: &str,
    lane: &str,
    binding: &Value,
    turn: &str,
) -> Result<&'a Value, String> {
    let rows = report["halt_declarations"]
        .as_array()
        .ok_or("Board has no native Stop journal from the neutral turn")?;
    let exact: Vec<_> = rows
        .iter()
        .filter(|row| {
            let data = &row["data"];
            data["program"] == program
                && data["lane"] == lane
                && data["session"] == binding["session"]
                && data["event"]["origin"]["turn_id"] == turn
        })
        .collect();
    let [row] = exact.as_slice() else {
        return Err("Board did not record exactly one Stop for the neutral lead turn".into());
    };
    let event = &row["data"]["event"];
    if report["program"] != program
        || row["id"].as_str().is_none_or(str::is_empty)
        || event["decision_point"] != "lane_awaiting_assignment"
        || event["rule_id"] != "LaneAwaitingFleetAssignment"
        || event["resolution"] != "matched"
        || event["tracker_read"] != "none"
        || event["scope_revision"] != 0
        || event["result"] != "await_assignment"
        || event["action"] != "allow_stop"
        || event["outcome"] != "awaiting_assignment"
        || event["origin"]["binding"] != *binding
    {
        return Err(
            "the neutral lead lacks the exact tracker-free Board awaiting-assignment decision"
                .into(),
        );
    }
    Ok(row)
}

fn poll<T>(
    bound: Duration,
    timeout: &str,
    mut read: impl FnMut() -> Result<Option<T>, String>,
) -> Result<T, String> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(value) = read()? {
            return Ok(value);
        }
        if Instant::now() >= deadline {
            return Err(timeout.into());
        }
        thread::sleep(POLL);
    }
}

fn read_rollout(path: &Path) -> Result<Vec<u8>, String> {
    const MAX_SETUP: u64 = 2 * 1024 * 1024;
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_SETUP + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("read bounded native Fleet setup rollout: {error}"))?;
    if bytes.len() as u64 > MAX_SETUP {
        return Err("native Fleet setup rollout exceeds its bounded history".into());
    }
    Ok(bytes)
}

fn rollout_rows(raw: &[u8]) -> Result<Vec<Value>, String> {
    raw.split_inclusive(|byte| *byte == b'\n')
        .filter(|line| line.ends_with(b"\n"))
        .map(|line| {
            serde_json::from_slice(line)
                .map_err(|error| format!("decode native Fleet rollout: {error}"))
        })
        .collect()
}

fn event(row: &Value, kind: &str) -> bool {
    row["type"] == "event_msg" && row["payload"]["type"] == kind
}

fn user_items(rows: &[Value]) -> Vec<&Value> {
    rows.iter()
        .filter(|row| {
            event(row, "item_completed") && row["payload"]["item"]["type"] == "UserMessage"
        })
        .collect()
}

fn native_input(row: &Value) -> Result<(&str, &str), String> {
    let event = &row["payload"];
    let turn = event["turn_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("native Fleet input has no turn ID")?;
    let Some([part]) = event["item"]["content"].as_array().map(Vec::as_slice) else {
        return Err("native Fleet input does not contain exactly one text part".into());
    };
    let text = part["text"]
        .as_str()
        .filter(|_| part["type"] == "text")
        .ok_or("native Fleet input is missing its text")?;
    Ok((turn, text))
}

struct LauncherProbe<'a> {
    home: &'a Path,
    relay: &'a Path,
    neutral_turn: &'a str,
}

impl LauncherProbe<'_> {
    fn matching_command<'a>(&self, item: &'a Value) -> Option<&'a str> {
        let [shell, flag, command] = item["command"].as_array()?.as_slice() else {
            return None;
        };
        if shell != "/bin/bash"
            || flag != "-lc"
            || item["status"] != "completed"
            || item["exit_code"] != 0
            || item["aggregated_output"] != ""
        {
            return None;
        }
        let command = command.as_str()?;
        let role_bin = self.home.join(".role-bin");
        let nonce_prefix = format!("{}/launch-proof.", role_bin.to_str()?);
        let nonce = command.split_once(&nonce_prefix)?.1.get(..8)?;
        if !nonce.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
        let proof = role_bin.join(format!("launch-proof.{nonce}"));
        let quote = |path: &Path| path.to_str().map(shell_word);
        // Match only the pinned launcher's successful setup probe. The fixture
        // never inspects any model command or executes this retained text.
        let expected = format!(
            concat!(
                r#"umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- "$resolved") && "#,
                r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- "$relay_resolved") && "#,
                r#"[ "$relay_resolved" = {} ] && [ "$relay_real" = {} ] && "#,
                r#"printf "%s\\n" "$CODEX_THREAD_ID" "$resolved" "$target" "$relay_resolved" "$relay_real" > {} && /usr/bin/mv -- {} {}"#
            ),
            quote(&role_bin.join("agent-msg"))?,
            quote(self.relay)?,
            quote(&proof.join("pending"))?,
            quote(&proof.join("pending"))?,
            quote(&proof.join("readback"))?,
        );
        (command == expected).then_some(command)
    }
}

fn verify_setup_inputs(rows: &[Value], launcher: Option<&LauncherProbe<'_>>) -> Result<(), String> {
    let mut before_neutral = launcher.is_some();
    let mut allowed_shell = None;
    let mut shell_echo = false;
    for row in rows {
        let payload = &row["payload"];
        if event(row, "task_started")
            && launcher.is_some_and(|probe| payload["turn_id"] == probe.neutral_turn)
        {
            before_neutral = false;
        }
        if event(row, "item_completed") {
            let item = &payload["item"];
            if item["type"] == "HookPrompt" {
                let fragments = item["fragments"]
                    .as_array()
                    .ok_or("native setup hook has no typed fragments")?;
                for fragment in fragments {
                    let text = fragment["text"]
                        .as_str()
                        .ok_or("native setup hook fragment has no text")?;
                    if text.contains("[ix-relay] from ") {
                        return Err(
                            "additional Relay HookPrompt input reached the native setup".into()
                        );
                    }
                }
            }
            if item["type"] == "CommandExecution" && item["source"] == "user_shell" {
                if !before_neutral || allowed_shell.is_some() {
                    return Err("additional native shell input reached the Fleet setup".into());
                }
                allowed_shell = launcher.and_then(|probe| probe.matching_command(item));
                if allowed_shell.is_none() {
                    return Err(
                        "native shell before neutral setup did not match the pinned launcher probe"
                            .into(),
                    );
                }
            }
        }
        if row["type"] == "response_item"
            && payload["type"] == "message"
            && payload["role"] == "user"
        {
            let metadata = &payload["internal_chat_message_metadata_passthrough"];
            if let (Some(parts), Some(sources)) = (
                payload["content"].as_array(),
                metadata["content_item_metadata"].as_array(),
            ) {
                for (part, source) in parts.iter().zip(sources) {
                    let source = &source["provenance"];
                    if source["type"] == "harness"
                        && source["hook"] == true
                        && part["text"]
                            .as_str()
                            .is_some_and(|text| text.contains("[ix-relay] from "))
                    {
                        return Err(
                            "additional Relay hook input was projected into the native setup"
                                .into(),
                        );
                    }
                }
            }
            if metadata["content_item_kinds"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "shell.user_command"))
            {
                let echo_matches = allowed_shell.is_some_and(|command| {
                    metadata["content_item_kinds"] == json!(["shell.user_command"])
                        && metadata["content_item_metadata"] == json!([{"provenance":{"type":"harness","hook":false}}])
                        && matches!(payload["content"].as_array().map(Vec::as_slice),
                            Some([part]) if part["type"] == "input_text" && part["text"].as_str()
                                .is_some_and(|text| text.starts_with(&format!("<user_shell_command>\n<command>\n{command}\n</command>\n<result>\nExit code: 0\n"))))
                });
                if !before_neutral || shell_echo || !echo_matches {
                    return Err("unexpected native shell response reached the Fleet setup".into());
                }
                shell_echo = true;
            }
        }
    }
    if allowed_shell.is_some() != shell_echo {
        return Err("the pinned launcher shell probe has no matching native response".into());
    }
    Ok(())
}

fn observed_measured_input(
    rows: &[Value],
    session: &str,
    prompt: &str,
) -> Result<Option<(Value, i64)>, String> {
    let Some((index, user)) = rows.iter().enumerate().find(|(_, row)| {
        event(row, "item_completed") && row["payload"]["item"]["type"] == "UserMessage"
    }) else {
        verify_setup_inputs(rows, None)?;
        return Ok(None);
    };
    let (turn, text) = native_input(user)?;
    let starts: Vec<_> = rows[..index]
        .iter()
        .filter(|row| event(row, "task_started"))
        .collect();
    if user["payload"]["thread_id"] != session
        || text != prompt
        || !matches!(starts.as_slice(), [start] if start["payload"]["turn_id"] == turn)
    {
        return Err(
            "native input after Fleet setup is not the sole exact measured work prompt".into(),
        );
    }
    verify_setup_inputs(&rows[..=index], None)?;
    let at = user["payload"]["completed_at_ms"]
        .as_i64()
        .filter(|at| {
            user["payload"]["started_at_ms"]
                .as_i64()
                .is_some_and(|start| 0 < start && start <= *at)
        })
        .ok_or("the exact measured native user item lacks a producer timestamp")?;
    Ok(Some((user.clone(), at)))
}

fn closed_turn<'a>(rows: &'a [Value], turn: &str) -> Result<Option<&'a Value>, String> {
    let events: Vec<_> = rows
        .iter()
        .filter(|row| {
            row["payload"]["turn_id"] == turn
                && ["task_started", "task_complete", "turn_aborted"]
                    .iter()
                    .any(|kind| event(row, kind))
        })
        .collect();
    match events.as_slice() {
        [start, done] if event(start, "task_started") && event(done, "task_complete") => {
            Ok(Some(done))
        }
        [start] if event(start, "task_started") => Ok(None),
        _ => {
            Err("native Fleet setup turn was interrupted or has ambiguous lifecycle events".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "01a2c76a-fde3-7670-ae57-216a667ba20b";
    const TURN: &str = "01a2c76c-a864-7730-b162-94f690b55051";
    const CLIENT: &str = "d6c2a1e5-5110-5f3a-8bd6-d838546b1018";
    const RECIPIENT: &str = "session/machine/thread";
    const SENDER: &str = "titan:swm1500-test:lead-watcher";
    const ATTEMPT: &str = "claim/session/machine/thread/1";
    const ORIGINAL_ID: &str = "21-0/1";

    fn original() -> FleetOriginal {
        FleetOriginal {
            id: ORIGINAL_ID.into(),
            recipient: RECIPIENT.into(),
            sent_at_ms: 19,
            assigned_at_ms: 20,
            claim_digest: "a1".repeat(32),
            rendered_body_sha256: format!(
                "{:x}",
                Sha256::digest(b"Assigned SWM-1510\n    Run the local test")
            ),
        }
    }

    fn receipt() -> Value {
        json!({
            "schema":1,"recipient":RECIPIENT,"session":SESSION,"batch":1,
            "claim":{"original_id":ORIGINAL_ID,"attempt_id":ATTEMPT},
            "acceptance":{"session":SESSION,"queued_submission":"01a2c76c-8b90-7211-9a53-7d1ab4d9e556","client_message":CLIENT,"first_observed_at_ms":23},
            "consumed":{"session":SESSION,"turn":TURN,"client_message":CLIENT,"first_observed_at_ms":25},
            "failure":null,"observed_late":null,
        })
    }

    fn transport() -> Value {
        let row = |outcome, attempt, at, evidence| {
            json!({"event":{"outcome":outcome,"attempt_id":attempt,
            "observed_at_ms":at,"evidence":evidence,"sender":SENDER,"target":RECIPIENT,"original_id":ORIGINAL_ID}})
        };
        json!({"events":[row("queued",None,21,None),row("attempt_started",Some(ATTEMPT),22,None),
            row("delivered",Some(ATTEMPT),24,Some("codex_queued")),row("acknowledged",Some(ATTEMPT),26,None)]})
    }

    #[test]
    fn protected_fleet_requires_the_exact_claim_acceptance_consumption_and_ack() {
        let original = original();
        let export = transport();
        let chain = delivery_chain(&export, &original, SENDER).unwrap().unwrap();
        let receipt = receipt();
        assert!(
            settlement(&receipt, &original, SESSION, &chain)
                .unwrap()
                .is_some()
        );
        let mut changed = receipt.clone();
        changed["consumed"]["client_message"] = json!(SESSION);
        assert!(settlement(&changed, &original, SESSION, &chain).is_err());

        let mut competing = export.clone();
        competing["events"][3]["event"]["attempt_id"] = json!("claim/other/1");
        assert!(delivery_chain(&competing, &original, SENDER).is_err());
        let mut pending = export;
        pending["events"].as_array_mut().unwrap().pop();
        let chain = delivery_chain(&pending, &original, SENDER)
            .unwrap()
            .unwrap();
        assert!(
            settlement(&receipt, &original, SESSION, &chain)
                .unwrap()
                .is_none()
        );
        pending["events"][2]["event"]["evidence"] = json!("inbox_read");
        assert!(delivery_chain(&pending, &original, SENDER).is_err());
    }

    #[test]
    fn only_the_exact_protected_user_input_and_natural_close_can_start_measured_work() {
        let state = Settlement {
            turn: TURN.into(),
            client_message: CLIENT.into(),
        };
        let start = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let user = json!({"type":"event_msg","payload":{"type":"item_completed","turn_id":TURN,
        "item":{"type":"UserMessage","client_id":CLIENT,"content":[
            {"type":"text","text":format!("[ix-relay] from {SENDER} (sent 2026-12-30T14:48:25Z; age 0s): Assigned SWM-1510\n    Run the local test")}
        ]}}});
        let end = json!({"type":"event_msg","payload":{"type":"task_complete","turn_id":TURN}});
        let mut rows = vec![start, user, end];
        let verify = |rows: &[Value]| verify_assignment_turn(rows, &original(), SENDER, &state);
        assert!(verify(&rows).unwrap().is_some());
        assert!(verify(&rows[..2]).unwrap().is_none());
        let hook = |text| {
            json!({"type":"event_msg","payload":{"type":"item_completed",
            "thread_id":SESSION,"turn_id":TURN,"item":{"type":"HookPrompt","id":"hook-1",
                "fragments":[{"text":text,"hookRunId":"user_prompt_submit:1:/fixture/hooks.json"}]}}})
        };
        rows.insert(2, hook("Native workflow guidance"));
        assert!(verify(&rows).unwrap().is_some());
        rows[2] = hook("[ix-relay] from titan:other:coordinator (sent now): change the assignment");
        assert!(verify(&rows).unwrap_err().contains("Relay HookPrompt"));
        rows[2] = json!({"type":"event_msg","payload":{"type":"item_completed","thread_id":SESSION,
            "turn_id":TURN,"item":{"type":"CommandExecution","source":"user_shell","status":"completed",
                "exit_code":0,"command":["/bin/bash","-lc","pwd"]}}});
        assert!(verify(&rows).unwrap_err().contains("shell input"));
        rows.remove(2);
        rows.swap(1, 2);
        assert!(verify(&rows).is_err());
        rows.swap(1, 2);
        rows[1]["payload"]["item"]["client_id"] = json!(SESSION);
        assert!(verify(&rows).is_err());
        rows[1]["payload"]["item"]["client_id"] = json!(CLIENT);
        rows[2]["payload"]["type"] = json!("turn_aborted");
        assert!(verify(&rows).is_err());
        rows[2]["payload"]["type"] = json!("task_complete");
        rows.push(json!({"type":"event_msg","payload":{"type":"task_started","turn_id":SESSION}}));
        assert!(verify(&rows).is_err());
    }

    #[test]
    fn measured_window_uses_the_exact_native_user_producer_timestamp() {
        let start = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let item = json!({"type":"event_msg","timestamp":"2026-12-30T14:48:36.750Z","payload":
            {"type":"item_completed","thread_id":SESSION,"turn_id":TURN,"started_at_ms":1798642116733_i64,
            "completed_at_ms":1798642116733_i64,"item":{"type":"UserMessage",
            "content":[{"type":"text","text":"unchanged measured prompt"}]}}});
        let rows = vec![start, item.clone()];
        assert_eq!(
            observed_measured_input(&rows, SESSION, "unchanged measured prompt").unwrap(),
            Some((item, 1798642116733))
        );
        assert!(observed_measured_input(&rows, SESSION, "other prompt").is_err());
        assert!(observed_measured_input(&rows, TURN, "unchanged measured prompt").is_err());
    }

    #[test]
    fn only_the_paired_pinned_launcher_shell_is_permitted_before_neutral_input() {
        // The CommandExecution JSON from the 18320800 launcher probe in
        // qv2pre4, with only its private run root replaced by /fixture.
        let command: String = serde_json::from_str(concat!(
            r#""umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- \"$resolved\") && "#,
            r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- \"$relay_resolved\") && "#,
            r#"[ \"$relay_resolved\" = '/fixture/lead-codex-home/.role-bin/agent-msg' ] && [ \"$relay_real\" = '/fixture/runtime/agent-msg' ] && "#,
            r#"printf \"%s\\\\n\" \"$CODEX_THREAD_ID\" \"$resolved\" \"$target\" \"$relay_resolved\" \"$relay_real\" > "#,
            r#"'/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/pending' && /usr/bin/mv -- "#,
            r#"'/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/pending' '/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/readback'""#,
        )).unwrap();
        let shell = json!({"type":"event_msg","payload":{"type":"item_completed","item":{
            "type":"CommandExecution","source":"user_shell","status":"completed","exit_code":0,
            "aggregated_output":"","command":["/bin/bash","-lc",command]}}});
        let response = json!({"type":"response_item","payload":{"type":"message","role":"user",
            "internal_chat_message_metadata_passthrough":{"content_item_kinds":["shell.user_command"],
                "content_item_metadata":[{"provenance":{"type":"harness","hook":false}}]},
            "content":[{"type":"input_text","text":format!("<user_shell_command>\n<command>\n{command}\n</command>\n<result>\nExit code: 0\nDuration: 1 seconds\nOutput:\n\n</result>\n</user_shell_command>")}] }});
        let neutral = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let launcher = LauncherProbe {
            home: Path::new("/fixture/lead-codex-home"),
            relay: Path::new("/fixture/runtime/agent-msg"),
            neutral_turn: TURN,
        };
        assert!(
            verify_setup_inputs(
                &[shell.clone(), response.clone(), neutral.clone()],
                Some(&launcher)
            )
            .is_ok()
        );
        let mut wrong_escape = shell.clone();
        wrong_escape["payload"]["item"]["command"][2] =
            json!(command.replacen(r#"%s\\n"#, r#"%s\n"#, 1));
        assert!(
            launcher
                .matching_command(&wrong_escape["payload"]["item"])
                .is_none()
        );
        assert!(verify_setup_inputs(&[shell.clone(), neutral.clone()], Some(&launcher)).is_err());
        assert!(verify_setup_inputs(&[neutral, shell, response], Some(&launcher)).is_err());
    }
}

pub(in super::super) struct Delivery {
    root: PathBuf,
    rollout: PathBuf,
    session: String,
    before_assignment: Vec<u8>,
    settled: Option<Settlement>,
}

impl Delivery {
    pub(in super::super) fn await_neutral(
        root: &Path,
        rollout: &Path,
        session: &str,
        board: &Path,
        relay: &Path,
        home: &Path,
        program: &str,
        lane: &str,
        pane: &str,
        herdr: &PrivateHerdr,
        redis: &PrivateRedis,
    ) -> Result<Self, String> {
        let (raw, turn, close) = poll(
            SETUP_BOUND,
            "the neutral native lead turn did not complete naturally",
            || {
                let mut raw = read_rollout(rollout)?;
                raw.truncate(
                    raw.iter()
                        .rposition(|byte| *byte == b'\n')
                        .map_or(0, |index| index + 1),
                );
                let rows = rollout_rows(&raw)?;
                let users = user_items(&rows);
                let [user] = users.as_slice() else {
                    return if users.is_empty() {
                        Ok(None)
                    } else {
                        Err("the neutral lead received additional user input".into())
                    };
                };
                let (turn, text) = native_input(user)?;
                if text != NEUTRAL {
                    return Err(
                        "the lead's first native input differs from the approved neutral setup"
                            .into(),
                    );
                }
                let complete = closed_turn(&rows, turn)?;
                if let Some(close) = complete {
                    check_user_in_turn(&rows, user, close, turn)?;
                    let launch = LauncherProbe {
                        home,
                        relay,
                        neutral_turn: turn,
                    };
                    verify_setup_inputs(&rows, Some(&launch))?;
                    if rows
                        .iter()
                        .skip_while(|row| !std::ptr::eq(*row, close))
                        .skip(1)
                        .any(|row| {
                            event(row, "task_started")
                                || event(row, "turn_aborted")
                                || event(row, "task_complete")
                        })
                    {
                        return Err(
                            "another native interaction followed the neutral turn before Fleet"
                                .into(),
                        );
                    }
                }
                Ok(complete.map(|close| (raw, turn.to_owned(), close.clone())))
            },
        )?;
        let idle = wait_idle(herdr, redis, pane, session)?;
        let work = read(redis, relay, &["work", "--lead", lane, "snapshot"])?;
        verify_binding(&work, lane, pane, Some(session))?;
        if !work["scope"].is_null()
            || work["assignments"]
                .as_array()
                .is_none_or(|rows| !rows.is_empty())
        {
            return Err("the naturally idle lead is not unassigned before Fleet".into());
        }
        let events = read(
            redis,
            board,
            &[
                "lead",
                "events",
                "--program",
                program,
                "--lane",
                lane,
                "--json",
            ],
        )?;
        retain(root, "declared-wait-neutral-board-events.json", &events)?;
        let stop = awaiting_stop(&events, program, lane, &work["binding"], &turn)?;
        retain(
            root,
            "declared-wait-neutral.json",
            &json!({"task_complete":close,"stop":stop,"native_work":work,"herdr":idle}),
        )?;
        Ok(Self {
            root: root.to_owned(),
            rollout: rollout.to_owned(),
            session: session.into(),
            before_assignment: raw,
            settled: None,
        })
    }

    pub(in super::super) fn settle(
        &mut self,
        relay: &Path,
        herdr: &PrivateHerdr,
        redis: &PrivateRedis,
        pane: &str,
        verify_no_fixture_request: impl Fn() -> Result<(), String>,
    ) -> Result<(), String> {
        let plan: Plan = read_retained(&self.root, super::PLAN)?;
        let original: FleetOriginal = read_retained(&self.root, ORIGINAL)?;
        let mut last_export = Value::Null;
        let mut last_receipt = Value::Null;
        let settled = poll(
            Duration::from_secs(65),
            "Fleet did not settle the exact protected native receipt",
            || {
                last_export = receipt_export(redis, relay, original.assigned_at_ms)?;
                let Some(chain) = delivery_chain(&last_export, &original, &plan.coordinator)?
                else {
                    return Ok(None);
                };
                last_receipt = read(
                    redis,
                    relay,
                    &[
                        "fleet-receipt",
                        "--recipient",
                        &original.recipient,
                        "--original",
                        &original.id,
                        "--attempt",
                        chain.attempt,
                    ],
                )?;
                settlement(&last_receipt, &original, &self.session, &chain)
            },
        );
        let evidence = require_fixture_proof([
            retain(
                &self.root,
                "declared-wait-fleet-transport-receipts.json",
                &last_export,
            ),
            retain(
                &self.root,
                "declared-wait-fleet-protected-receipt.json",
                &last_receipt,
            ),
        ]);
        let settled = match settled {
            Ok(settled) => {
                evidence?;
                settled
            }
            Err(error) => return require_fixture_proof([Err(error), evidence]),
        };
        let mut next_build_read = Instant::now();
        let (user, complete) = poll(
            SETUP_BOUND,
            "protected Fleet native setup turn did not close naturally",
            || {
                let raw = read_rollout(&self.rollout)?;
                if Instant::now() >= next_build_read {
                    verify_no_fixture_request()?;
                    next_build_read = Instant::now() + Duration::from_secs(2);
                }
                self.assignment_turn(&raw, &plan, &original, &settled)
            },
        )?;
        let idle = wait_idle(herdr, redis, pane, &self.session)?;
        if !read_inbox(&plan, &original.recipient)?.is_empty() {
            return Err(
                "protected Fleet settlement did not leave the exact ordinary inbox empty".into(),
            );
        }
        retain(
            &self.root,
            "declared-wait-fleet-native-setup.json",
            &json!({"original_id":original.id,
            "session":self.session,"native_user":user,"task_complete":complete,"herdr":idle}),
        )?;
        self.settled = Some(settled);
        Ok(())
    }

    pub(in super::super) fn verify_before_work(&self) -> Result<Vec<u8>, String> {
        let plan: Plan = read_retained(&self.root, super::PLAN)?;
        let original: FleetOriginal = read_retained(&self.root, ORIGINAL)?;
        let settled = self
            .settled
            .as_ref()
            .ok_or("Fleet setup was never settled")?;
        let raw = read_rollout(&self.rollout)?;
        if raw.last() != Some(&b'\n')
            || self
                .assignment_turn(&raw, &plan, &original, settled)?
                .is_none()
            || !read_inbox(&plan, &original.recipient)?.is_empty()
        {
            return Err(
                "the verified Fleet setup or exact empty inbox changed before the measured prompt"
                    .into(),
            );
        }
        Ok(raw)
    }

    pub(in super::super) fn observe_measured_input(
        &self,
        before_input: &[u8],
        prompt: &str,
    ) -> Result<i64, String> {
        let (item, observed_at_ms) = poll(
            Duration::from_secs(15),
            "the exact measured prompt did not produce its native user item",
            || {
                let raw = read_rollout(&self.rollout)?;
                let suffix = raw
                    .strip_prefix(before_input)
                    .ok_or("the verified Fleet rollout changed before the measured input")?;
                let rows = rollout_rows(suffix)?;
                observed_measured_input(&rows, &self.session, prompt)
            },
        )?;
        retain(
            &self.root,
            "declared-wait-measured-input.json",
            &json!({
                "session":self.session,"rollout":self.rollout,"observed_at_ms":observed_at_ms,"item":item,
            }),
        )?;
        Ok(observed_at_ms)
    }

    pub(in super::super) fn verify_session(
        &self,
        rollout: &Path,
        session: &str,
    ) -> Result<(), String> {
        if session != self.session || rollout != self.rollout {
            return Err(
                "the measured prompt did not retain the verified Fleet native session and rollout"
                    .into(),
            );
        }
        Ok(())
    }

    fn assignment_turn(
        &self,
        raw: &[u8],
        plan: &Plan,
        original: &FleetOriginal,
        settled: &Settlement,
    ) -> Result<Option<(Value, Value)>, String> {
        let suffix = raw
            .strip_prefix(self.before_assignment.as_slice())
            .ok_or("native lead rollout changed before its Fleet boundary")?;
        verify_assignment_turn(&rollout_rows(suffix)?, original, &plan.coordinator, settled)
    }
}
