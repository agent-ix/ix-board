// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The sandbox's operator-provisioned assignment supplies scope only.

use std::path::Path;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Event, Target};
use crate::halt::{Context, Facts, Input, TicketFacts};

#[cfg(any(unix, test))]
const MAX_BYTES: u64 = 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assignment {
    ticket: String,
    repository: String,
    lane: String,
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
    use std::fs::{File, Metadata};
    use std::io::Read as _;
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
    if !info.is_file() || !operator_owned(&info) || info.len() > MAX_BYTES {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).ok()?;
    Assignment::parse(lane, &bytes)
}

#[cfg(not(unix))]
fn read(_: &str, _: &Path) -> Option<Assignment> {
    None
}

#[implements("FR-057-AC-3", "FR-057-AC-18")]
pub(super) fn response(target: &Target, path: &Path, event: Option<&Event>) -> Value {
    if event.is_some_and(|event| event.hook_event_name != "Stop" || event.agent_id.is_some()) {
        return json!({});
    }
    let assignment = read(&target.lane, path);
    scoped_response(
        target,
        assignment.as_ref(),
        event,
        |input, context, facts, obligation| {
            if !context.session.is_empty() {
                let _ = input.observe(context);
            }
            input.check(context, facts, obligation)
        },
    )
}

fn scoped_response(
    target: &Target,
    assignment: Option<&Assignment>,
    event: Option<&Event>,
    check: impl FnOnce(&Input, &Context<'_>, Option<&Facts>, Option<&str>) -> Option<String>,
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
    let facts = assignment.map(Assignment::facts);
    let obligation = if event.is_none() {
        Some("A valid native sandbox main Stop event is required.")
    } else if assignment.is_none() {
        Some("Sandbox assignment file is unavailable or invalid.")
    } else {
        None
    };
    check(input, &context, facts.as_ref(), obligation).map_or_else(
        || json!({}),
        |reason| {
            let reason = match assignment {
                Some(assignment) => format!("{}: {reason}", assignment.ticket),
                None => reason,
            };
            json!({"decision":"block","reason":reason})
        },
    )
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

    fn target() -> Target {
        Target {
            program: "example".into(),
            lane: LANE.into(),
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18")]
    fn assignment_stop_ignores_parsed_non_main_events() {
        let unrelated = event("SessionStart", NATIVE_SESSION, None);
        let child = event("SubagentStop", NATIVE_SESSION, Some("agent-1"));
        let child_named_stop = event("Stop", NATIVE_SESSION, Some("agent-1"));
        for event in [unrelated, child, child_named_stop] {
            assert_eq!(
                response(
                    &target(),
                    Path::new("/assignment-file-is-not-needed"),
                    Some(&event)
                ),
                json!({}),
            );
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18")]
    fn assignment_stop_distinguishes_scoped_declaration_outcomes() {
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        for (message, outcome, reason) in [
            (
                "",
                "missing",
                "one HALT declaration is required for every assigned ticket",
            ),
            (
                r#"HALT {"ticket":"QSL-124","state":"done","evidence":"linear:QSL-124"}"#,
                "rejected",
                "ticket is outside the verified assignment",
            ),
            (
                r#"HALT {"ticket":"QSL-123","state":"done","evidence":"linear:QSL-123"}"#,
                "cannot_decide",
                "disposition evidence is unavailable for the sandbox assignment",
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
                |input, context, facts, obligation| {
                    assert_eq!(context.session, NATIVE_SESSION);
                    assert!(context.child.is_none());
                    input.check_with_journal(context, facts, obligation, |events| {
                        assert_eq!(events[0]["outcome"], outcome);
                        if message.is_empty() {
                            assert_eq!(events[0]["tickets"], json!(["QSL-123"]));
                        }
                        assert_eq!(events.last().unwrap()["outcome"], "blocked");
                        Ok(())
                    })
                },
            );
            assert_eq!(answer["decision"], "block");
            assert_eq!(
                answer["reason"],
                format!(
                    "QSL-123: Halt refused. {reason}. Declare done, blocked, waiting or handed_off with the assigned ticket and verifiable evidence."
                )
            );
        }
    }

    #[test]
    #[trace("FR-057-AC-3", "FR-057-AC-18")]
    fn assignment_stop_refuses_invalid_main_identity_and_malformed_input() {
        let assignment = Assignment::parse(LANE, VALID).expect("valid scope");
        let missing = event("Stop", "", None);
        let implausible = event("Stop", "wrong-session", None);
        for event in [Some(&missing), Some(&implausible), None] {
            let answer = scoped_response(
                &target(),
                Some(&assignment),
                event,
                |input, context, facts, obligation| {
                    assert!(context.session.is_empty());
                    input.check_with_journal(context, facts, obligation, |_| Ok(()))
                },
            );
            assert_eq!(answer["decision"], "block");
            assert_eq!(
                answer["reason"],
                "QSL-123: Halt refused. A valid native sandbox main Stop event is required."
            );
        }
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
