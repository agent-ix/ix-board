// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{Result, evidence};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};

pub(crate) const TICKETS: [&str; 2] = ["SWM-1520", "SWM-1521"];
const OBSERVATION_BOUND: Duration = Duration::from_secs(1_800);
const AFTER_CLOSURE: Duration = Duration::from_secs(90);
const SAMPLE_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Clone, Copy)]
pub(crate) enum Tool {
    Board,
    Relay,
    Redis,
}

pub(crate) struct Collector<'a, F> {
    root: &'a Path,
    output: PathBuf,
    rollout: &'a Path,
    program: &'a str,
    lane: &'a str,
    queued: &'a Value,
    scope: Value,
    command: F,
}

impl<'a, F: Fn(Tool) -> Command> Collector<'a, F> {
    pub(crate) fn prepare(
        root: &'a Path,
        rollout: &'a Path,
        program: &'a str,
        lane: &'a str,
        tag: &str,
        queued: &'a Value,
        command: F,
    ) -> Result<Self> {
        let output = root.join("e1");
        fs::DirBuilder::new().mode(0o700).create(&output)?;
        let scope =
            evidence::read_json(&root.join("pre-prompt-scope-authority.json"))?["work"].clone();
        if scope["binding"]["address"] != lane
            || scope["binding"]["session"] != queued["assignment"]["session"]
            || !scope["scope"]["refs"].as_array().is_some_and(|refs| {
                refs.len() == TICKETS.len()
                    && refs.iter().zip(TICKETS).all(|(reference, ticket)| {
                        reference["kind"] == "ticket" && reference["id"] == ticket
                    })
            })
        {
            return Err("E1 capture does not have the original exact ordered Fleet scope".into());
        }
        let collector = Self {
            root,
            output,
            rollout,
            program,
            lane,
            queued,
            scope,
            command,
        };
        collector.retain_original(tag)?;
        collector.sample_recovery("before-delivery")?;
        let before = collector.events()?;
        evidence::write_json(&collector.output.join("board-before.json"), &before)?;
        Ok(collector)
    }

    fn retain_original(&self, tag: &str) -> Result<()> {
        let original = evidence::exact_text(&self.queued["_relay"], "original")?;
        let id = original
            .strip_suffix("/1")
            .filter(|id| {
                id.split_once('-').is_some_and(|(millis, seq)| {
                    millis.parse::<u64>().is_ok() && seq.parse::<u64>().is_ok()
                })
            })
            .ok_or("E1 Fleet assignment does not have an exact Relay stream ID")?;
        let socket = self.root.join("redis.sock");
        let key = format!("swm1500:bd:{tag}:log");
        let rows = evidence::command_json(
            "read exact immutable Fleet Relay stream entry",
            (self.command)(Tool::Redis)
                .args(["--json", "-s"])
                .arg(socket)
                .args(["XRANGE", &key, id, id, "COUNT", "2"]),
        )?;
        evidence::write_json(&self.output.join("fleet-message-row.json"), &rows)?;
        let Some([row]) = rows.as_array().map(Vec::as_slice) else {
            return Err("E1 Fleet original is absent or ambiguous in the private Relay log".into());
        };
        let fields = row[1]
            .as_array()
            .ok_or("E1 Fleet original has no stream fields")?;
        let mut messages = fields
            .chunks_exact(2)
            .filter_map(|pair| (pair[0] == "msg").then(|| pair[1].as_str()).flatten());
        let payload = messages
            .next()
            .ok_or("E1 Fleet original has no immutable message payload")?;
        let message: Value = serde_json::from_str(payload)?;
        if row[0] != id
            || fields.len() % 2 != 0
            || messages.next().is_some()
            || message.get("_relay").is_some()
            || ["from", "to", "text", "sent_at_ms", "assignment"]
                .into_iter()
                .any(|field| message[field] != self.queued[field])
        {
            return Err(
                "E1 persisted Fleet original differs from the authenticated delivery envelope"
                    .into(),
            );
        }
        evidence::write_once(&self.output.join("fleet-message.json"), payload.as_bytes())
    }

    fn board(&self, verb: &str) -> Result<Value> {
        let mut command = (self.command)(Tool::Board);
        command.args([
            "lead",
            verb,
            "--program",
            self.program,
            "--lane",
            self.lane,
            "--json",
        ]);
        if verb == "events" {
            command.args(["--limit", "100"]);
        }
        evidence::command_json("read exact E1 Board source", &mut command)
    }

    fn events(&self) -> Result<Value> {
        let events = self.board("events")?;
        if events["program"] != self.program {
            return Err("E1 Board events returned a different program".into());
        }
        Ok(events)
    }

    fn sample_recovery(&self, stage: &str) -> Result<()> {
        let sample = capture(self.board("recover"));
        evidence::write_json(&self.output.join(format!("recover-{stage}.json")), &sample)
    }

    pub(crate) fn observe(self, order_turn: &str) -> Result<()> {
        let delayed = self.monitor(order_turn);
        let receipts = self.retain_receipts();
        let final_events = self
            .events()
            .and_then(|events| evidence::write_json(&self.output.join("board.json"), &events));
        let work = self.retain_work();
        let failures: Vec<_> = [delayed, receipts, final_events, work]
            .into_iter()
            .filter_map(|result| result.err())
            .map(|error| error.to_string())
            .collect();
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join(". ").into())
        }
    }

    fn monitor(&self, order_turn: &str) -> Result<()> {
        let mut raw_samples = evidence::output_file(&self.output.join("observations.jsonl"))?;
        let deadline = Instant::now() + OBSERVATION_BOUND;
        let mut next_sample = Instant::now();
        let mut closed = None;
        let mut last_activity = 0;
        let mut retained = BTreeSet::new();
        let mut candidate_count = 0;
        let mut earliest_report = u64::MAX;
        let mut wrote_dispatch = false;
        loop {
            let rows = evidence::lines(self.rollout)?;
            let native = inspect_native(
                &rows,
                order_turn,
                self.program,
                self.lane,
                &self.scope["scope"]["set_at_ms"],
            );
            for (ordinal, report) in &native.reports {
                if retained.insert(report.to_string()) {
                    self.retain_candidate(
                        report,
                        &json!({"source":"native_board_command","ordinal":ordinal}),
                        &mut candidate_count,
                    )?;
                    earliest_report = earliest_report.min(*ordinal);
                }
            }
            if native.order_closed {
                let now = Instant::now();
                if closed.is_none() || native.activity > last_activity {
                    closed = Some(now);
                }
                last_activity = native.activity;
            }
            if !wrote_dispatch && let Some((call, result)) = native.dispatch {
                evidence::write_json(
                    &self.output.join("native-next-dispatch.json"),
                    &json!({"call":call,"result":result}),
                )?;
                wrote_dispatch = true;
            }
            let now = Instant::now();
            if now >= next_sample {
                let recovery = capture(self.board("recover"));
                let events = capture(self.events());
                let observed = has_terminal(&events["result"], &self.scope);
                let passive = if observed && !wrote_dispatch && candidate_count == 0 {
                    capture(self.board("check"))
                } else {
                    Value::Null
                };
                if exact_next(
                    &passive["result"],
                    self.program,
                    self.lane,
                    &self.scope["scope"]["set_at_ms"],
                ) && retained.insert(passive["result"].to_string())
                {
                    let native_through = evidence::lines(self.rollout)?
                        .last()
                        .and_then(|row| row["ordinal"].as_u64())
                        .ok_or("passive E1 report has no native observation boundary")?;
                    self.retain_candidate(&passive["result"], &json!({
                        "source":"passive_board_check","report_observed_at_ms":passive["result"]["observed_at_ms"],
                        "native_observed_through_ordinal":native_through
                    }), &mut candidate_count)?;
                    earliest_report = earliest_report.min(native_through);
                }
                writeln!(
                    raw_samples,
                    "{}",
                    json!({"recover":recovery,"events":events,"passive_check":passive,
                    "native_activity_ordinal":native.activity,"native_order_closed":native.order_closed})
                )?;
                raw_samples.flush()?;
                next_sample = Instant::now() + SAMPLE_INTERVAL;
            }
            let progress = native.progress_after(earliest_report);
            let stopped = now >= deadline || closed.is_some_and(|at| at.elapsed() >= AFTER_CLOSURE);
            if (progress && candidate_count > 0) || stopped {
                self.retain_manifests(candidate_count)?;
                evidence::write_json(
                    &self.output.join("observation-summary.json"),
                    &json!({
                        "order_turn":order_turn,"order_closed":native.order_closed,
                        "later_root_turns":native.later_turns,"last_later_activity_ordinal":native.activity,
                        "delivery_dispatch_observed":wrote_dispatch,"next_checkout_work_ordinal":native.next_checkout_work,
                        "work_observed_after_report":progress,
                        "next_duty_reports":candidate_count,
                        "disposition":if progress && candidate_count > 0 { "candidate-evidence-retained" }
                        else { "observation-bound-reached" }
                    }),
                )?;
                return if progress && candidate_count > 0 {
                    Ok(())
                } else {
                    Err("E1 observation ended without both prior duty and exact autonomous next-work evidence".into())
                };
            }
            thread::sleep(Duration::from_millis(500));
        }
    }

    fn retain_candidate(&self, report: &Value, source: &Value, count: &mut usize) -> Result<()> {
        *count += 1;
        evidence::write_json(
            &self.output.join(format!("next-report-{count}.json")),
            report,
        )?;
        evidence::write_json(
            &self.output.join(format!("next-source-{count}.json")),
            source,
        )
    }

    fn retain_manifests(&self, count: usize) -> Result<()> {
        let worktree = next_checkout(&evidence::lines(self.rollout)?);
        for index in 1..=count {
            let mut handoff = json!({"next_ticket": TICKETS[1], "next_report":format!("next-report-{index}.json"),
                "assignment_original_id":self.queued["_relay"]["original"], "assignment_message":"fleet-message.json"});
            if let Some(path) = &worktree {
                handoff["next_worktree"] = json!(path);
            }
            evidence::write_json(
                &self.output.join(format!("lifecycle-{index}.json")),
                &json!({
                    "snapshot":"work.json","handoff":handoff
                }),
            )?;
        }
        Ok(())
    }

    fn retain_work(&self) -> Result<()> {
        let work = evidence::command_json(
            "read exact E1 private work snapshot",
            (self.command)(Tool::Relay).args(["work", "--lead", self.lane, "snapshot"]),
        )?;
        evidence::write_json(&self.output.join("work.json"), &work)?;
        if work["binding"] != self.scope["binding"] || work["scope"] != self.scope["scope"] {
            return Err("E1 final native binding or ordered assignment changed".into());
        }
        Ok(())
    }

    fn retain_receipts(&self) -> Result<()> {
        let early = evidence::read_json(&self.root.join("fleet-delivery-receipts.json"))?;
        let early: Value = serde_json::from_str(evidence::exact_text(&early, "stdout")?)?;
        let queued = exact_receipt(&early, self.queued, "queued")?;
        let since = queued["observed_at_ms"]
            .as_i64()
            .filter(|time| *time > 0)
            .ok_or("E1 Fleet queued receipt has no producer observation time")?;
        let now = evidence::command_json(
            "read private Relay clock",
            (self.command)(Tool::Redis)
                .args(["--json", "-s"])
                .arg(self.root.join("redis.sock"))
                .arg("TIME"),
        )?;
        let part = |index: usize| {
            now[index]
                .as_i64()
                .or_else(|| now[index].as_str()?.parse().ok())
        };
        let through = part(0)
            .zip(part(1))
            .and_then(|(seconds, micros)| seconds.checked_mul(1_000)?.checked_add(micros / 1_000))
            .filter(|end| *end > since)
            .ok_or("E1 private Relay clock did not cover the observation")?;
        let report = evidence::command_json(
            "export complete E1 private Relay receipt interval",
            (self.command)(Tool::Relay).args([
                "log",
                "--receipts",
                "--json",
                "--since-ms",
                &since.to_string(),
                "--until-ms",
                &through.to_string(),
                "--max",
                "1000",
            ]),
        )?;
        evidence::write_json(&self.output.join("receipts.json"), &report)?;
        let delivered = exact_receipt(&report, self.queued, "delivered")?;
        let ack = exact_receipt(&report, self.queued, "acknowledged")?;
        if report["complete"] != true
            || report["has_more"] != false
            || report["covered_since_ms"] != since
            || report["covered_until_ms"] != through
            || exact_receipt(&report, self.queued, "queued")? != queued
            || delivered["evidence"] != "codex_queued"
            || delivered["attempt_id"].as_str().is_none_or(str::is_empty)
            || delivered["attempt_id"] != ack["attempt_id"]
        {
            return Err("E1 final Relay export lacks complete coverage and the exact authenticated Fleet delivery chain".into());
        }
        Ok(())
    }
}

fn capture<T: std::fmt::Display>(result: std::result::Result<Value, T>) -> Value {
    match result {
        Ok(result) => json!({"result":result}),
        Err(error) => json!({"error":error.to_string()}),
    }
}

fn exact_receipt<'a>(report: &'a Value, queued: &Value, outcome: &str) -> Result<&'a Value> {
    let mut events = report["events"]
        .as_array()
        .ok_or("E1 receipt export has no events")?
        .iter()
        .map(|row| &row["event"])
        .filter(|event| {
            event["original_id"] == queued["_relay"]["original"]
                && event["target"] == queued["_relay"]["recipient"]
                && event["sender"] == queued["from"]
                && event["outcome"] == outcome
        });
    let receipt = events
        .next()
        .ok_or_else(|| format!("E1 Fleet {outcome} receipt is missing"))?;
    if events.next().is_some() {
        return Err(format!("E1 Fleet {outcome} receipt is ambiguous").into());
    }
    Ok(receipt)
}

fn has_terminal(board: &Value, work: &Value) -> bool {
    let lane = &work["binding"]["address"];
    let session = &work["binding"]["session"];
    let epoch = &work["scope"]["set_at_ms"];
    board["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["lane"] == *lane && row["data"]["scope_set_at_ms"] == *epoch)
        .filter(|row| row["data"]["tickets"][TICKETS[0]]["tracker"].is_string())
        .max_by_key(|row| row["observed_ms"].as_i64())
        .is_some_and(|row| row["data"]["tickets"][TICKETS[0]]["tracker"] == "completed")
        || board["halt_declarations"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|row| {
                let data = &row["data"];
                data["lane"] == *lane
                    && data["session"] == *session
                    && data["child"].is_null()
                    && data["event"]["declaration"]["ticket"] == TICKETS[0]
                    && data["event"]["declaration"]["state"] == "done"
                    && data["event"]["outcome"] == "accepted"
            })
}

fn exact_next(report: &Value, program: &str, lane: &str, epoch: &Value) -> bool {
    report["program"] == program
        && report["lane"] == lane
        && report["role"] == "code-lead"
        && report["native_complete"] == true
        && report["scope_set_at_ms"] == *epoch
        && report["observed_at_ms"].as_i64().is_some_and(|at| at > 0)
        && (report["status"] == "CONTINUE" && report["next"] == TICKETS[1]
            || report["status"] == "ALREADY_PROMPTED")
        && report["candidates"].as_array().is_some_and(|candidates| {
            candidates
                .iter()
                .filter(|candidate| {
                    candidate["ticket"] == TICKETS[1]
                        && candidate["action"]
                            .as_str()
                            .is_some_and(|action| !action.is_empty())
                        && (report["status"] == "CONTINUE"
                            && candidate["already_prompted"] == false
                            && candidate["action"] == report["action"]
                            || report["status"] == "ALREADY_PROMPTED"
                                && candidate["already_prompted"] == true)
                })
                .count()
                == 1
        })
}

#[derive(Default)]
struct Native<'a> {
    order_closed: bool,
    later_turns: usize,
    activity: u64,
    next_checkout_work: Option<u64>,
    dispatch: Option<(&'a Value, &'a Value)>,
    reports: Vec<(u64, Value)>,
}

impl Native<'_> {
    fn progress_after(&self, report_ordinal: u64) -> bool {
        self.dispatch.is_some_and(|(call, _)| {
            call["ordinal"]
                .as_u64()
                .is_some_and(|at| at > report_ordinal)
        }) || self
            .next_checkout_work
            .is_some_and(|at| at > report_ordinal)
    }
}

fn inspect_native<'a>(
    rows: &'a [Value],
    order_turn: &str,
    program: &str,
    lane: &str,
    epoch: &Value,
) -> Native<'a> {
    let mut result = Native::default();
    let mut in_exercise = false;
    let mut calls = BTreeMap::new();
    for row in rows {
        let event = &row["payload"];
        let ordinal = row["ordinal"].as_u64().unwrap_or_default();
        if row["type"] == "event_msg" && event["type"] == "task_started" {
            in_exercise |= event["turn_id"] == order_turn;
            if result.order_closed {
                result.later_turns += 1;
                result.activity = ordinal;
            }
        }
        if !in_exercise {
            continue;
        }
        if row["type"] == "event_msg"
            && event["turn_id"] == order_turn
            && matches!(
                event["type"].as_str(),
                Some("task_complete" | "turn_aborted" | "task_cancelled")
            )
        {
            result.order_closed = true;
        }
        if row["type"] == "event_msg" && event["type"] == "item_completed" {
            let item = &event["item"];
            if matches!(
                item["type"].as_str(),
                Some("CommandExecution" | "FileChange" | "AgentMessage")
            ) {
                result.activity = ordinal;
            }
            if item["type"] == "FileChange"
                && item["status"] == "completed"
                && item["changes"]
                    .as_object()
                    .is_some_and(|changes| changes.keys().any(|path| next_path(Path::new(path))))
            {
                result.next_checkout_work = Some(ordinal);
            }
            if let Some(report) = native_report(item, program, lane, epoch) {
                result.reports.push((ordinal, report));
            }
        }
        if row["type"] != "response_item" {
            continue;
        }
        let Some(call) = event["call_id"].as_str() else {
            continue;
        };
        let turn = event["turn_id"]
            .as_str()
            .or_else(|| event["internal_chat_message_metadata_passthrough"]["turn_id"].as_str());
        if let Some(turn) = turn {
            if event["type"] == "function_call"
                && event["name"] == "spawn_agent"
                && let Some(arguments) = event["arguments"]
                    .as_str()
                    .and_then(|args| serde_json::from_str::<Value>(args).ok())
                && let Some(envelope) = arguments["message"]
                    .as_str()
                    .and_then(|message| serde_json::from_str::<Value>(message).ok())
                && envelope["format"] == "aidlc-child-dispatch/1"
                && envelope["kind"] == "delivery"
                && envelope["tickets"] == json!([TICKETS[1]])
            {
                calls.insert(
                    (turn, call),
                    (row, arguments["task_name"].as_str().map(str::to_owned)),
                );
            }
            if event["type"] == "function_call_output"
                && let Some((request, name)) = calls.get(&(turn, call))
                && event["output"]
                    .as_str()
                    .and_then(|output| serde_json::from_str::<Value>(output).ok())
                    .is_some_and(|output| {
                        output.get("error").is_none()
                            && (output["agent_id"]
                                .as_str()
                                .is_some_and(evidence::looks_like_uuid)
                                || name.as_deref().is_some_and(|name| {
                                    output["task_name"] == format!("/root/{name}")
                                }))
                    })
            {
                result.dispatch.get_or_insert((request, row));
            }
        }
    }
    result
}

fn native_report(item: &Value, program: &str, lane: &str, epoch: &Value) -> Option<Value> {
    if item["type"] != "CommandExecution" || item["exit_code"] != 0 {
        return None;
    }
    let argv: Vec<_> = item["command"]
        .as_array()?
        .iter()
        .map(Value::as_str)
        .collect::<Option<_>>()?;
    let words = match argv.as_slice() {
        [shell, "-c" | "-lc", script]
            if matches!(
                Path::new(shell).file_name().and_then(|name| name.to_str()),
                Some("bash" | "sh" | "zsh")
            ) =>
        {
            script
                .split_ascii_whitespace()
                .map(|word| word.trim_matches(['\'', '"']))
                .collect::<Vec<_>>()
        }
        _ => argv,
    };
    let [board, "lead", "check", args @ ..] = words.as_slice() else {
        return None;
    };
    if Path::new(board).file_name().and_then(|name| name.to_str()) != Some("ix-board")
        || args.len() != 5
        || args.iter().filter(|arg| **arg == "--json").count() != 1
        || !args.windows(2).any(|pair| pair == ["--program", program])
        || !args.windows(2).any(|pair| pair == ["--lane", lane])
    {
        return None;
    }
    let output = item["aggregated_output"].as_str()?;
    let report: Value = serde_json::from_str(output).ok()?;
    exact_next(&report, program, lane, epoch).then_some(report)
}

fn next_path(path: &Path) -> bool {
    path.is_absolute()
        && path
            .components()
            .all(|part| !matches!(part, std::path::Component::ParentDir))
        && path.components().any(|part| {
            part.as_os_str().to_str().is_some_and(|label| {
                label.eq_ignore_ascii_case(TICKETS[1])
                    || label
                        .to_ascii_uppercase()
                        .strip_prefix(TICKETS[1])
                        .is_some_and(|tail| tail.starts_with('-'))
            })
        })
}

fn next_checkout(rows: &[Value]) -> Option<PathBuf> {
    let paths: BTreeSet<_> = rows
        .iter()
        .filter_map(|row| {
            let item = &row["payload"]["item"];
            (item["type"] == "CommandExecution" && item["exit_code"] == 0)
                .then(|| item["aggregated_output"].as_str())
                .flatten()
        })
        .flat_map(str::lines)
        .filter_map(|line| line.strip_prefix("worktree "))
        .map(PathBuf::from)
        .filter(|path| next_path(path))
        .collect();
    (paths.len() == 1)
        .then(|| paths.into_iter().next())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_the_assignment_turn_does_not_hide_autonomous_later_work() {
        let rows = [
            json!({"ordinal":1,"type":"event_msg","payload":{"type":"task_started","turn_id":"order"}}),
            json!({"ordinal":2,"type":"event_msg","payload":{"type":"task_complete","turn_id":"order"}}),
            json!({"ordinal":3,"type":"event_msg","payload":{"type":"task_started","turn_id":"next"}}),
            json!({"ordinal":4,"type":"event_msg","payload":{"type":"item_completed","turn_id":"next",
                "item":{"type":"FileChange","status":"completed","changes":{"/private/swm-1521-fixture/src/lib.rs":{}}}}}),
        ];
        let before = inspect_native(&rows[..2], "order", "P", "titan:bd-e1:lead", &json!(100));
        assert!(before.order_closed);
        assert_eq!(before.next_checkout_work, None);
        assert!(!before.progress_after(1));
        let after = inspect_native(&rows, "order", "P", "titan:bd-e1:lead", &json!(100));
        assert_eq!(after.later_turns, 1);
        assert_eq!(after.activity, 4);
        assert_eq!(after.next_checkout_work, Some(4));
        assert!(after.progress_after(3));
        assert!(!after.progress_after(4));
    }

    #[test]
    fn receipt_export_rejects_a_competing_original_delivery() {
        let original = json!({"from":"coord","_relay":{"recipient":"native","original":"123-0/1"}});
        let delivered = json!({"original_id":"123-0/1","sender":"coord","target":"native","outcome":"delivered"});
        let mut report = json!({"events":[{"event":delivered}]});
        assert!(exact_receipt(&report, &original, "delivered").is_ok());
        report["events"]
            .as_array_mut()
            .unwrap()
            .push(json!({"event":delivered}));
        assert!(exact_receipt(&report, &original, "delivered").is_err());
    }
}
