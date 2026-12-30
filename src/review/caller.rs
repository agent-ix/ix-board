// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only accounting identity for a review command, including a native child.

use crate::program_registry::{self, Caller};
use ix_trace_rs::implements;
use relay_core::{
    MachineName, Registration, Relay,
    config::{CoreFlags, load_core},
};
use std::{path::PathBuf, time::Duration};

#[implements("FR-066-AC-13")]
pub(super) fn discover() -> Result<Caller, String> {
    if let Ok(Caller::Lead(address)) = program_registry::caller() {
        return Ok(Caller::Lead(address));
    }
    let session =
        std::env::var("CODEX_THREAD_ID").map_err(|_| "native child session unavailable")?;
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or("native session home unavailable")?;
    let root = crate::agents::codex_request_root(&home, &session)?;
    let settings = load_core(CoreFlags::default()).map_err(|error| error.to_string())?;
    let mut relay = Relay::connect(&settings.url.value, Duration::from_secs(2))
        .map_err(|error| error.to_string())?
        .with_prefix(settings.prefix.value);
    let registrations = relay.agents().map_err(|error| error.to_string())?;
    if !registrations.skipped.is_empty() {
        return Err("native parent registry is incomplete".into());
    }
    let now = relay
        .lane_lists()
        .map_err(|error| error.to_string())?
        .now_ms;
    parent(
        &registrations.registrations,
        &settings.machine.value,
        &root,
        now,
    )
    .ok_or_else(|| "native root has no single fresh verified local lead registration".into())
}

#[implements("FR-066-AC-13")]
fn parent(
    registrations: &[Registration],
    machine: &MachineName,
    root: &str,
    now: i64,
) -> Option<Caller> {
    let mut matching = registrations.iter().filter(|registration| {
        registration
            .session_id
            .as_ref()
            .is_some_and(|session| session.as_str() == root)
    });
    let registration = matching.next()?;
    if matching.next().is_some() || registration.machine != *machine || registration.kind != "codex"
    {
        return None;
    }
    let address = registration.full_address()?.to_string();
    let found = crate::relay_identity::verified_registration(registrations, &address, now)?;
    (found.session_id == registration.session_id).then_some(Caller::Lead(address))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-066-AC-13")]
    fn native_child_parent_attribution_rejects_stale_foreign_and_ambiguous_registrations() {
        let registration: Registration = serde_json::from_value(serde_json::json!({
            "name":"root","machine":"fixture","kind":"codex","session_id":"parent",
            "herdr_pane":"w1:p1","last_seen_ms":1000,
            "place":{"workspace":"qsl","tab":"review","herdr_ids":{
                "workspace":"w1","tab":"t1","pane":"w1:p1",
                "session_id":"parent","verified_at_ms":1000}}
        }))
        .unwrap();
        let machine = "fixture".parse().unwrap();
        let rows = [registration.clone()];
        assert!(matches!(parent(&rows, &machine, "parent", 1000),
            Some(Caller::Lead(address)) if address == "fixture:qsl:review"));
        assert!(parent(&rows, &machine, "child", 1000).is_none());
        assert!(parent(&rows, &machine, "parent", 100_000).is_none());
        assert!(parent(&rows, &machine, "parent", 999).is_none());
        assert!(parent(&rows, &"other".parse().unwrap(), "parent", 1000).is_none());
        assert!(
            parent(
                &[registration.clone(), registration],
                &machine,
                "parent",
                1000
            )
            .is_none()
        );
    }
}
