// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Who may run `fleet tick` (FR-038): it commits actions and escalation rungs, so only the
//! program's coordinator (the minder) or orchestrator runs it, or a scheduled run that has no
//! session at all and says so with `--scheduled`.

use super::TickSettings;
use crate::fleet::FleetError;
use crate::fleet::live::CallerIdentity;
use ix_trace_rs::implements;
use serde::Serialize;

/// Why a tick was allowed to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TickAuthority {
    /// The verified caller is the program's coordinator.
    Minder,
    /// The verified caller is the program's orchestrator.
    Orchestrator,
    /// A caller with no session (a timer, cron or ssh run) that passed `--scheduled`.
    Scheduled,
}

/// Checks the caller of a tick against the program's roles before anything is read or written.
///
/// # Errors
///
/// [`FleetError::NotCoordinator`] for a verified caller bound to neither role;
/// [`FleetError::CallerUnresolved`] for an unverified Herdr session, or a caller with no session
/// that did not pass `--scheduled`.
#[implements("FR-038-AC-31", "FR-038-AC-32")]
pub fn authorize(
    settings: &TickSettings,
    caller: &CallerIdentity,
    scheduled: bool,
) -> Result<TickAuthority, FleetError> {
    match caller {
        CallerIdentity::Session(address) => match settings.role_of(&address.to_string()) {
            "minder" => Ok(TickAuthority::Minder),
            "orchestrator" => Ok(TickAuthority::Orchestrator),
            _ => Err(FleetError::NotCoordinator(format!(
                "{address} is neither the program's coordinator ({}) nor its orchestrator ({}); \
                 fleet tick commits actions and escalation rungs, so only they run it",
                settings.minder.as_deref().unwrap_or("unset"),
                settings.orchestrator.as_deref().unwrap_or("unset"),
            ))),
        },
        CallerIdentity::NoSession if scheduled => Ok(TickAuthority::Scheduled),
        CallerIdentity::NoSession => Err(FleetError::CallerUnresolved(
            "no session identity; a timer or cron run passes --scheduled".into(),
        )),
        CallerIdentity::Unverified(why) => Err(FleetError::CallerUnresolved(format!(
            "the caller's identity could not be verified ({why}); --scheduled does not apply to a \
             Herdr session"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::live::classify_caller;
    use crate::relay_identity::{Whoami, parse};
    use ix_trace_rs::trace;

    fn settings() -> TickSettings {
        TickSettings {
            minder: Some("host-a:prog:minder".into()),
            orchestrator: Some("host-a:prog:orch".into()),
            ..TickSettings::default()
        }
    }

    fn session(address: &str) -> CallerIdentity {
        CallerIdentity::Session(address.parse().expect("address"))
    }

    #[test]
    #[trace("FR-038-AC-31")]
    fn only_the_programs_minder_or_orchestrator_may_tick() {
        let settings = settings();
        for scheduled in [false, true] {
            assert_eq!(
                authorize(&settings, &session("HOST-A:prog:minder"), scheduled).unwrap(),
                TickAuthority::Minder
            );
            assert_eq!(
                authorize(&settings, &session("host-a:prog:orch"), scheduled).unwrap(),
                TickAuthority::Orchestrator
            );
            let Err(FleetError::NotCoordinator(message)) =
                authorize(&settings, &session("host-b:prog:lane-1"), scheduled)
            else {
                panic!("a lane must be refused");
            };
            assert!(
                message.contains("host-b:prog:lane-1") && message.contains("host-a:prog:minder"),
                "{message}"
            );
        }
        let unbound = TickSettings::default();
        assert!(matches!(
            authorize(&unbound, &session("host-a:prog:minder"), false),
            Err(FleetError::NotCoordinator(_))
        ));
        assert_eq!(
            FleetError::NotCoordinator("x".into())
                .to_string()
                .split(':')
                .next(),
            Some("not_coordinator")
        );
    }

    #[test]
    #[trace("FR-038-AC-32")]
    fn a_caller_with_no_session_ticks_only_with_scheduled_and_an_unverified_one_never() {
        let settings = settings();
        assert_eq!(
            authorize(&settings, &CallerIdentity::NoSession, true).unwrap(),
            TickAuthority::Scheduled
        );
        let Err(FleetError::CallerUnresolved(message)) =
            authorize(&settings, &CallerIdentity::NoSession, false)
        else {
            panic!("an unscheduled caller with no session must be refused");
        };
        assert!(message.contains("--scheduled"), "{message}");
        for scheduled in [false, true] {
            assert!(matches!(
                authorize(
                    &settings,
                    &CallerIdentity::Unverified("stale".into()),
                    scheduled
                ),
                Err(FleetError::CallerUnresolved(_))
            ));
        }
    }

    fn registration(pane: &str, verified_at_ms: i64) -> relay_core::Registration {
        serde_json::from_value(serde_json::json!({
            "name": "minder", "machine": "host-a", "kind": "claude", "session_id": "sid",
            "herdr_pane": pane, "last_seen_ms": verified_at_ms,
            "place": {"workspace": "prog", "tab": "minder", "herdr_ids": {
                "workspace": "w1", "tab": "t1", "pane": pane, "session_id": "sid",
                "verified_at_ms": verified_at_ms}}}))
        .expect("registration")
    }

    #[test]
    #[trace("FR-038-AC-31", "FR-039-AC-14")]
    fn the_caller_is_the_verified_native_identity_of_this_pane_on_this_machine() {
        let machine: relay_core::MachineName = "host-a".parse().expect("machine");
        let lead = || {
            parse(
                r#"{"name":"host-a:prog:minder","address":"host-a:prog:minder","source":"location"}"#,
            )
        };
        let registry = || Ok((vec![registration("w1:p1", 1000)], 1000));
        assert_eq!(
            classify_caller(lead(), Some("w1:p1"), registry, &machine),
            session("host-a:prog:minder")
        );
        // Another pane, a stale registration, another machine and an unreadable registry each
        // leave the caller unverified.
        for (pane, registry, machine) in [
            (
                "w1:p2",
                Ok((vec![registration("w1:p1", 1000)], 1000)),
                "host-a",
            ),
            (
                "w1:p1",
                Ok((vec![registration("w1:p1", 1000)], 10_000_000)),
                "host-a",
            ),
            (
                "w1:p1",
                Ok((vec![registration("w1:p1", 1000)], 1000)),
                "host-b",
            ),
            ("w1:p1", Err("down".to_owned()), "host-a"),
        ] {
            let machine: relay_core::MachineName = machine.parse().expect("machine");
            assert!(matches!(
                classify_caller(lead(), Some(pane), || registry, &machine),
                CallerIdentity::Unverified(_)
            ));
        }
        let not_a_lead = || Ok(Whoami::NotALead);
        let unreachable = || panic!("no registry read without a lead identity");
        assert_eq!(
            classify_caller(not_a_lead(), None, unreachable, &machine),
            CallerIdentity::NoSession
        );
        assert_eq!(
            classify_caller(
                Err(crate::fleet::SourceError("agent-msg missing".into())),
                None,
                unreachable,
                &machine
            ),
            CallerIdentity::NoSession
        );
        assert!(matches!(
            classify_caller(not_a_lead(), Some("w1:p1"), unreachable, &machine),
            CallerIdentity::Unverified(_)
        ));
        assert!(matches!(
            classify_caller(
                Err(crate::fleet::SourceError("agent-msg missing".into())),
                Some("w1:p1"),
                unreachable,
                &machine
            ),
            CallerIdentity::Unverified(_)
        ));
    }
}
