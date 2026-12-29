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
#[implements("FR-057-AC-18")]
pub(super) fn read(lane: &str, path: &Path) -> Option<Assignment> {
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
    let dirs = flags | OFlags::DIRECTORY;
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
pub(super) fn read(_: &str, _: &Path) -> Option<Assignment> {
    None
}

#[implements("FR-057-AC-3", "FR-057-AC-18")]
pub(super) fn response(
    target: &Target,
    assignment: Option<&Assignment>,
    event: Option<&Event>,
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
    if event.is_some() {
        let _ = input.observe(&context);
    }
    let facts = assignment.map(Assignment::facts);
    let obligation = if assignment.is_none() {
        Some("Sandbox assignment file is unavailable or invalid.")
    } else if event.is_none() {
        Some("A valid native sandbox main Stop event is required.")
    } else {
        None
    };
    input
        .check(&context, facts.as_ref(), obligation)
        .map_or_else(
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
