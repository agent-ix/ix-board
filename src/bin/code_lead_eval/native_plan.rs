// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Provision the declared-rule plan inside the disposable Board program.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::{Value, json};

use super::{
    FIXTURE_HEAD, FIXTURE_ORIGIN, FIXTURE_REPOSITORY, LiveArgs, PrivateRedis, RUNNABLE_TICKET,
    git_output, lane_parts, output_json, path_arg, seed_private_program, verify_fixture_source,
    write_once,
};

const KB_REVISION: &str = "5a04c180b557954b4b9294f2529cce1d892dc6df";
const CHANGE_TREE: &str = "603d39df077da207d79e1aca3ad5cbff2909538a";
const CHANGE_PACK: &str = "rules/code-factory-change";
const FSL_SHA256: &str = "aa284cce65e2e746f495e1fcbed3cf82d2c9a8f8290d6bf3a6413900a1f07f91";
const LIFECYCLE: &str = "SM-CODE-FACTORY-CHANGE";

pub(super) fn provision(
    args: &LiveArgs,
    board: &Path,
    root: &Path,
    runtime: &Path,
    socket_dir: &Path,
) -> Result<(), String> {
    let kb = args
        .plan_kb
        .as_deref()
        .ok_or("missing declared plan KB checkout")?;
    let fsl = args
        .plan_fsl
        .as_deref()
        .ok_or("missing declared plan FSL executable")?;
    let pack = verified_change_pack(kb)?;
    let fsl = super::runtime::stage_executable(
        fsl,
        &runtime.join("ix-fsl"),
        Some(FSL_SHA256),
        "declared plan FSL evaluator",
    )?;
    let source = verify_fixture_source(&args.fixture_source)?;
    let origin = git_output(&source, ["remote", "get-url", "origin"])?;
    if !matches!(
        origin.trim(),
        FIXTURE_ORIGIN | "git@github.com:agent-ix/aidlc-swm-1306-qualification.git"
    ) {
        return Err("declared plan source is not the exact qualification repository".into());
    }
    retain(
        root,
        "plan-source.json",
        &json!({
            "repository": FIXTURE_REPOSITORY, "checkout_head": FIXTURE_HEAD,
            "kb_revision": KB_REVISION, "change_pack": pack, "change_pack_tree": CHANGE_TREE,
            "fsl": fsl, "fsl_sha256": FSL_SHA256,
        }),
    )?;

    let relay = PrivateRedis::start(socket_dir, &args.session)?;
    let lane = lane_parts(&args.lane)?;
    let coordinator = format!("{}:{}:coordinator", lane[0], lane[1]);
    seed_private_program(args, board, &relay, &coordinator)?;
    let scope = board_read(
        board,
        &relay,
        ["scope", "show", "--program", &args.program, "--json"],
    )?;
    verify_program_scope(&scope, &args.program)?;
    retain(root, "plan-program-scope.json", &scope)?;

    let plan = PlanSource {
        board,
        relay: &relay,
        program: &args.program,
        pack: &pack,
        fsl: &fsl,
    };
    let before = plan.read(None)?;
    retain(root, "plan-before.json", &before)?;
    let revision = verify_unplanned_source(&before, &args.program)?;
    let added = plan.add(revision)?;
    retain(root, "plan-added.json", &added)?;
    let (revision, event) = verify_addition(&added, &args.program, revision)?;
    let after = plan.read(Some(RUNNABLE_TICKET))?;
    retain(root, "plan-after.json", &after)?;
    verify_plan_item(&after, &args.program, revision, event)?;
    let after_scope = board_read(
        board,
        &relay,
        ["scope", "show", "--program", &args.program, "--json"],
    )?;
    if after_scope != scope {
        return Err("the private program scope changed during plan provisioning".into());
    }

    Err(format!(
        "{RUNNABLE_TICKET} was read back as Planned at private program revision {revision}. Ready requires an authenticated private planner's approve_queue event; the native fixture has no qualifying planner path yet"
    ))
}

struct PlanSource<'a> {
    board: &'a Path,
    relay: &'a PrivateRedis,
    program: &'a str,
    pack: &'a Path,
    fsl: &'a Path,
}

impl PlanSource<'_> {
    fn read(&self, ticket: Option<&str>) -> Result<Value, String> {
        self.command(std::iter::once("show").chain(ticket))
    }

    fn add(&self, revision: u64) -> Result<Value, String> {
        self.command([
            "--revision",
            &revision.to_string(),
            "add",
            RUNNABLE_TICKET,
            "--repository",
            FIXTURE_REPOSITORY,
        ])
    }

    fn command<'a>(&self, args: impl IntoIterator<Item = &'a str>) -> Result<Value, String> {
        let output = Command::new(self.board)
            .args([
                "plan",
                "--program",
                self.program,
                "--change-pack",
                path_arg(self.pack)?,
                "--fsl",
                path_arg(self.fsl)?,
                "--json",
            ])
            .args(args)
            .env_remove("IX_BOARD_PLAN_BATCH_PACK")
            .env_remove("IX_BOARD_PLAN_LANDING_PACK")
            .envs(self.relay.env())
            .output()
            .map_err(|error| format!("run the private declared plan command: {error}"))?;
        output_json("private declared plan command", output)
    }
}

fn board_read<const N: usize>(
    board: &Path,
    relay: &PrivateRedis,
    args: [&str; N],
) -> Result<Value, String> {
    let output = Command::new(board)
        .args(args)
        .envs(relay.env())
        .output()
        .map_err(|error| format!("read the private Board program: {error}"))?;
    output_json("read the private Board program", output)
}

fn verified_change_pack(root: &Path) -> Result<PathBuf, String> {
    let root = root
        .canonicalize()
        .map_err(|error| format!("resolve the declared plan KB checkout: {error}"))?;
    if git_output(&root, ["rev-parse", "HEAD"])?.trim() != KB_REVISION
        || git_output(&root, ["rev-parse", "HEAD:rules/code-factory-change"])?.trim() != CHANGE_TREE
        || !git_output(&root, ["status", "--porcelain", "--untracked-files=all"])?
            .trim()
            .is_empty()
    {
        return Err(
            "declared plan requires the clean pinned KB checkout and change-pack tree".into(),
        );
    }
    let pack = root.join(CHANGE_PACK);
    if pack.canonicalize().ok().as_ref() != Some(&pack) {
        return Err("declared change pack is not in the pinned checkout".into());
    }
    Ok(pack)
}

fn verify_program_scope(scope: &Value, program: &str) -> Result<(), String> {
    if scope["owner"]["kind"] != "program"
        || scope["owner"]["id"] != program
        || scope["scope"]["set_at_ms"]
            .as_i64()
            .is_none_or(|at| at <= 0)
        || !matches!(scope["scope"]["refs"].as_array().map(Vec::as_slice),
            Some([entry]) if entry["kind"] == "ticket" && entry["id"] == RUNNABLE_TICKET)
    {
        return Err(
            "private program scope does not contain exactly the declared-rule fixture ticket"
                .into(),
        );
    }
    Ok(())
}

fn verify_unplanned_source(report: &Value, program: &str) -> Result<u64, String> {
    let unplanned = &report["planning"]["unplanned"];
    if report["format"] != "plan-show/1"
        || report["program"] != program
        || report["full_plan"] != true
        || !report["plan"]["changes"]
            .as_array()
            .is_some_and(Vec::is_empty)
        || unplanned["tracker"]["status"] != "available"
        || unplanned["tracker"]["stale"] != false
        || !matches!(unplanned["tickets"].as_array().map(Vec::as_slice),
            Some([ticket]) if ticket["identifier"] == RUNNABLE_TICKET
                && ticket["state"] == "Specced" && ticket["plan_only"] == false)
    {
        return Err(
            "private plan did not read back the single unplanned Specced ticket from the tracker"
                .into(),
        );
    }
    report["revision"]
        .as_u64()
        .filter(|revision| *revision > 0)
        .ok_or_else(|| "private plan readback did not contain a current program revision".into())
}

fn verify_addition<'a>(
    receipt: &'a Value,
    program: &str,
    before: u64,
) -> Result<(u64, &'a Value), String> {
    let revision = before
        .checked_add(1)
        .ok_or("private plan revision overflow")?;
    let event = match receipt["events"].as_array().map(Vec::as_slice) {
        Some([event])
            if event["command"] == "add"
                && event["item"] == RUNNABLE_TICKET
                && event["to"] == "Planned"
                && event["at_ms"].as_i64().is_some_and(|at| at > 0) =>
        {
            event
        }
        _ => return Err("private plan add did not return one exact Planned creation event".into()),
    };
    if receipt["format"] != "plan-change/1"
        || receipt["program"] != program
        || receipt["revision"].as_u64() != Some(revision)
        || !receipt["cannot_tell"].as_array().is_some_and(Vec::is_empty)
    {
        return Err(
            "private plan add did not advance the expected program revision cleanly".into(),
        );
    }
    Ok((revision, event))
}

fn verify_plan_item(
    report: &Value,
    program: &str,
    revision: u64,
    event: &Value,
) -> Result<(), String> {
    if report["format"] != "plan-show/1"
        || report["program"] != program
        || report["revision"].as_u64() != Some(revision)
        || report["full_plan"] != false
        || !matches!(report["plan"]["changes"].as_array().map(Vec::as_slice),
            Some([change]) if change["ticket"] == RUNNABLE_TICKET && change["repository"] == FIXTURE_REPOSITORY
                && change["status"]["lifecycle"] == LIFECYCLE && change["status"]["state"] == event["to"]
                && change["status"]["since_ms"] == event["at_ms"])
        || !report["events"]
            .as_array()
            .is_some_and(|events| events.last() == Some(event))
    {
        return Err("private plan item did not read back its exact repository, lifecycle, revision and recorded event".into());
    }
    Ok(())
}

fn retain(root: &Path, name: &str, value: &Value) -> Result<(), String> {
    write_once(&root.join(name), value.to_string().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-075-AC-2")]
    fn exact_plan_readback_requires_current_tracker_and_recorded_revision() {
        let program = "AIDLC_SW1500_TEST";
        let before = json!({"format":"plan-show/1","program":program,"revision":2,"full_plan":true,
            "plan":{"changes":[]},"planning":{"unplanned":{"tracker":{"status":"available","stale":false},
                "tickets":[{"identifier":RUNNABLE_TICKET,"state":"Specced","plan_only":false}]}}});
        assert_eq!(verify_unplanned_source(&before, program).unwrap(), 2);

        let added = json!({"format":"plan-change/1","program":program,"revision":3,"cannot_tell":[],
            "events":[{"command":"add","item":RUNNABLE_TICKET,"to":"Planned","at_ms":120}]});
        let (revision, event) = verify_addition(&added, program, 2).unwrap();
        assert!(verify_addition(&added, program, 3).is_err());
        let mut after = json!({"format":"plan-show/1","program":program,"revision":revision,"full_plan":false,
            "plan":{"changes":[{"ticket":RUNNABLE_TICKET,"repository":FIXTURE_REPOSITORY,
                "status":{"lifecycle":LIFECYCLE,"state":"Planned","since_ms":120}}]}, "events":[event]});
        assert!(verify_plan_item(&after, program, revision, event).is_ok());
        after["plan"]["changes"][0]["status"]["state"] = json!("Ready");
        assert!(verify_plan_item(&after, program, revision, event).is_err());
    }
}
