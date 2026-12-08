// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Shared read-only native caller discovery; aliases and inherited names are not authority.

use ix_trace_rs::implements;
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NativeIdentity {
    pub(crate) name: String,
    pub(crate) address: Option<String>,
    pub(crate) source: String,
}

/// What `agent-msg whoami --json` reports: a Herdr-placed lead's identity, or exactly
/// `{"lead":false}` for a session that is not a placed lead (a cold `claude -p`, ssh or cron).
pub(crate) enum Whoami {
    /// A placed lead.
    Lead(NativeIdentity),
    /// Not a placed lead: the caller has no identity.
    NotALead,
}

#[implements("FR-054-AC-11", "FR-054-AC-12", "FR-055-AC-22")]
pub(crate) fn current(timeout: Duration) -> Result<Whoami, crate::fleet::SourceError> {
    let mut command = std::process::Command::new("agent-msg");
    command.args(["whoami", "--json"]);
    let json = crate::agents::run_with_output_limit(&mut command, None, timeout, 16_384)
        .map_err(|error| crate::fleet::SourceError(error.to_string()))?;
    parse(&json)
}

/// Reads the two documented `agent-msg whoami --json` shapes; anything else is invalid.
#[implements("FR-055-AC-22")]
pub(crate) fn parse(json: &str) -> Result<Whoami, crate::fleet::SourceError> {
    let invalid = |error: &dyn std::fmt::Display| {
        crate::fleet::SourceError(format!("shared native identity response invalid: {error}"))
    };
    let value: serde_json::Value = serde_json::from_str(json).map_err(|error| invalid(&error))?;
    if value == serde_json::json!({"lead": false}) {
        return Ok(Whoami::NotALead);
    }
    serde_json::from_value(value)
        .map(Whoami::Lead)
        .map_err(|error| invalid(&error))
}

#[implements("FR-054-AC-11", "FR-054-AC-12")]
pub(crate) fn verified_registration<'a>(
    registrations: &'a [relay_core::Registration],
    address: &str,
    now_ms: i64,
) -> Option<&'a relay_core::Registration> {
    let mut matching = registrations.iter().filter(|registration| {
        registration
            .full_address()
            .is_some_and(|found| found.to_string().eq_ignore_ascii_case(address))
    });
    let registration = matching.next()?;
    if matching.next().is_some() {
        return None;
    }
    let ids = registration.verified_place()?.herdr_ids.as_ref()?;
    let session = registration.session_id.as_ref()?;
    if ids.is_stale(now_ms) || ids.verified_at_ms > now_ms || ids.session_id != *session {
        return None;
    }
    Some(registration)
}

impl NativeIdentity {
    #[implements("FR-054-AC-11", "FR-054-AC-12")]
    pub(crate) fn matches(
        &self,
        registration: &relay_core::Registration,
        address: &str,
        pane: Option<&str>,
    ) -> bool {
        self.source == "location"
            && self
                .address
                .as_deref()
                .is_some_and(|found| found.eq_ignore_ascii_case(address))
            // `agent-msg whoami --json` names a verified lead by its location address.
            && self.name.eq_ignore_ascii_case(address)
            && registration
                .full_address()
                .is_some_and(|found| found.to_string().eq_ignore_ascii_case(address))
            && pane.is_some()
            && registration.herdr_pane.as_ref().map(|found| found.as_str()) == pane
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-055-AC-22")]
    fn whoami_reads_a_lead_or_exactly_not_a_lead_and_refuses_anything_else() {
        let lead = parse(r#"{"name":"h:w:t","address":"h:w:t","source":"location"}"#).unwrap();
        assert!(
            matches!(lead, Whoami::Lead(identity) if identity.address.as_deref() == Some("h:w:t"))
        );
        assert!(matches!(
            parse(r#"{"lead":false}"#).unwrap(),
            Whoami::NotALead
        ));
        // A lead with a null address is read; the caller treats it as having no identity.
        let unverified =
            parse(r#"{"name":"unverified","source":"location","address":null}"#).unwrap();
        assert!(matches!(unverified, Whoami::Lead(identity) if identity.address.is_none()));
        for bad in [
            r#"{"lead":true}"#,
            r#"{"lead":false,"name":"h:w:t"}"#,
            r#"{"name":"h:w:t","address":"h:w:t","source":"location","lead":false}"#,
            r#"{"lead":"false"}"#,
            "[]",
            "not json",
        ] {
            let error = parse(bad).err().unwrap_or_else(|| panic!("{bad} parsed"));
            assert!(
                error.0.contains("shared native identity response invalid"),
                "{bad}: {}",
                error.0
            );
        }
    }

    #[test]
    #[trace("FR-054-AC-11", "FR-054-AC-12")]
    fn genuine_native_caller_produces_coordinator_writer_and_alias_or_stale_proofs_fail() {
        let registration: relay_core::Registration = serde_json::from_value(serde_json::json!({"name":"native-coordinator","machine":"draco","kind":"claude","session_id":"native-sid","herdr_pane":"w1:p1","last_seen_ms":1000,
            "place":{"workspace":"qsl","tab":"arch","herdr_ids":{"workspace":"w1","tab":"t1","pane":"w1:p1","session_id":"native-sid","verified_at_ms":1000}}})).expect("genuine registration");
        let registrations = [registration.clone()];
        // `agent-msg whoami --json` reports the lane address as `name`, never the session name.
        let identity: NativeIdentity = serde_json::from_value(serde_json::json!({"name":"draco:qsl:arch","address":"draco:qsl:arch","source":"location"})).expect("shared resolver wire");
        let genuine = verified_registration(&registrations, "draco:qsl:arch", 1000)
            .expect("unique fresh native caller");
        assert!(identity.matches(genuine, "draco:qsl:arch", Some("w1:p1")));
        assert!(!identity.matches(genuine, "draco:qsl:arch", Some("w1:p9")));
        assert!(!identity.matches(genuine, "draco:qsl:arch", None));
        let other: NativeIdentity = serde_json::from_value(serde_json::json!({"name":"draco:qsl:lane","address":"draco:qsl:lane","source":"location"})).expect("other lane wire");
        assert!(!other.matches(genuine, "draco:qsl:arch", Some("w1:p1")));
        let writer = crate::fleet::assign::AssignCaller::new(
            &"draco".parse().expect("machine"),
            genuine.full_address(),
        );
        assert_eq!(
            writer.name, "draco:qsl:arch",
            "normal fleet assignments record the same genuine coordinator used by roster transition verification"
        );
        assert!(verified_registration(&registrations, "draco:qsl:arch", 100_000).is_none());
        assert!(
            verified_registration(
                &[registration.clone(), registration],
                "draco:qsl:arch",
                1000
            )
            .is_none()
        );
        let alias: NativeIdentity = serde_json::from_value(serde_json::json!({"name":"draco:qsl:arch","address":"draco:qsl:arch","source":"alias"})).expect("alias wire");
        assert!(!alias.matches(genuine, "draco:qsl:arch", Some("w1:p1")));
        let generic =
            crate::fleet::assign::AssignCaller::new(&"draco".parse().expect("machine"), None);
        assert_eq!(generic.name, "orchestrator@draco");
    }
}
