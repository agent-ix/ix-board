// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Require the ordinary Relay watcher's native directory publication before
//! fencing delivery for the declared fixture's Fleet setup.

use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use relay_core::{Address, AgentName, DirectoryRead, Registration, Relay, SessionId};
use serde::{Deserialize, Serialize};

use super::{PrivateHerdr, PrivateRedis, native_session_in_pane, write_once};

const BEFORE_FENCE: &str = "declared-wait-directory-before-fence.json";
const BEFORE_POP: &str = "declared-wait-directory-before-pop.json";
const PUBLISH_BOUND: Duration = Duration::from_secs(50);
const FENCE_LEASE_MS: i64 = 60_000;
const POP_LEASE_MS: i64 = 10_000;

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
struct DirectoryProof {
    lead: PublishedIdentity,
    observer: PublishedIdentity,
}

pub(super) fn wait_for_publication(
    root: &Path,
    herdr: &PrivateHerdr,
    redis: &PrivateRedis,
    lead_lane: &str,
    lead_pane: &str,
    lead_session: &str,
    observer_lane: &str,
    observer_pane: &str,
) -> Result<(), String> {
    let lead = NativeIdentity {
        lane: lead_lane.into(),
        pane: lead_pane.into(),
        session: lead_session.into(),
    };
    let deadline = Instant::now() + PUBLISH_BOUND;
    loop {
        let proof = match native_session_in_pane(herdr, redis, observer_pane) {
            Some(session) => {
                let observer = NativeIdentity {
                    lane: observer_lane.into(),
                    pane: observer_pane.into(),
                    session,
                };
                prove_pair(herdr, redis, &lead, &observer, FENCE_LEASE_MS)
            }
            None => Err("native observer is not yet attached to its verified private pane".into()),
        };
        match proof {
            Ok(proof) => return retain(root, BEFORE_FENCE, &proof),
            Err(error) if Instant::now() >= deadline => {
                return Err(format!(
                    "ordinary Relay did not publish the exact native Fleet identities before its fence: {error}"
                ));
            }
            Err(_) => thread::sleep(Duration::from_millis(200)),
        }
    }
}

pub(super) fn verify_before_pop(
    root: &Path,
    herdr: &PrivateHerdr,
    redis: &PrivateRedis,
    pane: &str,
    session: &str,
) -> Result<(), String> {
    let proof: DirectoryProof = serde_json::from_slice(
        &fs::read(root.join(BEFORE_FENCE))
            .map_err(|error| format!("read verified private Fleet directory fence: {error}"))?,
    )
    .map_err(|error| format!("decode verified private Fleet directory fence: {error}"))?;
    if proof.lead.identity.pane != pane || proof.lead.identity.session != session {
        return Err(
            "Fleet pop does not target the lead from the verified native directory fence".into(),
        );
    }
    let current = prove_pair(
        herdr,
        redis,
        &proof.lead.identity,
        &proof.observer.identity,
        POP_LEASE_MS,
    )
    .map_err(|error| {
        format!("private Relay directory proof is unavailable before the native Fleet pop: {error}")
    })?;
    if current.lead.revision < proof.lead.revision {
        return Err(
            "private Relay directory revision moved backwards after the Fleet fence".into(),
        );
    }
    retain(root, BEFORE_POP, &current)
}

fn prove_pair(
    herdr: &PrivateHerdr,
    redis: &PrivateRedis,
    lead: &NativeIdentity,
    observer: &NativeIdentity,
    required_lease_ms: i64,
) -> Result<DirectoryProof, String> {
    let mut relay = Relay::connect(&redis.url, Duration::from_secs(2))
        .map_err(|error| format!("connect to the private Relay directory: {error}"))?
        .with_prefix(redis.prefix.clone());
    let lead = prove_identity(&mut relay, lead, required_lease_ms)?;
    let observer = prove_identity(&mut relay, observer, required_lease_ms)?;
    if lead.revision != observer.revision {
        return Err(
            "the private Relay directory changed between the lead and observer reads".into(),
        );
    }
    if native_session_in_pane(herdr, redis, &lead.identity.pane).as_deref()
        != Some(lead.identity.session.as_str())
        || native_session_in_pane(herdr, redis, &observer.identity.pane).as_deref()
            != Some(observer.identity.session.as_str())
    {
        return Err(
            "native Fleet lead or observer pane no longer matches its published session".into(),
        );
    }
    Ok(DirectoryProof { lead, observer })
}

fn prove_identity(
    relay: &mut Relay,
    identity: &NativeIdentity,
    required_lease_ms: i64,
) -> Result<PublishedIdentity, String> {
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
) -> Result<(), String> {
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

fn retain(root: &Path, name: &str, proof: &DirectoryProof) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(proof)
        .map_err(|error| format!("encode native directory evidence: {error}"))?;
    write_once(&root.join(name), &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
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
        assert!(verify_identity(&identity, &exact, &exact, 175_000, 190_000, POP_LEASE_MS).is_ok());
        assert!(
            verify_identity(&identity, &exact, &exact, 181_000, 190_000, POP_LEASE_MS).is_err()
        );
        let mut old = exact.clone();
        old.herdr_pane = Some("w1:p9".parse().unwrap());
        assert!(
            verify_identity(&identity, &old, &exact, 100_000, 190_000, FENCE_LEASE_MS).is_err()
        );
        assert!(verify_identity(&identity, &exact, &old, 175_000, 190_000, POP_LEASE_MS).is_err());
    }
}
