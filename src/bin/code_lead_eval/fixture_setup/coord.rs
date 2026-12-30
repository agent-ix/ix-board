// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{Opener, REPO, Result, WRITABLE_FIXTURE_PURPOSE, evidence, scope_matches};
use rusqlite::{Connection, OpenFlags, params};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) fn native(root: &str, action: &str) -> Result<()> {
    let root = Path::new(root).canonicalize()?;
    if root.parent() != Some(super::runtime::mounted_runs()?.as_path())
        || evidence::read_json(&root.join("fixture-preflight.json"))?["status"] != "pass"
    {
        return Err(
            "native coordinator requires the verified private mounted fixture preflight".into(),
        );
    }
    if !matches!(action, "adopt" | "fleet") {
        return Err("unsupported private coordinator action".into());
    }
    let result = native_action(&root, action);
    if let Err(error) = &result {
        evidence::write_json(
            &root.join(format!("{action}-failed.json")),
            &json!({"error":error.to_string()}),
        )?;
    }
    result
}

fn native_action(root: &Path, action: &str) -> Result<()> {
    let info = evidence::read_json(&root.join("scope-identity.json"))?;
    let board = PathBuf::from(evidence::exact_text(&info, "board")?);
    let relay = PathBuf::from(evidence::exact_text(&info, "relay")?);
    let program = evidence::exact_text(&info, "program")?;
    let lane = evidence::exact_text(&info, "lane")?;
    let coordinator = evidence::exact_text(&info, "coordinator")?;
    let prefix = evidence::exact_text(&info, "relay_prefix")?;
    let tracker = Path::new(evidence::exact_text(&info, "tracker_cache")?);
    let tickets: Vec<String> = serde_json::from_value(info["tickets"].clone())?;
    let socket = format!("redis+unix://{}", root.join("redis.sock").display());
    if env::var("IX_RELAY_URL").as_deref() != Ok(socket.as_str())
        || env::var("IX_RELAY_PREFIX").as_deref() != Ok(prefix)
        || env::var_os("IX_BOARD_LEDGER_PATH").as_deref()
            != Some(root.join("fleet.sqlite3").as_os_str())
        || env::var_os("IX_BOARD_CACHE_PATH").as_deref() != Some(tracker.as_os_str())
        || env::var("IX_BUILD_OWNER").as_deref() != Ok(coordinator)
        || env::var_os("TMPDIR").as_deref() != Some(root.join("t").as_os_str())
    {
        return Err("coordinator does not have the exact private tool environment".into());
    }
    let who = capture(
        root,
        action,
        "coordinator",
        Command::new(&relay).args(["work", "snapshot"]),
    )?;
    if who["binding"]["address"] != coordinator || who["binding"]["kind"] != "codex" {
        return Err("coordinator has no exact authenticated stock Codex binding".into());
    }
    if action == "fleet" {
        verify_writable_fixture(
            root,
            "fleet",
            program,
            coordinator,
            &mut Command::new(&board),
            &mut Command::new("gh"),
        )?;
        let report = capture(
            root,
            action,
            "assign",
            Command::new(&board)
                .args(["fleet", "assign", "--program", program, lane])
                .args(&tickets)
                .arg("--json"),
        )?;
        if report["lane"] != lane
            || report["sender_addr"] != coordinator
            || report["tickets"] != json!(tickets)
        {
            return Err(
                "Fleet assignment receipt differs from the exact private sender, lane or scope"
                    .into(),
            );
        }
    }
    let scope = capture(
        root,
        action,
        "scope",
        Command::new(&board).args(["scope", "show", "--lane", lane, "--json"]),
    )?;
    if scope["owner"]["id"] != lane
        || !scope["scope"]["refs"]
            .as_array()
            .is_some_and(|refs| scope_matches(refs, &tickets))
    {
        return Err("native scope did not enroll the exact ordered pair".into());
    }
    let work = capture(
        root,
        action,
        "target",
        Command::new(&relay).args(["work", "--lead", lane, "snapshot"]),
    )?;
    if work["binding"]["address"] != lane
        || work["binding"]["kind"] != "codex"
        || work["scope"] != scope["scope"]
    {
        return Err("native target binding disagrees with the exact assigned scope".into());
    }
    let session = evidence::exact_text(&work["binding"], "session")?;
    if action == "fleet" {
        let generation = capture(
            root,
            action,
            "generation",
            Command::new("redis-cli")
                .args(["--json", "-s"])
                .arg(root.join("redis.sock"))
                .args([
                    "HMGET",
                    &format!("{prefix}lane:scope-versions"),
                    lane,
                    &format!("epoch:{lane}"),
                ]),
        )?;
        if generation.as_array().is_none_or(|values| values.len() != 2) {
            return Err("Fleet assignment generation did not return its two exact fields".into());
        }
        return evidence::write_json(
            &root.join("fleet-complete.json"),
            &json!({
                "session":session,"actor":coordinator,"tickets":tickets,"scope":scope["scope"],
                "redis_generation":generation
            }),
        );
    }
    let assignment = evidence::read_json(&root.join("fleet-complete.json"))?;
    if assignment["session"] != session || assignment["scope"] != scope["scope"] {
        return Err("native Fleet generation changed before case adoption".into());
    }
    let epoch = assignment["redis_generation"][1]
        .as_str()
        .map(serde_json::from_str)
        .transpose()?
        .ok_or("missing protected assignment epoch for case adoption")?;
    adopt(root, &board, program, lane, coordinator, &tickets, &epoch)?;
    read_adopted_cases(root, program, lane, coordinator, &work["binding"], &epoch)?;
    evidence::write_json(
        &root.join("adopt-complete.json"),
        &json!({
            "session":session,"actor":coordinator,"ticket_order":tickets,"scope_revision":epoch["revision"]
        }),
    )
}

pub(crate) fn verify_writable_fixture(
    root: &Path,
    stage: &str,
    program: &str,
    coordinator: &str,
    board: &mut Command,
    gh: &mut Command,
) -> Result<()> {
    let record = capture(
        root,
        stage,
        "program-repository",
        board.args(["program", "show", program, "--json"]),
    )?;
    if record["program"] != program || record["coordinator"] != coordinator {
        return Err(
            "native program does not authorize the exact writable fixture repository".into(),
        );
    }
    let endpoint = format!("repos/{REPO}");
    let provider = capture(
        root,
        stage,
        "repository-provider",
        gh.args([
            "api",
            &endpoint,
            "--jq",
            "{full_name,private,archived,push:.permissions.push}",
        ]),
    )?;
    super::preflight::writable_repository(&record, &provider, REPO, WRITABLE_FIXTURE_PURPOSE)?;
    Ok(())
}

fn capture(root: &Path, action: &str, name: &str, command: &mut Command) -> Result<Value> {
    let output = command.output()?;
    evidence::write_json(
        &root.join(format!("{action}-{name}.json")),
        &json!({
            "exit":output.status.code(), "stdout":String::from_utf8_lossy(&output.stdout), "stderr":String::from_utf8_lossy(&output.stderr)
        }),
    )?;
    if !output.status.success() {
        return Err(format!("native {action} {name} exited with {}", output.status).into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

fn adopt(
    root: &Path,
    board: &Path,
    program: &str,
    lane: &str,
    coordinator: &str,
    tickets: &[String],
    epoch: &Value,
) -> Result<()> {
    let opener: Opener = serde_json::from_slice(&fs::read(root.join("approved-cases.json"))?)?;
    if opener.cases.len() != tickets.len() {
        return Err("approved case count differs from the exact assignment".into());
    }
    let mut refusals = Vec::new();
    for (case, ticket) in opener.cases.iter().zip(tickets) {
        if case.ticket != *ticket || case.evidence.is_empty() {
            return Err("approval omits exact ordered case evidence".into());
        }
        let mut command = Command::new(board);
        command.args([
            "lead",
            "case-adopt",
            "--program",
            program,
            "--lane",
            lane,
            "--ticket",
            ticket,
            "--state",
            &case.state,
        ]);
        for reference in &case.evidence {
            command.args(["--evidence", reference]);
        }
        let receipt = match capture(root, "adopt", ticket, &mut command) {
            Ok(receipt) => receipt,
            Err(error) => {
                refusals.push(error.to_string());
                continue;
            }
        };
        if receipt["ticket"] != ticket.as_str()
            || receipt["state"] != case.state.as_str()
            || receipt["actor"] != coordinator
            || receipt["program"] != program
            || receipt["lane"] != lane
            || (!epoch.is_null() && receipt["scope_revision"] != epoch["revision"])
            || receipt["case_id"].as_str().is_none_or(str::is_empty)
            || receipt["revision"] != 1
        {
            refusals.push(format!(
                "native coordinator did not confirm the exact case for {ticket}"
            ));
        }
    }
    let report = capture(
        root,
        "adopt",
        "declared-check",
        Command::new(board).args([
            "lead",
            "check",
            "--program",
            program,
            "--lane",
            lane,
            "--json",
        ]),
    );
    if let Err(error) = report {
        refusals.push(error.to_string());
    }
    if refusals.is_empty() {
        Ok(())
    } else {
        Err(refusals.join("\n").into())
    }
}

fn read_adopted_cases(
    root: &Path,
    program: &str,
    lane: &str,
    coordinator: &str,
    binding: &Value,
    epoch: &Value,
) -> Result<()> {
    let input: Opener = serde_json::from_slice(&fs::read(root.join("approved-cases.json"))?)?;
    let store = root.join(".ix-board-declared-cases/cases.sqlite3");
    let mut connection = Connection::open_with_flags(&store, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let snapshot = connection.transaction()?;
    let mut cases = Vec::with_capacity(input.cases.len());
    for case in input.cases {
        let current: String = snapshot.query_row(
            "SELECT payload FROM declared_case_current WHERE program=?1 AND ticket=?2",
            params![program, &case.ticket],
            |row| row.get(0),
        )?;
        let record: Value = serde_json::from_str(&current)?;
        let id = evidence::exact_text(&record, "case_id")?;
        let event: String = snapshot.query_row(
            "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=1",
            params![id],
            |row| row.get(0),
        )?;
        if current != event
            || record["program"] != program
            || record["lane"] != lane
            || record["ticket"] != case.ticket
            || record["state"] != case.state
            || record["binding"] != *binding
            || record["revision"] != 1
            || record["scope_revision"] != epoch["revision"]
            || record["scope_set_at_ms"] != epoch["set_at_ms"]
            || record["assignment_epoch_ms"] != epoch["tickets"][&case.ticket]
            || record["transition"]["actor"] != coordinator
            || record["transition"]["evidence"] != json!(case.evidence)
        {
            return Err(format!(
                "protected current and history rows do not verify the native adopted case for {}",
                case.ticket
            )
            .into());
        }
        cases.push(record);
    }
    evidence::write_json(
        &root.join("adopt-case-provider-readback.json"),
        &json!({
            "source":store,"authority":"protected current and exact revision event rows","cases":cases
        }),
    )
}
