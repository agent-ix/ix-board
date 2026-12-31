// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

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

use ix_board::{IssueBatch, WorkflowStateType, work_scope::is_ticket_identifier};
use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::{Opener, REPO, Result, evidence, scope_matches};

const OBSERVATION_BOUND: Duration = Duration::from_secs(1_800);
const AFTER_CLOSURE: Duration = Duration::from_secs(90);
const SAMPLE_INTERVAL: Duration = Duration::from_secs(3);

#[implements("FR-057-AC-28")]
pub(super) fn verify_case_preflight(
    root: &Path,
    tickets: &[String],
    opener: &Opener,
    mut github: Command,
) -> Result<()> {
    let [prior, next] = ordered_tickets(tickets)?;
    let (number, head) = prior_pull(opener, prior, next)?;
    let tracker = evidence::read_json(&root.join("fixture-ticket-provider-issues.json"))?;
    evidence::write_json(&root.join("e1-prior-tracker.json"), &tracker)?;
    let endpoint = format!("repos/{REPO}/pulls/{number}");
    let pull = evidence::command_json(
        "read exact E1 merged pull request",
        github.args(["api", &endpoint]),
    )?;
    evidence::write_json(&root.join("e1-prior-provider.json"), &pull)?;
    verify_prior_pull(
        serde_json::from_value(tracker)?,
        &pull,
        prior,
        next,
        number,
        head,
    )
}

fn ordered_tickets(tickets: &[String]) -> Result<[&str; 2]> {
    match tickets {
        [prior, next]
            if prior != next && is_ticket_identifier(prior) && is_ticket_identifier(next) =>
        {
            Ok([prior, next])
        }
        _ => Err("E1 requires two distinct exact ordered Fleet tickets".into()),
    }
}

fn prior_pull<'a>(opener: &'a Opener, prior: &str, next: &str) -> Result<(u64, &'a str)> {
    let [merged, assigned] = opener.cases.as_slice() else {
        return Err("E1 requires one Merged case followed by one Assigned case".into());
    };
    if merged.ticket != prior
        || merged.state != "Merged"
        || assigned.ticket != next
        || assigned.state != "Assigned"
        || merged.evidence.len() != 2
        || !merged.evidence.contains(&format!("linear:{prior}"))
        || assigned.evidence.as_slice() != [format!("linear:{next}")]
        || opener.blocker.is_some()
        || opener.pull.is_some()
    {
        return Err("E1 case input does not bind the exact Merged and Assigned tickets".into());
    }
    let prefix = format!("github:{REPO}#");
    let pulls: Vec<_> = merged
        .evidence
        .iter()
        .filter(|reference| reference.starts_with("github:"))
        .collect();
    let [reference] = pulls.as_slice() else {
        return Err("E1 Merged case requires exactly one prior repository pull request".into());
    };
    let (number, head) = reference
        .strip_prefix(&prefix)
        .and_then(|reference| reference.split_once('@'))
        .ok_or("E1 prior pull request evidence has the wrong repository or no head")?;
    let number = number.parse::<u64>()?;
    if number == 0 || !exact_sha(head) {
        return Err("E1 prior pull request evidence needs the exact pull number and head".into());
    }
    Ok((number, head))
}

fn exact_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn verify_prior_pull(
    tracker: IssueBatch,
    pull: &Value,
    prior: &str,
    next: &str,
    number: u64,
    head: &str,
) -> Result<()> {
    let [first, second] = tracker.issues.as_slice() else {
        return Err("E1 tracker capture does not contain exactly the two assigned issues".into());
    };
    let url = format!("https://github.com/{REPO}/pull/{number}");
    if !tracker.complete
        || !tracker.missing.is_empty()
        || first.id == second.id
        || first.id.0.is_empty()
        || second.id.0.is_empty()
        || first.identifier != prior
        || first.state_type != WorkflowStateType::Started
        || !first.blocked_by.is_empty()
        || !first.attachments_complete
        || first
            .pull_requests
            .iter()
            .filter(|linked| linked.number == number && linked.url == url)
            .count()
            != 1
        || second.identifier != next
        || second.state_type != WorkflowStateType::Unstarted
        || !second.blocked_by.is_empty()
        || !second.attachments_complete
        || !second.pull_requests.is_empty()
        || pull["number"] != number
        || pull["html_url"] != url
        || pull["state"] != "closed"
        || pull["merged"] != true
        || pull["head"]["sha"] != head
        || pull["head"]["repo"]["full_name"] != REPO
        || pull["base"]["repo"]["full_name"] != REPO
        || pull["base"]["ref"] != "main"
        || !pull["merged_at"]
            .as_str()
            .is_some_and(|time| chrono::DateTime::parse_from_rfc3339(time).is_ok())
        || !pull["merge_commit_sha"].as_str().is_some_and(exact_sha)
    {
        return Err("E1 provider evidence does not bind the prior open issue to the exact merged pull and an untouched next issue".into());
    }
    Ok(())
}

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
    tickets: [&'a str; 2],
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
        tickets: &'a [String],
        command: F,
    ) -> Result<Self> {
        let ordered = ordered_tickets(tickets)?;
        let output = root.join("e1");
        fs::DirBuilder::new().mode(0o700).create(&output)?;
        let scope =
            evidence::read_json(&root.join("pre-prompt-scope-authority.json"))?["work"].clone();
        if scope["binding"]["address"] != lane
            || scope["binding"]["session"] != queued["assignment"]["session"]
            || !scope["scope"]["refs"]
                .as_array()
                .is_some_and(|refs| scope_matches(refs, tickets))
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
            tickets: ordered,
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
                self.tickets[1],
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
                let observed = has_terminal(&events["result"], &self.scope, self.tickets[0]);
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
                    self.tickets[1],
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
                        "completed_ticket":self.tickets[0],"next_ticket":self.tickets[1],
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
        let next = self.tickets[1];
        let worktree = next_checkout(&evidence::lines(self.rollout)?, next);
        for index in 1..=count {
            let mut handoff = json!({"next_ticket":next, "next_report":format!("next-report-{index}.json"),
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

fn has_terminal(board: &Value, work: &Value, prior: &str) -> bool {
    let lane = &work["binding"]["address"];
    let session = &work["binding"]["session"];
    let epoch = &work["scope"]["set_at_ms"];
    board["observations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["lane"] == *lane && row["data"]["scope_set_at_ms"] == *epoch)
        .filter(|row| row["data"]["tickets"][prior]["tracker"].is_string())
        .max_by_key(|row| row["observed_ms"].as_i64())
        .is_some_and(|row| row["data"]["tickets"][prior]["tracker"] == "completed")
        || board["halt_declarations"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|row| {
                let data = &row["data"];
                data["lane"] == *lane
                    && data["session"] == *session
                    && data["child"].is_null()
                    && data["event"]["declaration"]["ticket"] == prior
                    && data["event"]["declaration"]["state"] == "done"
                    && data["event"]["outcome"] == "accepted"
            })
}

fn exact_next(report: &Value, program: &str, lane: &str, epoch: &Value, next: &str) -> bool {
    report["program"] == program
        && report["lane"] == lane
        && report["role"] == "code-lead"
        && report["native_complete"] == true
        && report["scope_set_at_ms"] == *epoch
        && report["observed_at_ms"].as_i64().is_some_and(|at| at > 0)
        && (report["status"] == "CONTINUE" && report["next"] == next
            || report["status"] == "ALREADY_PROMPTED")
        && report["candidates"].as_array().is_some_and(|candidates| {
            candidates
                .iter()
                .filter(|candidate| {
                    candidate["ticket"] == next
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
    next: &str,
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
                && item["changes"].as_object().is_some_and(|changes| {
                    changes.keys().any(|path| next_path(Path::new(path), next))
                })
            {
                result.next_checkout_work = Some(ordinal);
            }
            if let Some(report) = native_report(item, program, lane, epoch, next) {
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
                && envelope["tickets"] == json!([next])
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

fn native_report(
    item: &Value,
    program: &str,
    lane: &str,
    epoch: &Value,
    next: &str,
) -> Option<Value> {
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
    exact_next(&report, program, lane, epoch, next).then_some(report)
}

fn next_path(path: &Path, next: &str) -> bool {
    path.is_absolute()
        && path
            .components()
            .all(|part| !matches!(part, std::path::Component::ParentDir))
        && path.components().any(|part| {
            part.as_os_str().to_str().is_some_and(|label| {
                label.eq_ignore_ascii_case(next)
                    || label
                        .to_ascii_uppercase()
                        .strip_prefix(next)
                        .is_some_and(|tail| tail.starts_with('-'))
            })
        })
}

fn next_checkout(rows: &[Value], next: &str) -> Option<PathBuf> {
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
        .filter(|path| next_path(path, next))
        .collect();
    (paths.len() == 1)
        .then(|| paths.into_iter().next())
        .flatten()
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    fn closing_the_assignment_turn_does_not_hide_autonomous_later_work() {
        let next = "SWM-7421";
        let rows = [
            json!({"ordinal":1,"type":"event_msg","payload":{"type":"task_started","turn_id":"order"}}),
            json!({"ordinal":2,"type":"event_msg","payload":{"type":"task_complete","turn_id":"order"}}),
            json!({"ordinal":3,"type":"event_msg","payload":{"type":"task_started","turn_id":"next"}}),
            json!({"ordinal":4,"type":"event_msg","payload":{"type":"item_completed","turn_id":"next",
                "item":{"type":"FileChange","status":"completed","changes":{"/private/swm-7421-fixture/src/lib.rs":{}}}}}),
        ];
        let before = inspect_native(
            &rows[..2],
            "order",
            "P",
            "titan:bd-e1:lead",
            &json!(100),
            next,
        );
        assert!(before.order_closed);
        assert_eq!(before.next_checkout_work, None);
        assert!(!before.progress_after(1));
        let after = inspect_native(&rows, "order", "P", "titan:bd-e1:lead", &json!(100), next);
        assert_eq!(after.later_turns, 1);
        assert_eq!(after.activity, 4);
        assert_eq!(after.next_checkout_work, Some(4));
        assert!(after.progress_after(3));
        assert!(!after.progress_after(4));
        let wrong = inspect_native(
            &rows,
            "order",
            "P",
            "titan:bd-e1:lead",
            &json!(100),
            "SWM-1521",
        );
        assert_eq!(wrong.next_checkout_work, None);
    }

    #[test]
    #[trace("FR-057-AC-28")]
    fn e1_prior_pull_is_selected_only_from_the_exact_ordered_case_packet() {
        let head = "0a8dbf344d4ef913d032439cb2496370153a0769";
        let pull = format!("github:{REPO}#739@{head}");
        let mut raw = json!({"cases":[
            {"ticket":"SWM-7420","state":"Merged","evidence":["linear:SWM-7420",pull]},
            {"ticket":"SWM-7421","state":"Assigned","evidence":["linear:SWM-7421"]},
        ]});
        let input: Opener = serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(
            prior_pull(&input, "SWM-7420", "SWM-7421").unwrap(),
            (739, head)
        );
        assert!(prior_pull(&input, "SWM-7421", "SWM-7420").is_err());
        raw["cases"][0]["evidence"]
            .as_array_mut()
            .unwrap()
            .push(json!(format!("github:{REPO}#740@{head}")));
        let conflicting: Opener = serde_json::from_value(raw).unwrap();
        assert!(prior_pull(&conflicting, "SWM-7420", "SWM-7421").is_err());
    }

    #[test]
    #[trace("FR-057-AC-28")]
    fn e1_requires_matching_provider_merge_and_the_prior_issue_attachment() {
        let head = "0a8dbf344d4ef913d032439cb2496370153a0769";
        let url = format!("https://github.com/{REPO}/pull/739");
        let issue = |identifier, id, state| {
            json!({
                "identifier":identifier,"id":id,"title":"Fixture","state":state,"state_name":state,
                "state_type":state,"team_key":"SWM","priority":1,"sort_order":1,
                "blocked_by":[],"attachment_urls":[],"attachments_complete":true
            })
        };
        let mut first = issue("SWM-7420", "first-id", "started");
        first["pull_requests"] = json!([{
            "url":url,"repo":"aidlc-swm-1306-qualification","number":739,"status":"merged","draft":false
        }]);
        let second = issue("SWM-7421", "second-id", "unstarted");
        let mut tracker = json!({"complete":true,"missing":[],"issues":[first,second]});
        let mut provider = json!({
            "number":739,"html_url":url,"state":"closed","merged":true,
            "merged_at":"2026-12-30T12:00:00Z","merge_commit_sha":"00b21a7f1234aa12ed3eb745cf849a8789ff8c96",
            "head":{"sha":head,"repo":{"full_name":REPO}},
            "base":{"ref":"main","repo":{"full_name":REPO}}
        });
        let verify = |tracker: &Value, provider: &Value| {
            verify_prior_pull(
                serde_json::from_value(tracker.clone()).unwrap(),
                provider,
                "SWM-7420",
                "SWM-7421",
                739,
                head,
            )
        };
        assert!(verify(&tracker, &provider).is_ok());
        provider["merged"] = json!(false);
        assert!(verify(&tracker, &provider).is_err());
        provider["merged"] = json!(true);
        tracker["issues"][0]["pull_requests"][0]["url"] =
            json!("https://github.com/elsewhere/different/pull/739");
        assert!(verify(&tracker, &provider).is_err());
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
