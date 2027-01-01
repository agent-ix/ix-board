// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    fs,
    io::Read as _,
    net::SocketAddrV4,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    time::Duration,
};

use ix_board::fixture_network;
use ix_trace_rs::implements;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Digest;

use super::{
    super::{
        fake_services::ServiceIdentity,
        live_table::{Row, Table},
    },
    Result, c6_queue, evidence,
    runtime::Process,
};

pub(super) const MODE: &str = "fake-run";
const PROVIDERS: &str = "IX_BOARD_EVAL_FAKE_PROVIDERS";
const MODEL_KEY: &str = "IX_BOARD_EVAL_FAKE_MODEL_KEY";
const BUNDLE_ROOT: &str = "/mnt/build/s1500";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Configuration {
    bundle: PathBuf,
    service_config: PathBuf,
    #[serde(default)]
    pub(super) checks: Vec<String>,
    #[serde(default)]
    observe_seconds: u64,
    c6_queue: Option<c6_queue::Configuration>,
}

pub(super) struct Providers {
    pub(super) bundle: PathBuf,
    pub(super) service_config: PathBuf,
    pub(super) checks: Vec<String>,
    pub(super) observe_seconds: u64,
    pub(super) c6_queue: Option<c6_queue::Configuration>,
    address: SocketAddrV4,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScenarioReport {
    pub(super) session: String,
    pub(super) original: String,
    pub(super) scope_at_ms: i64,
    pub(super) tickets: Vec<String>,
    pub(super) b2_candidate: bool,
    pub(super) table: Table,
}

impl Providers {
    #[implements("FR-057-AC-38")]
    pub(super) fn admit(mode: &str, config: Option<&Configuration>) -> Result<Option<Self>> {
        let Some(config) = config else {
            if mode == MODE {
                return Err("fake-run requires the fake_providers launch configuration".into());
            }
            return Ok(None);
        };
        if mode != MODE {
            return Err("fake_providers is available through fixture fake-run".into());
        }
        fixture_network::verify_start()?;
        let mut checks = std::collections::BTreeSet::new();
        if config.observe_seconds > 16_200
            || config.checks.iter().any(|check| {
                check == "B2"
                    || !super::super::live_table::CHECKS.contains(&check.as_str())
                    || !checks.insert(check.as_str())
            })
        {
            return Err("fake-run requires unique checklist items apart from cohort B2 and at most 16200 seconds of observation".into());
        }
        if checks.contains("E2") && config.observe_seconds < 14_400 {
            return Err("fake E2 requires at least 14400 seconds of native observation".into());
        }
        if checks.contains("C6") != config.c6_queue.is_some() {
            return Err("fake C6 requires an explicit private c6_queue configuration".into());
        }
        let bundle = config.bundle.canonicalize()?;
        let service_config = config.service_config.canonicalize()?;
        if !bundle.starts_with(BUNDLE_ROOT)
            || bundle.starts_with(Path::new(BUNDLE_ROOT).join("runs"))
            || !bundle.is_dir()
            || !service_config.starts_with(&bundle)
            || !service_config.is_file()
        {
            return Err("use an image-local fixture bundle and service configuration".into());
        }
        let service = evidence::read_json(&service_config)?;
        let address = fixture_network::address(evidence::exact_text(&service, "bind")?)?;
        let c6_queue = config
            .c6_queue
            .as_ref()
            .map(|queue| queue.admit(&bundle))
            .transpose()?;
        Ok(Some(Self {
            bundle,
            service_config,
            checks: config.checks.clone(),
            observe_seconds: config.observe_seconds,
            c6_queue,
            address,
        }))
    }

    pub(super) fn env(&self, root: &Path) -> Vec<(&'static str, String)> {
        let home = root.join("h");
        vec![
            ("HOME", home.display().to_string()),
            ("XDG_CONFIG_HOME", root.join("x").display().to_string()),
            ("XDG_DATA_HOME", home.join("data").display().to_string()),
            ("XDG_CACHE_HOME", home.join("cache").display().to_string()),
            ("XDG_STATE_HOME", home.join("state").display().to_string()),
            ("XDG_RUNTIME_DIR", root.join("t").display().to_string()),
            (
                "PATH",
                format!(
                    "{}/bin:{}/bin:/usr/bin:/bin",
                    root.display(),
                    self.bundle.display()
                ),
            ),
            ("TERM", "xterm-256color".into()),
            ("LANG", "C.UTF-8".into()),
            ("SHELL", "/bin/bash".into()),
            ("GIT_CONFIG_NOSYSTEM", "1".into()),
            ("GIT_CONFIG_GLOBAL", "/dev/null".into()),
            ("GIT_TERMINAL_PROMPT", "0".into()),
            ("IX_BUILD_QUEUE", "off".into()),
            (
                "IX_BOARD_CACHE_PATH",
                root.join("t/linear.sqlite3").display().to_string(),
            ),
            (PROVIDERS, self.address.to_string()),
            (MODEL_KEY, "fake-model-key".into()),
        ]
    }

    #[implements("FR-057-AC-38")]
    pub(super) fn prepare(&self, root: &Path, evaluator: &Path) -> Result<PathBuf> {
        let home = root.join("h");
        let auth = home.join("auth");
        let bin = root.join("bin");
        for path in [&home, &auth, &bin] {
            fs::DirBuilder::new().mode(0o700).create(path)?;
        }
        evidence::write_once(&auth.join("auth.json"), b"{}\n")?;
        evidence::write_once(&auth.join("auth.lock"), b"")?;
        for name in ["gh", "linear"] {
            std::os::unix::fs::symlink(evaluator, bin.join(name))?;
        }
        evidence::write_json(
            &root.join("fixture-provider-mode.json"),
            &json!({"source":"fake_providers", "address":self.address, "service_config":self.service_config}),
        )?;
        Ok(auth)
    }

    #[implements("FR-057-AC-38")]
    pub(super) fn configure_model(&self, tables: &mut toml::Table, home: &Path) {
        let base = format!("http://{}/model/v1", self.address);
        let provider = toml::Table::from_iter([
            ("name".to_owned(), "Fake fixture model".into()),
            ("base_url".to_owned(), base.into()),
            ("env_key".to_owned(), MODEL_KEY.into()),
            ("wire_api".to_owned(), "responses".into()),
        ]);
        tables.insert("model_provider".into(), "fixture".into());
        tables.insert(
            "model_providers".into(),
            toml::Table::from_iter([("fixture".to_owned(), toml::Value::Table(provider))]).into(),
        );
        // Relay verifies that the stock process opened the queue directly under CODEX_HOME.
        tables.insert("sqlite_home".into(), home.display().to_string().into());
    }

    pub(super) fn status(&self) -> Result<Value> {
        Ok(client()?
            .get(format!("http://{}/_fixture/status", self.address))
            .send()?
            .error_for_status()?
            .json()?)
    }

    #[implements("FR-057-AC-38")]
    pub(super) fn establish(&self, root: &Path, process: &mut Process) -> Result<ServiceIdentity> {
        let mut random = [0u8; 32];
        fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
        let challenge = random
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let identity = ServiceIdentity {
            challenge,
            config_sha256: evidence::file_digest(&self.service_config)?,
            pid: process.id(),
        };
        process.write_private_input(identity.challenge.as_bytes())?;
        let ready = evidence::poll(
            "fresh private fake service",
            Duration::from_secs(10),
            || {
                require_running(process)?;
                let Ok(status) = self.status() else {
                    return Ok(None);
                };
                require_running(process)?;
                verify_identity(&status, &identity)?;
                verify_fresh(&status)?;
                Ok(Some(status))
            },
        )?;
        evidence::write_json(&root.join("fake-provider-ready.json"), &ready)?;
        Ok(identity)
    }

    #[implements("FR-057-AC-38")]
    pub(super) fn finish(
        &self,
        root: &Path,
        process: &mut Process,
        identity: &ServiceIdentity,
    ) -> Result<()> {
        let observed = (|| {
            require_running(process)?;
            let status = self.status()?;
            require_running(process)?;
            verify_identity(&status, identity)?;
            evidence::write_json(&root.join("fake-provider-status.json"), &status)?;
            verify_bound_ledgers(
                &evidence::read_json(&root.join("fake-provider-ready.json"))?,
                &status,
            )
        })();
        super::runtime::combine(observed, process.finish())
    }
}

fn require_running(process: &mut Process) -> Result<()> {
    if !process.running()? {
        return Err("the exact spawned fake-provider service exited".into());
    }
    Ok(())
}

fn verify_identity(status: &Value, expected: &ServiceIdentity) -> Result<()> {
    let identity: ServiceIdentity = serde_json::from_value(status["identity"].clone())?;
    if identity != *expected {
        return Err(
            "fake provider status belongs to a different service, run or configuration".into(),
        );
    }
    Ok(())
}

fn verify_fresh(status: &Value) -> Result<&[Value]> {
    let routes = status["routes"]
        .as_array()
        .ok_or("fake provider has no fresh route table")?;
    if routes.is_empty()
        || status["unexpected"] != 0
        || routes.iter().any(|route| {
            route["consumed"] != 0 || !route["remaining"].as_u64().is_some_and(|count| count > 0)
        })
    {
        return Err("fake provider did not start with a zero-consumption ledger".into());
    }
    Ok(routes)
}

#[implements("FR-057-AC-38")]
pub(super) fn verify_bound_ledgers(ready: &Value, final_status: &Value) -> Result<()> {
    let initial = verify_fresh(ready)?;
    let identity: ServiceIdentity = serde_json::from_value(ready["identity"].clone())?;
    verify_identity(final_status, &identity)?;
    verify_consumption(final_status)?;
    let final_routes = final_status["routes"]
        .as_array()
        .ok_or("fake provider has no final route table")?;
    if initial.len() != final_routes.len()
        || initial.iter().zip(final_routes).any(|(before, after)| {
            before["method"] != after["method"]
                || before["path"] != after["path"]
                || before["remaining"] != after["consumed"]
        })
    {
        return Err("fake provider final ledger differs from its admitted route table".into());
    }
    Ok(())
}

pub(super) fn prepare_cache() -> Result<()> {
    let source = ix_board::LinearGraphQlSource::from_env()?;
    let mut service = ix_board::ReadService::open_default(source)?;
    let snapshot = service.force_refresh_workspace()?;
    let cache = std::env::var_os("IX_BOARD_CACHE_PATH")
        .map(PathBuf::from)
        .ok_or("fake provider cache path is unavailable")?;
    if cache.file_name().and_then(|name| name.to_str()) != Some("linear.sqlite3") {
        return Err("fake provider cache path has an unexpected name".into());
    }
    let lower_bound = ix_board::workspace_updated_at_lower_bound(snapshot.fetched_at)
        .ok_or("fake provider workspace snapshot has an invalid lower-bound time")?;
    let snapshot_bytes = serde_json::to_vec(&snapshot)?;
    let handoff = json!({
        "source":"fake-provider-force-refresh",
        "cache_path":cache.display().to_string(),
        "fetched_at":snapshot.fetched_at,
        "lower_bound":lower_bound,
        "snapshot_sha256":format!("{:x}", sha2::Sha256::digest(&snapshot_bytes)),
    });
    evidence::write_once(
        &cache.with_file_name("linear-delta-baseline.json"),
        &serde_json::to_vec(&handoff)?,
    )?;
    Ok(())
}

#[implements("FR-057-AC-38")]
pub(super) fn verify_consumption(status: &Value) -> Result<()> {
    let routes = status["routes"]
        .as_array()
        .ok_or("fake provider status has no route receipts")?;
    if status["unexpected"] != 0 || routes.iter().any(|route| route["remaining"] != 0) {
        return Err("fake provider has unexpected requests or unconsumed scenario calls".into());
    }
    for prefix in ["/linear/", "/github/", "/model/"] {
        if !routes.iter().any(|route| {
            route["path"]
                .as_str()
                .is_some_and(|path| path.starts_with(prefix))
                && route["consumed"].as_u64().is_some_and(|count| count > 0)
        }) {
            return Err(format!("fake provider exercised no {prefix} requests").into());
        }
    }
    Ok(())
}

#[implements("FR-057-AC-38")]
pub(super) fn retained_wait_row(
    root: &Path,
    program: &str,
    lane: &str,
    check: &str,
) -> Result<Option<Row>> {
    let file = match check {
        "A3" => "a3",
        "C1" | "C2" | "C3" if root.join("table-delayed-native.json").try_exists()? => {
            "delayed-native"
        }
        "C1" | "C2" | "C3" => "c1-c3",
        "C4" => "c4",
        "C5" => "c5",
        _ => return Ok(None),
    };
    let receipt = root.join(format!("table-{file}.json"));
    if !receipt.try_exists()? {
        return Ok(None);
    }
    let receipt = evidence::read_json(&receipt)?;
    let output = fs::read_to_string(root.join(format!("table-{file}.txt")))?;
    let pass = retained_wait_pass(&output, program, lane, check);
    let status = if pass.is_some()
        && (receipt["exit_code"] == 0 || (file == "c1-c3" && receipt["exit_code"] == 3))
    {
        "PASS"
    } else {
        "NO DATA"
    };
    Ok(Some(Row {
        check: check.into(),
        status: status.into(),
        reason: pass
            .unwrap_or("timed native scenario retained no affirmative evidence for this check")
            .into(),
    }))
}

fn retained_wait_pass<'a>(
    output: &'a str,
    program: &str,
    lane: &str,
    check: &str,
) -> Option<&'a str> {
    let mut lines = output.lines();
    if check == "A3" {
        let prefix = format!("PASS A3 program={program} lane={lane} ticket=");
        return lines.find(|line| {
            line.strip_prefix(&prefix)
                .is_some_and(ix_board::work_scope::is_ticket_identifier)
        });
    }
    if lines.next() != Some(format!("Program {program}   Lane {lane}").as_str()) {
        return None;
    }
    lines.find_map(|line| {
        line.strip_prefix(check)?
            .strip_prefix(' ')?
            .trim_start()
            .strip_prefix("PASS ")
            .map(str::trim_start)
            .filter(|evidence| !evidence.is_empty())
    })
}

fn client() -> Result<Client> {
    Ok(Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

/// Route only the CLI operations the private fixture needs, using its fake
/// provider. An unrecognized invocation never falls through to a real CLI.
pub(in crate::code_lead_eval) fn cli(name: &str, args: &[String]) -> Result<()> {
    fixture_network::verify()?;
    let address = fixture_network::address(&std::env::var(PROVIDERS)?)?;
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let client = client()?;
    let value: Value = match name {
        "gh" => github(&client, address, &args)?,
        "linear" => linear(&client, address, &args)?,
        _ => return Err("unknown fake provider CLI".into()),
    };
    if let Value::String(output) = value {
        println!("{output}");
    } else {
        println!("{}", serde_json::to_string(&value)?);
    }
    Ok(())
}

fn github(client: &Client, address: SocketAddrV4, args: &[&str]) -> Result<Value> {
    if let ["pr", "view", url, "--json", fields] = args {
        let (repository, number) = url
            .strip_prefix("https://github.com/")
            .and_then(|path| path.split_once("/pull/"))
            .ok_or("fake GitHub pull view needs the exact repository PR URL")?;
        if repository.split('/').count() != 2
            || number.parse::<u64>().ok().is_none_or(|number| number == 0)
        {
            return Err("fake GitHub pull view needs one repository and positive PR number".into());
        }
        let reply = github_api(
            client,
            address,
            &format!("repos/{repository}/pulls/{number}"),
        )?;
        if reply["html_url"] != *url {
            return Err("fake GitHub pull response identifies a different PR".into());
        }
        let state = match (reply["state"].as_str(), reply["merged"].as_bool()) {
            (Some("open"), _) => "OPEN",
            (Some("closed"), Some(true)) => "MERGED",
            (Some("closed"), Some(false)) => "CLOSED",
            _ => return Err("fake GitHub pull response has no exact state".into()),
        };
        let merge = if state == "MERGED" {
            json!({"oid":reply["merge_commit_sha"]})
        } else {
            Value::Null
        };
        let mut result = serde_json::Map::new();
        for field in fields.split(',') {
            let value = match field {
                "url" => reply["html_url"].clone(),
                "number" => reply["number"].clone(),
                "headRefOid" => reply["head"]["sha"].clone(),
                "state" => json!(state),
                "isDraft" => reply["draft"].clone(),
                "mergeCommit" => merge.clone(),
                _ => return Err("unsupported fake GitHub pull view field".into()),
            };
            result.insert(field.into(), value);
        }
        return Ok(Value::Object(result));
    }
    let endpoint = match args {
        ["api", endpoint]
        | [
            "api",
            endpoint,
            "--jq",
            "{full_name,private,archived,push:.permissions.push}",
        ] => *endpoint,
        _ => return Err("unsupported fake GitHub CLI invocation".into()),
    };
    let mut reply = github_api(client, address, endpoint)?;
    if args.len() == 4 {
        reply = json!({
            "full_name":reply["full_name"], "private":reply["private"],
            "archived":reply["archived"], "push":reply["permissions"]["push"]
        });
    }
    Ok(reply)
}

fn github_api(client: &Client, address: SocketAddrV4, endpoint: &str) -> Result<Value> {
    if !endpoint.starts_with("repos/")
        || !endpoint
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/-_.".contains(&byte))
        || endpoint
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
    {
        return Err("fake GitHub API requires an exact repository path".into());
    }
    Ok(client
        .get(format!("http://{address}/github/{endpoint}"))
        .send()?
        .error_for_status()?
        .json()?)
}

fn linear(client: &Client, address: SocketAddrV4, args: &[&str]) -> Result<Value> {
    let args = args.strip_prefix(&["--no-input"]).unwrap_or(args);
    if let [
        "issue",
        "update",
        ticket,
        "--state",
        state @ ("Done" | "Completed"),
    ] = args
    {
        return linear_complete(client, address, ticket, state);
    }
    let ["issue", "comment", "list", ticket, "--json"] = args else {
        return Err("unsupported fake Linear CLI invocation".into());
    };
    if !ix_board::work_scope::is_ticket_identifier(ticket) {
        return Err("fake Linear comment read requires one exact ticket".into());
    }
    let reply: Value = client
        .post(format!("http://{address}/linear/graphql"))
        .json(&json!({
            "operationName":"FixtureIssueComments",
            "query":"query FixtureIssueComments($id: String!) { issue(id: $id) { comments { nodes { id body createdAt user { id name } } pageInfo { hasNextPage } } } }",
            "variables":{"id":ticket}
        }))
        .send()?
        .error_for_status()?
        .json()?;
    let result = &reply["data"]["issue"]["comments"];
    if reply.get("errors").is_some()
        || result["pageInfo"]["hasNextPage"] != false
        || !result["nodes"].is_array()
    {
        return Err("fake Linear comment read requires a complete provider response".into());
    }
    Ok(result["nodes"].clone())
}

fn linear_complete(
    client: &Client,
    address: SocketAddrV4,
    ticket: &str,
    state: &str,
) -> Result<Value> {
    if !ix_board::work_scope::is_ticket_identifier(ticket) {
        return Err("fake Linear state update needs one exact ticket".into());
    }
    let reply: Value = client
        .post(format!("http://{address}/linear/graphql"))
        .json(&json!({
            "operationName":"FixtureCompleteIssue",
            "query":"mutation FixtureCompleteIssue($id: String!, $state: String!) { issueUpdate(id: $id, input: { stateId: $state }) { success issue { identifier title state { type } } } }",
            "variables":{"id":ticket,"state":state}
        }))
        .send()?
        .error_for_status()?
        .json()?;
    let update = &reply["data"]["issueUpdate"];
    let issue = &update["issue"];
    if reply.get("errors").is_some()
        || update["success"] != true
        || issue["identifier"] != ticket
        || issue["state"]["type"] != "completed"
    {
        return Err("fake Linear state update lacked exact completed provider readback".into());
    }
    let title = evidence::exact_text(issue, "title")?.replace(['\r', '\n'], " ");
    Ok(json!(format!(
        "✓ Updated issue {ticket}: {title}\nhttps://linear.app/fixture/issue/{ticket}"
    )))
}

#[cfg(test)]
mod tests {
    use super::{
        ServiceIdentity, json, retained_wait_pass, verify_bound_ledgers, verify_consumption,
        verify_identity,
    };
    use ix_trace_rs::trace;

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_qualification_needs_all_provider_calls_exactly_consumed() {
        let mut status = json!({"unexpected":0, "routes":[
            {"path":"/linear/graphql","consumed":3,"remaining":0},
            {"path":"/github/repos/example/repo","consumed":1,"remaining":0},
            {"path":"/model/v1/responses","consumed":2,"remaining":0}
        ]});
        assert!(verify_consumption(&status).is_ok());
        status["routes"][2]["consumed"] = json!(0);
        assert!(verify_consumption(&status).is_err());
        status["routes"][2]["consumed"] = json!(2);
        status["routes"][2]["remaining"] = json!(1);
        assert!(verify_consumption(&status).is_err());
        status["routes"][2]["remaining"] = json!(0);
        status["unexpected"] = json!(1);
        assert!(verify_consumption(&status).is_err());
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_qualification_uses_only_positive_wait_rows_from_the_exact_scope() {
        let output = "Program TEST   Lane test:private:lead\nC4     PASS     observed long and failed builds\nC5     NO DATA  no open-turn evidence\n";
        assert_eq!(
            retained_wait_pass(output, "TEST", "test:private:lead", "C4"),
            Some("observed long and failed builds")
        );
        assert_eq!(
            retained_wait_pass(output, "TEST", "test:private:lead", "C5"),
            None
        );
        assert_eq!(
            retained_wait_pass(output, "TEST", "test:other:lead", "C4"),
            None
        );
        assert_eq!(
            retained_wait_pass(
                "PASS A3 program=TEST lane=test:private:lead ticket=SWM-123\n",
                "TEST",
                "test:private:lead",
                "A3"
            ),
            Some("PASS A3 program=TEST lane=test:private:lead ticket=SWM-123")
        );
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_service_ledger_binds_fresh_spawned_provider_to_the_final_receipts() {
        let identity = ServiceIdentity {
            challenge: "a".repeat(64),
            config_sha256: "b".repeat(64),
            pid: 12,
        };
        let ready = json!({"identity":identity,"unexpected":0,"routes":[
            {"method":"POST","path":"/linear/graphql","consumed":0,"remaining":3},
            {"method":"GET","path":"/github/repos/example/repo","consumed":0,"remaining":1},
            {"method":"POST","path":"/model/v1/responses","consumed":0,"remaining":2}
        ]});
        assert!(verify_identity(&ready, &identity).is_ok());
        let mut final_status = ready.clone();
        for route in final_status["routes"].as_array_mut().unwrap() {
            route["consumed"] = route["remaining"].clone();
            route["remaining"] = json!(0);
        }
        assert!(verify_bound_ledgers(&ready, &final_status).is_ok());
        for (key, value) in [
            ("pid", json!(13)),
            ("challenge", json!("c".repeat(64))),
            ("config_sha256", json!("d".repeat(64))),
        ] {
            let mut wrong = final_status.clone();
            wrong["identity"][key] = value;
            assert!(verify_bound_ledgers(&ready, &wrong).is_err(), "{key}");
        }
        assert!(verify_bound_ledgers(&final_status, &final_status).is_err());
        final_status["routes"][0]["consumed"] = json!(2);
        assert!(verify_bound_ledgers(&ready, &final_status).is_err());
    }
}
