// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Audit-only first-person statements about tracker blockers.

use std::process::ExitCode;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::Target;
use crate::{program_registry, program_review::ProgramScope};

const MAX_CLAIM_BYTES: usize = 4096;

/// Record or read a scoped first-person blocker claim.
#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Record that this verified lane added the named tracker blocker.
    Record {
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        relation: String,
        #[arg(long)]
        blocker: String,
        #[arg(long)]
        blocked: String,
    },
    /// Read the original audit claim as its lane or program coordinator.
    Show {
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        relation: String,
    },
}

pub(super) fn run(command: Command) -> ExitCode {
    let result = match command {
        Command::Record {
            target,
            relation,
            blocker,
            blocked,
        } => append(&target.program, &target.lane, &relation, &blocker, &blocked),
        Command::Show { target, relation } => read(&target.program, &target.lane, &relation),
    };
    match result.and_then(|claim| {
        serde_json::to_string(&claim).map_err(|_| "blocker claim could not be encoded")
    }) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!(
                "{}",
                serde_json::json!({"status":"UNKNOWN","reason":reason})
            );
            ExitCode::FAILURE
        }
    }
}

#[derive(Clone, Copy)]
enum Access {
    Append,
    Read,
}

struct Scope {
    program: String,
    lane: String,
}

impl Scope {
    fn authorize(
        roster: &ProgramScope,
        lane: &str,
        caller: &str,
        access: Access,
    ) -> Result<Self, &'static str> {
        let lane = roster
            .lanes
            .iter()
            .find(|entry| entry.address.eq_ignore_ascii_case(lane))
            .ok_or("blocker claim requires a registered lane")?;
        let own_lane = lane.address.eq_ignore_ascii_case(caller);
        let coordinator = matches!(access, Access::Read)
            && roster
                .coordinator
                .as_deref()
                .is_some_and(|coordinator| coordinator.eq_ignore_ascii_case(caller));
        if !own_lane && !coordinator {
            return Err("verified caller cannot access this blocker claim");
        }
        Ok(Self {
            program: roster.program.clone(),
            lane: lane.address.clone(),
        })
    }

    fn resolve(program: &str, lane: &str, access: Access) -> Result<Self, &'static str> {
        let caller = program_registry::caller_address()
            .map_err(|_| "blocker claim requires a verified caller")?;
        let program = program_registry::resolve_configured(program)
            .map_err(|_| "blocker claim program unavailable")?;
        Self::authorize(program.scope(), lane, &caller, access)
    }

    fn key(&self, prefix: &str, relation_id: &str) -> String {
        format!(
            "{prefix}board:lead:blocker-claim:v1:{}:{}:{relation_id}",
            self.program.to_ascii_lowercase(),
            self.lane.to_ascii_lowercase()
        )
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    BlockerCreatorAttestation,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    SelfReported,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum RelationType {
    Blocks,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Direction {
    relation_type: RelationType,
    blocker_issue_id: String,
    blocked_issue_id: String,
}

impl Direction {
    fn parse(blocker: &str, blocked: &str) -> Result<Self, &'static str> {
        let blocker_issue_id = exact_uuid(blocker)?;
        let blocked_issue_id = exact_uuid(blocked)?;
        if blocker_issue_id == blocked_issue_id {
            return Err("blocker claim requires distinct directed issue UUIDs");
        }
        Ok(Self {
            relation_type: RelationType::Blocks,
            blocker_issue_id,
            blocked_issue_id,
        })
    }
}

/// The verified lane's original audit statement about a directed relation.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Claim {
    kind: Kind,
    source: Source,
    program: String,
    lane: String,
    relation_id: String,
    direction: Direction,
    recorded_ms: i64,
}

fn exact_uuid(value: &str) -> Result<String, &'static str> {
    if value.len() != 36 || !relay_core::scope::is_uuid(value) {
        return Err("blocker claim requires an exact UUID");
    }
    Ok(value.to_ascii_lowercase())
}

/// Store a first-person claim for the caller's registered lane.
#[implements("FR-057-AC-34", "FR-057-AC-35")]
pub(super) fn append(
    program: &str,
    lane: &str,
    relation_id: &str,
    blocker_issue_id: &str,
    blocked_issue_id: &str,
) -> Result<Claim, &'static str> {
    let relation_id = exact_uuid(relation_id)?;
    let direction = Direction::parse(blocker_issue_id, blocked_issue_id)?;
    let scope = Scope::resolve(program, lane, Access::Append)?;
    let (prefix, mut conn) =
        crate::halt::connect().map_err(|_| "blocker claim store unavailable")?;
    append_once(&mut conn, &prefix, &scope, relation_id, direction)
}

/// Read a claim as its lane or that program's coordinator.
#[implements("FR-057-AC-34", "FR-057-AC-35")]
pub(super) fn read(program: &str, lane: &str, relation_id: &str) -> Result<Claim, &'static str> {
    let relation_id = exact_uuid(relation_id)?;
    let scope = Scope::resolve(program, lane, Access::Read)?;
    let (prefix, mut conn) =
        crate::halt::connect().map_err(|_| "blocker claim store unavailable")?;
    read_original(&mut conn, &prefix, &scope, &relation_id)
}

fn append_once(
    conn: &mut redis::Connection,
    prefix: &str,
    scope: &Scope,
    relation_id: String,
    direction: Direction,
) -> Result<Claim, &'static str> {
    let proposed = Claim {
        kind: Kind::BlockerCreatorAttestation,
        source: Source::SelfReported,
        program: scope.program.clone(),
        lane: scope.lane.clone(),
        relation_id,
        direction,
        recorded_ms: crate::work_scope::now_ms(),
    };
    let encoded =
        serde_json::to_string(&proposed).map_err(|_| "blocker claim could not be encoded")?;
    if encoded.len() > MAX_CLAIM_BYTES {
        return Err("blocker claim exceeds its bound");
    }
    let stored: Option<String> = redis::cmd("SET")
        .arg(scope.key(prefix, &proposed.relation_id))
        .arg(encoded)
        .arg("NX")
        .query(conn)
        .map_err(|_| "blocker claim store unavailable")?;
    if stored.is_some() {
        return Ok(proposed);
    }
    let original = read_original(conn, prefix, scope, &proposed.relation_id)?;
    if original.direction != proposed.direction {
        return Err("blocker claim conflicts with the original directed endpoints");
    }
    Ok(original)
}

fn read_original(
    conn: &mut redis::Connection,
    prefix: &str,
    scope: &Scope,
    relation_id: &str,
) -> Result<Claim, &'static str> {
    let encoded: String = redis::cmd("GETRANGE")
        .arg(scope.key(prefix, relation_id))
        .arg(0)
        .arg(MAX_CLAIM_BYTES)
        .query(conn)
        .map_err(|_| "blocker claim store unavailable")?;
    if encoded.is_empty() {
        return Err("unknown blocker claim");
    }
    if encoded.len() > MAX_CLAIM_BYTES {
        return Err("stored blocker claim exceeds its bound");
    }
    let claim: Claim =
        serde_json::from_str(&encoded).map_err(|_| "stored blocker claim is invalid")?;
    if !claim.program.eq_ignore_ascii_case(&scope.program)
        || !claim.lane.eq_ignore_ascii_case(&scope.lane)
        || claim.relation_id != relation_id
        || Direction::parse(
            &claim.direction.blocker_issue_id,
            &claim.direction.blocked_issue_id,
        )? != claim.direction
    {
        return Err("stored blocker claim scope or identity is inconsistent");
    }
    Ok(claim)
}

#[cfg(all(test, unix))]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::lead::attempt::test_relay::TestRelay;

    const RELATION: &str = "c0a80100-0000-4000-8000-000000000001";
    const FIRST: &str = "c0a80100-0000-4000-8000-000000000002";
    const SECOND: &str = "c0a80100-0000-4000-8000-000000000003";

    #[test]
    #[trace("FR-057-AC-34")]
    fn blocker_claim_scope_requires_the_acting_lane_or_coordinator_read() {
        let (mut program, _, _) = crate::lead::tests::fixture();
        let coordinator = "draco:QSL:coordinator";
        program.coordinator = Some(coordinator.into());
        let lane = &program.lanes[0].address;
        assert!(Scope::authorize(&program, lane, lane, Access::Append).is_ok());
        assert!(Scope::authorize(&program, lane, coordinator, Access::Append).is_err());
        assert!(Scope::authorize(&program, lane, coordinator, Access::Read).is_ok());
        assert!(Scope::authorize(&program, lane, "draco:QSL:other", Access::Read).is_err());
        assert!(Direction::parse(FIRST, &FIRST.to_ascii_uppercase()).is_err());
        assert!(exact_uuid("QSL-22").is_err());
    }

    #[test]
    #[trace("FR-057-AC-34", "FR-057-AC-35")]
    fn blocker_claim_replays_original_and_cannot_authorize_tracker_stop() {
        use crate::halt::{Context, Facts, Input, TicketFacts};

        let relay = TestRelay::with_programs([]);
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let (mut program, _, _) = crate::lead::tests::fixture();
        let peer = "titan:QSL:peer";
        let mut peer_lane = program.lanes[0].clone();
        peer_lane.address = peer.into();
        program.lanes.push(peer_lane);
        let lane = &program.lanes[0].address;
        let scope = Scope::authorize(&program, lane, lane, Access::Append).unwrap();
        let save = |conn: &mut redis::Connection, from: &str, to: &str| {
            append_once(
                conn,
                &relay.prefix,
                &scope,
                RELATION.into(),
                Direction::parse(from, to).unwrap(),
            )
        };
        let original = save(&mut conn, FIRST, SECOND).unwrap();
        assert_eq!(original.kind, Kind::BlockerCreatorAttestation);
        assert_eq!(original.source, Source::SelfReported);
        assert_eq!(save(&mut conn, FIRST, SECOND).unwrap(), original);
        assert!(save(&mut conn, SECOND, FIRST).is_err());
        let mut reopened = client.get_connection().unwrap();
        assert_eq!(
            read_original(&mut reopened, &relay.prefix, &scope, RELATION).unwrap(),
            original
        );

        let peer_scope = Scope::authorize(&program, peer, peer, Access::Append).unwrap();
        append_once(
            &mut conn,
            &relay.prefix,
            &peer_scope,
            RELATION.into(),
            Direction::parse(FIRST, SECOND).unwrap(),
        )
        .unwrap();
        let facts = Facts {
            tickets: [(
                "QSL-1".into(),
                TicketFacts {
                    blockers: [("OPERATOR-PAUSE".into(), "pause:42".into())].into(),
                    tracker_requires_creator: true,
                    ..Default::default()
                },
            )]
            .into(),
            ..Default::default()
        };
        for stopping in [lane.as_str(), peer] {
            let context = Context {
                program: &program.program,
                lane: stopping,
                session: "verified-turn",
                child: None,
            };
            for (blocker, evidence, permits) in [
                ("QSL-2", "linear:QSL-2", false),
                ("OPERATOR-PAUSE", "pause:42", true),
            ] {
                let input: Input = serde_json::from_value(serde_json::json!({
                    "last_assistant_message":format!("HALT {}", serde_json::json!({
                        "ticket":"QSL-1", "state":"blocked", "blocker":blocker,"evidence":evidence
                    }))
                }))
                .unwrap();
                let refusal = input.check_with_journal(&context, Ok(&facts), None, |rows| {
                    if !permits {
                        assert_eq!(
                            rows.last().unwrap()["reason"],
                            "blocker_creation_authority_unavailable"
                        );
                    }
                    Ok(())
                });
                assert_eq!(refusal.is_none(), permits);
            }
        }
    }
}
