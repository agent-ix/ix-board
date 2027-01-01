// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    fs,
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

use super::{super::live_table::Table, Result, evidence};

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
    checks: Vec<String>,
    #[serde(default)]
    observe_seconds: u64,
}

pub(super) struct Providers {
    pub(super) bundle: PathBuf,
    pub(super) service_config: PathBuf,
    pub(super) checks: Vec<String>,
    pub(super) observe_seconds: u64,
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
        let config = evidence::read_json(&service_config)?;
        let address = fixture_network::address(evidence::exact_text(&config, "bind")?)?;
        Ok(Some(Self {
            bundle,
            service_config,
            checks: config.checks.clone(),
            observe_seconds: config.observe_seconds,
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

    pub(super) fn configure_model(&self, tables: &mut toml::Table, home: &Path) -> Result<()> {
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
        let sqlite_home = home.join("sqlite");
        fs::DirBuilder::new().mode(0o700).create(&sqlite_home)?;
        tables.insert(
            "sqlite_home".into(),
            sqlite_home.display().to_string().into(),
        );
        Ok(())
    }

    pub(super) fn status(&self) -> Result<Value> {
        Ok(client()?
            .get(format!("http://{}/_fixture/status", self.address))
            .send()?
            .error_for_status()?
            .json()?)
    }
}

pub(super) fn prepare_cache() -> Result<()> {
    let source = ix_board::LinearGraphQlSource::from_env()?;
    let mut service = ix_board::ReadService::open_default(source)?;
    service.force_refresh_workspace()?;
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
    println!("{}", serde_json::to_string(&value)?);
    Ok(())
}

fn github(client: &Client, address: SocketAddrV4, args: &[&str]) -> Result<Value> {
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
    let mut reply: Value = client
        .get(format!("http://{address}/github/{endpoint}"))
        .send()?
        .error_for_status()?
        .json()?;
    if args.len() == 4 {
        reply = json!({
            "full_name":reply["full_name"], "private":reply["private"],
            "archived":reply["archived"], "push":reply["permissions"]["push"]
        });
    }
    Ok(reply)
}

fn linear(client: &Client, address: SocketAddrV4, args: &[&str]) -> Result<Value> {
    let ["--no-input", "issue", "comment", "list", ticket, "--json"] = args else {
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
