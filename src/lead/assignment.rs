// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The sandbox's operator-provisioned assignment supplies scope only.

use std::path::Path;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{AssignmentHarness, Event, Target, hosted_stop};
use crate::fleet::github::parse_pull_request_url;
use crate::halt::{Context, Facts, Input, TicketFacts};
use crate::role_state::TurnResult;

mod transcript;

#[cfg(any(unix, test))]
const MAX_BYTES: u64 = 4096;
const MAX_DECLARATION_BYTES: usize = 2048;
const MAX_REASON_BYTES: usize = 1024;

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum TurnDeclaration {
    Done { ticket: String, evidence: String },
    Blocked { ticket: String, reason: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assignment {
    pub(super) ticket: String,
    pub(super) repository: String,
    pub(super) lane: String,
}

impl Assignment {
    #[cfg(any(unix, test))]
    #[implements("FR-057-AC-18")]
    fn parse(lane: &str, bytes: &[u8]) -> Option<Self> {
        if bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        let assignment: Self = serde_json::from_slice(bytes).ok()?;
        (relay_core::scope::is_ticket_id(&assignment.ticket)
            && crate::program_review::valid_repo_path(&assignment.repository)
            && assignment
                .repository
                .split('/')
                .all(|part| !matches!(part, "." | ".."))
            && assignment.lane == lane
            && crate::relay_address::is_valid(&assignment.lane)
            && !assignment.lane.chars().any(char::is_control))
        .then_some(assignment)
    }

    fn facts(&self) -> Facts {
        Facts {
            tickets: [(
                self.ticket.clone(),
                TicketFacts {
                    sandbox_repository: Some(self.repository.clone()),
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        }
    }

    #[implements("FR-057-AC-19", "FR-057-AC-20", "FR-057-AC-21")]
    fn require_turn_declaration(
        &self,
        event: &Event,
        harness: AssignmentHarness,
        role_result: Option<TurnResult>,
    ) -> Result<(), &'static str> {
        let message = event.halt.last_assistant_message().unwrap_or_default();
        let mut declarations = message
            .lines()
            .filter_map(|line| line.strip_prefix("HALT "));
        let Some(payload) = declarations.next() else {
            return Err(
                "Include one HALT declaration for this ticket in the final assistant message.",
            );
        };
        if declarations.next().is_some() || payload.len() > MAX_DECLARATION_BYTES {
            return Err("Use one HALT line with at most 2048 bytes of JSON.");
        }
        let declaration = serde_json::from_str(payload).map_err(|_| {
            "Use HALT JSON with state done and a PR URL in evidence, or state blocked and a reason."
        })?;
        if let Some(result) = role_result
            && !matches!(
                (result, &declaration),
                (TurnResult::Terminal, TurnDeclaration::Done { .. })
                    | (TurnResult::Blocked, TurnDeclaration::Blocked { .. })
            )
        {
            return Err(
                "Match a terminal role result with HALT done, or a blocked role result with HALT blocked.",
            );
        }
        let (ticket, validation) = match declaration {
            TurnDeclaration::Done { ticket, evidence } => {
                let valid = parse_pull_request_url(&evidence).is_ok_and(|pr| {
                    pr.number > 0
                        && format!("{}/{}", pr.owner, pr.name)
                            .eq_ignore_ascii_case(&self.repository)
                        && evidence.ends_with(&format!("/pull/{}", pr.number))
                });
                (
                    ticket,
                    valid
                        .then_some(())
                        .ok_or("Use a GitHub pull request URL in the assigned repository."),
                )
            }
            TurnDeclaration::Blocked { ticket, reason } => {
                let valid = !reason.trim().is_empty()
                    && reason.len() <= MAX_REASON_BYTES
                    && !reason.chars().any(char::is_control);
                (
                    ticket,
                    valid
                        .then_some(())
                        .ok_or("Give a nonempty blocked reason of at most 1024 bytes on one line."),
                )
            }
        };
        if ticket != self.ticket {
            return Err("The HALT declaration must name this exact ticket.");
        }
        validation?;

        if !transcript::records_message(event, message, harness) {
            return Err(match harness {
                AssignmentHarness::Codex => {
                    "The current turn's final message must be present in the persisted Codex transcript. Retry in the persisted session."
                }
                AssignmentHarness::Claude => {
                    "The current turn's final message must be present in the persisted Claude transcript. Retry in the persisted session."
                }
            });
        }
        Ok(())
    }
}

#[cfg(unix)]
fn directory_open_flags() -> rustix::fs::OFlags {
    use rustix::fs::OFlags;

    // A Linux descriptor used only for metadata and traversal must not
    // request directory listing rights from the sandbox policy.
    #[cfg(target_os = "linux")]
    let access = OFlags::PATH;
    #[cfg(not(target_os = "linux"))]
    let access = OFlags::RDONLY | OFlags::NONBLOCK;
    access | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC
}

#[cfg(unix)]
#[implements("FR-057-AC-18")]
fn read(lane: &str, path: &Path) -> Option<Assignment> {
    use std::io::Read as _;

    let file = open_operator_file(path)?;
    if file.metadata().ok()?.len() > MAX_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    Assignment::parse(lane, &bytes)
}

#[cfg(unix)]
pub(super) fn open_operator_file(path: &Path) -> Option<std::fs::File> {
    use std::fs::{File, Metadata};
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Component;

    use rustix::fs::{Mode, OFlags, open, openat};

    fn operator_owned(info: &Metadata) -> bool {
        info.uid() == 0 && info.mode() & 0o022 == 0
    }

    if !path.is_absolute() {
        return None;
    }
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let dirs = directory_open_flags();
    let mut dir = File::from(open("/", dirs, Mode::empty()).ok()?);
    for component in path.parent()?.components().skip(1) {
        let Component::Normal(name) = component else {
            return None;
        };
        if !operator_owned(&dir.metadata().ok()?) {
            return None;
        }
        dir = File::from(openat(&dir, name, dirs, Mode::empty()).ok()?);
    }
    if !operator_owned(&dir.metadata().ok()?) {
        return None;
    }
    let file = File::from(openat(&dir, path.file_name()?, flags, Mode::empty()).ok()?);
    let info = file.metadata().ok()?;
    (info.is_file() && operator_owned(&info)).then_some(file)
}

#[cfg(not(unix))]
fn read(_: &str, _: &Path) -> Option<Assignment> {
    None
}

#[implements(
    "FR-057-AC-3",
    "FR-057-AC-18",
    "FR-057-AC-19",
    "FR-057-AC-20",
    "FR-057-AC-21",
    "FR-057-AC-32"
)]
pub(super) fn response(
    target: &Target,
    path: &Path,
    event: Option<&Event>,
    harness: AssignmentHarness,
    role_result: Option<TurnResult>,
    stop: Option<&super::attempt::Stop>,
    hosted: Option<hosted_stop::Stop<'_>>,
) -> Value {
    if event.is_some_and(|event| event.hook_event_name != "Stop" || event.agent_id.is_some()) {
        return json!({});
    }
    let assignment = read(&target.lane, path);
    let mut audit_intake_verified = hosted.is_none();
    let response = scoped_response(
        target,
        assignment.as_ref(),
        event,
        harness,
        role_result,
        |assignment, event| match hosted {
            Some(stop) => {
                let result = stop.verify(assignment, event, harness);
                audit_intake_verified = result.is_ok();
                result
            }
            None => Ok(()),
        },
        |input, context, refusal| {
            if !context.session.is_empty() {
                let _ = input.observe(context);
            }
            if let Some((reason, facts)) = refusal {
                let _ = input.check(context, facts, Some(reason));
            }
        },
    );
    if audit_intake_verified
        && let (Some(stop), Some(event), Some(assignment)) = (stop, event, assignment.as_ref())
        && event.main_stop()
        && (response["systemMessage"].is_string()
            || event
                .halt
                .last_assistant_message()
                .is_some_and(|message| transcript::records_message(event, message, harness)))
    {
        stop.verify(&event.session_id);
        let context = Context {
            program: &target.program,
            lane: &target.lane,
            session: &event.session_id,
            child: None,
        };
        let answer = if response["decision"] == "block" {
            "refuse"
        } else {
            "allow"
        };
        stop.candidate(
            &context,
            json!({"decision_point":"lead_stop_candidate","answer":answer,
                "ticket":assignment.ticket,"resolution":response}),
        );
    }
    response
}

/// Verify the protected sandbox and current native message for an early ROLE_STATE audit.
pub(super) fn verified_stop(
    target: &Target,
    path: &Path,
    event: &Event,
    harness: AssignmentHarness,
) -> bool {
    read(&target.lane, path).is_some() && verified_message(event, harness)
}

fn verified_message(event: &Event, harness: AssignmentHarness) -> bool {
    event.main_stop()
        && relay_core::scope::is_uuid(&event.session_id)
        && event
            .halt
            .last_assistant_message()
            .is_some_and(|message| transcript::records_message(event, message, harness))
}

#[implements("FR-057-AC-19", "FR-057-AC-20", "FR-057-AC-21", "FR-057-AC-32")]
fn scoped_response(
    target: &Target,
    assignment: Option<&Assignment>,
    event: Option<&Event>,
    harness: AssignmentHarness,
    role_result: Option<TurnResult>,
    authorize: impl FnOnce(&Assignment, &Event) -> Result<(), &'static str>,
    observe: impl FnOnce(&Input, &Context<'_>, Option<(&str, Option<&Facts>)>),
) -> Value {
    let event =
        event.filter(|event| event.main_stop() && relay_core::scope::is_uuid(&event.session_id));
    let context = Context {
        program: &target.program,
        lane: &target.lane,
        session: event.map_or("", |event| event.session_id.as_str()),
        child: None,
    };
    let fallback = Input::default();
    let input = event.map_or(&fallback, |event| &event.halt);
    let outcome = match (event, assignment) {
        (None, _) => Err("A valid native sandbox main Stop event is required."),
        (Some(_), None) => Err("Sandbox assignment file is unavailable or invalid."),
        (Some(event), Some(assignment)) => assignment
            .require_turn_declaration(event, harness, role_result)
            .and_then(|()| authorize(assignment, event))
            .map(|()| assignment),
    };
    match outcome {
        Ok(assignment) => {
            observe(input, &context, None);
            json!({"systemMessage": format!("{}: waiting-on-coordinator", assignment.ticket)})
        }
        Err(refusal) => {
            let facts = assignment.map(Assignment::facts);
            observe(input, &context, Some((refusal, facts.as_ref())));
            let reason = match (event, assignment) {
                (Some(_), Some(assignment)) => {
                    let ticket = &assignment.ticket;
                    format!(
                        r#"{ticket}: Halt refused. {refusal} Include exactly one of these lines: HALT {{"ticket":"{ticket}","state":"done","evidence":"<same-repository GitHub PR URL>"}} or HALT {{"ticket":"{ticket}","state":"blocked","reason":"<nonempty reason>"}}."#,
                    )
                }
                (None, Some(assignment)) => {
                    format!("{}: Halt refused. {refusal}", assignment.ticket)
                }
                (_, None) => format!("Halt refused. {refusal}"),
            };
            json!({"decision":"block","reason":reason})
        }
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    const LANE: &str = "titan:dev:disposable-lead";
    const VALID: &[u8] = br#"{"ticket":"QSL-123","repository":"agent-ix/ix-board","lane":"titan:dev:disposable-lead"}"#;
    const NATIVE_SESSION: &str = "01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7";

    #[cfg(target_os = "linux")]
    #[test]
    #[trace("FR-057-AC-18")]
    fn assignment_directory_descriptors_allow_traversal_without_listing() -> std::io::Result<()> {
        use std::fs::{self, File};
        use std::io::Read as _;
        use std::os::unix::fs::symlink;

        use rustix::fs::{Mode, OFlags, fcntl_getfl, open, openat};

        let fixture = tempfile::tempdir()?;
        fs::create_dir(fixture.path().join("codex"))?;
        fs::write(fixture.path().join("codex/assignment.json"), VALID)?;
        symlink("codex", fixture.path().join("alias"))?;
        let dirs = directory_open_flags();
        let root = File::from(open(fixture.path(), dirs, Mode::empty())?);
        let directory = File::from(openat(&root, "codex", dirs, Mode::empty())?);
        assert!(fcntl_getfl(&root)?.contains(OFlags::PATH));
        assert!(fcntl_getfl(&directory)?.contains(OFlags::PATH));
        assert!(directory.metadata()?.is_dir());
        assert!(openat(&root, "alias", dirs, Mode::empty()).is_err());

        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let mut file = File::from(openat(&directory, "assignment.json", flags, Mode::empty())?);
        let mut assignment = Vec::new();
        file.read_to_end(&mut assignment)?;
        assert_eq!(assignment, VALID);
        Ok(())
    }

    fn event(hook: &str, session: &str, child: Option<&str>) -> Event {
        native_event(json!({
            "hook_event_name": hook, "session_id": session, "stop_hook_active": false,
            "agent_id": child,
        }))
    }

    fn native_event(event: Value) -> Event {
        let input = serde_json::to_vec(&event).unwrap();
        super::super::read_stop_event(input.as_slice(), true)
            .unwrap()
            .1
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-057-AC-19", "FR-057-AC-20", "FR-057-AC-21")]
    fn assignment_stop_requires_the_current_claude_main_turn() -> std::io::Result<()> {
        const PARENT: &str = "61d691a8-35c6-4147-a64a-7af579ca75ec";
        const ANSWER: &str = "65a69364-9771-4122-bbe9-dccc3e845bc5";
        const LATER: &str = "ecbac028-d95c-4f45-8987-ce2a94154e0a";
        let fixture = tempfile::tempdir()?;
        let path = fixture.path().join(format!("{NATIVE_SESSION}.jsonl"));
        let halt = concat!(
            r#"ROLE_STATE {"role":"code_lead","state":"blocked","result":"blocked","next_move":null}"#,
            "\n",
            r#"HALT {"ticket":"QSL-123","state":"blocked","reason":"Coordinator input required"}"#,
        );
        let main = native_event(json!({
            "hook_event_name":"Stop", "session_id":NATIVE_SESSION, "stop_hook_active":true,
            "transcript_path":path, "last_assistant_message":halt,
        }));
        let assignment = Assignment::parse(LANE, VALID).unwrap();
        let opener = json!({
            "type":"user", "isSidechain":false, "sessionId":NATIVE_SESSION,
            "uuid":PARENT, "parentUuid":null, "message":{"role":"user", "content":"Continue"},
        });
        let final_answer = json!({
            "type":"assistant", "isSidechain":false, "sessionId":NATIVE_SESSION,
            "uuid":ANSWER, "parentUuid":PARENT, "version":"2.1.358",
            "message":{"role":"assistant", "stop_reason":"end_turn", "content":[{"type":"text", "text":halt}]},
        });
        let close = json!({
            "type":"system", "subtype":"stop_hook_summary", "isSidechain":false,
            "sessionId":NATIVE_SESSION, "uuid":LATER, "parentUuid":ANSWER,
        });
        let newer = json!({
            "type":"user", "isSidechain":false, "sessionId":NATIVE_SESSION,
            "uuid":LATER, "parentUuid":ANSWER, "message":{"role":"user", "content":"A new turn"},
        });
        let changed = |field: &str, value: Value| {
            let mut row = final_answer.clone();
            row[field] = value;
            row
        };
        for (rows, allowed) in [
            (vec![opener.clone(), final_answer.clone()], true),
            (vec![final_answer.clone()], false),
            (vec![opener.clone(), final_answer.clone(), close], false),
            (vec![opener.clone(), final_answer.clone(), newer], false),
            (
                vec![opener.clone(), changed("isSidechain", json!(true))],
                false,
            ),
            (
                vec![opener.clone(), changed("sessionId", json!(ANSWER))],
                false,
            ),
            (
                vec![opener.clone(), changed("parentUuid", json!(LATER))],
                false,
            ),
            (
                vec![
                    opener.clone(),
                    changed(
                        "message",
                        json!({"role":"assistant","stop_reason":"tool_use","content":[{"type":"text","text":halt}]}),
                    ),
                ],
                false,
            ),
        ] {
            let content: String = rows.into_iter().map(|row| format!("{row}\n")).collect();
            std::fs::write(&path, content)?;
            let response = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Claude,
                Some(TurnResult::Blocked),
                |_, _| Ok(()),
                |_, _, _| {},
            );
            if allowed {
                assert_eq!(
                    response,
                    json!({"systemMessage":"QSL-123: waiting-on-coordinator"})
                );
                assert!(
                    assignment
                        .require_turn_declaration(
                            &main,
                            AssignmentHarness::Codex,
                            Some(TurnResult::Blocked)
                        )
                        .is_err(),
                    "a missing Codex turn ID never falls back to Claude"
                );
                let mismatch = scoped_response(
                    &target(),
                    Some(&assignment),
                    Some(&main),
                    AssignmentHarness::Claude,
                    Some(TurnResult::Terminal),
                    |_, _| Ok(()),
                    |_, _, _| {},
                );
                assert_eq!(mismatch["decision"], "block");
                assert!(
                    mismatch["reason"]
                        .as_str()
                        .unwrap()
                        .contains("terminal role result with HALT done")
                );
            } else {
                assert_eq!(response["decision"], "block");
                assert!(
                    response["reason"]
                        .as_str()
                        .unwrap()
                        .contains("persisted Claude transcript")
                );
            }
        }
        std::fs::write(&path, format!("{opener}\n{final_answer}\n{{\n"))?;
        assert!(
            assignment
                .require_turn_declaration(
                    &main,
                    AssignmentHarness::Claude,
                    Some(TurnResult::Blocked)
                )
                .is_err()
        );
        Ok(())
    }

    fn target() -> Target {
        Target {
            program: "example".into(),
            lane: LANE.into(),
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-19")]
    fn assignment_stop_ignores_parsed_non_main_events() {
        let unrelated = event("SessionStart", NATIVE_SESSION, None);
        let child = event("SubagentStop", NATIVE_SESSION, Some("agent-1"));
        let child_named_stop = event("Stop", NATIVE_SESSION, Some("agent-1"));
        for event in [unrelated, child, child_named_stop] {
            assert_eq!(
                response(
                    &target(),
                    Path::new("/assignment-file-is-not-needed"),
                    Some(&event),
                    AssignmentHarness::Codex,
                    None,
                    None,
                    None,
                ),
                json!({}),
            );
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-19")]
    fn assignment_stop_distinguishes_scoped_declaration_outcomes() {
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        for (message, outcome, reason) in [
            (
                "",
                "missing",
                "Include one HALT declaration for this ticket in the final assistant message.",
            ),
            (
                r#"HALT {"ticket":"QSL-124","state":"done","evidence":"https://github.com/agent-ix/ix-board/pull/361"}"#,
                "rejected",
                "The HALT declaration must name this exact ticket.",
            ),
            (
                r#"HALT {"ticket":"QSL-123","state":"done","evidence":"linear:QSL-123"}"#,
                "cannot_decide",
                "Use a GitHub pull request URL in the assigned repository.",
            ),
            (
                "HALT {",
                "rejected",
                "Use HALT JSON with state done and a PR URL in evidence, or state blocked and a reason.",
            ),
        ] {
            let main = native_event(json!({
                "hook_event_name":"Stop",
                "session_id":NATIVE_SESSION,
                "stop_hook_active":false,
                "last_assistant_message":message,
            }));
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |input, context, refusal| {
                    assert_eq!(context.session, NATIVE_SESSION);
                    assert!(context.child.is_none());
                    let (obligation, facts) = refusal.expect("refusal uses the existing audit");
                    input.check_with_journal(
                        context,
                        facts.ok_or(obligation),
                        Some(obligation),
                        |events| {
                            assert_eq!(events[0]["outcome"], outcome);
                            if message.is_empty() {
                                assert_eq!(events[0]["tickets"], json!(["QSL-123"]));
                            }
                            assert_eq!(events.last().unwrap()["outcome"], "blocked");
                            Ok(())
                        },
                    );
                },
            );
            assert_eq!(answer["decision"], "block");
            let response = answer["reason"]
                .as_str()
                .expect("native continuation reason");
            assert!(response.starts_with(&format!("QSL-123: Halt refused. {reason}")));
            assert!(response.contains(r#"HALT {"ticket":"QSL-123","state":"done","evidence":"<same-repository GitHub PR URL>"}"#));
            assert!(response.contains(
                r#"HALT {"ticket":"QSL-123","state":"blocked","reason":"<nonempty reason>"}"#
            ));
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18", "FR-057-AC-19")]
    fn assignment_stop_refuses_invalid_main_identity_and_malformed_input() {
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        let missing = event("Stop", "", None);
        let implausible = event("Stop", "wrong-session", None);
        for event in [Some(&missing), Some(&implausible), None] {
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                event,
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |input, context, refusal| {
                    assert!(context.session.is_empty());
                    let (obligation, facts) = refusal.expect("invalid events retain refusal audit");
                    input.check_with_journal(
                        context,
                        facts.ok_or(obligation),
                        Some(obligation),
                        |_| Ok(()),
                    );
                },
            );
            assert_eq!(answer["decision"], "block");
            assert_eq!(
                answer["reason"],
                "QSL-123: Halt refused. A valid native sandbox main Stop event is required."
            );
        }
    }

    const DONE: &str = r#"HALT {"ticket":"QSL-123","state":"done","evidence":"https://github.com/agent-ix/ix-board/pull/361"}"#;
    const BLOCKED: &str =
        r#"HALT {"ticket":"QSL-123","state":"blocked","reason":"Coordinator input required"}"#;
    const TURN: &str = "01a2bc3e-ea3e-7a42-a5e1-8a5204ea7300";

    fn codex_stop(message: &str, transcript: Value, stop_hook_active: bool) -> Event {
        native_event(json!({
            "hook_event_name":"Stop",
            "session_id":NATIVE_SESSION,
            "turn_id":TURN,
            "stop_hook_active":stop_hook_active,
            "last_assistant_message":message,
            "transcript_path":transcript,
        }))
    }

    #[cfg(unix)]
    fn record(kind: &str, payload: Value) -> String {
        format!("{}\n", json!({"type":kind,"payload":payload}))
    }

    #[cfg(unix)]
    fn start_turn(turn: &str) -> String {
        record("event_msg", json!({"type":"task_started","turn_id":turn}))
            + &record("turn_context", json!({"turn_id":turn}))
    }

    #[cfg(unix)]
    fn assistant_output(turn: &str, message: &str, phase: Option<&str>) -> String {
        record(
            "response_item",
            json!({
                "type":"message", "role":"assistant", "status":"completed", "phase":phase,
                "internal_chat_message_metadata_passthrough":{"turn_id":turn},
                "content":[{"type":"output_text","text":message}],
            }),
        )
    }

    #[test]
    #[cfg(unix)]
    #[trace("FR-057-AC-37", "FR-057-AC-33")]
    fn role_refusal_audit_intake_requires_the_persisted_native_message() -> std::io::Result<()> {
        let fixture = tempfile::NamedTempFile::new()?;
        let invalid_declaration = "ROLE_STATE invalid";
        let rollout = record("session_meta", json!({"id":NATIVE_SESSION}))
            + &start_turn(TURN)
            + &assistant_output(TURN, invalid_declaration, Some("final_answer"));
        std::fs::write(fixture.path(), rollout)?;
        assert!(verified_message(
            &codex_stop(invalid_declaration, json!(fixture.path()), true),
            AssignmentHarness::Codex
        ));
        assert!(!verified_message(
            &codex_stop("ROLE_STATE substituted", json!(fixture.path()), true),
            AssignmentHarness::Codex
        ));
        Ok(())
    }

    #[test]
    #[cfg(unix)]
    #[trace("FR-057-AC-19")]
    fn assignment_stop_reports_waiting_for_done_and_blocked() -> std::io::Result<()> {
        let fixture = tempfile::NamedTempFile::new()?;
        let summary =
            format!("I need the coordinator's input.\n{BLOCKED}\nThe worktree is ready to resume.");
        for (message, stop_hook_active) in [(DONE, false), (summary.as_str(), true)] {
            let rollout = record("session_meta", json!({"id":NATIVE_SESSION}))
                + &start_turn(TURN)
                + &assistant_output(TURN, message, stop_hook_active.then_some("final_answer"));
            std::fs::write(fixture.path(), rollout)?;
            let main = codex_stop(message, json!(fixture.path()), stop_hook_active);
            let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |input, context, refusal| {
                    assert_eq!(context.session, NATIVE_SESSION);
                    assert_eq!(input.last_assistant_message(), Some(message));
                    assert!(refusal.is_none());
                },
            );
            assert_eq!(
                answer,
                json!({"systemMessage":"QSL-123: waiting-on-coordinator"})
            );
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[trace("FR-057-AC-19", "FR-057-AC-32")]
    fn hosted_stop_refuses_a_valid_assignment_declaration_without_authority() -> std::io::Result<()>
    {
        let fixture = tempfile::NamedTempFile::new()?;
        let rollout = record("session_meta", json!({"id":NATIVE_SESSION}))
            + &start_turn(TURN)
            + &assistant_output(TURN, DONE, None);
        std::fs::write(fixture.path(), rollout)?;
        let event = codex_stop(DONE, json!(fixture.path()), false);
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        let stop = hosted_stop::Stop {
            config: Path::new("/nonexistent/hosted-stop.json"),
            raw_event: b"{}",
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(5),
        };
        let answer = scoped_response(
            &target(),
            Some(&assignment),
            Some(&event),
            AssignmentHarness::Codex,
            None,
            |assignment, event| stop.verify(assignment, event, AssignmentHarness::Codex),
            |_, _, refusal| assert!(refusal.is_some()),
        );
        assert_eq!(answer["decision"], "block");
        assert!(
            answer["reason"]
                .as_str()
                .unwrap()
                .contains("protected hosted OpenShell")
        );
        assert!(answer.get("systemMessage").is_none());
        Ok(())
    }

    #[test]
    #[trace("FR-057-AC-19")]
    fn assignment_stop_requires_available_persisted_transcript() -> std::io::Result<()> {
        let directory = tempfile::tempdir()?;
        let empty = tempfile::NamedTempFile::new_in(directory.path())?;
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        for path in [
            Value::Null,
            json!("relative/rollout.jsonl"),
            json!(directory.path()),
            json!(directory.path().join("missing.jsonl")),
            json!(empty.path()),
        ] {
            let main = codex_stop(DONE, path, true);
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |_, _, refusal| {
                    assert!(refusal.is_some());
                },
            );
            assert_eq!(answer["decision"], "block");
            assert!(answer["reason"].as_str().unwrap().starts_with(
                "QSL-123: Halt refused. The current turn's final message must be present"
            ));
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    #[trace("FR-057-AC-19")]
    fn assignment_stop_refuses_transcript_without_current_final_message() -> std::io::Result<()> {
        let fixture = tempfile::NamedTempFile::new()?;
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        let header = record("session_meta", json!({"id":NATIVE_SESSION}));
        let earlier = "01a2bc3e-ea3e-7a42-a5e1-8a5204ea7299";
        let current = start_turn(TURN) + &assistant_output(TURN, DONE, Some("final_answer"));
        let old = start_turn(earlier)
            + &assistant_output(earlier, DONE, None)
            + &record(
                "event_msg",
                json!({"type":"task_complete","turn_id":earlier}),
            );
        for rollout in [
            DONE.to_owned(),
            record("session_meta", json!({"id":"wrong-session"})) + &current,
            header.clone() + &old + &start_turn(TURN),
            header.clone() + &current + &assistant_output(TURN, "different final message", None),
            header.clone() + &start_turn(TURN) + &assistant_output(TURN, DONE, Some("commentary")),
            header.clone() + &start_turn(TURN) + &assistant_output(earlier, DONE, None),
            header.clone() + &current + &start_turn(earlier),
            header
                + &current
                + &record("event_msg", json!({"type":"task_complete","turn_id":TURN})),
        ] {
            std::fs::write(fixture.path(), rollout)?;
            let main = codex_stop(DONE, json!(fixture.path()), false);
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |_, _, refusal| {
                    assert!(refusal.is_some());
                },
            );
            assert_eq!(answer["decision"], "block");
            assert!(
                answer["reason"]
                    .as_str()
                    .unwrap()
                    .contains("current turn's final message")
            );
        }
        Ok(())
    }

    #[test]
    #[trace("FR-057-AC-19")]
    fn assignment_stop_refuses_unsupported_and_implausible_declarations() -> std::io::Result<()> {
        let fixture = tempfile::NamedTempFile::new()?;
        std::fs::write(fixture.path(), DONE)?;
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        for message in [
            DONE.replace("agent-ix/ix-board", "agent-ix/ix-other"),
            DONE.replace("/361", "/0"),
            DONE.replace("/361", "/361?check=1"),
            DONE.replace("QSL-123", "qsl-123"),
            BLOCKED.replace("Coordinator input required", " "),
            BLOCKED.replace(
                "Coordinator input required",
                &"x".repeat(MAX_REASON_BYTES + 1),
            ),
            BLOCKED.replace("Coordinator input required", r"one\ntwo"),
            format!("{DONE}\n{BLOCKED}"),
            r#"HALT {"ticket":"QSL-123","state":"blocked","reason":"why","evidence":"extra"}"#
                .into(),
            r#"HALT {"ticket":"QSL-123","state":"waiting","job":"42","wake":"wake"}"#.into(),
        ] {
            let main = codex_stop(&message, json!(fixture.path()), false);
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                Some(&main),
                AssignmentHarness::Codex,
                None,
                |_, _| Ok(()),
                |_, _, refusal| {
                    assert!(refusal.is_some());
                },
            );
            assert_eq!(answer["decision"], "block", "{message}");
            assert!(
                !answer["reason"]
                    .as_str()
                    .unwrap()
                    .contains("persisted Codex transcript"),
                "{message}"
            );
        }
        Ok(())
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn assignment_file_accepts_only_one_exact_operator_scope() {
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        let facts = assignment.facts();
        assert_eq!(facts.tickets.len(), 1);
        assert_eq!(
            facts.tickets["QSL-123"].sandbox_repository.as_deref(),
            Some("agent-ix/ix-board"),
        );
        assert!(facts.codex.is_none());
        assert!(Assignment::parse("titan:dev:wrong", VALID).is_none());
        let mut oversized = VALID.to_vec();
        oversized.resize(MAX_BYTES as usize + 1, b' ');
        assert!(Assignment::parse(LANE, &oversized).is_none());
        for (field, invalid) in [
            ("ticket", json!("../QSL-123")),
            ("ticket", json!(123)),
            ("repository", json!("agent-ix/..")),
            ("repository", json!("https://github.com/agent-ix/ix-board")),
            ("lane", json!("titan:dev:disposable-lead:extra")),
            ("evidence", json!("linear:QSL-123")),
        ] {
            let mut value: Value = serde_json::from_slice(VALID).expect("test assignment");
            value[field] = invalid;
            assert!(Assignment::parse(LANE, &serde_json::to_vec(&value).unwrap()).is_none());
        }
    }

    #[test]
    #[trace("FR-057-AC-18")]
    fn assignment_file_declares_scope_without_verifying_dispositions() {
        let facts = Assignment::parse(LANE, VALID).expect("valid scope").facts();
        let context = Context {
            program: "example",
            lane: LANE,
            session: "01a2bc3e-ea3e-7a42-a5e1-8a5204ea72f7",
            child: None,
        };
        for declaration in [
            r#"{"ticket":"QSL-123","state":"done","evidence":"linear:QSL-123"}"#,
            r#"{"ticket":"QSL-123","state":"blocked","blocker":"QSL-42","evidence":"linear:QSL-42"}"#,
            r#"{"ticket":"QSL-123","state":"waiting","job":"job","wake":"wake"}"#,
            r#"{"ticket":"QSL-123","state":"handed_off","recipient":"titan:dev:another","receipt":"receipt"}"#,
            r#"{"ticket":"QSL-124","state":"done","evidence":"linear:QSL-124"}"#,
        ] {
            assert!(!Input::default().verify_declaration(&context, declaration, &facts));
        }
    }
}
