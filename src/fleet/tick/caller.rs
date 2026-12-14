// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Who may run `fleet tick` (FR-038): it commits actions and escalation rungs, so only the
//! program's minder runs it, or a run with no session that names a `fleet_tick` job of the
//! program's cadence manifest.

use super::TickSettings;
use crate::fleet::FleetError;
use crate::fleet::live::CallerIdentity;
use ix_trace_rs::implements;
use serde::Serialize;

/// Why a tick was allowed to run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TickAuthority {
    /// The verified caller is the program's minder (its coordinator).
    Minder,
    /// A caller with no session that named this `fleet_tick` job of the cadence manifest.
    Scheduled {
        /// The cadence job id.
        job: String,
    },
}

/// A caller the tick admitted, and the session address the tick records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Admission {
    /// Why the tick runs.
    pub authority: TickAuthority,
    /// The `--session` value, else the verified caller address; none for a scheduled run.
    pub session: Option<String>,
}

/// Checks the caller of a tick against the program's minder and its cadence manifest before any
/// source is read or the ledger is opened, and names the session the tick records.
///
/// `tick_jobs` holds the ids of the program's `fleet_tick` cadence jobs, or why the manifest
/// could not be read.
///
/// # Errors
///
/// [`FleetError::NotCoordinator`] for a verified caller that is not the program's minder, whatever
/// it passes; [`FleetError::CallerUnresolved`] for an unverified Herdr session, or a caller with
/// no session that names no job, or a job the manifest does not list as a `fleet_tick` job of the
/// program.
#[implements("FR-038-AC-31", "FR-038-AC-32", "FR-039-AC-14")]
pub fn admit(
    settings: &TickSettings,
    caller: &CallerIdentity,
    session: Option<&str>,
    scheduled_job: Option<&str>,
    tick_jobs: &Result<Vec<String>, String>,
) -> Result<Admission, FleetError> {
    let authority = authorize(settings, caller, scheduled_job, tick_jobs)?;
    let verified = match caller {
        CallerIdentity::Session(address) => Some(address.to_string()),
        CallerIdentity::NoSession | CallerIdentity::Unverified(_) => None,
    };
    Ok(Admission {
        authority,
        session: session.map(str::to_owned).or(verified),
    })
}

#[implements("FR-038-AC-31", "FR-038-AC-32")]
fn authorize(
    settings: &TickSettings,
    caller: &CallerIdentity,
    scheduled_job: Option<&str>,
    tick_jobs: &Result<Vec<String>, String>,
) -> Result<TickAuthority, FleetError> {
    match caller {
        CallerIdentity::Session(address) => {
            let address = address.to_string();
            let is_minder = settings
                .minder
                .as_deref()
                .is_some_and(|minder| minder.eq_ignore_ascii_case(&address));
            if is_minder {
                Ok(TickAuthority::Minder)
            } else {
                Err(FleetError::NotCoordinator(format!(
                    "{address} is not the program's minder ({}); fleet tick commits actions and \
                     escalation rungs, so only the minder runs it",
                    settings.minder.as_deref().unwrap_or("unset"),
                )))
            }
        }
        CallerIdentity::NoSession => {
            let Some(job) = scheduled_job else {
                return Err(FleetError::CallerUnresolved(
                    "no session identity; a scheduled run names its cadence job with \
                     --scheduled-job <job-id>"
                        .into(),
                ));
            };
            match tick_jobs {
                Ok(jobs) if jobs.iter().any(|id| id == job) => Ok(TickAuthority::Scheduled {
                    job: job.to_owned(),
                }),
                Ok(_) => Err(FleetError::CallerUnresolved(format!(
                    "cadence job {job} is not a fleet_tick job of the program's cadence manifest"
                ))),
                Err(reason) => Err(FleetError::CallerUnresolved(format!(
                    "cadence job {job} cannot be checked: the cadence manifest is unreadable \
                     ({reason})"
                ))),
            }
        }
        CallerIdentity::Unverified(why) => Err(FleetError::CallerUnresolved(format!(
            "the caller's identity could not be verified ({why}); a Herdr session is never a \
             scheduled run"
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

    fn jobs() -> Result<Vec<String>, String> {
        Ok(vec!["tick".to_owned()])
    }

    #[test]
    #[trace("FR-038-AC-31")]
    fn only_the_programs_minder_may_tick_whatever_it_passes() {
        let settings = settings();
        for job in [None, Some("tick")] {
            assert_eq!(
                admit(
                    &settings,
                    &session("HOST-A:prog:minder"),
                    None,
                    job,
                    &jobs()
                )
                .unwrap()
                .authority,
                TickAuthority::Minder
            );
            for other in ["host-a:prog:orch", "host-b:prog:lane-1"] {
                let Err(FleetError::NotCoordinator(message)) =
                    admit(&settings, &session(other), None, job, &jobs())
                else {
                    panic!("{other} must be refused");
                };
                assert!(
                    message.contains(other) && message.contains("host-a:prog:minder"),
                    "{message}"
                );
            }
        }
        // A coordinator that also holds the orchestrator role passes as the minder.
        let both = TickSettings {
            minder: Some("host-a:prog:lead".into()),
            orchestrator: Some("host-a:prog:lead".into()),
            ..TickSettings::default()
        };
        assert_eq!(
            admit(&both, &session("host-a:prog:lead"), None, None, &jobs())
                .unwrap()
                .authority,
            TickAuthority::Minder
        );
        let unbound = TickSettings::default();
        assert!(matches!(
            admit(
                &unbound,
                &session("host-a:prog:minder"),
                None,
                None,
                &jobs()
            ),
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
    fn a_caller_with_no_session_ticks_only_as_a_manifest_tick_job_and_an_unverified_one_never() {
        let settings = settings();
        assert_eq!(
            admit(
                &settings,
                &CallerIdentity::NoSession,
                None,
                Some("tick"),
                &jobs()
            )
            .unwrap()
            .authority,
            TickAuthority::Scheduled { job: "tick".into() }
        );
        let refused = |job: Option<&str>, jobs: &Result<Vec<String>, String>| {
            let Err(FleetError::CallerUnresolved(message)) =
                admit(&settings, &CallerIdentity::NoSession, None, job, jobs)
            else {
                panic!("{job:?} must be refused");
            };
            message
        };
        assert!(refused(None, &jobs()).contains("--scheduled-job"));
        assert!(refused(Some("retro"), &jobs()).contains("not a fleet_tick job"));
        assert!(refused(Some("tick"), &Err("missing".into())).contains("unreadable"));
        for job in [None, Some("tick")] {
            assert!(matches!(
                admit(
                    &settings,
                    &CallerIdentity::Unverified("stale".into()),
                    None,
                    job,
                    &jobs()
                ),
                Err(FleetError::CallerUnresolved(_))
            ));
        }
    }

    #[test]
    #[trace("FR-039-AC-14")]
    fn the_tick_records_the_session_flag_else_the_verified_caller_and_a_scheduled_run_none() {
        let settings = settings();
        let minder = session("host-a:prog:minder");
        assert_eq!(
            admit(&settings, &minder, None, None, &jobs())
                .unwrap()
                .session
                .as_deref(),
            Some("host-a:prog:minder")
        );
        assert_eq!(
            admit(&settings, &minder, Some("host-a:prog:other"), None, &jobs())
                .unwrap()
                .session
                .as_deref(),
            Some("host-a:prog:other")
        );
        assert_eq!(
            admit(
                &settings,
                &CallerIdentity::NoSession,
                None,
                Some("tick"),
                &jobs()
            )
            .unwrap()
            .session,
            None
        );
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
    #[trace("FR-038-AC-31")]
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
