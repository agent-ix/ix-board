// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Caller classes for Linear admission, and the plain-word account of the deciding gate.

use ix_trace_rs::implements;
use serde::Serialize;

use crate::quota_decision::{QuotaBlocker, QuotaDecision, QuotaDimension, QuotaState};

/// Who a Linear request serves. The operator share is kept from background calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestClass {
    /// A command a person or a coordinator runs by hand.
    Operator,
    /// Timers, watchers, hooks and every command not named as an operator call.
    Background,
}

impl RequestClass {
    /// Classifies a recorded caller command. This list is the only classification.
    ///
    /// A command that is not named here is a background call, so a new or unknown caller
    /// can never use the operator share by accident. A scheduled run of an operator command
    /// is a background call because cadence and hooks record their own caller label.
    #[implements("FR-032-AC-14")]
    pub fn of(command: &str) -> Self {
        match command {
            // Fleet and scope control.
            "fleet.assign" | "fleet.cycle" | "fleet.tick" | "fleet.status" | "fleet.capacity"
            | "scope" | "scope.set" | "scope.show" | "scope.resolve" | "scope.clear"
            | "scope.status" | "scope.plan" | "scope.hygiene" => Self::Operator,
            // Program records and approvals.
            "program" | "program.list" | "program.show" | "program.create" | "program.set"
            | "program.delete" | "program.check" => Self::Operator,
            // Case adoption, coordinator and lead checks.
            "lead.case-adopt" | "lead.check" | "lead.list" | "lead.recover"
            | "coordinator.check" | "coordinator.retry" => Self::Operator,
            // Review readbacks. Posting and merge readiness are background calls.
            "review.gate" | "review.stats" | "review.approval" => Self::Operator,
            // Plan commands other than the controller.
            "plan.show"
            | "plan.queue"
            | "plan.next"
            | "plan.add"
            | "plan.batch"
            | "plan.landing"
            | "plan.order"
            | "plan.assign"
            | "plan.move"
            | "plan.reconcile"
            | "plan.reconcile-many"
            | "plan.hold"
            | "plan.release"
            | "plan.eject"
            | "plan.radius" => Self::Operator,
            // Agent, factory and credential commands.
            "agents" | "factory" | "factory.ingest" | "factory.log" | "factory.replay"
            | "factory.advance" | "factory.view" | "factory.forecast" | "auth" | "auth.login"
            | "auth.status" | "auth.logout" => Self::Operator,
            // The local record of requests by run.
            "cache.requests" => Self::Operator,
            // Direct questions and single tracker writes.
            "next"
            | "project-chunk"
            | "search"
            | "issues"
            | "problem"
            | "project"
            | "project.set-status"
            | "project.set-priority"
            | "roadmap"
            | "chain"
            | "orphans"
            | "reconcile"
            | "logjam"
            | "drift"
            | "hygiene"
            | "hygiene.check"
            | "hygiene.clean" => Self::Operator,
            // A library caller that uses the gate directly states no command.
            super::quota::UNATTRIBUTED => Self::Operator,
            _ => Self::Background,
        }
    }

    /// Plural noun phrase for status and refusal text.
    pub fn label(self) -> &'static str {
        match self {
            Self::Operator => "operator calls",
            Self::Background => "background calls",
        }
    }
}

/// How much of one dimension one caller class may use, and where that limit comes from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum DimensionGate {
    /// A live observation of Linear's own remaining quota decides.
    Server {
        /// Limited dimension.
        dimension: QuotaDimension,
        /// Server capacity, absent when the server never reported it.
        capacity: Option<u64>,
        /// Observed remaining plus the refill, minus the charges, since that observation.
        effective_remaining: u64,
        /// Refill Linear's bucket gets each minute; zero when it is not known.
        refill_per_minute: u64,
        /// Charges since the observation.
        outstanding_charge: u64,
        /// Seconds since the observation.
        observation_age_seconds: i64,
        /// Quota no ix-board call may use.
        reserve: u64,
        /// Quota kept from this class for operator calls; zero for operator calls.
        operator_share: u64,
    },
    /// No live observation exists, so the local fallback allocation decides.
    LocalFallback {
        /// Limited dimension.
        dimension: QuotaDimension,
        /// Usage charged on this host in the fixed local window.
        used: u64,
        /// Local fallback allocation for all calls on this host.
        allocation: u64,
        /// Allocation kept from this class for operator calls; zero for operator calls.
        operator_share: u64,
        /// End of the local window, Unix milliseconds.
        window_reset_at: i64,
    },
}

/// Evaluated admission of one caller class, without permission to send.
#[derive(Clone, Debug, Serialize)]
pub struct ClassAdmission {
    /// Evaluated caller class.
    pub class: RequestClass,
    /// Whether one request of the evaluated estimate would be admitted now.
    pub admitted: bool,
    /// Plain-word statement of the deciding gate and its numbers.
    pub explanation: String,
    /// Governing limit of each dimension.
    pub gates: Vec<DimensionGate>,
    /// Typed decision behind the statement.
    pub decision: QuotaDecision,
}

impl ClassAdmission {
    pub(crate) fn new(
        class: RequestClass,
        decision: QuotaDecision,
        gates: Vec<DimensionGate>,
    ) -> Self {
        Self {
            class,
            admitted: decision.state == QuotaState::Available,
            explanation: explain(class, &decision, &gates),
            gates,
            decision,
        }
    }
}

fn dimension_name(dimension: QuotaDimension) -> &'static str {
    match dimension {
        QuotaDimension::Requests => "requests",
        QuotaDimension::Complexity => "complexity units",
        QuotaDimension::EndpointRequests => "endpoint requests",
    }
}

#[implements("FR-032-AC-13", "FR-032-AC-14")]
fn explain(class: RequestClass, decision: &QuotaDecision, gates: &[DimensionGate]) -> String {
    let mut text = if decision.state == QuotaState::Available {
        format!("OPEN for {}.", class.label())
    } else {
        let reasons = decision
            .blockers
            .iter()
            .map(|blocker| reason(blocker, decision.evaluated_at))
            .collect::<Vec<_>>();
        format!("HELD for {}: {}.", class.label(), reasons.join("; "))
    };
    for gate in gates {
        text.push(' ');
        text.push_str(&describe(class, gate, decision.evaluated_at));
    }
    text
}

fn reason(blocker: &QuotaBlocker, now: i64) -> String {
    let what = match (blocker.state, blocker.dimension) {
        (QuotaState::ServerReserveHeld, Some(dimension)) => format!(
            "Linear's own remaining {} are down to the reserve",
            dimension_name(dimension)
        ),
        (QuotaState::LocalWindowHeld, Some(dimension)) => format!(
            "the local fallback allocation of {} is used up",
            dimension_name(dimension)
        ),
        (QuotaState::OperatorShareHeld, Some(dimension)) => format!(
            "the background share of {} is used up and the rest is kept for operator calls",
            dimension_name(dimension)
        ),
        (QuotaState::ServerBackoff, _) => "Linear rate limited this account".to_owned(),
        (QuotaState::RequestRejected, _) => {
            "one request is larger than its allowed ceiling".to_owned()
        }
        (QuotaState::Available, _)
        | (
            QuotaState::EvidenceUnavailable
            | QuotaState::ServerReserveHeld
            | QuotaState::LocalWindowHeld
            | QuotaState::OperatorShareHeld,
            _,
        ) => "the stored quota evidence cannot be read safely".to_owned(),
    };
    match blocker.deadline {
        Some(until) => format!("{what} (next check in {}s)", seconds(until, now)),
        None => what,
    }
}

fn describe(class: RequestClass, gate: &DimensionGate, now: i64) -> String {
    match gate {
        DimensionGate::Server {
            dimension,
            capacity,
            effective_remaining,
            refill_per_minute,
            outstanding_charge,
            observation_age_seconds,
            reserve,
            operator_share,
        } => {
            let name = dimension_name(*dimension);
            let capacity =
                capacity.map_or_else(|| "an unknown limit".to_owned(), |limit| limit.to_string());
            let floor = if *operator_share == 0 {
                format!("{reserve} (the reserve)")
            } else {
                format!(
                    "{} (reserve {reserve} + operator share {operator_share})",
                    reserve.saturating_add(*operator_share)
                )
            };
            format!(
                "Gate for {name}: Linear's server, {effective_remaining} of {capacity} left \
                 (observed {observation_age_seconds}s ago, {outstanding_charge} charged since, \
                 {refill_per_minute} refill a minute); \
                 {} stop at {floor}.",
                class.label()
            )
        }
        DimensionGate::LocalFallback {
            dimension,
            used,
            allocation,
            operator_share,
            window_reset_at,
        } => {
            let name = dimension_name(*dimension);
            let kept = if *operator_share == 0 {
                String::new()
            } else {
                format!(" ({operator_share} kept for operator calls)")
            };
            format!(
                "Gate for {name}: local fallback, because there is no live server observation \
                 (none recorded, or the last one expired); {used} used of {allocation} on this \
                 host, {} stop at {}{kept}; the window resets in {}s.",
                class.label(),
                allocation.saturating_sub(*operator_share),
                seconds(*window_reset_at, now)
            )
        }
    }
}

fn seconds(until: i64, now: i64) -> u64 {
    until
        .saturating_sub(now)
        .max(0)
        .unsigned_abs()
        .div_ceil(1000)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicI64, Ordering};

    use ix_trace_rs::trace;
    use reqwest::header::{HeaderMap, HeaderName};

    use super::*;
    use crate::Error;
    use crate::quota::{PlanTier, QuotaClock, QuotaConfig, QuotaGate, RequestCaller, Reservation};

    const NOW: i64 = 1_800_000_000_000;
    const HOUR: i64 = 3_600_000;

    struct FixtureClock(AtomicI64);

    impl QuotaClock for FixtureClock {
        fn now_epoch_millis(&self) -> i64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    struct Fixture {
        directory: tempfile::TempDir,
        clock: Arc<FixtureClock>,
        gate: QuotaGate,
    }

    /// Business API-key limits: 5,000 requests, reserve 250, fallback allocation 2,250.
    fn fixture() -> Fixture {
        let directory = tempfile::tempdir().expect("temporary directory");
        let clock = Arc::new(FixtureClock(AtomicI64::new(NOW)));
        let config = QuotaConfig {
            tier: PlanTier::Business,
            ..QuotaConfig::default()
        };
        let gate = open(&directory.path().join("quota.sqlite"), &config, &clock);
        Fixture {
            directory,
            clock,
            gate,
        }
    }

    fn open(path: &Path, config: &QuotaConfig, clock: &Arc<FixtureClock>) -> QuotaGate {
        QuotaGate::open_with_clock(path, config, clock.clone()).expect("fixture gate")
    }

    fn headers(remaining: u64, reset: i64) -> HeaderMap {
        [
            ("x-complexity", 10),
            ("x-ratelimit-requests-limit", 5000),
            (
                "x-ratelimit-requests-remaining",
                i64::try_from(remaining).expect("small"),
            ),
            ("x-ratelimit-requests-reset", reset),
            ("x-ratelimit-complexity-limit", 6_000_000),
            ("x-ratelimit-complexity-remaining", 6_000_000),
            ("x-ratelimit-complexity-reset", reset),
        ]
        .into_iter()
        .map(|(name, value)| (HeaderName::from_static(name), value.into()))
        .collect()
    }

    impl Fixture {
        fn send(&self, command: &str) -> Result<Reservation, Error> {
            let caller = RequestCaller {
                command: command.to_owned(),
                program: None,
                lane: None,
            };
            self.gate.reserve_evaluated_for(
                100,
                &caller,
                crate::request_runs::RequestLabel::of("", false),
                None,
            )
        }

        fn observe(&self, remaining: u64) {
            let reset = self.clock.0.load(Ordering::SeqCst) + HOUR;
            self.gate
                .observe_headers(200, &headers(remaining, reset), None)
                .expect("server observation");
        }

        fn refused(&self, command: &str) -> QuotaDecision {
            self.send(command)
                .expect_err("refused before send")
                .quota_decision()
                .expect("typed refusal")
                .clone()
        }
    }

    #[trace("FR-032-AC-11")]
    #[test]
    fn a_used_up_local_allocation_holds_nobody_while_the_server_has_quota() {
        let fixture = fixture();
        // The titan evidence: 2,250 requests in one window, the server nearly full.
        for request in 0..2250 {
            fixture.clock.0.store(NOW + request, Ordering::SeqCst);
            let sent = fixture.send("fleet.assign").expect("server has quota");
            fixture
                .gate
                .observe(sent, 200, &headers(4978, NOW + request + HOUR), None)
                .expect("server answer");
        }
        let status = fixture.gate.status().expect("status");
        assert_eq!((status.requests_used, status.request_budget), (2250, 2250));
        for command in ["plan.controller", "fleet.assign"] {
            fixture
                .send(command)
                .unwrap_or_else(|error| panic!("{command} refused: {error}"));
        }

        // Only the server's own remaining quota holds an operator call.
        fixture.clock.0.store(NOW + 10_000, Ordering::SeqCst);
        // Two requests are still unsettled, so 253 observed leaves 251 for one more call.
        fixture.observe(253);
        fixture
            .send("fleet.assign")
            .expect("one request above the reserve");
        let held = fixture.refused("fleet.assign");
        assert_eq!(held.state, QuotaState::ServerReserveHeld);
        assert_eq!(held.blockers.len(), 1);
        assert_eq!(held.blockers[0].effective_remaining, Some(250));
        assert_eq!(held.blockers[0].reserve, Some(250));
    }

    #[trace("FR-032-AC-12")]
    #[test]
    fn background_calls_cannot_use_the_operator_share() {
        let fixture = fixture();
        fixture.observe(753);
        for _ in 0..3 {
            fixture.send("plan.controller").expect("background share");
        }
        for command in [
            "plan.controller",
            "flow.check",
            "review.post",
            "review.merge-ready",
            "cadence.run.queue-check",
        ] {
            let held = fixture.refused(command);
            assert_eq!(held.state, QuotaState::OperatorShareHeld, "{command}");
            assert_eq!(held.blockers[0].effective_remaining, Some(750));
            assert_eq!(held.blockers[0].reserve, Some(750));
        }
        for sent in 0..500 {
            fixture
                .send("fleet.assign")
                .unwrap_or_else(|error| panic!("operator call {sent} refused: {error}"));
        }
        assert_eq!(
            fixture.refused("fleet.assign").state,
            QuotaState::ServerReserveHeld
        );
    }

    #[trace("FR-032-AC-13")]
    #[test]
    fn a_missing_or_expired_observation_uses_the_named_local_fallback() {
        let fixture = fixture();
        for expired in [false, true] {
            if expired {
                // A live observation governs first, then expires at its own reset.
                fixture.clock.0.store(NOW + HOUR, Ordering::SeqCst);
                fixture.observe(4000);
                let live = fixture
                    .gate
                    .admission(100, RequestClass::Background)
                    .expect("live evaluation");
                assert!(
                    live.explanation
                        .contains("Linear's server, 1750 of 5000 left")
                );
                fixture.clock.0.store(NOW + 2 * HOUR, Ordering::SeqCst);
            }
            for _ in 0..2025 {
                fixture
                    .send("flow.check")
                    .expect("background fallback share");
            }
            let held = fixture.refused("flow.check");
            assert_eq!(held.state, QuotaState::OperatorShareHeld);
            assert!(held.evidence.is_empty(), "no server number is invented");
            for _ in 0..225 {
                fixture.send("scope.set").expect("operator fallback share");
            }
            assert_eq!(
                fixture.refused("scope.set").state,
                QuotaState::LocalWindowHeld
            );
            let explained = fixture
                .gate
                .admission(100, RequestClass::Operator)
                .expect("fallback evaluation");
            assert!(!explained.admitted);
            for part in [
                "HELD for operator calls: the local fallback allocation of requests is used up",
                "there is no live server observation",
                "2250 used of 2250 on this host",
            ] {
                assert!(
                    explained.explanation.contains(part),
                    "missing {part:?} in {}",
                    explained.explanation
                );
            }
        }
    }

    #[trace("FR-032-AC-3")]
    #[test]
    fn only_a_request_reserved_after_an_observation_replaces_it() {
        let fixture = fixture();
        let remaining = |fixture: &Fixture| {
            fixture.gate.decision(100).expect("decision").evidence[0].effective_remaining
        };
        let early = fixture.send("fleet.assign").expect("early request");
        let overlapping = fixture.send("fleet.assign").expect("overlapping request");
        let answer = |remaining| headers(remaining, NOW + HOUR);

        fixture.clock.0.store(NOW + 10, Ordering::SeqCst);
        fixture
            .gate
            .observe(overlapping, 200, &answer(1000), None)
            .expect("answer");
        fixture.clock.0.store(NOW + 20, Ordering::SeqCst);
        fixture
            .gate
            .observe(early, 200, &answer(3000), None)
            .expect("late answer to an earlier request");
        assert_eq!(remaining(&fixture), Some(999), "one request was pending");

        for (at, value) in [(30, 4000), (50, 900)] {
            fixture.clock.0.store(NOW + at, Ordering::SeqCst);
            let next = fixture.send("fleet.assign").expect("later request");
            fixture.clock.0.store(NOW + at + 10, Ordering::SeqCst);
            fixture
                .gate
                .observe(next, 200, &answer(value), None)
                .expect("newest server number");
            assert_eq!(remaining(&fixture), Some(value));
        }
    }

    #[trace("FR-032-AC-15")]
    #[test]
    fn a_hold_ends_when_the_refill_clears_it_long_before_the_reset() {
        let fixture = fixture();
        let at = |time: i64| fixture.clock.0.store(time, Ordering::SeqCst);
        fixture.observe(250);
        // One request of 5,000 an hour refills in 720 ms; 501 of them in 360,720 ms.
        for (command, clears) in [("fleet.assign", 720), ("plan.controller", 360_720)] {
            at(NOW);
            let held = fixture
                .gate
                .admission(100, RequestClass::of(command))
                .expect("evaluation")
                .decision;
            assert_ne!(held.state, QuotaState::Available);
            assert_eq!(held.next_reevaluation_at, Some(NOW + clears), "{command}");
            at(NOW + clears - 1);
            fixture.refused(command);
        }
        // The stored clock never runs backwards, so use a fresh gate for admission.
        for (command, clears) in [("fleet.assign", 720), ("plan.controller", 360_720)] {
            let fixture = self::fixture();
            fixture.observe(250);
            fixture.clock.0.store(NOW + clears, Ordering::SeqCst);
            fixture
                .send(command)
                .unwrap_or_else(|error| panic!("{command} refused: {error}"));
            fixture.refused(command);
        }
    }

    #[trace("FR-032-AC-15")]
    #[test]
    fn refill_uses_the_observed_window_and_each_capacity_and_stops_at_the_capacity() {
        let effective = |fixture: &Fixture, dimension| {
            fixture
                .gate
                .decision(100)
                .expect("decision")
                .evidence
                .into_iter()
                .find(|evidence| evidence.dimension == Some(dimension))
                .and_then(|evidence| evidence.effective_remaining)
        };
        // Thirty minutes refill half of each capacity in an hour window, all in half an hour.
        for (window, requests, complexity) in
            [(HOUR, 3500, 4_000_000), (HOUR * 3 / 4, 4333, 5_000_000)]
        {
            let fixture = fixture();
            let mut answer = headers(1000, NOW + window);
            answer.insert("x-ratelimit-complexity-remaining", 1_000_000.into());
            fixture
                .gate
                .observe_headers(200, &answer, None)
                .expect("answer");
            fixture.clock.0.store(NOW + HOUR / 2, Ordering::SeqCst);
            assert_eq!(
                effective(&fixture, QuotaDimension::Requests),
                Some(requests)
            );
            assert_eq!(
                effective(&fixture, QuotaDimension::Complexity),
                Some(complexity)
            );
        }
        let fixture = fixture();
        fixture.observe(4900);
        fixture.send("fleet.assign").expect("one charge");
        fixture.clock.0.store(NOW + HOUR / 2, Ordering::SeqCst);
        assert_eq!(
            effective(&fixture, QuotaDimension::Requests),
            Some(4999),
            "the bucket holds 5,000 and one request is charged"
        );
    }

    #[trace("FR-032-AC-16")]
    #[test]
    fn unanswered_reservations_stop_charging_after_one_window() {
        let fixture = fixture();
        let unknown_cost = |command: &str| {
            let caller = RequestCaller {
                command: command.to_owned(),
                program: None,
                lane: None,
            };
            fixture.gate.reserve_evaluated_for(
                10_000,
                &caller,
                crate::request_runs::RequestLabel::of("", false),
                None,
            )
        };
        fixture.observe(5000);
        // 570 unknown costs of 10,000 bring 6,000,000 complexity down to its reserve.
        let mut unanswered = Vec::new();
        for _ in 0..570 {
            unanswered.push(unknown_cost("fleet.assign").expect("above the reserve"));
        }
        unknown_cost("fleet.assign").expect_err("the unanswered charges hold everyone");

        fixture.clock.0.store(NOW + HOUR, Ordering::SeqCst);
        fixture.observe(5000);
        unknown_cost("fleet.assign").expect_err("still charged for one whole window");

        fixture.clock.0.store(NOW + HOUR + 1, Ordering::SeqCst);
        unknown_cost("plan.controller").expect("the live answer gave the charges back");
        fixture.observe(5000);
        let charged = |fixture: &Fixture| {
            fixture
                .gate
                .decision(100)
                .expect("decision")
                .evidence
                .iter()
                .map(|evidence| evidence.outstanding_charge)
                .collect::<Vec<_>>()
        };
        assert_eq!(charged(&fixture), [Some(1), Some(10_000)]);

        let used = fixture.gate.status().expect("status").complexity_used;
        let late = unanswered.pop().expect("one retired reservation");
        let mut cost_only = HeaderMap::new();
        cost_only.insert("x-complexity", 5.into());
        fixture
            .gate
            .observe(late, 200, &cost_only, None)
            .expect("a retired completion is accepted");
        assert_eq!(charged(&fixture), [Some(1), Some(10_000)]);
        assert_eq!(fixture.gate.status().expect("status").complexity_used, used);
    }

    #[trace("FR-032-AC-16")]
    #[test]
    fn untimed_reservations_of_an_older_client_retire_by_local_generation() {
        let fixture = fixture();
        fixture.send("fleet.assign").expect("unanswered request");
        let db = rusqlite::Connection::open(fixture.directory.path().join("quota.sqlite"))
            .expect("fixture database");
        db.execute_batch(
            "BEGIN IMMEDIATE; UPDATE linear_shared_quota SET paired_writer=1;
             UPDATE linear_quota_reservations SET reserved_at=0;
             UPDATE linear_shared_quota SET paired_writer=0; COMMIT",
        )
        .expect("row of a client without the column");
        for (windows, rows) in [(1, 1), (2, 0)] {
            fixture
                .clock
                .0
                .store(NOW + windows * HOUR, Ordering::SeqCst);
            fixture.gate.status().expect("advance");
            let left: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM linear_quota_reservations",
                    [],
                    |row| row.get(0),
                )
                .expect("rows");
            assert_eq!(left, rows, "after {windows} windows");
        }
    }

    #[trace("FR-032-AC-2")]
    #[test]
    fn a_used_up_allocation_outranks_the_operator_share() {
        let fixture = fixture();
        // Requests reach the full 2,250; complexity stays between 2,430,000 and 2,700,000.
        for _ in 0..2250 {
            fixture
                .gate
                .reserve_evaluated(1100, None)
                .expect("operator fallback allocation");
        }
        let held = fixture.refused("plan.controller");
        assert_eq!(held.state, QuotaState::LocalWindowHeld);
        let blockers = held
            .blockers
            .iter()
            .map(|blocker| (blocker.state, blocker.dimension))
            .collect::<Vec<_>>();
        assert_eq!(
            blockers,
            [
                (QuotaState::LocalWindowHeld, Some(QuotaDimension::Requests)),
                (
                    QuotaState::OperatorShareHeld,
                    Some(QuotaDimension::Complexity)
                ),
            ]
        );
    }

    #[trace("FR-032-AC-14")]
    #[test]
    fn every_named_command_has_its_declared_class() {
        for command in [
            "fleet.assign",
            "scope",
            "scope.set",
            "scope.show",
            "lead.case-adopt",
            "review.gate",
            "review.stats",
            "review.approval",
            "coordinator.check",
            "fleet.status",
            "fleet.capacity",
            "lead.recover",
            "agents",
            "factory.view",
            "auth.status",
            "cache.requests",
        ] {
            assert_eq!(
                RequestClass::of(command),
                RequestClass::Operator,
                "{command}"
            );
        }
        for command in [
            "plan.controller",
            "plan.controller.fpc-timer",
            "flow",
            "flow.check",
            "review.post",
            "review.merge-ready",
            "cadence.run.queue-check",
            "coordinator.hook.refresh",
            "other",
            "a-new-command",
        ] {
            assert_eq!(
                RequestClass::of(command),
                RequestClass::Background,
                "{command}"
            );
        }
        for operator_share in [0.0, -0.1, 0.51, f64::NAN, f64::INFINITY] {
            let config = QuotaConfig {
                operator_share,
                ..QuotaConfig::default()
            };
            assert!(matches!(
                config.validate(),
                Err(Error::InvalidQuotaConfig { .. })
            ));
        }
    }
}
