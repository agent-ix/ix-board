// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Exact lead decision phases (FR-057-AC-37, FR-057-AC-33, FR-057-AC-36).

use std::cell::OnceCell;
use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::halt::Context;

const MAX_RECORD_BYTES: usize = 128 * 1024;
pub(super) const SUPERVISOR_AUDIT_WINDOW: Duration = Duration::from_millis(60);
pub(super) const STOP_ID_ENV: &str = "IX_BOARD_PRIVATE_STOP_ATTEMPT";

pub(crate) fn connect_bounded(
    deadline: Instant,
) -> Result<(String, redis::Connection), &'static str> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    let operation = remaining.min(SUPERVISOR_AUDIT_WINDOW) / 20;
    if operation < Duration::from_millis(1) {
        return Err("attempt audit deadline elapsed");
    }
    crate::halt::connect_for(operation)
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct Id(String);

impl Id {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        (!value.is_empty()
            && value.len() <= 128
            && value
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b':' | b'.')))
        .then(|| Self(value.to_owned()))
    }

    #[cfg(unix)]
    pub(super) fn stop() -> Option<Self> {
        use std::io::Read;
        let mut random = [0; 16];
        std::fs::File::open("/dev/urandom")
            .ok()?
            .read_exact(&mut random)
            .ok()?;
        Some(Self(format!("stop-{:032x}", u128::from_ne_bytes(random))))
    }

    #[cfg(not(unix))]
    pub(super) fn stop() -> Option<Self> {
        None
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Phase {
    Candidate,
    Delivered,
    Admission,
    Outcome,
}

/// Private supervisor correlation. Only verified worker intake can attach a phase.
pub(crate) struct Stop {
    id: Id,
    session: OnceCell<String>,
    deadline: Instant,
}

impl Stop {
    pub(super) fn from_supervisor(deadline: Instant) -> Option<Self> {
        let raw = std::env::var(STOP_ID_ENV).ok()?;
        let suffix = raw.strip_prefix("stop-")?;
        if suffix.len() != 32 || !suffix.bytes().all(|ch| ch.is_ascii_hexdigit()) {
            return None;
        }
        Some(Self::new(Id::parse(&raw)?, deadline))
    }

    fn new(id: Id, deadline: Instant) -> Self {
        Self {
            id,
            session: OnceCell::new(),
            deadline,
        }
    }

    pub(super) fn verify(&self, session: &str) {
        if !session.is_empty() {
            let _ = self.session.set(session.to_owned());
        }
    }

    pub(crate) fn id_for(&self, context: &Context<'_>) -> Option<&Id> {
        (self
            .session
            .get()
            .is_some_and(|session| session == context.session)
            && context.child.is_none())
        .then_some(&self.id)
    }

    /// Project a verified candidate after the owner makes its decision.
    pub(super) fn candidate(&self, context: &Context<'_>, event: Value) {
        self.publish(context, event, write_bounded);
    }

    fn publish(
        &self,
        context: &Context<'_>,
        mut event: Value,
        write: impl FnOnce(Instant, &Record) -> Result<(), &'static str>,
    ) {
        let Some(id) = self.id_for(context) else {
            return;
        };
        if let Some(object) = event.as_object_mut() {
            object.insert("decision_point".to_owned(), json!("lead_stop_candidate"));
        }
        let result = write(
            self.deadline,
            &Record::new(context, id, Phase::Candidate, event),
        );
        if let Err(reason) = result {
            eprintln!("{}", json!({"status":"UNKNOWN","reason":reason}));
        }
    }

    #[implements("FR-057-AC-37", "FR-057-AC-36")]
    pub(super) fn after_halt(
        &self,
        context: &Context<'_>,
        original: Result<(), &'static str>,
        candidate: Value,
        policy: Option<&Value>,
    ) -> Result<(), &'static str> {
        self.after_halt_with(context, original, candidate, policy, write_bounded)
    }

    fn after_halt_with(
        &self,
        context: &Context<'_>,
        original: Result<(), &'static str>,
        mut candidate: Value,
        policy: Option<&Value>,
        write: impl FnOnce(Instant, &Record) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        if let Some(policy) = policy {
            candidate["declared_policy"] = json!({
                "sha256":super::declared_policy::embedded_sha256(), "decision":policy
            });
        }
        if let Err(reason) = original {
            candidate["computed_answer"] = candidate["answer"].take();
            candidate["answer"] = json!("cannot_decide");
            candidate["action"] = json!("refuse");
            candidate["outcome"] = json!("blocked");
            candidate["missing_fact"] = json!("halt_event_journal");
            candidate["reason"] = json!(reason);
        }
        self.publish(context, candidate, write);
        original
    }
}

fn write_bounded(deadline: Instant, row: &Record) -> Result<(), &'static str> {
    let (prefix, mut conn) = connect_bounded(deadline)?;
    write(&mut conn, &prefix, row)
}

#[implements("FR-057-AC-37", "FR-057-AC-36")]
pub(super) fn delivered(
    program: &str,
    lane: &str,
    id: &Id,
    response: &Value,
    failure: Option<&str>,
    deadline: Instant,
) -> Result<(), &'static str> {
    let (prefix, mut conn) = connect_bounded(deadline)?;
    deliver_on(&mut conn, &prefix, program, lane, id, response, failure)
}

fn deliver_on(
    conn: &mut redis::Connection,
    prefix: &str,
    program: &str,
    lane: &str,
    id: &Id,
    response: &Value,
    failure: Option<&str>,
) -> Result<(), &'static str> {
    let original = read(conn, prefix, program, lane, id)?
        .into_iter()
        .find(|row| {
            row.phase == Phase::Candidate
                && !row.session.is_empty()
                && row.child.is_none()
                && row.event["decision_point"] == "lead_stop_candidate"
        });
    let Some(original) = original else {
        return Ok(());
    };
    let original =
        watch_phase(conn, prefix, &original)?.ok_or("original Stop candidate unavailable")?;
    let result = if failure.is_some() {
        "cannot_decide"
    } else if response["decision"] == "block" {
        if original.event["answer"] == "cannot_decide" {
            "cannot_decide"
        } else {
            "refuse"
        }
    } else {
        "allow"
    };
    let row = Record::new(
        &original.context(),
        id,
        Phase::Delivered,
        json!({"decision_point":"lead_stop_delivery","result":result,"resolution":response,
            "reason":failure}),
    );
    write(conn, prefix, &row)
}

pub(crate) fn write(
    conn: &mut redis::Connection,
    prefix: &str,
    row: &Record,
) -> Result<(), &'static str> {
    if let Some(prior) = watch_phase(conn, prefix, row)? {
        redis::cmd("UNWATCH")
            .exec(conn)
            .map_err(|_| "attempt journal unavailable")?;
        return if prior.event == row.event {
            Ok(())
        } else {
            Err("attempt phase conflicts with its original")
        };
    }
    let mut pipe = redis::pipe();
    pipe.atomic();
    index(&mut pipe, prefix, row)?;
    recent(&mut pipe, prefix, row)?;
    pipe.query::<Option<()>>(conn)
        .map_err(|_| "attempt journal unavailable")?
        .ok_or("attempt changed during append")
}

impl Phase {
    pub(crate) const fn field(self) -> &'static str {
        match self {
            Self::Candidate => "candidate",
            Self::Delivered => "delivered",
            Self::Admission => "admission",
            Self::Outcome => "outcome",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    v: u8,
    pub(crate) attempt: Id,
    program: String,
    lane: String,
    session: String,
    child: Option<String>,
    observed_ms: i64,
    pub(crate) phase: Phase,
    pub(crate) event: Value,
}

impl Record {
    pub(crate) fn new(context: &Context<'_>, attempt: &Id, phase: Phase, event: Value) -> Self {
        Self {
            v: 1,
            attempt: attempt.clone(),
            program: context.program.to_owned(),
            lane: context.lane.to_owned(),
            session: context.session.to_owned(),
            child: context.child.map(str::to_owned),
            observed_ms: crate::work_scope::now_ms(),
            phase,
            event,
        }
    }

    pub(crate) fn encode(&self) -> Result<String, &'static str> {
        let encoded = serde_json::to_string(self).map_err(|_| "attempt record is invalid")?;
        (encoded.len() <= MAX_RECORD_BYTES)
            .then_some(encoded)
            .ok_or("attempt record exceeds its bound")
    }

    pub(crate) fn key(&self, prefix: &str) -> String {
        key(prefix, &self.program, &self.lane, &self.attempt)
    }

    pub(crate) fn stream(&self, prefix: &str) -> String {
        format!(
            "{prefix}board:halt:events:v1:{}",
            self.program.to_ascii_lowercase()
        )
    }

    pub(crate) fn context(&self) -> Context<'_> {
        Context {
            program: &self.program,
            lane: &self.lane,
            session: &self.session,
            child: self.child.as_deref(),
        }
    }
}

fn key(prefix: &str, program: &str, lane: &str, attempt: &Id) -> String {
    format!(
        "{prefix}board:lead:attempt:v1:{}:{}:{}",
        program.to_ascii_lowercase(),
        lane.to_ascii_lowercase(),
        attempt.as_str()
    )
}

#[implements("FR-057-AC-37", "FR-057-AC-36")]
pub(crate) fn read(
    conn: &mut redis::Connection,
    prefix: &str,
    program: &str,
    lane: &str,
    attempt: &Id,
) -> Result<Vec<Record>, &'static str> {
    let phases = [
        Phase::Candidate,
        Phase::Delivered,
        Phase::Admission,
        Phase::Outcome,
    ];
    let encoded: Vec<Option<String>> = redis::cmd("HMGET")
        .arg(key(prefix, program, lane, attempt))
        .arg(phases.map(Phase::field).as_slice())
        .query(conn)
        .map_err(|_| "attempt journal unavailable")?;
    phases
        .into_iter()
        .zip(encoded)
        .filter_map(|(phase, encoded)| encoded.map(|encoded| (phase, encoded)))
        .map(|(phase, encoded)| {
            let row = decode(&encoded)?;
            if row.attempt != *attempt
                || row.phase != phase
                || !row.program.eq_ignore_ascii_case(program)
                || !row.lane.eq_ignore_ascii_case(lane)
            {
                return Err("attempt record scope or phase is inconsistent");
            }
            Ok(row)
        })
        .collect()
}

fn decode(encoded: &str) -> Result<Record, &'static str> {
    if encoded.len() > MAX_RECORD_BYTES {
        return Err("attempt record exceeds its bound");
    }
    let row: Record = serde_json::from_str(encoded).map_err(|_| "attempt record is invalid")?;
    (row.v == 1)
        .then_some(row)
        .ok_or("attempt record version is unavailable")
}

/// Watch the exact attempt and return the original record, if that phase exists.
#[implements("FR-057-AC-37", "FR-057-AC-36")]
pub(crate) fn watch_phase(
    connection: &mut redis::Connection,
    prefix: &str,
    row: &Record,
) -> Result<Option<Record>, &'static str> {
    let key = row.key(prefix);
    redis::cmd("WATCH")
        .arg(&key)
        .exec(connection)
        .map_err(|_| "attempt journal unavailable")?;
    let encoded: Option<String> = redis::cmd("HGET")
        .arg(&key)
        .arg(row.phase.field())
        .query(connection)
        .map_err(|_| "attempt journal unavailable")?;
    let Some(encoded) = encoded else {
        return Ok(None);
    };
    let saved = decode(&encoded)?;
    if saved.key(prefix) != key || saved.phase != row.phase || saved.session != row.session {
        return Err("attempt record scope or phase is inconsistent");
    }
    Ok(Some(saved))
}

/// Queue the immutable phase with the owner's watched ledger operation.
#[implements("FR-057-AC-37", "FR-057-AC-36")]
pub(crate) fn index(
    pipe: &mut redis::Pipeline,
    prefix: &str,
    row: &Record,
) -> Result<(), &'static str> {
    pipe.cmd("HSETNX")
        .arg(row.key(prefix))
        .arg(row.phase.field())
        .arg(row.encode()?)
        .ignore();
    Ok(())
}

pub(crate) fn recent(
    pipe: &mut redis::Pipeline,
    prefix: &str,
    row: &Record,
) -> Result<(), &'static str> {
    pipe.cmd("XADD")
        .arg(row.stream(prefix))
        .arg("MAXLEN")
        .arg("~")
        .arg(10_000)
        .arg("*")
        .arg("data")
        .arg(row.encode()?)
        .ignore();
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/support/relay.rs"]
pub(super) mod test_relay;

#[cfg(all(test, unix))]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    #[trace("FR-057-AC-37", "FR-057-AC-33", "FR-057-AC-36")]
    fn attempt_journal_exact_readback_survives_recent_rotation() {
        let relay = test_relay::TestRelay::with_programs([]);
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut conn = client.get_connection().unwrap();
        let context = Context {
            program: "FACTORY",
            lane: "titan:factory:tools",
            session: "one-turn",
            child: None,
        };
        let deadline = Instant::now() + Duration::from_secs(1);
        let first = Stop::new(Id::stop().unwrap(), deadline);
        let next = Stop::new(Id::stop().unwrap(), deadline);
        assert!(first.id_for(&context).is_none());
        first.verify(context.session);
        next.verify(context.session);
        let id = first.id_for(&context).unwrap();
        assert_ne!(next.id_for(&context).unwrap(), id);
        let original = json!({"decision_point":"lead_stop_candidate","answer":"allow"});
        let timeout = json!({"decision":"block","reason":"guard deadline"});
        deliver_on(
            &mut conn,
            &relay.prefix,
            context.program,
            context.lane,
            id,
            &timeout,
            Some("verification_deadline"),
        )
        .unwrap();
        assert!(
            read(&mut conn, &relay.prefix, context.program, context.lane, id)
                .unwrap()
                .is_empty()
        );
        let candidate = Record::new(&context, id, Phase::Candidate, original.clone());
        write(&mut conn, &relay.prefix, &candidate).unwrap();
        let conflicting = Record::new(&context, id, Phase::Candidate, json!({"answer":"refuse"}));
        assert!(write(&mut conn, &relay.prefix, &conflicting).is_err());
        deliver_on(
            &mut conn,
            &relay.prefix,
            context.program,
            context.lane,
            id,
            &timeout,
            Some("verification_deadline"),
        )
        .unwrap();
        redis::cmd("DEL")
            .arg(candidate.stream(&relay.prefix))
            .exec(&mut conn)
            .unwrap();
        let mut reopened = client.get_connection().unwrap();
        let rows = read(
            &mut reopened,
            &relay.prefix,
            context.program,
            context.lane,
            id,
        )
        .unwrap();
        assert_eq!(
            rows.iter().map(|row| row.phase).collect::<Vec<_>>(),
            [Phase::Candidate, Phase::Delivered]
        );
        assert_eq!(rows[0].event, original);
        assert_eq!(rows[1].event["result"], "cannot_decide");
        assert_eq!(rows[1].event["reason"], "verification_deadline");
        assert!(
            read(
                &mut reopened,
                &relay.prefix,
                context.program,
                "titan:factory:other",
                id
            )
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    #[trace("FR-057-AC-36", "FR-1593-AC-3")]
    fn audit_append_refusal_preserves_the_accepted_ordinary_wait_and_index() {
        use crate::halt::{self, Facts, Input, TicketFacts};
        use crate::plan::authority::coordination::divergence;

        let context = Context {
            program: "FACTORY",
            lane: "titan:factory:tools",
            session: "verified-turn",
            child: None,
        };
        let program = crate::program_review::ProgramScope::from_body(
            context.program,
            &json!({"version":1,"program":context.program,"lanes":[{"address":context.lane}]}),
        )
        .unwrap();
        let relay = test_relay::TestRelay::isolated([]);
        relay
            .connect()
            .put_program_doc(
                context.program,
                None,
                &program.to_body().unwrap(),
                "fixture",
            )
            .unwrap();
        let client = redis::Client::open(relay.url.as_str()).unwrap();
        let mut native = client.get_connection().unwrap();
        let mut audit = client.get_connection().unwrap();
        let mut store = crate::program_store::RelayStore::open(
            &relay.url,
            &relay.prefix,
            Duration::from_secs(1),
        )
        .unwrap();
        let p = crate::program_registry::fetch(&mut store, context.program).unwrap();
        let membership =
            divergence::stop_membership_from(&mut store, &p, context.lane, context.session);
        let id = Id::stop().unwrap();
        let stop = Stop::new(id.clone(), Instant::now() + Duration::from_secs(1));
        stop.verify(context.session);
        let audit_key = key(&relay.prefix, context.program, context.lane, &id);
        redis::cmd("SET")
            .arg(&audit_key)
            .arg("wrong Redis type")
            .exec(&mut audit)
            .unwrap();
        let input: Input = serde_json::from_value(json!({
            "last_assistant_message":r#"HALT {"ticket":"SWM-1518","state":"waiting","job":"build-1","wake":""}"#
        })).unwrap();
        let facts = Facts {
            tickets: [(
                "SWM-1518".into(),
                TicketFacts {
                    builds_available: true,
                    builds: ["build-1".into()].into(),
                    ..Default::default()
                },
            )]
            .into(),
            ordinary_wait: true,
            ..Default::default()
        };
        let mut audit_failure = None;
        let refusal = input.check_membership(
            &context,
            Ok(&facts),
            None,
            Some(p.revision()),
            membership,
            |events, proof| {
                assert_eq!(events[0]["outcome"], "accepted");
                let candidate = events.last().unwrap().clone();
                let original = halt::append_ordinary_stop_fixture_on(
                    &mut native,
                    &relay.prefix,
                    &context,
                    events,
                    proof,
                );
                stop.after_halt_with(&context, original, candidate, None, |deadline, row| {
                    assert!(deadline > Instant::now());
                    let result = write(&mut audit, &relay.prefix, row);
                    audit_failure = result.err();
                    result
                })
            },
        );
        assert_eq!(audit_failure, Some("attempt journal unavailable"));
        assert_eq!(refusal, None);
        let saved = halt::read_wait_fixture_on(&mut native, &relay.prefix, &context)
            .unwrap()
            .unwrap();
        assert_eq!(saved.decision["answer"], "allow");
        assert_eq!(
            saved.decision["facts"]["source_evidence"][0]["source_evidence"]["verified"],
            true
        );
        halt::record_wait_fixture_on(
            &mut store,
            &mut native,
            &relay.prefix,
            &context,
            saved.decision.clone(),
        )
        .unwrap();
        let retained = halt::read_wait_fixture_on(&mut native, &relay.prefix, &context)
            .unwrap()
            .unwrap();
        assert_eq!(retained.decision, saved.decision);
        assert_ne!(
            retained.stream_id, saved.stream_id,
            "the static acceptance fixture must commit its own indexed original"
        );
    }

    #[test]
    #[trace("FR-057-AC-37", "FR-057-AC-36")]
    fn failed_halt_commit_keeps_the_selected_policy_and_effective_refusal() {
        let relay = test_relay::TestRelay::with_programs([]);
        let mut conn = redis::Client::open(relay.url.as_str())
            .unwrap()
            .get_connection()
            .unwrap();
        let context = Context {
            program: "FACTORY",
            lane: "titan:factory:tools",
            session: "verified-turn",
            child: None,
        };
        let id = Id::stop().unwrap();
        let stop = Stop::new(id.clone(), Instant::now() + Duration::from_secs(1));
        stop.verify(context.session);
        let policy = json!({"rule_id":"LaneWait","resolution":"matched"});
        let before = json!({"answer":"allow","action":"allow","outcome":"allowed",
            "decider":{"id":"ix_board_stop","version":"test-version"}});
        assert_eq!(
            stop.after_halt_with(
                &context,
                Err("halt event journal unavailable"),
                before,
                Some(&policy),
                |_, row| write(&mut conn, &relay.prefix, row)
            ),
            Err("halt event journal unavailable")
        );
        let rows = read(&mut conn, &relay.prefix, context.program, context.lane, &id).unwrap();
        let event = &rows[0].event;
        assert_eq!(event["declared_policy"]["decision"], policy);
        assert_eq!(
            event["declared_policy"]["sha256"],
            json!(super::super::declared_policy::embedded_sha256())
        );
        assert_eq!(event["decider"]["version"], "test-version");
        assert_eq!(event["computed_answer"], "allow");
        assert_eq!(event["answer"], "cannot_decide");
        assert_eq!(event["action"], "refuse");
        assert_eq!(event["missing_fact"], "halt_event_journal");
    }
}
