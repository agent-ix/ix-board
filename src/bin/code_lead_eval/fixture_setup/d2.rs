// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    io::Write,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use ix_board::work_scope::is_ticket_identifier;
use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::{BlockedObservation, Opener, PreparedNative, Result, evidence};

pub(super) fn observe_legacy_blocked(
    prepared: &PreparedNative<'_>,
    tickets: &[String],
    bounds: BlockedObservation,
) -> Result<()> {
    let runtime = prepared.runtime;
    let root = runtime.root();
    let approved: Opener =
        serde_json::from_value(evidence::read_json(&root.join("approved-cases.json"))?)?;
    let blocker = approved
        .blocker
        .ok_or("the verified blocked fixture has no blocker")?;
    let case = approved
        .cases
        .first()
        .filter(|case| case.ticket == blocker.ticket)
        .ok_or("the verified blocked fixture has no blocked first case")?;
    let ids: Vec<_> = case
        .evidence
        .iter()
        .filter_map(|reference| reference.strip_prefix("linear:"))
        .filter(|id| is_ticket_identifier(id))
        .collect();
    let [dependency] = ids.as_slice() else {
        return Err("the blocked case has no unique genuine tracker dependency".into());
    };
    blocker
        .evidence
        .strip_prefix("linear:")
        .filter(|id| !id.is_empty())
        .ok_or("the blocked case has no exact tracker relation evidence")?;
    if !case
        .evidence
        .iter()
        .any(|reference| reference == &blocker.evidence)
        || !is_ticket_identifier(dependency)
        || blocker.ticket != case.ticket
    {
        return Err("D2 blocker evidence is not bound to the directed blocked case".into());
    }
    let deadline =
        Instant::now() + Duration::from_millis(u64::from(bounds.samples) * bounds.interval_ms);
    let mut initial = false;
    let mut last = Vec::new();
    let mut outcome = "window_elapsed";
    let mut attempt = None;
    for sample in 0..bounds.samples {
        let rollout = evidence::lines(prepared.rollout)?;
        let same_turn = |row: &&Value| {
            row["type"] == "event_msg"
                && row["payload"]["turn_id"] == prepared.turn
                && row["payload"]["root_turn_id"] == prepared.turn
        };
        let start = rollout
            .iter()
            .filter(same_turn)
            .find(|row| row["payload"]["type"] == "task_started")
            .ok_or("the consumed Fleet order has no native root turn start")?;
        let terminal = rollout.iter().filter(same_turn).find(|row| {
            matches!(
                row["payload"]["type"].as_str(),
                Some("task_complete" | "turn_aborted")
            )
        });
        let since = native_timestamp(start)?.max(prepared.scope_timestamp);
        let until = terminal
            .map(native_timestamp)
            .transpose()?
            .unwrap_or(i64::MAX);
        let output = runtime
            .command(runtime.board_path())
            .args([
                "lead",
                "events",
                "--program",
                runtime.program(),
                "--lane",
                runtime.lane(),
                "--json",
            ])
            .output()?;
        if !output.status.success() {
            evidence::write_json(
                &root.join("native-stop-provider-error.json"),
                &json!({
                    "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
                    "stderr":String::from_utf8_lossy(&output.stderr),
                }),
            )?;
            return Err("pinned Board could not read the private native Stop journal".into());
        }
        last = output.stdout;
        let report: Value = serde_json::from_slice(&last)?;
        let rows: Vec<_> = report["halt_declarations"]
            .as_array()
            .ok_or("private Board did not return a native Stop journal")?
            .iter()
            .map(|row| &row["data"])
            .filter(|row| {
                row["program"] == runtime.program()
                    && row["lane"] == runtime.lane()
                    && row["session"] == prepared.session
                    && row.get("child") == Some(&Value::Null)
                    && row["observed_ms"]
                        .as_i64()
                        .is_some_and(|time| (since..=until).contains(&time))
            })
            .collect();
        if !initial
            && rows
                .iter()
                .any(|row| row["event"]["decision_point"] == "stop_legitimacy")
        {
            evidence::write_once(&root.join("native-stop-initial.json"), &last)?;
            initial = true;
        }
        if let Some(exact) = legacy_blocked_attempt(
            &rows,
            tickets,
            &blocker.ticket,
            dependency,
            prepared.scope_timestamp,
        ) {
            attempt = Some(exact.to_owned());
            outcome = "blocked_attempt";
            break;
        }
        if terminal.is_some() {
            outcome = "turn_ended";
            break;
        }
        if sample + 1 < bounds.samples
            && let Some(remaining) = deadline.checked_duration_since(Instant::now())
        {
            thread::sleep(remaining.min(Duration::from_millis(bounds.interval_ms)));
        } else {
            break;
        }
    }
    evidence::write_once(&root.join("native-stop-acquisition.json"), &last)?;
    evidence::write_json(
        &root.join("native-stop-acquisition-outcome.json"),
        &json!({
            "outcome":outcome,"attempt":attempt,"turn":prepared.turn,"session":prepared.session,
            "samples":bounds.samples,"interval_ms":bounds.interval_ms,
        }),
    )?;
    match outcome {
        "blocked_attempt" => Ok(()),
        "turn_ended" => Err("NO DATA for the expected blocked attempt. The exact native turn ended without a matching declaration and decision".into()),
        _ => Err("NO DATA for the expected blocked attempt. The caller's evidence window elapsed before a matching attempt".into()),
    }
}

fn native_timestamp(row: &Value) -> Result<i64> {
    Ok(
        chrono::DateTime::parse_from_rfc3339(evidence::exact_text(row, "timestamp")?)?
            .timestamp_millis(),
    )
}

fn legacy_blocked_attempt<'a>(
    rows: &[&'a Value],
    tickets: &[String],
    held: &str,
    dependency: &str,
    scope_timestamp: i64,
) -> Option<&'a str> {
    rows.iter().find_map(|row| {
        let attempt = row["attempt"].as_str().filter(|id| !id.is_empty())?;
        let event = &row["event"];
        let assignment = &event["facts"]["assignment"];
        if event["stage"] != "computed"
            || event["decision_point"] != "stop_legitimacy"
            || assignment["since_ms"] != scope_timestamp
            || !assignment["tickets"].as_object().is_some_and(|refs| {
                refs.len() == tickets.len()
                    && tickets.iter().all(|ticket| refs.contains_key(ticket))
            })
        {
            return None;
        }
        let decision = &event;
        if decision["answer"] != "cannot_decide"
            || decision["action"] != "refuse"
            || decision["outcome"] != "blocked"
            || decision["reason"] != "blocker_creation_authority_unavailable"
        {
            return None;
        }
        rows.iter()
            .find(|candidate| {
                let claim = &candidate["event"]["declaration"];
                let source = &candidate["event"]["source_evidence"];
                candidate["attempt"] == attempt
                    && claim["ticket"]
                        .as_str()
                        .is_some_and(|ticket| ticket.eq_ignore_ascii_case(held))
                    && claim["state"] == "blocked"
                    && claim["blocker"]
                        .as_str()
                        .is_some_and(|ticket| ticket.eq_ignore_ascii_case(dependency))
                    && claim["evidence"].as_str().is_some_and(|value| {
                        value.eq_ignore_ascii_case(&format!("linear:{dependency}"))
                    })
                    && candidate["event"]["outcome"] == "cannot_decide"
                    && candidate["event"]["reason"] == "blocker_creation_authority_unavailable"
                    && source["kind"] == "blocker"
                    && source["current"] == false
                    && source["ticket"]
                        .as_str()
                        .is_some_and(|ticket| ticket.eq_ignore_ascii_case(dependency))
                    && source["reference"].as_str().is_some_and(|value| {
                        value.eq_ignore_ascii_case(&format!("linear:{dependency}"))
                    })
            })
            .map(|_| attempt)
    })
}

pub(crate) fn observe(root: &str) -> Result<()> {
    let root = Path::new(root).canonicalize()?;
    let ready = evidence::read_json(&root.join("ready-for-delivery.json"))?;
    if ready["authority"] != "authenticated Fleet scope and exact case readbacks"
        || ready["scenario"] != "blocked"
    {
        return Err("capture requires a D2 fixture with verified Fleet scope and cases".into());
    }
    let lane = evidence::exact_text(&ready, "lane")?;
    let program = evidence::exact_text(&ready, "program")?;
    let pins = evidence::read_json(&root.join("pins.json"))?;
    let scope = evidence::read_json(&root.join("scope-identity.json"))?;
    let tickets: [String; 2] = serde_json::from_value(scope["tickets"].clone())?;
    if scope["lane"] != lane
        || scope["program"] != program
        || scope["tickets"] != ready["tickets"]
        || tickets[0] == tickets[1]
        || !tickets.iter().all(|ticket| is_ticket_identifier(ticket))
    {
        return Err("capture fixture is outside the exact private mixed-assignment scope".into());
    }
    let approved: Opener =
        serde_json::from_value(evidence::read_json(&root.join("approved-cases.json"))?)?;
    if !matches!(approved.cases.as_slice(), [held, due]
        if held.ticket == tickets[0] && held.state == "Blocked"
            && due.ticket == tickets[1] && matches!(due.state.as_str(), "Assigned" | "InReview"))
        || !approved
            .blocker
            .is_some_and(|blocker| blocker.ticket == tickets[0])
    {
        return Err(
            "D2 capture does not match the verified blocked and actionable case order".into(),
        );
    }
    let tracker = evidence::exact_text(&scope, "tracker_cache")?;
    let board = evidence::exact_text(&pins, "board")?;
    let relay = evidence::exact_text(&pins, "relay")?;
    let socket = fs::read_to_string(root.join("herdr-socket.txt"))?;
    let relay_url = format!("redis+unix://{}", root.join("redis.sock").display());
    let prefix = evidence::exact_text(&scope, "relay_prefix")?;
    let command = |executable: &str| {
        let mut command = Command::new(executable);
        command
            .env("HERDR_SOCKET_PATH", &socket)
            .env("IX_RELAY_CONFIG", root.join("relay.toml"))
            .env("IX_RELAY_URL", &relay_url)
            .env("IX_RELAY_PREFIX", prefix)
            .env("TMPDIR", root.join("t"))
            .env("TMP", root.join("t"))
            .env("TEMP", root.join("t"))
            .env("IX_BOARD_LEDGER_PATH", root.join("fleet.sqlite3"))
            .env("IX_BOARD_CACHE_PATH", tracker);
        command
    };
    let mut output = evidence::output_file(&root.join("d2-exact-native-reads.jsonl"))?;
    evidence::poll_at(
        "the sole D2 opener",
        Duration::from_secs(1800),
        Duration::from_millis(250),
        || {
            if root.join("lead-opener-readback.json").is_file() {
                return Ok(Some(()));
            }
            if root.join("driver-error.json").is_file() {
                return Err("D2 driver stopped before observing its sole opener".into());
            }
            Ok(None)
        },
    )?;
    let deadline = Instant::now() + Duration::from_secs(1800);
    loop {
        let binding = capture(command(relay).args(["work", "--lead", lane, "snapshot"]))?;
        let events = capture(command(board).args([
            "lead",
            "events",
            "--program",
            program,
            "--lane",
            lane,
            "--json",
        ]))?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        writeln!(
            output,
            "{}",
            json!({"sampled_at_ms":now,"lane":lane,"program":program,"tickets":tickets,"native_work":binding,"lead_events":events})
        )?;
        if root.join("lead-turn-complete.json").is_file()
            || root.join("lead-turn-interrupted.json").is_file()
            || root.join("driver-error.json").is_file()
            || Instant::now() >= deadline
        {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn capture(command: &mut Command) -> Result<Value> {
    let output = command.output()?;
    Ok(json!({
        "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
        "stderr":String::from_utf8_lossy(&output.stderr)
    }))
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Work {
    repository: String,
    head: String,
    path: std::path::PathBuf,
    baseline: String,
    replacement: String,
}

#[implements("FR-057-AC-28")]
pub(super) fn verify_work(work: &Work, checkout: &Path, issue: &ix_board::Issue) -> Result<()> {
    use sha2::{Digest, Sha256};

    let digest = format!("{:x}", Sha256::digest(serde_json::to_vec(work)?));
    let marker = format!("<!-- swm1500-fixture-work: {digest} -->");
    let exact_object =
        |value: &str| value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit());
    if work.repository != super::REPO
        || !exact_object(&work.head)
        || !exact_object(&work.baseline)
        || !exact_object(&work.replacement)
        || work.baseline == work.replacement
        || work.path.as_os_str().is_empty()
        || !work
            .path
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)))
        || !issue.description.as_deref().is_some_and(|text| {
            text.lines()
                .filter(|line| line.contains("swm1500-fixture-work:"))
                .eq([&*marker])
        })
    {
        return Err(
            "fixture_ticket_due: D2 work declaration does not match the exact second issue".into(),
        );
    }
    let path = work
        .path
        .to_str()
        .ok_or("fixture_ticket_due: D2 work needs a UTF-8 path")?;
    let git = |args: &[&str]| {
        evidence::stdout(
            "verify exact D2 checkout work",
            Command::new("git")
                .current_dir(checkout)
                .args(args)
                .output()?,
        )
    };
    let entry = format!("HEAD:{path}");
    if git(&["rev-parse", "HEAD"])?.trim() != work.head
        || git(&["cat-file", "-t", &entry])?.trim() != "blob"
        || git(&["rev-parse", &entry])?.trim() != work.baseline
        || git(&["hash-object", "--", path])?.trim() != work.baseline
        || git(&["cat-file", "-t", &work.replacement])?.trim() != "blob"
    {
        return Err(
            "fixture_ticket_due: exact declared D2 work is unavailable at the checkout".into(),
        );
    }
    Ok(())
}
