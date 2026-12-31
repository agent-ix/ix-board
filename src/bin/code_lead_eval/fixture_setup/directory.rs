// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Verify the native Relay directory at both sides of the ordinary delivery fence.

use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use relay_core::{Address, AgentName, DirectoryRead, Registration, Relay, SessionId};
use serde::{Deserialize, Serialize};

use super::{Result, evidence, run::NativeRun};

const BEFORE_FENCE: &str = "fleet-directory-before-fence.json";
const BEFORE_DELIVERY: &str = "fleet-directory-before-delivery.json";
const PUBLISH_BOUND: Duration = Duration::from_secs(50);
const FENCE_LEASE_MS: i64 = 60_000;
const DELIVERY_LEASE_MS: i64 = 10_000;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct NativeIdentity {
    lane: String,
    pane: String,
    session: String,
}

impl NativeIdentity {
    fn matches_registration(&self, registration: &Registration) -> bool {
        let Ok(address) = self.lane.parse::<Address>() else {
            return false;
        };
        let Ok(session) = self.session.parse::<SessionId>() else {
            return false;
        };
        registration.kind == "codex"
            && registration.machine.as_str() == address.server()
            && registration.full_address().as_ref() == Some(&address)
            && registration.session_id.as_ref() == Some(&session)
            && registration
                .herdr_pane
                .as_ref()
                .is_some_and(|pane| pane.as_str() == self.pane)
            && registration.name == AgentName::for_session(&registration.machine, &session)
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct PublishedIdentity {
    identity: NativeIdentity,
    revision: u64,
    observed_at_ms: i64,
    expires_at_ms: i64,
}

#[derive(Deserialize, Serialize)]
pub(super) struct DirectoryProof {
    lead: PublishedIdentity,
    observer: PublishedIdentity,
}

impl DirectoryProof {
    pub(super) fn lead_pane(&self) -> &str {
        &self.lead.identity.pane
    }

    pub(super) fn coordinator_pane(&self) -> &str {
        &self.observer.identity.pane
    }
}

#[implements("FR-057-AC-28")]
pub(super) fn wait_for_publication(
    run: &NativeRun,
    lead_pane: &str,
    coordinator_pane: &str,
) -> Result<DirectoryProof> {
    let deadline = Instant::now() + PUBLISH_BOUND;
    loop {
        let result = (|| {
            let lead = native_identity(run, run.lane(), lead_pane)?;
            let coordinator = native_identity(run, run.coordinator(), coordinator_pane)?;
            prove_pair(run, &lead, &coordinator, FENCE_LEASE_MS)
        })();
        match result {
            Ok(proof) => {
                evidence::write_json(
                    &run.root().join(BEFORE_FENCE),
                    &serde_json::to_value(&proof)?,
                )?;
                return Ok(proof);
            }
            Err(error) if Instant::now() >= deadline => {
                return Err(format!("ordinary Relay did not publish exact Fleet identities before its fence: {error}").into());
            }
            Err(_) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

#[implements("FR-057-AC-28")]
pub(super) fn verify_before_delivery(
    run: &NativeRun,
    proof: &DirectoryProof,
    session: &str,
) -> Result<()> {
    if proof.lead.identity.session != session {
        return Err(
            "Fleet delivery does not target the lead from the verified directory fence".into(),
        );
    }
    let current = prove_pair(
        run,
        &proof.lead.identity,
        &proof.observer.identity,
        DELIVERY_LEASE_MS,
    )
    .map_err(|error| {
        format!("private Relay directory is unavailable before Fleet delivery: {error}")
    })?;
    verify_revision(proof.lead.revision, current.lead.revision)?;
    evidence::write_json(
        &run.root().join(BEFORE_DELIVERY),
        &serde_json::to_value(&current)?,
    )
}

fn native_identity(run: &NativeRun, lane: &str, pane: &str) -> Result<NativeIdentity> {
    let work = run.herdr_json(&["agent", "get", pane])?;
    let agent = &work["result"]["agent"];
    let session = &agent["agent_session"];
    if agent["pane_id"] != pane
        || agent["agent"] != "codex"
        || session["agent"] != "codex"
        || session["kind"] != "id"
    {
        return Err(format!("native Fleet role does not match {lane} in pane {pane}").into());
    }
    Ok(NativeIdentity {
        lane: lane.into(),
        pane: pane.into(),
        session: evidence::exact_text(session, "value")?.into(),
    })
}

fn prove_pair(
    run: &NativeRun,
    lead: &NativeIdentity,
    observer: &NativeIdentity,
    required_lease_ms: i64,
) -> Result<DirectoryProof> {
    let url = format!("redis+unix://{}", run.root().join("redis.sock").display());
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .map_err(|error| format!("connect to the private Relay directory: {error}"))?
        .with_prefix(run.relay_prefix());
    let lead = prove_identity(&mut relay, lead, required_lease_ms)?;
    let observer = prove_identity(&mut relay, observer, required_lease_ms)?;
    if lead.revision != observer.revision {
        return Err("private Relay directory changed between native Fleet role reads".into());
    }
    for row in [&lead, &observer] {
        if native_identity(run, &row.identity.lane, &row.identity.pane)?.session
            != row.identity.session
        {
            return Err("native Fleet role no longer matches its published session".into());
        }
    }
    Ok(DirectoryProof { lead, observer })
}

fn prove_identity(
    relay: &mut Relay,
    identity: &NativeIdentity,
    required_lease_ms: i64,
) -> std::result::Result<PublishedIdentity, String> {
    let address = identity
        .lane
        .parse()
        .map_err(|_| "invalid verified private Fleet lane")?;
    let observed = match relay
        .directory_recipient(&address)
        .map_err(|error| format!("read Relay directory for {}: {error}", identity.lane))?
    {
        DirectoryRead::Unique(observed) => observed,
        DirectoryRead::Absent => {
            return Err(format!("published Relay directory omits {}", identity.lane));
        }
        DirectoryRead::Unavailable => {
            return Err(format!(
                "no current Relay directory publication for {}",
                identity.lane
            ));
        }
        DirectoryRead::Ambiguous => {
            return Err(format!(
                "published Relay directory is ambiguous for {}",
                identity.lane
            ));
        }
    };
    let (registration, observed_at_ms, expires_at_ms) = relay
        .directory_proof_times(&observed)
        .map_err(|error| {
            format!(
                "read authoritative Relay registration and lease for {}: {error}",
                identity.lane
            )
        })?
        .ok_or_else(|| {
            format!(
                "Relay directory publication changed or expired for {}",
                identity.lane
            )
        })?;
    verify_identity(
        identity,
        &observed.registration,
        &registration,
        observed_at_ms,
        expires_at_ms,
        required_lease_ms,
    )?;
    Ok(PublishedIdentity {
        identity: identity.clone(),
        revision: observed.revision(),
        observed_at_ms,
        expires_at_ms,
    })
}

fn verify_identity(
    identity: &NativeIdentity,
    published: &Registration,
    registered: &Registration,
    now: i64,
    expires: i64,
    required_lease_ms: i64,
) -> std::result::Result<(), String> {
    if !identity.matches_registration(published) || !identity.matches_registration(registered) {
        return Err(format!(
            "published or registered native Fleet identity differs for {} in {} session {}",
            identity.lane, identity.pane, identity.session
        ));
    }
    let remaining = expires.saturating_sub(now);
    if now <= 0 || remaining < required_lease_ms {
        return Err(format!(
            "Relay directory lease for {} has {remaining}ms remaining, need {required_lease_ms}ms",
            identity.lane
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;
    use serde_json::json;

    use super::*;

    #[test]
    #[trace("FR-057-AC-28")]
    fn native_fleet_fence_requires_both_publication_and_registration_with_remaining_lease() {
        let identity = NativeIdentity {
            lane: "titan:swm1500-fixture:lead".into(),
            pane: "w1:p1".into(),
            session: "01a2c772-2236-7373-875f-6c615a578d5f".into(),
        };
        let machine = "titan".parse().unwrap();
        let session = identity.session.parse().unwrap();
        let exact: Registration = serde_json::from_value(json!({
            "name":AgentName::for_session(&machine,&session), "machine":machine, "kind":"codex",
            "session_id":session, "cwd":null, "herdr_pane":identity.pane,"last_seen_ms":100_000,
            "place":{"workspace":"swm1500-fixture","tab":"lead","herdr_ids":{
                "workspace":"w1","tab":"w1:t1","pane":identity.pane,"session_id":session,"verified_at_ms":100_000
            }}
        })).unwrap();
        assert!(
            verify_identity(&identity, &exact, &exact, 100_000, 190_000, FENCE_LEASE_MS).is_ok()
        );
        assert!(
            verify_identity(&identity, &exact, &exact, 135_000, 190_000, FENCE_LEASE_MS).is_err()
        );
        assert!(
            verify_identity(
                &identity,
                &exact,
                &exact,
                175_000,
                190_000,
                DELIVERY_LEASE_MS
            )
            .is_ok()
        );
        assert!(
            verify_identity(
                &identity,
                &exact,
                &exact,
                181_000,
                190_000,
                DELIVERY_LEASE_MS
            )
            .is_err()
        );
        let original_queued = std::cell::Cell::new(true);
        let drain = || {
            original_queued.set(false);
            Ok(())
        };
        assert!(deliver_if_current(|| verify_revision(7, 8), drain).is_err());
        assert!(
            deliver_if_current(
                || verify_identity(
                    &identity,
                    &exact,
                    &exact,
                    181_000,
                    190_000,
                    DELIVERY_LEASE_MS
                )
                .map_err(Into::into),
                drain,
            )
            .is_err()
        );
        assert!(original_queued.get());
        deliver_if_current(|| verify_revision(7, 7), drain).unwrap();
        assert!(!original_queued.get());
        let mut old = exact.clone();
        old.herdr_pane = Some("w1:p9".parse().unwrap());
        assert!(
            verify_identity(&identity, &old, &exact, 100_000, 190_000, FENCE_LEASE_MS).is_err()
        );
        assert!(
            verify_identity(&identity, &exact, &old, 175_000, 190_000, DELIVERY_LEASE_MS).is_err()
        );
    }
}

fn verify_revision(expected: u64, actual: u64) -> Result<()> {
    if expected != actual {
        return Err("private Relay directory revision changed after the Fleet fence".into());
    }
    Ok(())
}

pub(super) fn deliver_if_current<T>(
    verify: impl FnOnce() -> Result<()>,
    start: impl FnOnce() -> Result<T>,
) -> Result<T> {
    verify()?;
    start()
}
