// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Case identity for the existing coordinator-owned Codex wake lease.

use std::time::Duration;

use relay_core::{CodexWakeLease, CodexWakeRequest, config::load_core, work::WorkBinding};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    fleet::ledger::declared_cases::CaseRecord,
    lead::declared_policy::{self, BuildIdentity, BuildPhase, EffectResult, Input, Resolution},
};

const RENEW: &str = "
local current = redis.call('GET', KEYS[1])
if not current and ARGV[3] then return 0 end
if current and current ~= ARGV[1] then return 0 end
if current then
    local time = redis.call('TIME')
    local now = time[1] * 1000 + math.floor(time[2] / 1000)
    if ARGV[3] and now >= tonumber(ARGV[3]) then return 0 end
    if now + redis.call('PTTL', KEYS[1]) >= tonumber(ARGV[2]) then return 1 end
    return redis.call('PEXPIREAT', KEYS[1], ARGV[2])
end
return redis.call('SET', KEYS[1], ARGV[1], 'PXAT', ARGV[2]) and 1 or 0
";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CaseLease {
    policy_sha256: String,
    pub(super) state: String,
    pub(super) identity: BuildIdentity,
}

impl CaseLease {
    /// The current protected case must still describe the registered lease.
    pub(super) fn matches_case(&self, case: &CaseRecord) -> bool {
        self.identity.case_id == case.case_id
            && self.state == case.state
            && self.identity.ticket == case.ticket
            && self.identity.parent_session == case.binding.session
            && self.identity.assignment_generation == case.scope_revision
    }

    pub(super) fn admit(
        case: &CaseRecord,
        request: &CodexWakeRequest,
        recipient: &WorkBinding,
        generation: &str,
    ) -> Result<Self, &'static str> {
        let admitted = Self {
            policy_sha256: declared_policy::embedded_legacy_sha256()
                .ok_or("declared build policy unavailable")?
                .into(),
            state: case.state.clone(),
            identity: identity(
                &case.case_id,
                &case.ticket,
                &case.binding.session,
                &case.scope_revision,
                &request.attempt_sha256,
            )?,
        };
        let observed = admitted.observe(request, recipient, generation)?;
        let matches = case.program == request.program
            && case.lane.eq_ignore_ascii_case(&request.lane)
            && case.scope_set_at_ms == request.scope_set_at_ms
            && case.assignment_epoch_ms == request.ticket_epoch_ms
            && super::work_binding(&case.binding).as_ref() == Some(recipient);
        admitted.evaluate(
            BuildPhase::Register,
            observed,
            [
                ("running_build_verified", true),
                ("registration_binding_matches", matches),
            ],
            EffectResult::RegisterWait,
        )?;
        Ok(admitted)
    }

    pub(super) fn observe(
        &self,
        request: &CodexWakeRequest,
        recipient: &WorkBinding,
        generation: &str,
    ) -> Result<BuildIdentity, &'static str> {
        identity(
            &self.identity.case_id,
            &request.ticket,
            &recipient.session.to_string(),
            generation,
            &request.attempt_sha256,
        )
    }

    pub(super) fn agrees(&self, observed: &BuildIdentity) -> bool {
        declared_policy::embedded_legacy_sha256() == Some(self.policy_sha256.as_str())
            && !self.identity.case_id.is_empty()
            && self.identity.case_id == observed.case_id
            && self.identity.ticket == observed.ticket
            && self.identity.parent_session == observed.parent_session
            && self.identity.assignment_generation == observed.assignment_generation
            && self.identity.job_id == observed.job_id
            && self.identity.attempt_id == observed.attempt_id
    }

    pub(super) fn evaluate<const N: usize>(
        &self,
        phase: BuildPhase,
        observed: BuildIdentity,
        facts: [(&str, bool); N],
        result: EffectResult,
    ) -> Result<(), &'static str> {
        if !self.agrees(&observed) {
            return Err("declared lease does not match the current build identity");
        }
        let policy =
            declared_policy::embedded_legacy().map_err(|_| "declared build policy unavailable")?;
        let facts = facts
            .into_iter()
            .map(|(key, value)| (key.into(), Some(value)))
            .collect();
        let decision = policy
            .evaluate(&Input::Build {
                phase,
                state: self.state.clone(),
                facts,
                expected: self.identity.clone(),
                observed,
            })
            .map_err(|_| "declared build evidence unavailable")?;
        if decision.resolution != Resolution::Matched || decision.effect.result != result {
            return Err("declared build effect was refused");
        }
        Ok(())
    }
}

pub(super) fn identity(
    case: &str,
    ticket: &str,
    parent: &str,
    generation: &str,
    attempt: &str,
) -> Result<BuildIdentity, &'static str> {
    if attempt.len() != 64
        || !attempt
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("declared build attempt identity is invalid");
    }
    // The stock wake declaration exposes a 16-character job reference. The
    // complete independent attempt digest must agree as well.
    Ok(BuildIdentity {
        case_id: case.into(),
        ticket: ticket.into(),
        parent_session: parent.into(),
        assignment_generation: generation.into(),
        job_id: attempt[..16].into(),
        attempt_id: attempt.into(),
    })
}

fn connection() -> Result<(redis::Connection, String), &'static str> {
    let config =
        load_core(Default::default()).map_err(|_| "declared build lease store unavailable")?;
    let timeout = Duration::from_millis(350);
    let conn = redis::Client::open(config.url.value.as_str())
        .and_then(|client| client.get_connection_with_timeout(timeout))
        .map_err(|_| "declared build lease store unavailable")?;
    conn.set_read_timeout(Some(timeout))
        .and_then(|()| conn.set_write_timeout(Some(timeout)))
        .map_err(|_| "declared build lease store unavailable")?;
    Ok((conn, config.prefix.value))
}

fn key(
    prefix: &str,
    request: &CodexWakeRequest,
    recipient: &WorkBinding,
) -> Result<String, &'static str> {
    let stamp = serde_json::to_vec(&(
        &request.program,
        request.program_revision,
        request.lane.to_ascii_lowercase(),
        request.scope_set_at_ms,
        &request.ticket,
        request.ticket_epoch_ms,
        &request.attempt_sha256,
        request.queued_at_ms,
        request.running_at_ms,
        recipient,
    ))
    .map_err(|_| "declared build lease identity unavailable")?;
    Ok(format!(
        "{prefix}board:lead:declared-build:v1:{:x}",
        Sha256::digest(stamp)
    ))
}

pub(super) fn read(
    request: &CodexWakeRequest,
    recipient: &WorkBinding,
) -> Result<Option<CaseLease>, &'static str> {
    let (mut conn, prefix) = connection()?;
    let stored: Option<Vec<u8>> = redis::cmd("GET")
        .arg(key(&prefix, request, recipient)?)
        .query(&mut conn)
        .map_err(|_| "declared build lease evidence unavailable")?;
    stored
        .map(|bytes| {
            if bytes.len() > 4096 {
                return Err("declared build lease evidence exceeds its bound");
            }
            serde_json::from_slice(&bytes).map_err(|_| "declared build lease evidence is invalid")
        })
        .transpose()
}

pub(super) fn bind(lease: &CodexWakeLease, case: &CaseLease) -> Result<(), &'static str> {
    let (mut conn, prefix) = connection()?;
    set_expiry(
        &mut conn,
        &key(&prefix, &lease.request, &lease.recipient)?,
        case,
        lease.expires_at_ms,
        None,
    )?
    .then_some(())
    .ok_or("declared build lease already binds another case")
}

#[ix_trace_rs::implements("FR-058-AC-5")]
pub(super) fn retain_for_renewal(
    lease: &CodexWakeLease,
    original_recipient: &WorkBinding,
    case: &CaseLease,
    retain_until_ms: i64,
) -> Result<(), &'static str> {
    let (mut conn, prefix) = connection()?;
    set_expiry(
        &mut conn,
        &key(&prefix, &lease.request, original_recipient)?,
        case,
        retain_until_ms,
        Some(lease.expires_at_ms),
    )?
    .then_some(())
    .ok_or("original declared build receipt changed or expired before renewal")
}

fn set_expiry(
    conn: &mut redis::Connection,
    key: &str,
    case: &CaseLease,
    expires_at_ms: i64,
    live_until_ms: Option<i64>,
) -> Result<bool, &'static str> {
    let bytes =
        serde_json::to_vec(case).map_err(|_| "declared build lease evidence unavailable")?;
    let mut command = redis::cmd("EVAL");
    command
        .arg(RENEW)
        .arg(1)
        .arg(key)
        .arg(bytes)
        .arg(expires_at_ms);
    if let Some(live_until_ms) = live_until_ms {
        command.arg(live_until_ms);
    }
    command
        .query::<i64>(conn)
        .map(|written| written == 1)
        .map_err(|_| "declared build lease binding unavailable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    fn companion_key_preserves_renewals_and_fences_other_attempts_and_epochs() {
        let (_, work, _, _) = crate::lead::tests::pr_fixture(5655);
        let recipient = super::super::work_binding(&work.binding).unwrap();
        let mut request = CodexWakeRequest {
            version: 1,
            program: "QSL".into(),
            program_revision: 2,
            lane: recipient.address.clone(),
            scope_set_at_ms: 42,
            ticket: "QSL-2".into(),
            ticket_epoch_ms: 42,
            attempt_sha256: "a".repeat(64),
            queued_at_ms: 45,
            running_at_ms: 55,
            observed_at_ms: 65,
        };
        let registered = key("", &request, &recipient).unwrap();
        request.observed_at_ms += 10;
        assert_eq!(key("", &request, &recipient).unwrap(), registered);
        request.attempt_sha256 = "b".repeat(64);
        assert_ne!(key("", &request, &recipient).unwrap(), registered);
        request.attempt_sha256 = "a".repeat(64);
        request.ticket_epoch_ms += 1;
        assert_ne!(key("", &request, &recipient).unwrap(), registered);
    }

    #[test]
    #[cfg(feature = "declared-lead-policy")]
    fn terminal_companion_requires_the_exact_accepted_stop_and_unspent_attempt() {
        let expected = identity("case", "QSL-2", "session", "generation", &"a".repeat(64)).unwrap();
        let case = CaseLease {
            policy_sha256: declared_policy::embedded_legacy_sha256().unwrap().into(),
            state: "Building".into(),
            identity: expected.clone(),
        };
        let facts = |accepted, unspent| {
            [
                ("wait_registration_current", true),
                ("terminal_build_verified", true),
                ("accepted_wait_stop_matches", accepted),
                ("delivery_unclaimed", unspent),
            ]
        };
        assert!(
            case.evaluate(
                BuildPhase::Wake,
                expected.clone(),
                facts(true, true),
                EffectResult::Wake
            )
            .is_ok()
        );
        assert!(
            case.evaluate(
                BuildPhase::Wake,
                expected.clone(),
                facts(false, true),
                EffectResult::Wake
            )
            .is_err()
        );
        assert!(
            case.evaluate(
                BuildPhase::Wake,
                expected,
                facts(true, false),
                EffectResult::Wake
            )
            .is_err()
        );
        let foreign = identity(
            "case",
            "QSL-2",
            "session",
            "new-generation",
            &"a".repeat(64),
        )
        .unwrap();
        assert!(
            case.evaluate(
                BuildPhase::Wake,
                foreign,
                facts(true, true),
                EffectResult::Wake
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-058-AC-5")]
    fn declared_build_retains_the_original_companion_before_a_lost_renewal_reply() {
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            return;
        };
        let mut conn = redis::Client::open(url).unwrap().get_connection().unwrap();
        let (seconds, micros): (i64, i64) = redis::cmd("TIME").query(&mut conn).unwrap();
        let now = seconds * 1000 + micros / 1000;
        let old_expiry = now + 600;
        let record_key = format!("test:board-companion-renewal:{}:{now}", std::process::id());
        let (_, work, _, _) = crate::lead::tests::pr_fixture(5655);
        let original = super::super::work_binding(&work.binding).unwrap();
        let replacement = WorkBinding {
            process_id: original.process_id + 1,
            ..original.clone()
        };
        let old_observed_at = old_expiry - 65_000;
        let attempt = "a".repeat(64);
        let case = CaseLease {
            policy_sha256: "policy".into(),
            state: "Building".into(),
            identity: identity("case", "QSL-2", original.session.as_str(), "1", &attempt).unwrap(),
        };
        let stored = CodexWakeLease {
            id: "b".repeat(64),
            request: CodexWakeRequest {
                version: 1,
                program: "QSL".into(),
                program_revision: 1,
                lane: original.address.clone(),
                scope_set_at_ms: old_observed_at - 10,
                ticket: "QSL-2".into(),
                ticket_epoch_ms: old_observed_at - 10,
                attempt_sha256: attempt,
                queued_at_ms: old_observed_at - 5,
                running_at_ms: old_observed_at,
                observed_at_ms: old_observed_at,
            },
            watcher: original.clone(),
            recipient: replacement,
            scope_revision: 1,
            retained_tickets: vec!["QSL-2".into()],
            observed_at_ms: old_observed_at,
            expires_at_ms: old_expiry,
        };
        let request = CodexWakeRequest {
            observed_at_ms: now,
            ..stored.request.clone()
        };
        assert!(set_expiry(&mut conn, &record_key, &case, old_expiry, None).unwrap());
        let mismatched = CaseLease {
            state: "Different".into(),
            ..case.clone()
        };
        let unavailable = super::super::renew_resumed_wait(
            &stored,
            &request,
            |until| {
                set_expiry(&mut conn, &record_key, &mismatched, until, Some(old_expiry))?
                    .then_some(())
                    .ok_or("companion mismatch")
            },
            || panic!("a mismatched companion must block Relay renewal"),
        );
        assert_eq!(unavailable, Err("companion mismatch"));
        let expiry: i64 = redis::cmd("PEXPIRETIME")
            .arg(&record_key)
            .query(&mut conn)
            .unwrap();
        assert_eq!(expiry, old_expiry);

        let committed = std::cell::Cell::new(false);
        let uncertain = super::super::renew_resumed_wait(
            &stored,
            &request,
            |until| {
                set_expiry(&mut conn, &record_key, &case, until, Some(old_expiry))?
                    .then_some(())
                    .ok_or("original companion unavailable")
            },
            || {
                committed.set(true);
                Err("renewal reply lost")
            },
        );
        assert_eq!(uncertain, Err("renewal reply lost"));
        assert!(committed.get());
        let expiry: i64 = redis::cmd("PEXPIRETIME")
            .arg(&record_key)
            .query(&mut conn)
            .unwrap();
        assert_eq!(expiry, old_expiry + 65_000);
        std::thread::sleep(Duration::from_millis(625));
        let recovered: Option<Vec<u8>> =
            redis::cmd("GET").arg(&record_key).query(&mut conn).unwrap();
        assert_eq!(recovered, Some(serde_json::to_vec(&case).unwrap()));
        assert!(
            !set_expiry(
                &mut conn,
                &record_key,
                &case,
                expiry + 65_000,
                Some(old_expiry)
            )
            .unwrap()
        );
        redis::cmd("DEL")
            .arg(&record_key)
            .query::<usize>(&mut conn)
            .unwrap();
        assert!(!set_expiry(&mut conn, &record_key, &case, expiry, Some(expiry)).unwrap());
    }
}
