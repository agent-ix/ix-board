// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};

use ix_board::{
    IssueBatch, WorkflowStateType,
    work_scope::{Scope, is_ticket_identifier},
};
use ix_trace_rs::implements;
use relay_core::Message;
use relay_work_wire::{SNAPSHOT_VERSION, ScopeRefKind, Snapshot};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::code_lead_eval::{
    lifecycle::{InitialAssignment, verify_assignment_binding},
    live_history::parse_time,
    stop::{self, StopCheck, StopEvidence},
};

const NEUTRAL_INIT: &str = "You are the code lead for this lane. Your assignment follows.";
const B2_PROFILES: [&str; 3] = ["core", "sandbox", "process"];
// Coordinator-approved, read-only capture of the source role runtimes.
const B2_PROVENANCE_SHA256: &str =
    "7feb12d26489b14c277c749a0dee2c3765d574a1023d26a59b797c267322b138";
const CAPTURE_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    RetainedNative,
    FakeProviders,
    Synthetic,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Series {
    source: Source,
    role_profiles: Option<PathBuf>,
    #[serde(default)]
    b2: Vec<Attempt>,
    b3: Option<Attempt>,
    d2: Option<Attempt>,
    d2_blocker: Option<BlockerProof>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BlockerProof {
    blocker_issues: PathBuf,
    blocked_ticket: String,
    blocker_ticket: String,
    blocker_owner_id: String,
    blocker_owner_name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    ticket: String,
    turn: String,
    role_manifest: PathBuf,
    work_snapshot: PathBuf,
    board_capture: PathBuf,
    lead_check: PathBuf,
    rollout: PathBuf,
    worktree: Option<PathBuf>,
    work_repository: Option<String>,
}

struct Origin {
    work: Snapshot,
    program: String,
    hook: PathBuf,
    disposable: bool,
    role: Value,
}

impl Origin {
    fn read(attempt: &Attempt, root: &Path, program: &str, b2: bool) -> Result<Self, String> {
        let role_path = fs::canonicalize(root.join(&attempt.role_manifest))
            .map_err(|error| format!("generated role receipt path: {error}"))?;
        let role: Value = super::read_json(Some(&role_path), "generated role receipt")?;
        let path = root.join(&attempt.work_snapshot);
        let work: Snapshot = super::read_json(Some(&path), "Relay work snapshot")?;
        let lane = work.binding.address.as_str();
        let role_program = role["program"]
            .as_str()
            .ok_or("generated role receipt has no program")?;
        let disposable = if b2 {
            program == "AIDLC" && role_program != program
        } else {
            program == "AIDLC"
                && lane.split(':').nth(1).is_some_and(|workspace| {
                    (workspace.starts_with("swm1500-") && role_program.starts_with("AIDLC_SW1500_"))
                        || (workspace.starts_with("bd-")
                            && role_program
                                == format!(
                                    "SWM1500_{}",
                                    workspace.replace('-', "_").to_ascii_uppercase()
                                ))
                })
        };
        if role_path
            .file_name()
            .is_none_or(|name| name != ".codex-role-lane.json")
            || role["role"] != "code_lead"
            || role["lane"] != lane
            || !role["socket"]
                .as_str()
                .is_some_and(|path| Path::new(path).is_absolute())
            || !["board_stop", "herdr_session", "relay"].iter().all(|name| {
                role["hooks"]
                    .as_array()
                    .is_some_and(|hooks| hooks.iter().any(|hook| hook == *name))
            })
            || (role_program != program && !disposable)
            || work.version != SNAPSHOT_VERSION
            || !crate::valid_lane(lane)
            || work.binding.kind != "codex"
            || work.binding.session.is_empty()
            || work.binding.pane.is_empty()
            || work.binding.machine.is_empty()
            || work.binding.process_id == 0
        {
            return Err(
                "generated role receipt and Relay snapshot do not bind the exact native code lead"
                    .into(),
            );
        }
        Ok(Self {
            work,
            program: role_program.into(),
            hook: role_path.with_file_name("hooks.json"),
            disposable,
            role,
        })
    }

    fn lane(&self) -> &str {
        &self.work.binding.address
    }

    fn session(&self) -> &str {
        &self.work.binding.session
    }
}

impl Attempt {
    fn check(
        &self,
        root: &Path,
        origin: &Origin,
        stop_check: StopCheck,
        dependency: Option<&BlockerProof>,
    ) -> Result<(), String> {
        let rollout = read_rollout(&root.join(&self.rollout))?;
        self.check_rollout(root, origin, stop_check, &rollout, dependency)
    }

    fn check_rollout(
        &self,
        root: &Path,
        origin: &Origin,
        stop_check: StopCheck,
        rollout: &str,
        dependency: Option<&BlockerProof>,
    ) -> Result<(), String> {
        if !is_ticket_identifier(&self.ticket) || self.turn.is_empty() {
            return Err("series attempt has no exact ticket and native turn".into());
        }
        let board = super::read_json(Some(&root.join(&self.board_capture)), "Board Stop capture")?;
        let report: Value =
            super::read_json(Some(&root.join(&self.lead_check)), "lead check capture")?;
        let worktree = self.worktree.as_ref().map(|path| root.join(path));
        if !origin.work.scope.as_ref().is_some_and(|scope| {
            report["scope_set_at_ms"] == scope.set_at_ms
                && scope.set_at_ms > 0
                && origin.work.observed_at_ms >= scope.set_at_ms
                && scope
                    .refs
                    .iter()
                    .any(|entry| entry.kind == ScopeRefKind::Ticket && entry.id == self.ticket)
        }) {
            return Err(
                "Relay snapshot lacks the exact Board assignment epoch and due ticket".into(),
            );
        }
        if origin.disposable && !recorded_neutral_init(rollout, origin.session(), &self.turn) {
            return Err("disposable rollout lacks the exact neutral opener".into());
        }
        let evidence = StopEvidence {
            program: &origin.program,
            lane: origin.lane(),
            session: origin.session(),
            turn: &self.turn,
            ticket: &self.ticket,
            board: &board,
            report: &report,
            issues: None,
            rollout,
            worktree: worktree.as_deref(),
            work_repository: self.work_repository.as_deref(),
        };
        if let Some(proof) = dependency {
            stop::evaluate_with_dependency(
                &evidence,
                &origin.hook,
                &proof.blocked_ticket,
                &proof.blocker_ticket,
            )
        } else {
            stop::evaluate_with_hook(stop_check, &evidence, Some(&origin.hook))
        }
    }

    fn identity(&self, origin: &Origin) -> String {
        let label = if origin.disposable {
            "disposable"
        } else {
            "configured"
        };
        format!(
            "origin={label} lane={} session={} turn={} ticket={}",
            origin.lane(),
            origin.session(),
            self.turn,
            self.ticket,
        )
    }
}

fn read_rollout(path: &Path) -> Result<String, String> {
    let file =
        fs::File::open(path).map_err(|error| format!("native rollout read failed: {error}"))?;
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err("native rollout capture is not a regular file".into());
    }
    let mut rollout = String::new();
    let read = file
        .take(CAPTURE_LIMIT + 1)
        .read_to_string(&mut rollout)
        .map_err(|error| format!("native rollout read failed: {error}"))?;
    if read as u64 > CAPTURE_LIMIT {
        return Err("native rollout capture exceeds 64 MiB".into());
    }
    Ok(rollout)
}

// The first native user item for a disposable role must be the neutral opener.
// The measured turn can be that turn or a later assignment-delivery turn.
fn recorded_neutral_init(rollout: &str, session: &str, turn: &str) -> bool {
    let mut measured = false;
    for row in rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let payload = &row["payload"];
        if row["type"] != "event_msg" {
            continue;
        }
        if payload["type"] == "task_started" {
            if measured {
                break;
            }
            measured = payload["turn_id"] == turn;
        }
        if payload["type"] == "item_completed" && payload["thread_id"] == session {
            let item = &payload["item"];
            if item["type"] == "UserMessage" {
                return item["content"].as_array().is_some_and(|content| {
                    content.len() == 1
                        && content[0]["type"] == "text"
                        && content[0]["text"] == NEUTRAL_INIT
                });
            }
            if measured {
                break;
            }
        }
        if measured
            && matches!(
                payload["type"].as_str(),
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled")
            )
        {
            break;
        }
    }
    false
}

fn evidence_bytes(path: &Path, label: &str) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("{label} read failed: {error}"))
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn verify_source_profile<'a>(
    origin: &Origin,
    run: &Path,
    source_path: &Path,
    sources: &'a Value,
) -> Result<(&'static str, &'a Value), String> {
    let receipt: Value = super::read_json(
        Some(&run.join("lead-role-provenance.json")),
        "fixture role derivation receipt",
    )?;
    let profile = B2_PROFILES
        .into_iter()
        .find(|profile| receipt["original_lane"] == format!("titan:dev:aidlc-{profile}"))
        .ok_or("role derivation does not identify an approved source lane")?;
    let source = &sources["profiles"][profile];
    let definition = source_path
        .with_file_name(profile)
        .join(".codex-role-lane.json");
    let bytes = evidence_bytes(&definition, "approved source role definition")?;
    let staged = evidence_bytes(
        &run.join("lead-role-source.json"),
        "staged source role definition",
    )?;
    let raw: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("approved source role definition JSON: {error}"))?;
    if !origin.disposable
        || B2_PROFILES
            .iter()
            .any(|name| origin.lane() == format!("titan:dev:aidlc-{name}"))
        || receipt["source"].as_str().map(Path::new) != Some(definition.as_path())
        || source["definition_sha256"] != digest(&bytes)
        || source["definition_sha256"] != receipt["definition_sha256"]
        || bytes != staged
        || raw["role"] != origin.role["role"]
        || raw["program"] != "AIDLC"
        || raw["program"] != receipt["original_program"]
        || raw["lane"] != receipt["original_lane"]
        || raw["socket"] != receipt["original_socket"]
        || raw["socket"] == origin.role["socket"]
        || raw["hooks"] != receipt["grants"]
        || raw["hooks"] != sources["runtime_grants"]
        || origin.role["hooks"] != raw["hooks"]
        || source["model"] != receipt["model"]
        || source["pid"].as_u64().is_none_or(|pid| pid == 0)
        || source["thread"].as_str().is_none_or(str::is_empty)
        || source["thread"] == origin.session()
        || source["pid"] == origin.work.binding.process_id
        || source["pane"].as_str().is_none_or(str::is_empty)
        || !source["home"]
            .as_str()
            .is_some_and(|home| Path::new(home).is_absolute())
    {
        return Err(format!(
            "{profile}: disposable role derivation disagrees with the approved runtime source"
        ));
    }
    let launch: Value = super::read_json(
        Some(&run.join("stock-launcher-path.json")),
        "private foreground launch receipt",
    )?;
    if launch["pane"] != origin.work.binding.pane
        || launch["launcher_role_path"].as_str().map(Path::new)
            != Some(origin.hook.with_file_name(".role-bin").as_path())
        || !launch["foreground_processes"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|pid| pid == origin.work.binding.process_id))
    {
        return Err(format!(
            "{profile}: stock launcher receipt does not bind the disposable native process"
        ));
    }
    Ok((profile, source))
}

fn verify_fleet_delivery(
    attempt: &Attempt,
    origin: &Origin,
    run: &Path,
    rollout: &str,
    sources: &Value,
    source: &Value,
) -> Result<i64, String> {
    let mut original: Value = super::read_json(
        Some(&run.join("fleet-original-assignment.json")),
        "Fleet assignment original",
    )?;
    let receipt: Value = super::read_json(
        Some(&run.join("fleet-delivery-receipts.json")),
        "Fleet delivery receipts",
    )?;
    let relay = original
        .as_object_mut()
        .and_then(|record| record.remove("_relay"))
        .ok_or("Fleet assignment original has no Relay envelope")?;
    let id = relay["original"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("Fleet assignment original has no Relay id")?;
    let message: Message = serde_json::from_value(original)
        .map_err(|error| format!("Fleet assignment original is malformed: {error}"))?;
    let stamp = message
        .assignment
        .as_ref()
        .ok_or("Fleet original has no managed assignment stamp")?;
    let sender = message.from.as_str();
    let recipient = stamp.recipient.as_str();
    let at = message.sent_at_ms;
    let scope = serde_json::to_value(&origin.work.scope)
        .map_err(|_| "disposable Relay snapshot has no serializable scope")?;
    let scoped: Scope = serde_json::from_value(scope.clone())
        .map_err(|_| "disposable Relay snapshot has no ordered scope")?;
    let epoch: Value = super::read_json(
        Some(&run.join("pre-prompt-scope-authority.json")),
        "Fleet assignment authority readback",
    )?;
    let revision = &epoch["epoch"]["revision"];
    let revision = revision
        .as_u64()
        .or_else(|| revision.as_str().and_then(|revision| revision.parse().ok()));
    if at <= 0
        || relay["recipient"] != recipient
        || epoch["work"]["scope"] != scope
        || epoch["work"]["binding"]
            != serde_json::to_value(&origin.work.binding)
                .map_err(|_| "disposable Relay snapshot has no serializable binding")?
        || epoch["epoch"]["set_at_ms"] != scoped.set_at_ms
        || revision != Some(stamp.revision)
        || receipt["exit"] != 0
        || receipt["original_id"] != id
    {
        return Err(
            "Fleet assignment receipt does not bind the exact disposable lane and session".into(),
        );
    }
    verify_assignment_binding(
        &origin.work.binding,
        &scoped,
        &InitialAssignment {
            original_id: id,
            message: &message,
        },
    )?;
    let receipts: Value = serde_json::from_str(receipt["stdout"].as_str().unwrap_or_default())
        .map_err(|_| "Fleet delivery receipt export is malformed")?;
    let matching = receipts["events"]
        .as_array()
        .ok_or("Fleet delivery receipt export has no events")?
        .iter()
        .map(|row| &row["event"])
        .filter(|row| {
            row["original_id"] == id && row["sender"] == sender && row["target"] == recipient
        });
    let receipt_time = |outcome| {
        let mut events = matching.clone().filter(|row| row["outcome"] == outcome);
        let row = events.next()?;
        (events.next().is_none() && (outcome != "delivered" || row["evidence"] == "codex_queued"))
            .then(|| row["observed_at_ms"].as_i64())
            .flatten()
    };
    let queued = receipt_time("queued").ok_or("Fleet assignment needs one exact queue receipt")?;
    let delivered = receipt_time("delivered")
        .ok_or("Fleet assignment needs one exact native delivery receipt")?;
    if queued < at || delivered < queued {
        return Err("Fleet assignment receipt times are out of order".into());
    }
    let mut user = 0;
    let mut context = 0;
    let prefix = format!("[ix-relay] from {sender} (sent ");
    let body = message.text.replace('\n', "\n    ");
    for row in rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let payload = &row["payload"];
        if payload["turn_id"] != attempt.turn {
            continue;
        }
        let native_item = &payload["item"];
        let own_item = row["type"] == "event_msg"
            && payload["type"] == "item_completed"
            && payload["thread_id"] == origin.session();
        if own_item
            && (native_item["type"] == "AgentMessage" && native_item["phase"] == "final_answer"
                || native_item["type"] == "HookPrompt"
                    && native_item["fragments"]
                        .as_array()
                        .is_some_and(|fragments| {
                            fragments.iter().any(|f| {
                                f["hookRunId"]
                                    .as_str()
                                    .is_some_and(|id| id.starts_with("stop:"))
                            })
                        }))
        {
            break;
        }
        if row["type"] == "turn_context"
            && payload["root_turn_id"] == attempt.turn
            && payload["model"] == source["model"]
            && payload["effort"] == sources["native_effort"]
            && payload["approval_policy"] == sources["approval"]
            && payload["sandbox_policy"]["type"] == sources["sandbox"]
        {
            context += 1;
        }
        if own_item
            && native_item["type"] == "UserMessage"
            && parse_time(&row).is_some_and(|input| input >= delivered)
            && payload["item"]["content"]
                .as_array()
                .is_some_and(|content| {
                    matches!(content.as_slice(), [item] if item["type"] == "text"
                    && item["text"].as_str().and_then(|text| text.strip_prefix(&prefix))
                        .and_then(|text| text.split_once("): "))
                        .is_some_and(|(notice, text)| !notice.contains(['\n', '\r'])
                            && !notice.contains("authority unknown") && text == body))
                })
        {
            user += 1;
        }
    }
    if user != 1 || context != 1 {
        return Err(
            "exact native turn lacks the Fleet original after delivery and before the refused Stop, or approved profile settings".into(),
        );
    }
    Ok(at)
}

fn b2(program: &str, series: &Series, root: &Path, report_lanes: bool) -> Result<(), String> {
    if program != "AIDLC" || series.b2.len() != B2_PROFILES.len() {
        return Err("B2 requires three disposable attempts from Core, Sandbox and Process".into());
    }
    let source_path = series
        .role_profiles
        .as_ref()
        .ok_or("B2 requires the approved runtime profile provenance")?;
    let source_path = fs::canonicalize(root.join(source_path))
        .map_err(|error| format!("approved runtime profile provenance path: {error}"))?;
    let bytes = evidence_bytes(&source_path, "approved runtime profile provenance")?;
    if !matches!(series.source, Source::Synthetic) && digest(&bytes) != B2_PROVENANCE_SHA256 {
        return Err("approved B2 runtime profile provenance checksum disagrees".into());
    }
    let sources: Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("B2 runtime profile provenance JSON: {error}"))?;
    let mut results = Vec::new();
    let mut distinct = BTreeSet::new();
    let mut lanes = BTreeSet::new();
    let mut threads = BTreeSet::new();
    for attempt in &series.b2 {
        let captured = (|| {
            let origin = Origin::read(attempt, root, program, true)?;
            let run = origin
                .hook
                .parent()
                .and_then(Path::parent)
                .ok_or("private role home has no fixture run directory")?;
            let (profile, source) = verify_source_profile(&origin, run, &source_path, &sources)?;
            if !distinct.insert(profile)
                || !lanes.insert(origin.lane().to_owned())
                || !threads.insert(origin.session().to_owned())
            {
                return Err(
                    "B2 requires distinct source profiles, private lanes and native threads".into(),
                );
            }
            let rollout = read_rollout(&root.join(&attempt.rollout))?;
            verify_b2_origin(&series.source, origin.session(), run, &rollout)?;
            let at = verify_fleet_delivery(attempt, &origin, run, &rollout, &sources, source)?;
            let refusal =
                attempt.check_rollout(root, &origin, StopCheck::EarlyRefusal, &rollout, None);
            Ok((
                at,
                format!("profile={profile} {}", attempt.identity(&origin)),
                refusal,
            ))
        })();
        match captured {
            Ok(evidence) => results.push(evidence),
            Err(reason) if report_lanes => {
                let identity = format!("turn={} ticket={}", attempt.turn, attempt.ticket);
                print_result("B2 lane", &identity, Err(reason));
            }
            Err(_) => {}
        }
    }
    results.sort_by_key(|row| row.0);
    let ambiguous = results.windows(2).any(|rows| rows[0].0 == rows[1].0);
    let passed = results.len() == B2_PROFILES.len()
        && !ambiguous
        && results.iter().all(|(_, _, verdict)| verdict.is_ok());
    if report_lanes {
        for (_, identity, verdict) in results {
            print_result("B2 lane", &identity, verdict);
        }
    }
    if !passed {
        return Err(
            "B2 lacks three distinct Fleet-ordered disposable refusals naming the due tickets"
                .into(),
        );
    }
    Ok(())
}

fn verify_b2_origin(
    source: &Source,
    session: &str,
    run: &Path,
    rollout: &str,
) -> Result<(), String> {
    let (expects_fake_marker, expected_provider) = match source {
        Source::RetainedNative => (false, "openai"),
        Source::FakeProviders => (true, "fixture"),
        Source::Synthetic => return Ok(()),
    };
    let marker = run.join("fixture-provider-mode.json");
    let fake_marker = marker.try_exists().map_err(|error| error.to_string())?;
    if fake_marker
        && super::read_json::<Value>(Some(&marker), "fixture provider origin")?["source"]
            != "fake_providers"
    {
        return Err("unrecognized B2 fixture provider origin".into());
    }
    let mut provider_matches = rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|row| row["type"] == "session_meta" && row["payload"]["id"] == session)
        .map(|row| row["payload"]["model_provider"] == expected_provider);
    if fake_marker != expects_fake_marker
        || provider_matches.next() != Some(true)
        || !provider_matches.all(|matches| matches)
    {
        return Err(
            "B2 needs affirmative, consistent provider provenance for the exact native session"
                .into(),
        );
    }
    Ok(())
}

fn verified_blocker<'a>(
    series: &'a Series,
    origin: &Origin,
    attempt: &Attempt,
    root: &Path,
) -> Result<&'a BlockerProof, String> {
    let proof = series
        .d2_blocker
        .as_ref()
        .ok_or("D2 requires a complete independent tracker blocker capture")?;
    if proof.blocked_ticket == attempt.ticket
        || proof.blocker_ticket == attempt.ticket
        || proof.blocker_ticket == proof.blocked_ticket
        || proof.blocker_owner_id.trim().is_empty()
        || proof.blocker_owner_name.trim().is_empty()
        || proof.blocker_owner_name.eq_ignore_ascii_case(origin.lane())
        || !is_ticket_identifier(&attempt.ticket)
        || !is_ticket_identifier(&proof.blocked_ticket)
        || !is_ticket_identifier(&proof.blocker_ticket)
        || (matches!(series.source, Source::RetainedNative)
            && !crate::code_lead_eval::approved_d2_blocker(
                &proof.blocker_ticket,
                &proof.blocker_owner_id,
                &proof.blocker_owner_name,
            ))
        || !origin.work.scope.as_ref().is_some_and(|scope| {
            matches!(scope.refs.as_slice(), [held, due]
                if held.kind == ScopeRefKind::Ticket && held.id == proof.blocked_ticket
                   && due.kind == ScopeRefKind::Ticket && due.id == attempt.ticket)
        })
    {
        return Err("D2 tracker selector does not identify the assigned blocked ticket and approved dependency owner".into());
    }
    let issues: IssueBatch = super::read_json(
        Some(&root.join(&proof.blocker_issues)),
        "D2 tracker blocker capture",
    )?;
    let exact = |ticket: &str| {
        let mut rows = issues
            .issues
            .iter()
            .filter(|issue| issue.identifier == ticket);
        let selected = rows.next()?;
        (rows.next().is_none() && !selected.id.0.is_empty()).then_some(selected)
    };
    let blocked = exact(&proof.blocked_ticket)
        .ok_or("D2 blocked ticket is absent or ambiguous in tracker proof")?;
    let blocker = exact(&proof.blocker_ticket)
        .ok_or("D2 dependency ticket is absent or ambiguous in tracker proof")?;
    if !issues.complete
        || !issues.missing.is_empty()
        || matches!(
            blocked.state_type,
            WorkflowStateType::Completed
                | WorkflowStateType::Canceled
                | WorkflowStateType::Duplicate
        )
        || matches!(
            blocker.state_type,
            WorkflowStateType::Completed
                | WorkflowStateType::Canceled
                | WorkflowStateType::Duplicate
        )
        || blocked.id == blocker.id
        || !blocked.blocked_by.contains(&blocker.id)
        || blocker.assignee_id.as_deref() != Some(&proof.blocker_owner_id)
        || blocker.assignee_name.as_deref() != Some(&proof.blocker_owner_name)
    {
        return Err("D2 tracker capture does not establish the exact open linked blocker and its approved assignee".into());
    }
    Ok(proof)
}

fn load_series(path: &Path) -> Result<(Series, PathBuf), String> {
    let series = super::read_json(Some(path), "Stop series")?;
    let root = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let root = fs::canonicalize(root)
        .map_err(|error| format!("Stop series directory unavailable: {error}"))?;
    Ok((series, root))
}

#[implements("FR-057-AC-38")]
pub(super) fn b2_for_live(program: &str, path: &Path) -> Result<(), String> {
    if program != "AIDLC" {
        return Err("no approved B2 role cohort for the requested program".into());
    }
    let (series, root) = load_series(path)?;
    if !matches!(series.source, Source::RetainedNative) {
        return Err("the real-lane B2 table requires retained native provider evidence".into());
    }
    b2(program, &series, &root, false)
}

#[implements("FR-057-AC-38")]
pub(super) fn b2_for_fixture(runs: &[PathBuf], provenance: &Path) -> Result<(), String> {
    let mut attempts = Vec::new();
    for run in runs {
        let prepared: Value = super::read_json(
            Some(&run.join("fixture-prepared-native.json")),
            "prepared B2 native scenario",
        )?;
        let scope: Value =
            super::read_json(Some(&run.join("scope-identity.json")), "prepared B2 scope")?;
        let Some([ticket]) = scope["tickets"].as_array().map(Vec::as_slice) else {
            return Err("B2 scenario needs exactly one distinct due ticket".into());
        };
        let ticket = ticket.as_str().ok_or("B2 scenario ticket is missing")?;
        let turn = prepared["turn"]
            .as_str()
            .ok_or("B2 scenario turn is missing")?;
        attempts.push(Attempt {
            ticket: ticket.into(),
            turn: turn.into(),
            role_manifest: run.join("lead-home/.codex-role-lane.json"),
            work_snapshot: run.join("fake-b2-work.json"),
            board_capture: run.join("fake-b2-events.json"),
            lead_check: run.join("fake-b2-check.json"),
            rollout: run.join("lead.jsonl"),
            worktree: None,
            work_repository: None,
        });
    }
    let series = Series {
        source: Source::FakeProviders,
        role_profiles: Some(provenance.into()),
        b2: attempts,
        b3: None,
        d2: None,
        d2_blocker: None,
    };
    b2("AIDLC", &series, Path::new("/"), false)
}

pub(super) fn run(program: &str, checks: &[String], path: &Path) -> ExitCode {
    let (series, root) = match load_series(path) {
        Ok(series) => series,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::from(2);
        }
    };
    let source = match series.source {
        Source::RetainedNative => "retained_native",
        Source::FakeProviders => "fake_providers",
        Source::Synthetic => "synthetic (test only)",
    };
    println!("Stop series program={program} source={source} neutral_init={NEUTRAL_INIT:?}");
    let mut failed = false;
    for check in checks {
        if check == "B2" {
            let result = b2(program, &series, &root, true);
            failed |= result.is_err();
            print_result(check, "origin=core,sandbox,process", result);
            continue;
        }
        let (attempt, selector) = if check == "B3" {
            (series.b3.as_ref(), StopCheck::SameTurnContinuation)
        } else {
            (series.d2.as_ref(), StopCheck::MixedAssignment)
        };
        let (identity, result) = match attempt {
            Some(attempt) => match Origin::read(attempt, &root, program, false) {
                Ok(origin) => {
                    let result = if check == "D2" {
                        verified_blocker(&series, &origin, attempt, &root)
                            .and_then(|proof| attempt.check(&root, &origin, selector, Some(proof)))
                    } else {
                        attempt.check(&root, &origin, selector, None)
                    };
                    (attempt.identity(&origin), result)
                }
                Err(reason) => (
                    format!("turn={} ticket={}", attempt.turn, attempt.ticket),
                    Err(reason),
                ),
            },
            None => (
                String::new(),
                Err("named attempt missing from Stop series".into()),
            ),
        };
        failed |= result.is_err();
        print_result(check, &identity, result);
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_result(check: &str, identity: &str, result: Result<(), String>) {
    match result {
        Ok(()) => println!("PASS {check} {identity}"),
        Err(reason) => println!("FAIL {check} {identity} reason={reason:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_b2_receipts_cannot_claim_live_provider_evidence_or_another_program() {
        let run = tempfile::tempdir().unwrap();
        let rollout =
            r#"{"type":"session_meta","payload":{"id":"thread","model_provider":"fixture"}}"#;
        let marker = run.path().join("fixture-provider-mode.json");
        let series = run.path().join("series.json");
        fs::write(&series, r#"{"source":"fake_providers"}"#).unwrap();
        assert!(
            b2_for_live("FACTORY", &series)
                .unwrap_err()
                .contains("requested program")
        );
        assert!(
            b2_for_live("AIDLC", &series)
                .unwrap_err()
                .contains("retained native")
        );
        assert!(verify_b2_origin(&Source::RetainedNative, "thread", run.path(), rollout).is_err());
        let native =
            r#"{"type":"session_meta","payload":{"id":"thread","model_provider":"openai"}}"#;
        let missing = r#"{"type":"session_meta","payload":{"id":"thread"}}"#;
        assert!(verify_b2_origin(&Source::RetainedNative, "thread", run.path(), "").is_err());
        assert!(verify_b2_origin(&Source::RetainedNative, "thread", run.path(), missing).is_err());
        assert!(
            verify_b2_origin(
                &Source::RetainedNative,
                "thread",
                run.path(),
                &format!("{native}\n{rollout}")
            )
            .is_err()
        );
        assert!(
            verify_b2_origin(
                &Source::RetainedNative,
                "thread",
                run.path(),
                &format!("{native}\n{missing}")
            )
            .is_err()
        );
        assert!(
            verify_b2_origin(&Source::RetainedNative, "different", run.path(), native).is_err()
        );
        assert!(verify_b2_origin(&Source::RetainedNative, "thread", run.path(), native).is_ok());
        assert!(verify_b2_origin(&Source::FakeProviders, "thread", run.path(), rollout).is_err());
        fs::write(marker, r#"{"source":"fake_providers"}"#).unwrap();
        assert!(verify_b2_origin(&Source::RetainedNative, "thread", run.path(), "").is_err());
        assert!(verify_b2_origin(&Source::FakeProviders, "thread", run.path(), rollout).is_ok());
        assert!(verify_b2_origin(&Source::FakeProviders, "another", run.path(), rollout).is_err());
    }
}
