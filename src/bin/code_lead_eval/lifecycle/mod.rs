// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeSet, path::Path};

use ix_board::agents::HerdrAgent;
use ix_trace_rs::implements;
use relay_core::CodexWakeRequest;
use relay_work_wire::Binding;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

mod continuity;
mod native;
mod tracker_update;

pub(crate) use continuity::{
    Continuity, InitialAssignment, Progress, Wake, evaluate_handoff, evaluate_recorded_handoffs,
    evaluate_run, evaluate_run_native, verify_assignment, verify_assignment_binding,
};
pub(crate) use native::Native;

/// Actual process identity paired with the generated role binding.
pub(crate) struct Launch<'a> {
    pub(crate) program: &'a str,
    pub(crate) binding: &'a Binding,
    pub(crate) role: &'a Value,
    pub(crate) process: &'a Value,
    pub(crate) agent: &'a HerdrAgent,
    pub(crate) workspace: &'a str,
    pub(crate) tab: &'a str,
    /// Read from the selected foreground process, without its other environment.
    pub(crate) codex_home: &'a Path,
    pub(crate) herdr_socket: &'a Path,
    pub(crate) started_ms: i64,
    pub(crate) observed_ms: i64,
    pub(crate) rollout: &'a str,
}

/// Exact installed paths supplied to the canonical role setup for this case.
pub(crate) struct HookPaths<'a> {
    pub(crate) board: &'a str,
    pub(crate) relay: &'a str,
    pub(crate) launcher: &'a str,
    pub(crate) association: &'a str,
}

/// A native hooks/list request and response for the loaded thread.
pub(crate) struct HookInventory<'a> {
    pub(crate) request: &'a Value,
    pub(crate) response: &'a Value,
    pub(crate) observed_ms: i64,
}

/// A1 checks the foreground command and its effective native permission profile.
#[implements("FR-053-AC-5", "FR-053-AC-6")]
pub(crate) fn evaluate_launch(launch: &Launch<'_>) -> Result<(), String> {
    let native = Native::read(launch.rollout, &launch.binding.session)?;
    evaluate_launch_native(launch, &native)
}

pub(crate) fn evaluate_launch_native(launch: &Launch<'_>, native: &Native) -> Result<(), String> {
    let process = launch_identity(launch)?;
    let argv = process["argv"]
        .as_array()
        .ok_or("Codex foreground argv is unavailable")?;
    verify_permission_argv(argv)?;
    if argv.get(1).is_some_and(|arg| arg == "resume")
        && argv.last().and_then(Value::as_str) != Some(&launch.binding.session)
    {
        return Err("resume argv names a different native session".into());
    }
    let applied = native
        .settings
        .iter()
        .filter(|setting| (launch.started_ms..=launch.observed_ms).contains(&setting.at_ms));
    let settings: Vec<_> = applied.collect();
    if settings.is_empty() || settings.iter().any(|setting| !setting.full_access) {
        return Err(
            "native Codex never applied full access with approval policy never for this launch"
                .into(),
        );
    }
    if native
        .approvals
        .iter()
        .any(|at| (launch.started_ms..=launch.observed_ms).contains(at))
        || launch.agent.agent_status == "blocked"
    {
        return Err("native approval or unresolved interactive dialog was observed".into());
    }
    Ok(())
}

pub(super) const FULL_ACCESS_MODE: &str = "danger-full-access";
pub(super) const NO_APPROVALS: &str = "never";

pub(super) fn verify_permission_argv(argv: &[Value]) -> Result<(), String> {
    if !argv.iter().any(|arg| arg == "--no-daemon") {
        return Err("foreground Codex was not launched through the direct role command".into());
    }
    for (flag, value) in [("-s", FULL_ACCESS_MODE), ("-a", NO_APPROVALS)] {
        if argv.iter().filter(|arg| *arg == flag).count() != 1
            || !argv
                .windows(2)
                .any(|pair| pair[0] == flag && pair[1] == value)
        {
            return Err(format!(
                "foreground Codex did not launch with {flag} {value}"
            ));
        }
    }
    Ok(())
}

pub(super) fn recorded_permission_profile(
    rollout: &str,
    session: &str,
) -> Result<Option<bool>, String> {
    let native = Native::read(rollout, session)?;
    Ok((!native.settings.is_empty())
        .then(|| native.settings.iter().all(|setting| setting.full_access)))
}

fn launch_identity<'a>(launch: &'a Launch<'_>) -> Result<&'a Value, String> {
    let binding = launch.binding;
    if binding.address != format!("{}:{}:{}", binding.machine, launch.workspace, launch.tab)
        || launch.role["lane"] != binding.address
        || launch.role["program"] != launch.program
        || launch.role["role"] != "code_lead"
        || !launch.codex_home.is_absolute()
        || launch.herdr_socket.to_str() != launch.role["socket"].as_str()
        || !launch.herdr_socket.is_absolute()
        || launch.started_ms <= 0
        || launch.observed_ms < launch.started_ms
    {
        return Err("launch does not match the generated role binding and exact Herdr lane".into());
    }
    if launch.agent.agent != "codex"
        || binding.kind != "codex"
        || launch.agent.session_id() != Some(&binding.session)
        || launch.agent.pane_id != binding.pane
    {
        return Err(
            "Herdr does not associate the exact pane and role with this Codex session".into(),
        );
    }
    let info = &launch.process["result"]["process_info"];
    if info["pane_id"] != binding.pane {
        return Err("foreground probe belongs to a different pane".into());
    }
    let mut matching = info["foreground_processes"]
        .as_array()
        .ok_or("Herdr has no foreground process inventory")?
        .iter()
        .filter(|process| process["name"] == "codex");
    let process = matching
        .next()
        .ok_or("Herdr has no foreground Codex process")?;
    if process["pid"] != binding.process_id || matching.next().is_some() {
        return Err(
            "Herdr foreground Codex process is ambiguous or outside the verified binding".into(),
        );
    }
    Ok(process)
}

/// A2 joins the canonical five handlers to the three granted facilities.
#[implements("FR-053-AC-5", "FR-057-AC-20")]
pub(crate) fn evaluate_hooks(
    launch: &Launch<'_>,
    paths: &HookPaths<'_>,
    hooks: &Value,
    effective: &HookInventory<'_>,
    board: &Value,
) -> Result<(), String> {
    let native = evaluate_loaded_hook_inventory(launch, paths, hooks, effective)?;
    if board["program"] != launch.program
        || !board["halt_declarations"].as_array().is_some_and(|rows| {
            rows.iter().any(|row| {
                let data = &row["data"];
                data["program"] == launch.program
                    && data["lane"] == launch.binding.address
                    && data["session"] == launch.binding.session
                    && data.get("child") == Some(&Value::Null)
                    && data["event"]["decision_point"] == "stop_legitimacy"
                    && data["event"]["stage"] == "computed"
                    && data["observed_ms"]
                        .as_i64()
                        .is_some_and(|at| (launch.started_ms..=launch.observed_ms).contains(&at))
                    && native.turns.iter().any(|turn| {
                        data["observed_ms"].as_i64().is_some_and(|at| {
                            turn.start <= at && turn.end.is_none_or(|end| at <= end)
                        })
                    })
            })
        })
    {
        return Err(
            "this role launch has no native main Stop audit in the exact bound session".into(),
        );
    }
    Ok(())
}

/// Verify the effective hooks of the bound Codex thread before judging its Stop.
#[implements("FR-053-AC-5", "FR-057-AC-20")]
pub(crate) fn evaluate_loaded_hook_inventory(
    launch: &Launch<'_>,
    paths: &HookPaths<'_>,
    hooks: &Value,
    effective: &HookInventory<'_>,
) -> Result<Native, String> {
    let process = launch_identity(launch)?;
    if launch.role["hooks"] != json!(["board_stop", "herdr_session", "relay"])
        || ![paths.board, paths.relay, paths.launcher, paths.association]
            .iter()
            .all(|path| Path::new(path).is_absolute())
        || hooks != &canonical_hooks(launch, paths)
    {
        return Err(
            "active role home does not have exactly the three canonical hook facilities".into(),
        );
    }
    effective_hooks(launch, effective, process, hooks)?;
    let native = Native::read(launch.rollout, &launch.binding.session)?;
    let hook_path = launch.codex_home.join("hooks.json");
    for id in native
        .hooks
        .iter()
        .filter(|hook| (launch.started_ms..=launch.observed_ms).contains(&hook.at_ms))
    {
        if id.value.splitn(3, ':').nth(2).map(Path::new) != Some(hook_path.as_path()) {
            return Err("native Codex reported a hook outside the configured role home".into());
        }
    }
    Ok(native)
}

fn effective_hooks(
    launch: &Launch<'_>,
    native: &HookInventory<'_>,
    process: &Value,
    configured: &Value,
) -> Result<(), String> {
    if native.request["method"] != "hooks/list"
        || native.request["params"]["threadId"] != launch.binding.session
        || native.request["params"].get("cwds").is_some()
        || native.request["id"].is_null()
        || native.response["id"] != native.request["id"]
        || !(launch.started_ms..=launch.observed_ms).contains(&native.observed_ms)
    {
        return Err("native effective hook inventory is unavailable for this loaded thread".into());
    }
    let rows = native.response["result"]["data"]
        .as_array()
        .ok_or("loaded thread did not provide an effective hook inventory")?;
    let [scope] = rows.as_slice() else {
        return Err(
            "effective hook inventory does not identify one exact execution environment".into(),
        );
    };
    if scope["cwd"].as_str().is_none()
        || scope["cwd"] != process["cwd"]
        || !scope["errors"].as_array().is_some_and(Vec::is_empty)
        || !scope["warnings"].as_array().is_some_and(Vec::is_empty)
    {
        return Err(
            "effective hook inventory is incomplete or belongs to a different checkout".into(),
        );
    }
    let active = scope["hooks"]
        .as_array()
        .ok_or("loaded thread has no hook handler list")?;
    let mut expected = BTreeSet::new();
    for (local, wire) in [
        ("SessionStart", "sessionStart"),
        ("UserPromptSubmit", "userPromptSubmit"),
        ("PostToolUse", "postToolUse"),
        ("Stop", "stop"),
    ] {
        let handlers = configured["hooks"][local][0]["hooks"]
            .as_array()
            .ok_or("canonical handlers unavailable")?;
        for handler in handlers {
            expected.insert((
                wire,
                handler["command"].as_str().unwrap_or_default(),
                handler["timeout"].as_u64().unwrap_or(0),
            ));
        }
    }
    let hook_file = launch.codex_home.join("hooks.json");
    for hook in active {
        if hook["enabled"] == false {
            continue;
        }
        let key = (
            hook["eventName"].as_str().unwrap_or_default(),
            hook["command"].as_str().unwrap_or_default(),
            hook["timeoutSec"].as_u64().unwrap_or(0),
        );
        if hook["enabled"] != true
            || hook["handlerType"] != "command"
            || hook["source"] != "user"
            || hook["trustStatus"] != "trusted"
            || !hook["matcher"].is_null()
            || hook["async"] == true
            || hook["sourcePath"].as_str().map(Path::new) != Some(hook_file.as_path())
            || !expected.remove(&key)
        {
            return Err("loaded thread has an extra, duplicate or untrusted effective hook".into());
        }
    }
    if !expected.is_empty() {
        return Err("loaded thread is missing a required trusted hook".into());
    }
    Ok(())
}

fn canonical_hooks(launch: &Launch<'_>, paths: &HookPaths<'_>) -> Value {
    let relay = format!("{} hook codex", shell_word(paths.relay));
    let start = format!(
        "bash {} session-start {} {}",
        shell_word(paths.launcher),
        shell_word(paths.association),
        shell_word(paths.relay)
    );
    let stop = format!(
        "{} lead stop --program {} --lane {} --enforce --require-halt --role-state code_lead",
        shell_word(paths.board),
        launch.program,
        shell_word(&launch.binding.address)
    );
    let handler =
        |command: &str, timeout: u8| json!({"type":"command","command":command,"timeout":timeout});
    json!({"hooks":{
        "SessionStart":[{"hooks":[handler(&start,7)]}],
        "UserPromptSubmit":[{"hooks":[handler(&relay,2)]}],
        "PostToolUse":[{"hooks":[handler(&relay,2)]}],
        "Stop":[{"hooks":[handler(&relay,2),handler(&stop,8)]}]
    }})
}

fn shell_word(path: &str) -> String {
    format!("'{}'", path.replace('\'', "'\\''"))
}

/// Independent ix-build and native binding observations on either side of a restart.
pub(crate) struct RestartSample<'a> {
    pub(crate) binding: Option<&'a Binding>,
    pub(crate) ix_build: &'a Value,
    pub(crate) at_ms: i64,
}

/// A3 requires the same running request and newly bound supervision after restart.
#[implements("FR-062-AC-1", "FR-062-AC-2", "FR-058-AC-2")]
pub(crate) fn evaluate_restart(
    program: &str,
    ticket: &str,
    request: &str,
    before: &RestartSample<'_>,
    after: &RestartSample<'_>,
    resumed_ms: i64,
    watcher: &Value,
) -> Result<(), String> {
    let old = before
        .binding
        .ok_or("pre-restart native binding is unavailable")?;
    let new = after.binding.ok_or_else(|| {
        format!("{ticket}: restart ended supervision; no post-restart native binding")
    })?;
    if old.session.is_empty()
        || old.session != new.session
        || old.address != new.address
        || old.machine != new.machine
        || old.pane != new.pane
        || old.process_id == new.process_id
        || old.kind != "codex"
        || new.kind != "codex"
        || !(before.at_ms < resumed_ms && resumed_ms <= after.at_ms)
    {
        return Err(format!(
            "{ticket}: exact same-session restart was not observed"
        ));
    }
    let old_running = observed_build(before, request, &old.address, ticket)?;
    let new_running = observed_build(after, request, &new.address, ticket)?;
    if old_running != new_running || old_running > before.at_ms {
        return Err(format!(
            "{ticket}: the original build did not remain running across restart"
        ));
    }
    let digest = format!("{:x}", Sha256::digest(request));
    let recipient = serde_json::to_value(new).map_err(|_| "post-restart binding is unavailable")?;
    let rows = watcher["recovery"]
        .as_array()
        .filter(|_| watcher["program"] == program && watcher["complete"] == true)
        .ok_or_else(|| {
            format!("{ticket}: post-restart watcher frame is incomplete or out of scope")
        })?;
    let mut matching = rows.iter().filter(|row| row["lane"] == new.address);
    let row = matching
        .next()
        .ok_or_else(|| format!("{ticket}: post-restart watcher has no observation for the lane"))?;
    if matching.next().is_some() {
        return Err(format!(
            "{ticket}: post-restart watcher has competing observations for the lane"
        ));
    }
    let wake = &row["codex_wake"];
    let registered = serde_json::from_value::<CodexWakeRequest>(wake["request"].clone());
    if row["outcome"] != "WAIT_REGISTERED"
        || row["ticket"] != ticket
        || wake["recipient"] != recipient
        || wake["attempt_sha256"] != digest
        || !registered.is_ok_and(|r| {
            r.version == 1
                && r.program == program
                && r.lane == new.address
                && r.ticket == ticket
                && r.attempt_sha256 == digest
                && r.running_at_ms == new_running
                && (resumed_ms..=after.at_ms).contains(&r.observed_at_ms)
        })
        || wake["expires_at_ms"]
            .as_i64()
            .is_none_or(|expires| expires <= after.at_ms)
    {
        return Err(format!(
            "{ticket}: post-restart watcher did not supervise the original running request"
        ));
    }
    Ok(())
}

fn observed_build(
    sample: &RestartSample<'_>,
    request: &str,
    lane: &str,
    ticket: &str,
) -> Result<i64, String> {
    let mut matches = sample.ix_build["requests"]
        .as_array()
        .ok_or("ix-build snapshot has no request inventory")?
        .iter()
        .filter(|row| row["request_id"] == request);
    let row = matches
        .next()
        .filter(|row| {
            row["owner"] == lane
                && row["ticket"] == ticket
                && row["lifecycle_state"] == "running"
                && row["suspect"] == false
        })
        .ok_or_else(|| format!("{ticket}: exact owned request is not verified running"))?;
    if matches.next().is_some() {
        return Err(format!("{ticket}: running request is ambiguous"));
    }
    row["running_at_ms"]
        .as_i64()
        .filter(|at| *at > 0)
        .ok_or_else(|| format!("{ticket}: running request has no producer start timestamp"))
}
