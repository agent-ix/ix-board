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
    let role_home = std::env::var_os("CODEX_HOME").map(PathBuf::from);
    let socket = std::env::var_os("HERDR_SOCKET_PATH").map(PathBuf::from);
    let root: crate::agents::CodexRequestRoot = crate::agents::codex_request_root(
        &home,
        &session,
        role_home.as_deref().zip(socket.as_deref()),
    )?;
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
        &root.session,
        now,
        root.lane.as_deref(),
    )
    .ok_or_else(|| "native root has no single fresh verified local lead registration".into())
}

#[implements("FR-066-AC-13")]
fn parent(
    registrations: &[Registration],
    machine: &MachineName,
    root: &str,
    now: i64,
    role_lane: Option<&str>,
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
    if role_lane.is_some_and(|lane| !lane.eq_ignore_ascii_case(&address)) {
        return None;
    }
    let found = crate::relay_identity::verified_registration(registrations, &address, now)?;
    (found.session_id == registration.session_id).then_some(Caller::Lead(address))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn registered_parent(
        rows: &[Registration],
        machine: &MachineName,
        root: &str,
        now: i64,
    ) -> Option<Caller> {
        super::parent(rows, machine, root, now, None)
    }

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
        assert!(matches!(registered_parent(&rows, &machine, "parent", 1000),
            Some(Caller::Lead(address)) if address == "fixture:qsl:review"));
        assert!(registered_parent(&rows, &machine, "child", 1000).is_none());
        assert!(registered_parent(&rows, &machine, "parent", 100_000).is_none());
        assert!(registered_parent(&rows, &machine, "parent", 999).is_none());
        assert!(registered_parent(&rows, &"other".parse().unwrap(), "parent", 1000).is_none());
        assert!(
            super::parent(&rows, &machine, "parent", 1000, Some("fixture:qsl:other")).is_none()
        );
        assert!(matches!(
            super::parent(&rows, &machine, "parent", 1000, Some("fixture:qsl:review")),
            Some(Caller::Lead(_))
        ));
        assert!(
            registered_parent(
                &[registration.clone(), registration],
                &machine,
                "parent",
                1000
            )
            .is_none()
        );
    }
}
