// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Accepted-table fixtures plus real transactional owner routes, with synthetic original sources.
use super::*;
use ix_factory_contracts::{
    identity::SubjectRevision,
    operations::{cadence as j, measurement as m, release as r},
    permission::*,
    protected_effect::*,
    scope::OriginalEvidence,
};
use ix_trace_rs::trace;
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};

fn id(name: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "synthetic-source".into(),
        kind: "reference".into(),
        issued_id: name.into(),
    }
}
fn rev(name: &str) -> SubjectRevision {
    SubjectRevision {
        subject: id(name),
        revision: "1".into(),
    }
}
fn original(name: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: rev(name),
        bytes: name.as_bytes().to_vec(),
    }
}
fn clock(name: &str, deadline: u64, observed: u64) -> Clock {
    Clock {
        owner: id("clock-owner"),
        domain: "synthetic-domain".into(),
        instance: rev(name),
        policy: rev("clock-policy"),
        arming: id(name),
        deadline,
        observed,
    }
}
fn job() -> j::Declaration {
    j::Declaration {
        job: rev("job"),
        owner: id("actor"),
        hosts: vec![id("host")],
        interval: 100,
        deadline_bound: 20,
        claim_bound: 10,
        execution_bound: 30,
        retries: 1,
        receipt_kind: rev("service-receipt"),
        command: vec!["ix-board".into(), "retro".into(), "snapshot".into()],
    }
}
fn due() -> j::Due {
    j::Due {
        id: id("due"),
        schedule: job().job,
        control_revision: 1,
        period: id("period"),
        due_at: 100,
        clock: clock("due-timer", 120, 100),
        event: id("E244"),
        outbox: id("due-outbox"),
        cut: rev("due-cut"),
        prior: None,
    }
}
fn run() -> j::Run {
    j::Run {
        id: id("run"),
        claim: id("claim"),
        due: due(),
        declaration: job(),
        worker: id("actor"),
        start_clock: clock("start-timer", 110, 100),
        execution_clock: clock("execution-timer", 130, 100),
        attempt: 1,
    }
}
fn completion() -> j::Completion {
    j::Completion {
        run: id("run"),
        claim: id("claim"),
        outcome: j::RunOutcome::Succeeded,
        receipt: Some(original("service-completion")),
        receipt_kind: job().receipt_kind,
    }
}
fn job_record(state: j::State) -> j::Record {
    j::Record {
        declaration: job(),
        state,
        enabled: state != j::State::Disabled,
        control_revision: 1,
        dues: vec![due()],
        current_due: Some(id("due")),
        run: Some(run()),
        completions: vec![],
        deferral: Some(j::Deferral {
            due: id("due"),
            cause: j::DeferralCause::QueueHeld,
            retry: clock("retry", 115, 115),
        }),
        missed: vec![],
    }
}
fn series() -> m::Declaration {
    m::Declaration {
        job: job().job,
        series: rev("series"),
        owner: id("actor"),
        target: id("target"),
        producers: vec![id("actor")],
        required: vec![m::Source {
            source: id("source"),
            host: id("host"),
        }],
        labels: BTreeMap::from([("kind".into(), "capacity".into())]),
        period: id("period"),
        starts_at: 100,
        ends_at: 200,
        expires_at: 250,
        domain: "synthetic-domain".into(),
    }
}
fn sample() -> m::Sample {
    m::Sample {
        id: id("sample"),
        producer: id("actor"),
        source: series().required[0].clone(),
        period: id("period"),
        labels: series().labels,
        collected_at: Some(150),
        domain: "synthetic-domain".into(),
        payload: original("sample-payload"),
    }
}
fn measurement_claim() -> m::Claim {
    m::Claim {
        series: series().series,
        run: run(),
        original: original("M57-live-claim"),
    }
}
fn attempt() -> m::Attempt {
    let mut attempt = m::Attempt {
        id: id("publication-attempt"),
        series: series().series,
        period: id("period"),
        sealed_revision: 1,
        samples: vec![sample()],
        cut: rev("period"),
        payload: original("period"),
        target: series().target,
        expected_target_revision: 1,
        ordering: 100,
        collected_at: 150,
        expires_at: 250,
        coverage: m::Coverage::Complete,
        gaps: vec![],
    };
    attempt.payload.bytes = crate::measurement::rendered_payload(&attempt).unwrap();
    attempt
}
fn refresh_attempt_payload(attempt: &mut m::Attempt) {
    attempt.payload.source = attempt.cut.clone();
    attempt.payload.bytes = crate::measurement::rendered_payload(attempt).unwrap();
}
fn target() -> m::TargetReceipt {
    m::TargetReceipt {
        attempt: attempt(),
        receipt: original("target-original"),
        target_revision: 2,
        current_ordering: 100,
    }
}
fn target_slot() -> m::TargetSlot {
    m::TargetSlot {
        target: series().target,
        revision: 1,
        ordering: 100,
        current_attempt: None,
    }
}
fn journal() -> m::JournalReceipt {
    m::JournalReceipt {
        attempt: attempt().id,
        target_receipt: target().receipt,
        original: original("M55-original-journal-receipt"),
    }
}
fn measurement(state: m::State) -> m::Record {
    m::Record {
        declaration: series(),
        state,
        claim: Some(measurement_claim()),
        samples: vec![sample()],
        refused: vec![],
        sealed_revision: Some(1),
        sealed_cut: Some(rev("period")),
        coverage: Some(m::Coverage::Complete),
        gaps: vec![],
        attempt: if state == m::State::Publishing {
            Some(attempt())
        } else {
            None
        },
        publication: None,
        journal: None,
        annotations: vec![],
    }
}
fn candidate() -> r::Candidate {
    r::Candidate {
        revision: rev("release"),
        project: id("project"),
        reason: r::Reason::ProjectFinished,
        ticket: None,
        reason_evidence: vec![original("complete-project-inventory")],
        authors: vec![id("author")],
        executor: id("actor"),
        entries: vec![r::Entry {
            repository: id("repository"),
            commit: "a".repeat(40),
            tag: "v1.0.0".into(),
            dependencies: vec![],
            channels: vec![],
            pins: vec![],
        }],
    }
}
fn assessment() -> r::Assessment {
    r::Assessment {
        candidate: candidate(),
        assessor: id("assessor"),
        method: rev("required-assessment-method"),
        evidence: original("Quoin-result"),
        acceptance: original("independent-assessment-acceptance"),
        delivered: vec![r::DeliveredEntry {
            entry: candidate().entries[0].clone(),
            original: original("exact-merge-review-closure-cut"),
        }],
    }
}
fn authorization() -> r::Authorization {
    r::Authorization::Standing {
        candidate: candidate(),
        record: rev("standing-authority"),
        issuer: id("policy-issuer"),
        evaluator: id("evaluator"),
        valid_until: clock("authority-validity", 1000, 100).into(),
        reason_evidence: candidate().reason_evidence,
    }
}
fn binding() -> EffectBinding {
    EffectBinding {
        intent: rev("intent"),
        first_e160: id("E160"),
        attempt: id("protected-attempt"),
        case: id("case"),
        pre_revision: "1".into(),
        assignment_epoch: "1".into(),
        native_generation: id("generation"),
        provider: id("provider"),
        arguments: original("exact-release-arguments"),
        recovery_lookup: id("provider-lookup"),
        selected_transition: rev("release-transition"),
        evidence_cut: rev("release-cut"),
    }
}
fn dispatch() -> r::Dispatch {
    r::Dispatch {
        candidate: candidate().revision,
        index: 0,
        binding: binding(),
        claim: NativeClaimRead {
            original: original("native-claim"),
            binding: binding(),
            reservation: Some(rev("reservation")),
            admission: Some(rev("admission")),
            disposition: ClaimDisposition::Spent,
            clock: id("clock-owner"),
            claimed_at: Some(100),
            permission: Some(AuthorityRead {
                original: original("native-permission"),
                scope: case_scope(),
                selected_transition: rev("release-transition"),
                policy: rev("permission-policy"),
                disposition: AuthorityDisposition::Allowed,
                intent_max_ms: 100,
                grant_expires_at: 1000,
                readback_budget_ms: 30,
            }),
        },
        clock: clock("native-claim", 130, 100),
        executor: id("actor"),
        latest_tag: original("latest-tag"),
        prerequisite_pins: vec![],
    }
}
fn case_scope() -> ix_factory_contracts::scope::CaseAuthorityCut {
    ix_factory_contracts::scope::CaseAuthorityCut {
        program: rev("program"),
        case: id("case"),
        pre_revision: "1".into(),
        state: "Active".into(),
        assignment: rev("assignment"),
        assignment_epoch: "1".into(),
        role_assignment: id("role-assignment"),
        holder: id("actor"),
        native_session: id("session"),
        native_generation: id("generation"),
        grant: rev("grant"),
        adoption: original("E075"),
        declarations: ix_factory_contracts::scope::DeclarationBinding {
            role: rev("role"),
            task_kind: rev("task"),
            case_kind: rev("kind"),
            lifecycle: rev("lifecycle"),
            model: rev("model"),
        },
    }
}
fn provider() -> r::ProviderReceipt {
    r::ProviderReceipt {
        dispatch: dispatch(),
        entry: candidate().entries[0].clone(),
        outcome: ProviderOutcome::Applied,
        channels: vec![],
        pins: vec![],
        original: original("provider-tag-original"),
        observer: id("observer"),
    }
}
fn duty_request() -> r::DutyRequest {
    r::DutyRequest {
        key: id("original-duty-key"),
        opening: original("E508"),
        candidate: candidate(),
        deadline: Some(clock("original-duty-timer", 2000, 100)),
    }
}
fn release(state: r::State) -> r::Record {
    r::Record {
        candidate: candidate(),
        state,
        assessment: Some(assessment()),
        authorization: Some(authorization()),
        dispatch: Some(dispatch()),
        publications: vec![],
        confirmations: vec![],
        decisions: vec![],
        duty_request: duty_request(),
        duty: None,
        hold: if state == r::State::Held {
            Some(original("original-hold"))
        } else {
            None
        },
        terminal: None,
        observations: vec![],
    }
}
fn caps() -> BTreeSet<Capability> {
    [
        Capability::DeclareJob,
        Capability::ControlJob,
        Capability::Schedule,
        Capability::Work,
        Capability::Supervise,
        Capability::NativeHandle,
        Capability::DeclareSeries,
        Capability::Collect,
        Capability::PublishMeasurement,
        Capability::MeasurementClock,
        Capability::OpenRelease,
        Capability::FreezeRelease,
        Capability::AssessRelease,
        Capability::AuthorizeRelease,
        Capability::PublishRelease,
        Capability::ObserveRelease,
        Capability::WithdrawRelease,
    ]
    .into_iter()
    .collect()
}
fn command(action: Action, subject: &str) -> Command {
    Command {
        id: id("command"),
        subject: id(subject),
        revision: 1,
        actor: id("actor"),
        model: model(machine(&action)),
        original: original("canonical-occurrence"),
        action,
    }
}
fn qualified(c: &Command, facts: Vec<Fact>) -> Qualified {
    qualified_with_capabilities(c, facts, caps())
}
fn qualified_with_capabilities(
    c: &Command,
    facts: Vec<Fact>,
    capabilities: BTreeSet<Capability>,
) -> Qualified {
    let mut observations = vec![Observation {
        original: original("authority"),
        fact: Fact::Authority(
            Authority {
                principal: c.actor.clone(),
                subject: c.subject.clone(),
                revision: c.revision,
                capabilities,
                basis: AuthorityBasis::Native {
                    declaration: rev("actual-native-service"),
                    no_assignment: original("positive-no-assignment").into(),
                },
            }
            .into(),
        ),
    }];
    observations.extend(facts.into_iter().map(|fact| Observation {
        original: original("actual-owning-source"),
        fact,
    }));
    Qualified {
        cut: Readback {
            command: c.id.clone(),
            subject: c.subject.clone(),
            revision: c.revision,
            observations,
        },
    }
}
fn measurement_capability(action: &m::Action) -> Capability {
    match action {
        m::Action::Declare { .. } => Capability::DeclareSeries,
        m::Action::Start { .. }
        | m::Action::Collect { .. }
        | m::Action::Seal { .. }
        | m::Action::Finish { .. } => Capability::Collect,
        m::Action::Publish { .. }
        | m::Action::ObservePublication
        | m::Action::PublicationFailed { .. } => Capability::PublishMeasurement,
        m::Action::Expire => Capability::MeasurementClock,
        m::Action::Overdue => Capability::Schedule,
        m::Action::Annotate { event } => match event {
            m::Event::E244 | m::Event::E245 => Capability::Schedule,
            _ => Capability::Collect,
        },
    }
}

fn oracle(
    machine: &str,
    path: &str,
    raw: &[u8],
) -> crate::lead::declared_policy::operating_source::OperatingSource {
    use crate::lead::declared_policy::operating_source::{OperatingSource, test_machine_context};
    OperatingSource::parse(
        &SubjectRevision {
            subject: QualifiedRef {
                issuer: "agent-ix/ix-board".into(),
                kind: "state_machine".into(),
                issued_id: machine.into(),
            },
            revision: format!("{:x}", Sha256::digest(raw)),
        },
        raw,
        &test_machine_context(path),
        &quire_rs::semantic::RequiredSections::default(),
    )
    .unwrap()
}
fn job_state(s: &str) -> j::State {
    match s {
        "Scheduled" => j::State::Scheduled,
        "NotDue" => j::State::NotDue,
        "Due" => j::State::Due,
        "Claimed" => j::State::Claimed,
        "Running" => j::State::Running,
        "Succeeded" => j::State::Succeeded,
        "Failed" => j::State::Failed,
        "Deferred" => j::State::Deferred,
        "Overdue" => j::State::Overdue,
        "Disabled" => j::State::Disabled,
        _ => panic!("unknown source state {s}"),
    }
}
fn measurement_state(s: &str) -> m::State {
    match s {
        "Scheduled" => m::State::Scheduled,
        "Collecting" => m::State::Collecting,
        "Complete" => m::State::Complete,
        "Partial" => m::State::Partial,
        "Publishing" => m::State::Publishing,
        "Published" => m::State::Published,
        "Failed" => m::State::Failed,
        "Expired" => m::State::Expired,
        _ => panic!("unknown source state {s}"),
    }
}

#[test]
#[trace("FR-1693-AC-1", "FR-1693-AC-3")]
fn operating_m57_source_rows_select_exact_state_events_and_refusals() {
    let oracle = oracle(
        "M57",
        "spec/machines/M57-cadence-and-scheduled-execution.md",
        include_bytes!("../../../spec/machines/M57-cadence-and-scheduled-execution.md"),
    );
    let mut visited = BTreeSet::new();
    for (binding, row) in oracle.test_rows() {
        let n: u16 = binding
            .id
            .split('_')
            .nth(1)
            .unwrap()
            .trim_start_matches('T')
            .parse()
            .unwrap();
        let mut r = job_record(job_state(&row.from));
        let mut facts = vec![];
        let action = match n {
            1 | 2 | 3 | 29 => {
                let mut d = job();
                if n == 3 {
                    d.job.revision = "2".into()
                }
                if n == 2 {
                    d.execution_bound = 0
                }
                facts.push(Fact::Job(d.clone().into()));
                j::Action::Declare { declaration: d }
            }
            4 => {
                r.dues.clear();
                r.current_due = None;
                r.run = None;
                facts.push(Fact::Due(
                    j::DueEvaluation::Window {
                        due: due(),
                        previous_receipt: None,
                        observed: 100,
                    }
                    .into(),
                ));
                j::Action::EvaluateDue
            }
            5 => {
                facts.push(Fact::Due(
                    j::DueEvaluation::Unknown {
                        operation: id("evaluation"),
                        missing: rev("clock-read"),
                        failure: original("actual-failed-read"),
                    }
                    .into(),
                ));
                j::Action::EvaluateDue
            }
            6 | 7 | 11 => {
                let proposed = run();
                let mut sourced = proposed.clone();
                if n == 7 {
                    sourced.claim = id("competing-claim")
                } else {
                    r.run = None
                }
                facts.push(Fact::Run(sourced.into()));
                j::Action::Claim {
                    run: proposed.into(),
                }
            }
            8 => {
                let mut v = r.deferral.clone().unwrap();
                v.retry.observed = 100;
                facts.push(Fact::Deferral(v.into()));
                j::Action::Defer
            }
            9 => {
                facts.push(Fact::Deferral(r.deferral.clone().unwrap().into()));
                facts.push(Fact::Due(
                    j::DueEvaluation::Original {
                        due: due(),
                        publication: Some(original("original-outbox-ack")),
                    }
                    .into(),
                ));
                j::Action::RetryDue
            }
            10 | 22 => {
                if n == 22 {
                    let mut v = completion();
                    v.outcome = j::RunOutcome::Failed;
                    r.completions.push(v)
                }
                facts.push(Fact::Clock(clock("due-timer", 120, 120).into()));
                j::Action::Overdue
            }
            12 => {
                let mut d = due();
                d.id = id("successor");
                d.period = id("successor-period");
                d.event = id("successor-E244");
                d.outbox = id("successor-outbox");
                d.due_at = 200;
                d.clock = clock("next-period-timer", 220, 200);
                d.prior = Some(due().period);
                facts.push(Fact::Due(
                    j::DueEvaluation::Window {
                        due: d,
                        previous_receipt: None,
                        observed: 200,
                    }
                    .into(),
                ));
                j::Action::SuccessorDue
            }
            13 => {
                facts.push(Fact::Run(run().into()));
                j::Action::Start {
                    run: id("run"),
                    claim: id("claim"),
                }
            }
            14 | 18 | 19 => {
                if row.to == "Disabled" {
                    r.enabled = false
                }
                let mut timer = if n == 14 {
                    run().start_clock
                } else {
                    run().execution_clock
                };
                timer.observed = timer.deadline;
                facts.push(Fact::Supervisor(
                    j::Loss {
                        run: id("run"),
                        claim: id("claim"),
                        state: if n == 19 {
                            j::WorkerState::Unknown
                        } else {
                            j::WorkerState::Gone
                        },
                        clock: timer,
                    }
                    .into(),
                ));
                j::Action::Lost
            }
            15 | 16 | 17 => {
                let mut v = completion();
                if n == 16 {
                    v.receipt = None
                }
                if n == 17 {
                    v.outcome = j::RunOutcome::Failed
                }
                facts.push(Fact::Completion(v.clone().into()));
                j::Action::Finish { completion: v }
            }
            20 => {
                if binding.event.ends_with("E246") {
                    j::Action::Start {
                        run: id("run"),
                        claim: id("claim"),
                    }
                } else {
                    r.completions.push(completion());
                    j::Action::Finish {
                        completion: completion(),
                    }
                }
            }
            28 => {
                r.completions.push(completion());
                j::Action::Finish {
                    completion: completion(),
                }
            }
            21 => {
                if binding.event.ends_with("E246") {
                    j::Action::Start {
                        run: id("wrong-run"),
                        claim: id("claim"),
                    }
                } else {
                    let mut v = completion();
                    v.run = id("wrong-run");
                    j::Action::Finish { completion: v }
                }
            }
            23 | 25 | 27 => j::Action::Control { enabled: false },
            24 => j::Action::Control { enabled: true },
            26 => {
                r.run = None;
                facts.push(Fact::Due(
                    j::DueEvaluation::Original {
                        due: due(),
                        publication: None,
                    }
                    .into(),
                ));
                j::Action::RecoverDue
            }
            30 | 31 => {
                r.enabled = row.to != "Disabled";
                if row.to == "NotDue" {
                    r.run.as_mut().unwrap().attempt = 2
                }
                j::Action::ProjectCompletion
            }
            _ => panic!("unhandled source row {}", binding.id),
        };
        let mut c = command(Action::Cadence(action.into()), "job");
        if n == 28 {
            c.actor = id("scheduler");
        }
        let mut q = qualified(&c, facts);
        if n == 25 {
            if let Fact::Authority(a) = &mut q.cut.observations[0].fact {
                a.capabilities.remove(&Capability::ControlJob);
            }
        }
        let expected_evidence = q
            .cut
            .observations
            .iter()
            .map(|observation| observation.original.clone())
            .collect::<Vec<_>>();
        let d = transition::select(&c, if n == 1 || n == 2 { None } else { Some(&r) }, &q)
            .unwrap_or_else(|e| panic!("{}: {e:?}", binding.id));
        assert_eq!(d.row, format!("M57-T{n:02}"), "{} row", binding.id);
        assert_eq!(
            d.evidence, expected_evidence,
            "{} original evidence",
            binding.id
        );
        let state = match &d.next {
            Some(Record::Cadence(v)) => format!("{:?}", v.state),
            None => "Scheduled".into(),
            _ => panic!("wrong machine"),
        };
        assert_eq!(state, row.to, "{} state", binding.id);
        assert_eq!(
            d.publications
                .iter()
                .map(|e| e.kind.as_str())
                .collect::<Vec<_>>(),
            binding
                .emitted_events
                .iter()
                .map(|e| e.rsplit('/').next().unwrap())
                .collect::<Vec<_>>(),
            "{} canonical events",
            binding.id
        );
        assert!(
            d.effects.is_empty(),
            "no provider invocation in {}",
            binding.id
        );
        assert_eq!(
            d.refusal,
            match n {
                2 => Some(Refusal::InvalidDeclaration),
                5 | 19 => Some(Refusal::UnknownEvidence),
                7 => Some(Refusal::AlreadyClaimed),
                21 => Some(Refusal::StaleRun),
                25 => Some(Refusal::Unauthorized),
                29 => Some(Refusal::StaleRevision),
                _ => None,
            },
            "{} refusal",
            binding.id
        );
        visited.insert(binding.id.clone());
    }
    assert_eq!(visited.len(), 81, "every normalized M57 row is selected");
}

#[test]
#[trace("FR-1695-AC-1", "FR-1695-AC-2", "FR-1695-AC-3")]
fn operating_m64_source_rows_select_exact_state_events_and_refusals() {
    let oracle = oracle(
        "M64",
        "spec/machines/M64-measurement-and-publishing.md",
        include_bytes!("../../../spec/machines/M64-measurement-and-publishing.md"),
    );
    let mut visited = BTreeSet::new();
    for (binding, row) in oracle.test_rows() {
        let n: u16 = binding
            .id
            .split('_')
            .nth(1)
            .unwrap()
            .trim_start_matches('T')
            .parse()
            .unwrap();
        if n == 24 {
            let r = measurement(measurement_state(&row.from));
            let c = command(
                Action::Measurement(
                    m::Action::Annotate {
                        event: m::Event::E244,
                    }
                    .into(),
                ),
                "period",
            );
            let q = qualified(&c, vec![]);
            let expected_evidence = q
                .cut
                .observations
                .iter()
                .map(|observation| observation.original.clone())
                .collect::<Vec<_>>();
            let original = crate::measurement::select(&c, Some(&r), &q).unwrap();
            assert_eq!(
                original.evidence, expected_evidence,
                "{} original evidence",
                binding.id
            );
            let mut s =
                store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
            s.connection
                .execute(
                    "INSERT INTO operating_current VALUES(?1,?2,?3)",
                    rusqlite::params![
                        serde_json::to_vec(&c.subject).unwrap(),
                        original.revision,
                        serde_json::to_vec(original.next.as_ref().unwrap()).unwrap()
                    ],
                )
                .unwrap();
            s.connection
                .execute(
                    "INSERT INTO operating_commands VALUES(?1,?2,?3)",
                    rusqlite::params![
                        serde_json::to_vec(&c.id).unwrap(),
                        serde_json::to_vec(&c).unwrap(),
                        serde_json::to_vec(&original).unwrap()
                    ],
                )
                .unwrap();
            s.connection
                .execute(
                    "INSERT INTO operating_inputs VALUES(?1,?2,?3)",
                    rusqlite::params![
                        store::original_key(&c).unwrap(),
                        store::logical_input(&c).unwrap(),
                        serde_json::to_vec(&original).unwrap()
                    ],
                )
                .unwrap();
            assert_eq!(s.execute(&c, &mut ports::Closed).unwrap(), original);
            let mut delivery = c.clone();
            delivery.id = id("redelivery-wrapper");
            delivery.revision = original.revision;
            assert_eq!(s.execute(&delivery, &mut ports::Closed).unwrap(), original);
            assert_eq!(row.from, row.to);
            assert!(s.outbox().unwrap().is_empty());
            assert!(s.effects().unwrap().is_empty());
            let (_, Record::Measurement(after)) = s.read(&c.subject).unwrap().unwrap() else {
                panic!("wrong owner")
            };
            assert_eq!(format!("{:?}", after.state), row.to);
            visited.insert(binding.id.clone());
            continue;
        }
        let event: Option<m::Event> =
            binding.event.rsplit('/').next().and_then(|event| {
                serde_json::from_str(&format!("\"{}\"", event.to_lowercase())).ok()
            });
        let mut r = measurement(measurement_state(&row.from));
        let mut facts = vec![];
        let action = match n {
            1 => {
                facts.push(Fact::Series(series().into()));
                m::Action::Declare {
                    declaration: series(),
                }
            }
            2 | 3 | 21 => {
                facts.push(Fact::MeasurementClaim(measurement_claim().into()));
                m::Action::Start {
                    event: event.unwrap(),
                }
            }
            4 | 5 | 6 => {
                r.samples.clear();
                let mut s = sample();
                if n == 5 {
                    s.labels.insert("wrong".into(), "label".into());
                }
                if n == 6 {
                    s.collected_at = None;
                }
                facts.push(Fact::Sample(s.clone().into()));
                m::Action::Collect {
                    event: event.unwrap(),
                    sample: s,
                }
            }
            7 | 8 => {
                r.sealed_revision = None;
                if n == 8 {
                    r.samples.clear()
                }
                facts.push(Fact::MeasurementClaim(measurement_claim().into()));
                m::Action::Seal {
                    event: event.unwrap(),
                }
            }
            9 | 10 => {
                r.sealed_revision = None;
                // This accepted row is the real empty-source case. Construct its
                // missing required sample from the case identity, independent of
                // the expected output state.
                if matches!(
                    binding.id.as_str(),
                    "M64_T10_E247_actor_3_62" | "M64_T10_E482_actor_3_64"
                ) {
                    r.samples.clear();
                }
                facts.push(Fact::MeasurementClaim(measurement_claim().into()));
                m::Action::Finish {
                    outcome: if n == 9 {
                        m::Finish::Failed
                    } else {
                        m::Finish::Succeeded
                    },
                }
            }
            11 => m::Action::Overdue,
            12 | 13 => {
                let mut a = attempt();
                facts.push(Fact::MeasurementSlot(target_slot().into()));
                if n == 13 {
                    r.coverage = Some(m::Coverage::Partial);
                    r.gaps = series().required;
                    a.coverage = m::Coverage::Partial;
                    a.gaps = r.gaps.clone();
                    refresh_attempt_payload(&mut a);
                }
                m::Action::Publish { attempt: a }
            }
            14 => {
                facts.push(Fact::MeasurementTarget(target().into()));
                facts.push(Fact::Journal(journal().into()));
                m::Action::ObservePublication
            }
            15 | 16 => m::Action::PublicationFailed {
                outcome: if n == 15 {
                    m::Failure::Certain
                } else {
                    m::Failure::Uncertain
                },
            },
            17 | 18 | 19 => {
                facts.push(Fact::Clock(clock("series-expiry", 250, 250).into()));
                m::Action::Expire
            }
            20 => m::Action::Annotate {
                event: event.unwrap(),
            },
            22 => {
                let mut claim = measurement_claim();
                claim.run.id = id("second-live-run");
                claim.run.claim = id("second-claim");
                facts.push(Fact::MeasurementClaim(claim.into()));
                m::Action::Start {
                    event: event.unwrap(),
                }
            }
            23 => m::Action::ObservePublication,
            25 => {
                facts.push(Fact::MeasurementClaim(measurement_claim().into()));
                m::Action::Finish {
                    outcome: m::Finish::Cancelled,
                }
            }
            26 => m::Action::PublicationFailed {
                outcome: m::Failure::Interrupted,
            },
            _ => panic!("unhandled {}", binding.id),
        };
        let c = command(Action::Measurement(action.into()), "period");
        let capability = if n == 23 {
            Capability::NativeHandle
        } else {
            measurement_capability(match &c.action {
            Action::Measurement(action) => action.as_ref(),
            _ => unreachable!(),
            })
        };
        let q = qualified_with_capabilities(&c, facts, [capability].into_iter().collect());
        let expected_evidence = q
            .cut
            .observations
            .iter()
            .map(|observation| observation.original.clone())
            .collect::<Vec<_>>();
        let d = crate::measurement::select(&c, if n == 1 { None } else { Some(&r) }, &q)
            .unwrap_or_else(|e| panic!("{}: {e:?}", binding.id));
        assert_eq!(d.row, format!("M64-T{n:02}"), "{} row", binding.id);
        assert_eq!(
            d.evidence, expected_evidence,
            "{} original evidence",
            binding.id
        );
        let state = match &d.next {
            Some(Record::Measurement(v)) => format!("{:?}", v.state),
            _ => panic!("wrong machine"),
        };
        assert_eq!(state, row.to, "{} state", binding.id);
        assert_eq!(
            d.publications
                .iter()
                .map(|e| e.kind.as_str())
                .collect::<Vec<_>>(),
            binding
                .emitted_events
                .iter()
                .map(|e| e.rsplit('/').next().unwrap())
                .collect::<Vec<_>>(),
            "{} canonical events",
            binding.id
        );
        let expected = match n {
            5 => Some(Refusal::WrongScope),
            22 => Some(Refusal::AlreadyClaimed),
            23 => Some(Refusal::Terminal),
            _ => None,
        };
        assert_eq!(d.refusal, expected, "{} refusal", binding.id);
        match n {
            12 | 13 => {
                let [Effect::PublishMeasurement { attempt: published }] = d.effects.as_slice()
                else {
                    panic!("{} publication effect shape", binding.id)
                };
                assert_eq!(published.series, series().series, "{} series", binding.id);
                assert_eq!(published.period, series().period, "{} period", binding.id);
                assert_eq!(published.target, series().target, "{} target", binding.id);
                assert_eq!(published.samples, vec![sample()], "{} samples", binding.id);
                assert_eq!(
                    published.coverage,
                    if n == 13 {
                        m::Coverage::Partial
                    } else {
                        m::Coverage::Complete
                    },
                    "{} coverage",
                    binding.id
                );
                assert_eq!(
                    published.gaps,
                    if n == 13 {
                        series().required
                    } else {
                        vec![]
                    },
                    "{} gaps",
                    binding.id
                );
            }
            16 | 26 => assert_eq!(
                d.effects,
                vec![Effect::Reconcile {
                    attempt: attempt().id
                }]
            ),
            _ => assert!(d.effects.is_empty(), "{} unexpected effect", binding.id),
        }
        visited.insert(binding.id.clone());
    }
    assert_eq!(
        visited.len(),
        106,
        "all actual rows include eight exact replay rows through the durable journal"
    );
}

fn release_state(s: &str) -> r::State {
    match s {
        "Open" => r::State::Open,
        "GatheringEvidence" => r::State::GatheringEvidence,
        "Accepted" => r::State::Accepted,
        "Held" => r::State::Held,
        "Authorized" => r::State::Authorized,
        "Publishing" => r::State::Publishing,
        "Published" => r::State::Published,
        "Confirmed" => r::State::Confirmed,
        "Withdrawn" => r::State::Withdrawn,
        _ => panic!("unknown state {s}"),
    }
}
fn add_entry(r: &mut r::Record) {
    let mut entry = r.candidate.entries[0].clone();
    entry.repository = id("second-repository");
    entry.dependencies = vec![0];
    r.candidate.entries.push(entry)
}
fn owner_order(c: &r::Candidate) -> r::Authorization {
    r::Authorization::OwnerOrder {
        candidate: c.clone(),
        owner: id("owner"),
        escalation: original("exact-M23-escalation"),
        decision: original("exact-M23-E110"),
    }
}

#[test]
#[trace(
    "FR-1628-AC-1",
    "FR-1628-AC-2",
    "FR-1628-AC-3",
    "FR-1628-AC-4",
    "FR-1628-AC-5",
    "FR-1628-AC-6",
    "FR-1628-AC-7"
)]
fn operating_m74_all_typed_edges_keep_exact_candidate_and_effect_custody() {
    use crate::lead::declared_policy::operating_source::test_machine_context;
    let raw = include_str!("../../../spec/machines/machine_m74.md");
    let extracted = quire_rs::extract_semantic(
        raw,
        &test_machine_context("spec/machines/machine_m74.md"),
        &quire_rs::semantic::RequiredSections::default(),
    );
    assert!(
        extracted.diagnostics.is_empty(),
        "{:?}",
        extracted.diagnostics
    );
    let bindings: ix_factory_contracts::machine::MachineOperatingContract = serde_json::from_value(
        extracted
            .record
            .unwrap()
            .get("operating_contract")
            .unwrap()
            .clone(),
    )
    .unwrap();
    let model = extracted.model.unwrap();
    let rows = model.transitions.unwrap();
    assert_eq!(rows.len(), 67);
    assert_eq!(bindings.transitions.len(), 43);
    let mut visited = BTreeSet::new();
    for row in rows {
        let operation = row.trigger.as_str();
        let binding = bindings
            .transitions
            .iter()
            .find(|binding| binding.operation == operation)
            .unwrap();
        if operation == "m74_refuse_overlap" {
            continue;
        }
        let mut r = release(if row.from == "Unopened" {
            r::State::Open
        } else {
            release_state(&row.from)
        });
        let mut facts = vec![];
        let mut actor = id("actor");
        let mut expected_refusal = None;
        let action = match operation {
            "m74_open_finished" | "m74_open_early" | "m74_refuse_reason" => {
                let mut v = candidate();
                if operation == "m74_open_early" {
                    v.reason = r::Reason::SecurityFix;
                    v.ticket = Some(id("security-ticket"));
                }
                if operation == "m74_refuse_reason" {
                    v.reason_evidence.clear();
                    expected_refusal = Some(Refusal::InvalidDeclaration);
                }
                facts.push(Fact::Candidate(v.clone().into()));
                let mut duty = duty_request();
                duty.candidate = v.clone();
                r::Action::Open {
                    candidate: v,
                    duty: duty.into(),
                }
            }
            "m74_bind_evidence" => {
                r.dispatch = None;
                facts.push(Fact::Candidate(r.candidate.clone().into()));
                r::Action::Freeze {
                    candidate: r.candidate.clone(),
                }
            }
            "m74_observe_merge" | "m74_observe_closure" => r::Action::ObserveSource,
            "m74_accept" | "m74_refuse_acceptance" => {
                let mut a = assessment();
                actor = a.assessor.clone();
                if operation == "m74_refuse_acceptance" {
                    a.assessor = id("author");
                    actor = a.assessor.clone();
                    expected_refusal = Some(Refusal::NotIndependent);
                }
                facts.push(Fact::Assessment(a.into()));
                r::Action::Assess
            }
            "m74_hold_assessment" | "m74_hold_release" => r::Action::Hold,
            "m74_authorize"
            | "m74_authorize_owner"
            | "m74_reauthorize"
            | "m74_reauthorize_owner"
            | "m74_reauthorize_settled"
            | "m74_reauthorize_settled_owner" => {
                r.dispatch = None;
                if operation.contains("settled") {
                    r.publications.push(provider())
                }
                if r.state == r::State::Held {
                    facts.push(Fact::ReleaseResume(
                        r::Resume {
                            candidate: r.candidate.revision.clone(),
                            hold: r.hold.clone().unwrap(),
                            clearance: original("actual-hold-clearance"),
                        }
                        .into(),
                    ));
                }
                facts.push(Fact::ReleaseAuthority(
                    if operation.ends_with("owner") {
                        owner_order(&r.candidate)
                    } else {
                        authorization()
                    }
                    .into(),
                ));
                facts.push(Fact::Assessment(r.assessment.clone().unwrap().into()));
                r::Action::Authorize
            }
            "m74_request_owner_order" | "m74_request_held_owner_order" => {
                r.candidate.reason = r::Reason::OwnerOrdered;
                r.candidate.ticket = Some(id("real-reason-ticket"));
                facts.push(Fact::DecisionRoute(
                    r::DecisionRoute {
                        candidate: r.candidate.revision.clone(),
                        ticket: id("real-reason-ticket"),
                        absence: original("complete-current-order-absence"),
                        route: rev("qualified-M23-route"),
                        request: id("one-order-request"),
                    }
                    .into(),
                ));
                r::Action::RequestOrder
            }
            "m74_hold_owner_admission" => {
                expected_refusal = Some(Refusal::UnknownEvidence);
                r::Action::RequestOrder
            }
            "m74_record_dispatch" => {
                r.dispatch = None;
                facts.push(Fact::ReleaseAuthority(authorization().into()));
                facts.push(Fact::ReleaseClaim(dispatch().into()));
                facts.push(Fact::Assessment(assessment().into()));
                r::Action::ObserveClaim
            }
            "m74_refuse_dispatch" => {
                let mut d = dispatch();
                d.executor = id("wrong-lane");
                facts.push(Fact::ReleaseClaim(d.into()));
                expected_refusal = Some(Refusal::WrongScope);
                r::Action::ObserveDispatch
            }
            "m74_complete_entry"
            | "m74_record_published"
            | "m74_retain_publication_pending_pins"
            | "m74_retain_held_publication"
            | "m74_advance_after_pin_readback"
            | "m74_finish_after_pin_readback" => {
                if operation == "m74_complete_entry"
                    || operation == "m74_advance_after_pin_readback"
                {
                    add_entry(&mut r)
                }
                let mut p = provider();
                if operation == "m74_retain_publication_pending_pins" {
                    r.candidate.entries[0].pins = vec![rev("required-pin")];
                    p.entry = r.candidate.entries[0].clone();
                }
                facts.push(Fact::ReleaseProvider(p.into()));
                if operation.contains("pin_readback") {
                    r::Action::ObservePins
                } else {
                    r::Action::ObservePublication
                }
            }
            "m74_record_uncertainty" | "m74_retain_held_uncertainty" => {
                facts.push(Fact::ReleaseClaim(dispatch().into()));
                facts.push(Fact::Clock(dispatch().clock.into()));
                r::Action::Uncertain
            }
            "m74_read_applied" | "m74_read_held_applied" => {
                facts.push(Fact::ReleaseProvider(provider().into()));
                r::Action::Reconcile
            }
            "m74_read_no_effect" => {
                let mut p = provider();
                p.outcome = ProviderOutcome::Absent;
                facts.push(Fact::ReleaseProvider(p.into()));
                r::Action::Reconcile
            }
            "m74_hold_provider_refusal" => {
                facts.push(Fact::ReleaseClaim(dispatch().into()));
                r::Action::Refused
            }
            "m74_record_confirmation" | "m74_confirm_release" | "m74_record_wrong_publication" => {
                if operation == "m74_record_confirmation" {
                    add_entry(&mut r)
                }
                r.publications.push(provider());
                let mut p = provider();
                actor = p.observer.clone();
                p.original = original(&format!("provider-observation-{operation}"));
                if operation == "m74_record_wrong_publication" {
                    p.entry.commit = "b".repeat(40);
                    expected_refusal = Some(Refusal::WrongScope);
                }
                facts.push(Fact::ReleaseProvider(p.into()));
                r::Action::Confirm
            }
            "m74_withdraw_prepublication" => {
                r.dispatch = None;
                facts.push(Fact::Candidate(r.candidate.clone().into()));
                facts.push(Fact::ReleaseAbsence(
                    r::Absence {
                        candidate: r.candidate.revision.clone(),
                        entries: r.candidate.entries.clone(),
                        original: original("complete-provider-no-effect-readback"),
                    }
                    .into(),
                ));
                r::Action::Withdraw
            }
            "m74_refuse_partial_withdrawal" => {
                r.publications.push(provider());
                expected_refusal = Some(Refusal::UnsettledCustody);
                r::Action::Withdraw
            }
            "m74_observe_submission"
            | "m74_observe_review"
            | "m74_observe_listing"
            | "m74_observe_catalogue_status" => r::Action::ObservePlugin,
            _ => panic!("unhandled accepted operation {operation}"),
        };
        let mut c = command(Action::Release(action.into()), "release");
        c.actor = actor;
        if let Action::Release(action) = &mut c.action
            && let r::Action::Open { duty, .. } = action.as_mut()
        {
            duty.opening = c.original.clone();
        }
        let q = qualified(&c, facts);
        let d = crate::release::select(
            &c,
            if row.from == "Unopened" {
                None
            } else {
                Some(&r)
            },
            &q,
        )
        .unwrap_or_else(|e| panic!("{operation} {}: {e:?}", row.from));
        let state = match &d.next {
            Some(Record::Release(v)) => format!("{:?}", v.state),
            None => "Unopened".into(),
            _ => panic!("wrong machine"),
        };
        assert_eq!(state, row.to, "{operation} {}", row.from);
        assert_eq!(d.refusal, expected_refusal, "{operation} refusal");
        assert!(
            d.publications.is_empty(),
            "original M74 inputs must not be reissued by {operation}"
        );
        assert!(binding.emitted_events.is_empty());
        assert_eq!(
            d.evidence,
            q.evidence(),
            "{operation} original source attribution"
        );
        match operation {
            "m74_refuse_dispatch" | "m74_record_wrong_publication" => {
                assert!(matches!(d.effects.as_slice(), [Effect::Divergence { .. }]))
            }
            "m74_request_owner_order" | "m74_request_held_owner_order" => assert!(matches!(
                d.effects.as_slice(),
                [Effect::OwnerDecision { .. }]
            )),
            "m74_record_uncertainty" | "m74_retain_held_uncertainty" => {
                assert!(matches!(d.effects.as_slice(), [Effect::Reconcile { .. }]))
            }
            "m74_confirm_release" | "m74_withdraw_prepublication" => {
                assert!(matches!(d.effects.as_slice(), [Effect::SettleDuty { .. }]))
            }
            "m74_open_finished" | "m74_open_early" => {
                assert!(matches!(d.effects.as_slice(), [Effect::ReleaseDuty { .. }]))
            }
            "m74_authorize"
            | "m74_authorize_owner"
            | "m74_reauthorize"
            | "m74_reauthorize_owner"
            | "m74_complete_entry"
            | "m74_advance_after_pin_readback" => assert!(matches!(
                d.effects.as_slice(),
                [Effect::ReleaseOperation { .. }]
            )),
            "m74_read_no_effect" if row.from != "Held" => assert!(matches!(
                d.effects.as_slice(),
                [Effect::ReleaseOperation { .. }]
            )),
            _ => assert!(d.effects.is_empty(), "unexpected effect for {operation}"),
        }
        visited.insert((row.from.clone(), row.trigger.clone(), row.to.clone()));
    }
    assert_eq!(
        visited.len(),
        66,
        "the protected overlap-index refusal edge is verified through the durable writer"
    );
}

#[derive(Default)]
struct Sources {
    inputs: BTreeMap<QualifiedRef, Command>,
    cuts: BTreeMap<QualifiedRef, Readback>,
    captured: BTreeMap<QualifiedRef, (Command, Readback)>,
    recoveries: BTreeMap<QualifiedRef, Recovery>,
    domain: Option<SourcePermissionDomain>,
    registered: Option<OriginalPermissionDisposition>,
    pending: Option<OriginalGroupPermissionDisposition>,
    pend_calls: usize,
    register_calls: usize,
    lose_pend: bool,
    tamper: bool,
    changed: bool,
}
impl Sources {
    fn allow(&mut self, c: &Command, facts: Vec<Fact>) {
        self.inputs.insert(c.id.clone(), c.clone());
        let mut cut = qualified(c, facts).cut;
        for (index, o) in cut.observations.iter_mut().enumerate() {
            o.original = OriginalEvidence {
                source: rev(&format!("source-{index}")),
                bytes: serde_json::to_vec(&(&cut.subject, cut.revision, &o.fact)).unwrap(),
            };
        }
        self.captured.insert(c.id.clone(), (c.clone(), cut.clone()));
        self.cuts.insert(c.id.clone(), cut);
    }
}
fn unavailable() -> ContractError {
    failure(ErrorCode::Unavailable, "synthetic unavailable")
}
impl ports::Owners for Sources {
    fn input(&mut self, c: &Command) -> Result<(), ContractError> {
        if self.inputs.get(&c.id) == Some(c) {
            Ok(())
        } else {
            Err(failure(
                ErrorCode::Unauthorized,
                "unknown synthetic source occurrence",
            ))
        }
    }
    fn read(&mut self, c: &Command) -> Result<Readback, ContractError> {
        let mut cut = self.cuts.get(&c.id).cloned().ok_or_else(unavailable)?;
        if self.tamper {
            if let Fact::Authority(a) = &mut cut.observations[0].fact {
                a.principal = id("tampered-principal");
            }
        }
        Ok(cut)
    }
    fn authenticate(&mut self, c: &Command, o: &Observation) -> Result<(), ContractError> {
        if self
            .cuts
            .get(&c.id)
            .is_some_and(|cut| cut.observations.contains(o))
        {
            Ok(())
        } else {
            Err(failure(
                ErrorCode::Unauthorized,
                "source bytes do not decode to this fact",
            ))
        }
    }
    fn revalidate(&mut self, _: &Command, _: &Readback) -> Result<(), ContractError> {
        if self.changed {
            Err(failure(
                ErrorCode::MismatchedPins,
                "source cut changed before commit",
            ))
        } else {
            Ok(())
        }
    }
    fn recover(
        &mut self,
        r: &Recovery,
        c: &Command,
        cut: &Readback,
    ) -> Result<OriginalEvidence, ContractError> {
        if self.recoveries.get(&r.id) != Some(r)
            || self.captured.get(&c.id) != Some(&(c.clone(), cut.clone()))
            || r.operation != c.id
            || r.subject != c.subject
        {
            return Err(failure(
                ErrorCode::Unauthorized,
                "current handling or captured original source write is unqualified",
            ));
        }
        Ok(OriginalEvidence {
            source: rev("current-native-handling-authorization"),
            bytes: serde_json::to_vec(r).unwrap(),
        })
    }
    fn domain(
        &mut self,
        source: &SubjectRevision,
    ) -> Result<Option<SourcePermissionDomain>, ContractError> {
        if self.domain.as_ref().is_some_and(|d| &d.source != source) {
            return Err(unavailable());
        }
        Ok(self.domain.clone())
    }
    fn register(&mut self, request: &SourcePermissionRegistration) -> Result<(), ContractError> {
        self.register_calls += 1;
        self.registered = Some(OriginalPermissionDisposition {
            operation: request.operation.clone(),
            request_bytes: ix_factory_contracts::codec::encode(request)?,
            native_commit: rev("native-registration-CAS"),
            audit: original("native-registration-audit"),
            status: PermissionStatus::Valid,
            key: request.key.clone(),
        });
        Ok(())
    }
    fn registration(
        &mut self,
        request: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError> {
        self.registered
            .as_ref()
            .filter(|r| r.operation == request.operation && r.key == request.key)
            .cloned()
            .ok_or_else(|| failure(ErrorCode::NoRecord, "verified absent original registration"))
    }
    fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        self.pend_calls += 1;
        self.pending = Some(OriginalGroupPermissionDisposition {
            operation: request.operation.clone(),
            request_bytes: ix_factory_contracts::codec::encode(request)?,
            domain: request.domain.clone(),
            members: self.registered.iter().map(|r| r.key.clone()).collect(),
            fence: original("native-no-future-enrollment-fence"),
            native_commit: rev("native-group-CAS"),
            audit: original("native-pend-audit"),
        });
        if self.lose_pend {
            self.lose_pend = false;
            Err(unavailable())
        } else {
            Ok(())
        }
    }
    fn original_pend(
        &mut self,
        request: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        self.pending
            .as_ref()
            .filter(|r| r.operation == request.operation && r.domain == request.domain)
            .cloned()
            .ok_or_else(|| {
                failure(
                    ErrorCode::NoRecord,
                    "verified absent original group operation",
                )
            })
    }
}
fn named(mut c: Command, name: &str, revision: u64) -> Command {
    c.id = id(name);
    c.original = original(name);
    c.revision = revision;
    c
}
fn apply(s: &mut store::Store, p: &mut Sources, c: &Command, facts: Vec<Fact>) -> Decision {
    p.allow(c, facts);
    s.execute(c, p).unwrap_or_else(|error| panic!("{}: {error:?}", c.id.issued_id))
}

#[test]
#[trace("FR-1693-AC-2", "FR-1693-AC-3", "FR-1693-AC-5")]
fn operating_cadence_due_claim_disable_completion_and_original_outbox_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut s = store::Store::open(&path).unwrap();
    let mut p = Sources::default();
    let declare = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "declare",
        0,
    );
    let d = apply(&mut s, &mut p, &declare, vec![Fact::Job(job().into())]);
    assert_eq!(d.row, "M57-T01");
    let evaluate = named(
        command(Action::Cadence(j::Action::EvaluateDue.into()), "job"),
        "evaluate",
        1,
    );
    let d = apply(
        &mut s,
        &mut p,
        &evaluate,
        vec![Fact::Due(
            j::DueEvaluation::Window {
                due: due(),
                previous_receipt: None,
                observed: 100,
            }
            .into(),
        )],
    );
    assert_eq!(d.row, "M57-T04");
    let outbox = s.outbox().unwrap();
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].id, due().event);
    let claim = named(
        command(
            Action::Cadence(j::Action::Claim { run: run().into() }.into()),
            "job",
        ),
        "claim",
        2,
    );
    let d = apply(&mut s, &mut p, &claim, vec![Fact::Run(run().into())]);
    assert_eq!(d.row, "M57-T06");
    let disable = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "disable",
        d.revision,
    );
    let d = apply(&mut s, &mut p, &disable, vec![]);
    let Some(Record::Cadence(r)) = &d.next else {
        panic!("wrong owner")
    };
    assert!(!r.enabled);
    assert_eq!(r.state, j::State::Claimed);
    let start = named(
        command(
            Action::Cadence(
                j::Action::Start {
                    run: id("run"),
                    claim: id("claim"),
                }
                .into(),
            ),
            "job",
        ),
        "start",
        d.revision,
    );
    let d = apply(&mut s, &mut p, &start, vec![Fact::Run(run().into())]);
    let finish = named(
        command(
            Action::Cadence(
                j::Action::Finish {
                    completion: completion(),
                }
                .into(),
            ),
            "job",
        ),
        "finish",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &finish,
        vec![Fact::Completion(completion().into())],
    );
    let projection = named(
        command(Action::Cadence(j::Action::ProjectCompletion.into()), "job"),
        "completion-projection",
        d.revision,
    );
    let done = apply(&mut s, &mut p, &projection, vec![]);
    let Some(Record::Cadence(r)) = &done.next else {
        panic!("wrong owner")
    };
    assert_eq!(r.state, j::State::Disabled);
    assert_eq!(r.completions, vec![completion()]);
    drop(s);
    let mut s = store::Store::open(&path).unwrap();
    assert_eq!(s.execute(&finish, &mut ports::Closed).unwrap(), d);
    let recovery = named(
        command(Action::Cadence(j::Action::RecoverDue.into()), "job"),
        "recover-old-due",
        done.revision,
    );
    let recovered = apply(
        &mut s,
        &mut p,
        &recovery,
        vec![Fact::Due(
            j::DueEvaluation::Original {
                due: due(),
                publication: None,
            }
            .into(),
        )],
    );
    assert_eq!(
        recovered.publications,
        vec![outbox[0].clone()],
        "original E244 bytes and causation, never later control snapshot"
    );
    let Some(Record::Cadence(r)) = recovered.next else {
        panic!("wrong owner")
    };
    assert_eq!(r.state, j::State::Disabled);
    assert!(!r.enabled);
    assert_eq!(r.run, Some(run()));
    assert_eq!(
        s.outbox()
            .unwrap()
            .iter()
            .filter(|p| p.kind == "E244")
            .count(),
        1
    );
}

#[test]
#[trace(
    "FR-1695-AC-1",
    "FR-1695-AC-2",
    "FR-1695-AC-3",
    "FR-1695-AC-4",
    "FR-1695-AC-5"
)]
fn operating_measurement_public_route_requires_exact_target_and_journal_preserving_data_age() {
    let mut s = store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut p = Sources::default();
    let c = named(
        command(
            Action::Measurement(
                m::Action::Declare {
                    declaration: series(),
                }
                .into(),
            ),
            "period",
        ),
        "declare-series",
        0,
    );
    let d = apply(&mut s, &mut p, &c, vec![Fact::Series(series().into())]);
    let c = named(
        command(
            Action::Measurement(
                m::Action::Start {
                    event: m::Event::E246,
                }
                .into(),
            ),
            "period",
        ),
        "start-collector",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &c,
        vec![Fact::MeasurementClaim(measurement_claim().into())],
    );
    let c = named(
        command(
            Action::Measurement(
                m::Action::Collect {
                    event: m::Event::E260,
                    sample: sample(),
                }
                .into(),
            ),
            "period",
        ),
        "sample",
        d.revision,
    );
    let d = apply(&mut s, &mut p, &c, vec![Fact::Sample(sample().into())]);
    let c = named(
        command(
            Action::Measurement(
                m::Action::Seal {
                    event: m::Event::E482,
                }
                .into(),
            ),
            "period",
        ),
        "seal",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &c,
        vec![Fact::MeasurementClaim(measurement_claim().into())],
    );
    let mut a = attempt();
    a.sealed_revision = d.revision;
    a.cut.revision = d.revision.to_string();
    refresh_attempt_payload(&mut a);
    let mut changed_payload = a.clone();
    changed_payload.payload.bytes.push(b'!');
    let changed_payload_command = named(
        command(
            Action::Measurement(m::Action::Publish {
                attempt: changed_payload,
            }
            .into()),
            "period",
        ),
        "changed-rendered-payload",
        d.revision,
    );
    p.allow(
        &changed_payload_command,
        vec![Fact::MeasurementSlot(target_slot().into())],
    );
    assert_eq!(
        s.execute(&changed_payload_command, &mut p)
            .unwrap_err()
            .code,
        ErrorCode::Unauthorized
    );
    let mut changed_target = a.clone();
    changed_target.target = id("substituted-target");
    let changed_target_command = named(
        command(
            Action::Measurement(m::Action::Publish {
                attempt: changed_target,
            }
            .into()),
            "period",
        ),
        "changed-publication-target",
        d.revision,
    );
    p.allow(
        &changed_target_command,
        vec![Fact::MeasurementSlot(target_slot().into())],
    );
    assert_eq!(
        s.execute(&changed_target_command, &mut p)
            .unwrap_err()
            .code,
        ErrorCode::Unauthorized
    );
    let mut changed_cas = a.clone();
    changed_cas.expected_target_revision += 1;
    let changed_cas_command = named(
        command(
            Action::Measurement(m::Action::Publish {
                attempt: changed_cas,
            }
            .into()),
            "period",
        ),
        "changed-target-cas",
        d.revision,
    );
    p.allow(&changed_cas_command, vec![Fact::MeasurementSlot(target_slot().into())]);
    assert_eq!(
        s.execute(&changed_cas_command, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    let c = named(
        command(
            Action::Measurement(m::Action::Publish { attempt: a.clone() }.into()),
            "period",
        ),
        "publish",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &c,
        vec![Fact::MeasurementSlot(target_slot().into())],
    );
    assert_eq!(
        d.effects,
        vec![Effect::PublishMeasurement { attempt: a.clone() }]
    );
    let uncertain = named(
        command(
            Action::Measurement(
                m::Action::PublicationFailed {
                    outcome: m::Failure::Uncertain,
                }
                .into(),
            ),
            "period",
        ),
        "uncertain",
        d.revision,
    );
    let d = apply(&mut s, &mut p, &uncertain, vec![]);
    assert_eq!(
        d.effects,
        vec![Effect::Reconcile {
            attempt: a.id.clone()
        }]
    );
    let rewrite = named(
        command(
            Action::Measurement(m::Action::Publish { attempt: a.clone() }.into()),
            "period",
        ),
        "forbidden-second-write",
        d.revision,
    );
    p.allow(&rewrite, vec![]);
    assert_eq!(
        s.execute(&rewrite, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    let mut t = target();
    t.attempt = a.clone();
    t.current_ordering = 200;
    let observe = named(
        command(
            Action::Measurement(m::Action::ObservePublication.into()),
            "period",
        ),
        "target-only",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &observe,
        vec![Fact::MeasurementTarget(t.clone().into())],
    );
    assert_eq!(d.refusal, Some(Refusal::UnknownEvidence));
    assert_eq!(s.read(&observe.subject).unwrap().unwrap().0, d.revision);
    assert_eq!(d.revision, uncertain.revision);
    assert!(matches!(
        d.effects.as_slice(),
        [Effect::JournalMeasurement { .. }]
    ));
    let mut conflicting_target = t.clone();
    conflicting_target.receipt = original("different-target-write");
    let conflicting_observe = named(
        command(
            Action::Measurement(m::Action::ObservePublication.into()),
            "period",
        ),
        "conflicting-target-replay",
        d.revision,
    );
    p.allow(
        &conflicting_observe,
        vec![Fact::MeasurementTarget(conflicting_target.into())],
    );
    assert_eq!(
        s.execute(&conflicting_observe, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    let mut j = journal();
    j.attempt = a.id.clone();
    j.target_receipt = t.receipt.clone();
    let observe = named(
        command(
            Action::Measurement(m::Action::ObservePublication.into()),
            "period",
        ),
        "journal-readback",
        d.revision,
    );
    p.allow(
        &observe,
        vec![
            Fact::MeasurementTarget(t.clone().into()),
            Fact::Journal(j.into()),
        ],
    );
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), serde_json::to_vec(&observe).unwrap()).unwrap();
    let done = crate::operations_cli::apply(file.path(), &mut s, &mut p).unwrap();
    let Some(Record::Measurement(r)) = &done.next else {
        panic!("wrong machine")
    };
    assert_eq!(r.state, m::State::Published);
    assert_eq!(r.attempt, Some(a.clone()));
    assert_eq!(r.publication.as_ref().unwrap().current_ordering, 200);
    assert_eq!(r.attempt.as_ref().unwrap().collected_at, 150);
    assert_eq!(r.attempt.as_ref().unwrap().expires_at, 250);
    assert_eq!(s.execute(&observe, &mut ports::Closed).unwrap(), done);
    assert_eq!(
        s.effects()
            .unwrap()
            .iter()
            .filter(|e| matches!(e, Effect::PublishMeasurement { .. }))
            .count(),
        1
    );
}

#[test]
#[trace("FR-1695-AC-1")]
fn measurement_claim_requires_the_declared_m57_job_and_period() {
    let command = command(
        Action::Measurement(
            m::Action::Start {
                event: m::Event::E246,
            }
            .into(),
        ),
        "period",
    );
    let mut claim = measurement_claim();
    claim.run.declaration.job = rev("other-scheduled-job");
    claim.run.due.schedule = claim.run.declaration.job.clone();
    let q = qualified(&command, vec![Fact::MeasurementClaim(claim.into())]);
    let mut record = measurement(m::State::Scheduled);
    record.claim = None;
    assert_eq!(
        crate::measurement::select(&command, Some(&record), &q).unwrap_err(),
        Refusal::WrongScope
    );
    let q = qualified(
        &command,
        vec![Fact::MeasurementClaim(measurement_claim().into())],
    );
    let started = crate::measurement::select(&command, Some(&record), &q).unwrap();
    assert_eq!(started.row, "M64-T02");
    assert!(matches!(started.next, Some(Record::Measurement(next)) if next.claim == Some(measurement_claim())));
    record.declaration.job = rev("changed-job");
    assert_eq!(
        crate::measurement::select(&command, Some(&record), &q).unwrap_err(),
        Refusal::WrongScope
    );
}

#[test]
#[trace("FR-1695-AC-1", "FR-1695-AC-2")]
fn measurement_collect_refuses_neighboring_actor_without_changing_exact_sample_cut() {
    let mut command = command(
        Action::Measurement(
            m::Action::Collect {
                event: m::Event::E260,
                sample: sample(),
            }
            .into(),
        ),
        "period",
    );
    command.actor = id("neighboring-actor");
    let q = qualified_with_capabilities(
        &command,
        vec![Fact::Sample(sample().into())],
        [Capability::Collect].into_iter().collect(),
    );
    let record = measurement(m::State::Collecting);
    assert_eq!(
        crate::measurement::select(&command, Some(&record), &q).unwrap_err(),
        Refusal::WrongScope
    );
}

#[test]
#[trace(
    "FR-1693-AC-2",
    "FR-1693-AC-5",
    "FR-1695-AC-4",
    "FR-1695-AC-5",
    "FR-1628-AC-6"
)]
fn operating_missing_tampered_stale_or_changed_sources_create_no_authority() {
    let mut s = store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
    let c = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "declaration",
        0,
    );
    assert_eq!(
        s.execute(&c, &mut ports::Closed).unwrap_err().code,
        ErrorCode::UnsupportedBoundary
    );
    assert!(s.read(&c.subject).unwrap().is_none());
    let mut p = Sources::default();
    p.allow(&c, vec![Fact::Job(job().into())]);
    p.tamper = true;
    assert_eq!(
        s.execute(&c, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    p.tamper = false;
    p.changed = true;
    assert_eq!(
        s.execute(&c, &mut p).unwrap_err().code,
        ErrorCode::MismatchedPins
    );
    assert!(s.read(&c.subject).unwrap().is_none());
    p.changed = false;
    let d = s.execute(&c, &mut p).unwrap();
    let mut conflict = c.clone();
    if let Action::Cadence(action) = &mut conflict.action
        && let j::Action::Declare { declaration } = action.as_mut()
    {
        declaration.execution_bound += 1;
    }
    assert_eq!(
        s.execute(&conflict, &mut ports::Closed).unwrap_err().code,
        ErrorCode::ConflictingOriginals
    );
    let stale = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "stale-control",
        0,
    );
    p.allow(&stale, vec![]);
    assert_eq!(
        s.execute(&stale, &mut p).unwrap_err().code,
        ErrorCode::MismatchedPins
    );
    assert_eq!(s.read(&c.subject).unwrap().unwrap().0, d.revision);
    assert!(s.outbox().unwrap().is_empty());
    let mut bad = serde_json::to_value(&c).unwrap();
    bad.as_object_mut()
        .unwrap()
        .insert("authorizes".into(), serde_json::Value::Bool(true));
    assert!(serde_json::from_value::<Command>(bad).is_err());
}

fn registration(subject: &QualifiedRef) -> SourcePermissionRegistration {
    SourcePermissionRegistration {
        operation: id("enroll-original-source"),
        key: SourcePermissionKey {
            participant: id("Board-owner"),
            participant_epoch: "1".into(),
            source: SubjectRevision {
                subject: subject.clone(),
                revision: "1".into(),
            },
            guard: rev("actual-source-guard"),
            scope: PermissionScope {
                native_authority: id("Runtime-native-authority"),
                tenant: id("tenant"),
                case: rev("case"),
                assignment: rev("assignment"),
                assignment_epoch: "1".into(),
                native_generation: id("generation"),
                first_e160: id("E160"),
                intent: id("intent"),
                admission: id("admission"),
                transition: rev("actual-transition"),
            },
        },
        authority: rev("source-authority"),
        adapter: rev("actual-mutation-adapter"),
        endpoint: rev("actual-production-endpoint"),
        decoder: rev("qualified-owner-decoder"),
        adoption: original("adopted-first-invalidity-contract"),
    }
}
fn domain(request: &SourcePermissionRegistration) -> SourcePermissionDomain {
    SourcePermissionDomain {
        native_authority: request.key.scope.native_authority.clone(),
        tenant: request.key.scope.tenant.clone(),
        source_authority: request.authority.clone(),
        participant: request.key.participant.clone(),
        participant_epoch: request.key.participant_epoch.clone(),
        domain: rev("native-complete-affected-domain"),
        membership_rule: rev("native-membership-rule"),
        source: request.key.source.clone(),
        scope: original("complete-affected-scope"),
    }
}

#[test]
#[trace("FR-1693-AC-2", "FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3")]
fn operating_source_fence_keeps_uncertain_native_pend_and_blocks_other_writer_and_enrollment() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut s = store::Store::open(&path).unwrap();
    let mut p = Sources::default();
    let c = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "declare",
        0,
    );
    apply(&mut s, &mut p, &c, vec![Fact::Job(job().into())]);
    let request = registration(&c.subject);
    p.domain = Some(domain(&request));
    let original = s.enroll(&request, &mut p).unwrap();
    assert_eq!(original.status, PermissionStatus::Valid);
    assert_eq!(p.register_calls, 1);
    let control = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "disable",
        1,
    );
    p.allow(&control, vec![]);
    p.lose_pend = true;
    assert_eq!(
        s.execute(&control, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    assert_eq!(p.pend_calls, 1);
    let (_, Record::Cadence(before)) = s.read(&c.subject).unwrap().unwrap() else {
        panic!("wrong owner")
    };
    assert!(
        before.enabled,
        "source invalidity cannot become effective before original native readback"
    );
    let mut second = store::Store::open(&path).unwrap();
    let other = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "second-writer",
        1,
    );
    p.allow(&other, vec![]);
    assert_eq!(
        second.execute(&other, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    assert_eq!(p.pend_calls, 1);
    let mut competing = request.clone();
    competing.operation = id("second-enrollment");
    assert_eq!(
        second.enroll(&competing, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    assert_eq!(p.register_calls, 1);
    drop(s);
    let mut s = store::Store::open(&path).unwrap();
    let done = s.execute(&control, &mut p).unwrap();
    assert_eq!(
        p.pend_calls, 1,
        "recovery reads the original native commit without another pend"
    );
    let Some(Record::Cadence(after)) = done.next else {
        panic!("wrong owner")
    };
    assert!(!after.enabled);
    assert_eq!(after.state, j::State::Disabled);
    assert_eq!(
        p.pending.as_ref().unwrap().request_bytes,
        ix_factory_contracts::codec::encode(
            &ix_factory_contracts::codec::decode::<PendSourcePermissionDomain>(
                &p.pending.as_ref().unwrap().request_bytes
            )
            .unwrap()
        )
        .unwrap()
    );
}

#[test]
#[trace("FR-1693-AC-3")]
fn due_recovery_does_not_reopen_a_successfully_settled_run_period() {
    let command = command(Action::Cadence(j::Action::RecoverDue.into()), "job");
    let mut settled = job_record(j::State::NotDue);
    settled.completions.push(completion());
    let q = qualified(
        &command,
        vec![Fact::Due(
            j::DueEvaluation::Original {
                due: due(),
                publication: None,
            }
            .into(),
        )],
    );
    let decision = crate::cadence::owner::transition::select(&command, Some(&settled), &q)
        .expect("original due publication can recover without reopening its completed period");
    let Some(Record::Cadence(projected)) = decision.next else {
        panic!("wrong owner record")
    };
    assert_eq!(projected.state, j::State::NotDue);
    assert_eq!(projected.current_due, Some(due().id));
}

#[test]
#[trace("FR-1693-AC-4")]
fn prepared_unenrolled_operation_recovers_without_a_native_pend_row() {
    let mut s = store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut p = Sources::default();
    let c = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "prepared-unenrolled-control",
        1,
    );
    p.allow(&c, vec![]);
    let old = job_record(j::State::Scheduled);
    let q = qualified(&c, vec![]);
    let decision = crate::cadence::owner::transition::select(&c, Some(&old), &q).unwrap();
    let cut = p.cuts.get(&c.id).unwrap();
    s.connection
        .execute(
            "INSERT INTO operating_current VALUES(?1,?2,?3)",
            rusqlite::params![
                serde_json::to_vec(&c.subject).unwrap(),
                1,
                serde_json::to_vec(&Record::Cadence(Box::new(old))).unwrap(),
            ],
        )
        .unwrap();
    s.connection
        .execute(
            "INSERT INTO operating_prepared VALUES(?1,?2,?3,?4)",
            rusqlite::params![
                serde_json::to_vec(&c.id).unwrap(),
                serde_json::to_vec(&c).unwrap(),
                serde_json::to_vec(cut).unwrap(),
                serde_json::to_vec(&decision).unwrap(),
            ],
        )
        .unwrap();
    s.connection
        .execute(
            "INSERT INTO operating_fence VALUES(?1,?2,?3)",
            rusqlite::params![
                serde_json::to_vec(&c.subject).unwrap(),
                serde_json::to_vec(&c.id).unwrap(),
                serde_json::to_vec(&c).unwrap(),
            ],
        )
        .unwrap();
    let recovery = Recovery {
        id: id("unenrolled-current-recovery"),
        operation: c.id.clone(),
        subject: c.subject.clone(),
        handler: id("current-handler"),
        original: original("unenrolled-recovery-original"),
    };
    p.recoveries.insert(recovery.id.clone(), recovery.clone());
    let done = s.recover_original(&recovery, &mut p).unwrap();
    assert_eq!(done.row, "M57-T23");
    assert_eq!(p.pend_calls, 0);
    assert!(s.connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM operating_pending WHERE id=?1)",
            [serde_json::to_vec(&c.id).unwrap()],
            |row| row.get::<_, bool>(0),
        )
        .unwrap()
        == false);
}

#[test]
#[trace("FR-1693-AC-3", "FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3")]
fn operating_original_pend_recovers_with_current_handler_after_originating_grant_ends() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut s = store::Store::open(&path).unwrap();
    let mut p = Sources::default();
    let declare = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "declare-before-grant-end",
        0,
    );
    apply(&mut s, &mut p, &declare, vec![Fact::Job(job().into())]);
    let registration = registration(&declare.subject);
    p.domain = Some(domain(&registration));
    s.enroll(&registration, &mut p).unwrap();

    let denied = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "unprivileged-source-write",
        1,
    );
    p.allow(&denied, vec![]);
    let cut = p.cuts.get_mut(&denied.id).unwrap();
    let observation = &mut cut.observations[0];
    let Fact::Authority(authority) = &mut observation.fact else {
        panic!("missing authority")
    };
    authority.capabilities.remove(&Capability::ControlJob);
    observation.original.bytes =
        serde_json::to_vec(&(&cut.subject, cut.revision, &observation.fact)).unwrap();
    let refusal = s.execute(&denied, &mut p).unwrap();
    assert_eq!(refusal.refusal, Some(Refusal::Unauthorized));
    assert_eq!(
        refusal.revision, 1,
        "refusal cannot advance the protected source revision"
    );
    assert_eq!(
        p.pend_calls, 0,
        "unprivileged input cannot invalidate native permissions"
    );

    let control = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "original-admitted-source-write",
        1,
    );
    p.allow(&control, vec![]);
    let cut = p.cuts.get_mut(&control.id).unwrap();
    let observation = &mut cut.observations[0];
    let Fact::Authority(authority) = &mut observation.fact else {
        panic!("missing authority")
    };
    let mut current = case_scope();
    current.grant = rev("originating-workflow-grant");
    authority.basis = AuthorityBasis::Workflow {
        current: Box::new(current),
    };
    observation.original.bytes =
        serde_json::to_vec(&(&cut.subject, cut.revision, &observation.fact)).unwrap();
    p.captured
        .insert(control.id.clone(), (control.clone(), cut.clone()));
    p.lose_pend = true;
    assert_eq!(
        s.execute(&control, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    let before = s.outbox().unwrap();
    let captured: Vec<u8> = s
        .connection
        .query_row(
            "SELECT result FROM operating_prepared WHERE id=?1",
            [serde_json::to_vec(&control.id).unwrap()],
            |row| row.get(0),
        )
        .unwrap();
    let captured: Decision = serde_json::from_slice(&captured).unwrap();
    assert_eq!(captured.publications.len(), 1);
    assert_eq!(captured.publications[0].kind, "E461");
    assert_eq!(captured.publications[0].cause, control.id);
    assert_eq!(captured.publications[0].subject, control.subject);
    assert!(
        !before
            .iter()
            .any(|publication| publication.id == captured.publications[0].id),
        "the captured E461 must wait for original native pend readback"
    );
    assert!(captured.effects.is_empty());
    let native_original = p.pending.clone().unwrap();
    assert_eq!(p.pend_calls, 1);
    p.inputs.remove(&control.id);
    p.cuts.remove(&control.id);
    assert_eq!(
        s.execute(&control, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    let recovery = Recovery {
        id: id("current-native-recovery"),
        operation: control.id.clone(),
        subject: control.subject.clone(),
        handler: id("current-native-handler"),
        original: original("current-native-recovery-occurrence"),
    };
    assert_eq!(
        s.recover_original(&recovery, &mut p).unwrap_err().code,
        ErrorCode::Unauthorized
    );
    p.recoveries.insert(recovery.id.clone(), recovery.clone());
    drop(s);
    let mut s = store::Store::open(&path).unwrap();
    let done = s.recover_original(&recovery, &mut p).unwrap();
    assert_eq!(
        done, captured,
        "recovery commits the complete original prepared disposition"
    );
    assert_eq!(done.row, "M57-T23");
    assert_eq!(done.revision, 2);
    let Some(Record::Cadence(after)) = &done.next else {
        panic!("wrong owner")
    };
    assert!(!after.enabled);
    assert_eq!(after.state, j::State::Disabled);
    assert_eq!(p.pending.as_ref(), Some(&native_original));
    assert_eq!(
        p.pend_calls, 1,
        "recovery must only read the original native operation"
    );
    // M57-T23 emits E461. Recovery commits that captured publication once under its original cause.
    let expected_outbox: BTreeMap<_, _> = before
        .into_iter()
        .chain(captured.publications)
        .map(|publication| (publication.id.clone(), publication))
        .collect();
    let actual_outbox = |store: &store::Store| {
        store
            .outbox()
            .unwrap()
            .into_iter()
            .map(|publication| (publication.id.clone(), publication))
            .collect::<BTreeMap<_, _>>()
    };
    assert_eq!(actual_outbox(&s), expected_outbox);
    assert_eq!(
        s.recover_original(&recovery, &mut ports::Closed).unwrap(),
        done
    );
    assert_eq!(s.execute(&control, &mut ports::Closed).unwrap(), done);
    assert_eq!(
        actual_outbox(&s),
        expected_outbox,
        "both original replays preserve the exact outbox"
    );
    assert_eq!(p.pend_calls, 1);
    assert_eq!(p.register_calls, 1);
    assert_eq!(p.pending.as_ref(), Some(&native_original));
    let authorization: Vec<u8> = s
        .connection
        .query_row("SELECT authorization FROM operating_recovery", [], |row| {
            row.get(0)
        })
        .unwrap();
    let authorization: OriginalEvidence = serde_json::from_slice(&authorization).unwrap();
    assert_eq!(
        authorization.source,
        rev("current-native-handling-authorization")
    );
    assert_eq!(authorization.bytes, serde_json::to_vec(&recovery).unwrap());
}

#[test]
#[trace("FR-1693-AC-3", "FR-1693-AC-4")]
fn operating_pending_source_fence_survives_a_new_failed_source_read() {
    let mut s = store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut p = Sources::default();
    let declare = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "declare-before-unknown-cut",
        0,
    );
    apply(&mut s, &mut p, &declare, vec![Fact::Job(job().into())]);
    let registration = registration(&declare.subject);
    p.domain = Some(domain(&registration));
    s.enroll(&registration, &mut p).unwrap();
    let evaluate = named(
        command(Action::Cadence(j::Action::EvaluateDue.into()), "job"),
        "admitted-original-due",
        1,
    );
    p.allow(
        &evaluate,
        vec![Fact::Due(
            j::DueEvaluation::Window {
                due: due(),
                previous_receipt: None,
                observed: 100,
            }
            .into(),
        )],
    );
    p.lose_pend = true;
    assert_eq!(
        s.execute(&evaluate, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    let exact = p.cuts.get(&evaluate.id).unwrap().clone();
    p.cuts
        .get_mut(&evaluate.id)
        .unwrap()
        .observations
        .retain(|o| !matches!(o.fact, Fact::Due(_)));
    assert!(s.execute(&evaluate, &mut p).is_err());
    let competing = named(
        command(
            Action::Cadence(j::Action::Control { enabled: false }.into()),
            "job",
        ),
        "writer-after-failed-original-read",
        1,
    );
    p.allow(&competing, vec![]);
    assert!(
        s.execute(&competing, &mut p).is_err(),
        "a failed fresh read must not release the original source fence"
    );
    assert_eq!(p.pend_calls, 1);
    p.cuts.insert(evaluate.id.clone(), exact);
    assert_eq!(s.execute(&evaluate, &mut p).unwrap().row, "M57-T04");
    assert_eq!(p.pend_calls, 1);
}

#[test]
#[trace(
    "FR-1628-AC-1",
    "FR-1628-AC-2",
    "FR-1628-AC-3",
    "FR-1628-AC-5",
    "FR-1628-AC-6",
    "FR-1628-AC-7"
)]
fn operating_release_public_route_requires_assessment_original_claim_provider_and_independent_confirmation()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut s = store::Store::open(&path).unwrap();
    let mut p = Sources::default();
    let mut opening = named(
        command(
            Action::Release(
                r::Action::Open {
                    candidate: candidate(),
                    duty: duty_request().into(),
                }
                .into(),
            ),
            "release",
        ),
        "E508-open",
        0,
    );
    if let Action::Release(action) = &mut opening.action
        && let r::Action::Open { duty, .. } = action.as_mut()
    {
        duty.opening = opening.original.clone();
    }
    let d = apply(
        &mut s,
        &mut p,
        &opening,
        vec![Fact::Candidate(candidate().into())],
    );
    assert_eq!(d.row, "M74-T01");
    let mut concurrent_candidate = candidate();
    concurrent_candidate.revision.subject = id("concurrent-project-release");
    concurrent_candidate.reason = r::Reason::SecurityFix;
    concurrent_candidate.ticket = Some(id("security-ticket"));
    concurrent_candidate.entries[0].repository = id("other-repository");
    let mut concurrent_duty = duty_request();
    concurrent_duty.candidate = concurrent_candidate.clone();
    let mut concurrent = named(
        command(
            Action::Release(
                r::Action::Open {
                    candidate: concurrent_candidate.clone(),
                    duty: concurrent_duty.into(),
                }
                .into(),
            ),
            "concurrent-project-release",
        ),
        "second-open-project",
        0,
    );
    if let Action::Release(action) = &mut concurrent.action
        && let r::Action::Open { duty, .. } = action.as_mut()
    {
        duty.opening = concurrent.original.clone();
    }
    p.allow(
        &concurrent,
        vec![Fact::Candidate(concurrent_candidate.into())],
    );
    assert_eq!(
        s.execute(&concurrent, &mut p).unwrap_err().code,
        ErrorCode::ConflictingOriginals,
        "a distinct repository cannot open a second live release for the same project"
    );
    let overlap_subject = id("overlapping-release");
    let mut overlap_candidate = candidate();
    overlap_candidate.revision.subject = overlap_subject.clone();
    let mut overlap_duty = duty_request();
    overlap_duty.candidate = overlap_candidate.clone();
    let mut overlap = named(
        command(
            Action::Release(
                r::Action::Open {
                    candidate: overlap_candidate.clone(),
                    duty: overlap_duty.into(),
                }
                .into(),
            ),
            "overlapping-release",
        ),
        "overlap-E508",
        0,
    );
    if let Action::Release(action) = &mut overlap.action
        && let r::Action::Open { duty, .. } = action.as_mut()
    {
        duty.opening = overlap.original.clone();
    }
    p.allow(&overlap, vec![Fact::Candidate(overlap_candidate.into())]);
    assert_eq!(
        s.execute(&overlap, &mut p).unwrap_err().code,
        ErrorCode::ConflictingOriginals
    );
    assert!(
        s.read(&overlap_subject).unwrap().is_none(),
        "m74_refuse_overlap retains Unopened and creates no second release"
    );
    let freeze = named(
        command(
            Action::Release(
                r::Action::Freeze {
                    candidate: candidate(),
                }
                .into(),
            ),
            "release",
        ),
        "E300-freeze",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &freeze,
        vec![Fact::Candidate(candidate().into())],
    );
    let premature = named(
        command(Action::Release(r::Action::Authorize.into()), "release"),
        "premature-authority",
        d.revision,
    );
    p.allow(
        &premature,
        vec![Fact::ReleaseAuthority(authorization().into())],
    );
    assert!(s.execute(&premature, &mut p).is_err());
    let mut assess = named(
        command(Action::Release(r::Action::Assess.into()), "release"),
        "E301-assess",
        d.revision,
    );
    assess.actor = id("assessor");
    let d = apply(
        &mut s,
        &mut p,
        &assess,
        vec![Fact::Assessment(assessment().into())],
    );
    let authorize = named(
        command(Action::Release(r::Action::Authorize.into()), "release"),
        "E302-authorize",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &authorize,
        vec![
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    assert!(matches!(
        d.effects.as_slice(),
        [Effect::ReleaseOperation { index: 0, .. }]
    ));
    let claim = named(
        command(Action::Release(r::Action::ObserveClaim.into()), "release"),
        "claim-readback-without-E005",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &claim,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    let Some(Record::Release(r)) = &d.next else {
        panic!("wrong owner")
    };
    assert_eq!(r.dispatch.as_ref().unwrap().clock, dispatch().clock);
    let unknown = named(
        command(Action::Release(r::Action::Uncertain.into()), "release"),
        "E008-original-uncertainty",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &unknown,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::Clock(dispatch().clock.into()),
        ],
    );
    assert_eq!(
        d.effects,
        vec![Effect::Reconcile {
            attempt: binding().attempt
        }]
    );
    let again = named(
        command(Action::Release(r::Action::ObserveClaim.into()), "release"),
        "second-conflicting-attempt",
        d.revision,
    );
    let mut second_claim = dispatch();
    second_claim.binding.attempt = id("second-attempt");
    second_claim.claim.binding = second_claim.binding.clone();
    p.allow(
        &again,
        vec![
            Fact::ReleaseClaim(second_claim.into()),
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    assert!(s.execute(&again, &mut p).is_err());
    let recovered = named(
        command(Action::Release(r::Action::Reconcile.into()), "release"),
        "E009-applied",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &recovered,
        vec![Fact::ReleaseProvider(provider().into())],
    );
    assert_eq!(d.row, "M74-T17");
    assert!(d.effects.is_empty());
    let published = named(
        command(
            Action::Release(r::Action::ObservePublication.into()),
            "release",
        ),
        "E303-publication",
        d.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &published,
        vec![Fact::ReleaseProvider(provider().into())],
    );
    assert_eq!(d.row, "M74-T15");
    let mut reused_publication_receipt = named(
        command(Action::Release(r::Action::Confirm.into()), "release"),
        "E304-reused-E303-receipt",
        d.revision,
    );
    reused_publication_receipt.actor = id("observer");
    p.allow(
        &reused_publication_receipt,
        vec![Fact::ReleaseProvider(provider().into())],
    );
    assert_eq!(
        s.execute(&reused_publication_receipt, &mut p)
            .unwrap_err()
            .code,
        ErrorCode::Unauthorized
    );
    let mut confirm = named(
        command(Action::Release(r::Action::Confirm.into()), "release"),
        "E304-independent-confirmation",
        d.revision,
    );
    confirm.actor = id("observer");
    let mut independent_provider_readback = provider();
    independent_provider_readback.original = original("independent-E304-provider-readback");
    let done = apply(
        &mut s,
        &mut p,
        &confirm,
        vec![Fact::ReleaseProvider(independent_provider_readback.into())],
    );
    let Some(Record::Release(r)) = &done.next else {
        panic!("wrong owner")
    };
    assert_eq!(r.state, r::State::Confirmed);
    assert!(
        r.duty.is_none(),
        "E304 alone cannot settle the original M68 duty"
    );
    assert_eq!(r.terminal, Some(confirm.original.clone()));
    drop(s);
    let mut s = store::Store::open(&path).unwrap();
    assert_eq!(s.execute(&confirm, &mut ports::Closed).unwrap(), done);
    let request = r.duty_request.clone();
    let admitted = r::Duty {
        request: request.clone(),
        instance: rev("actual-M68-instance"),
        deadline: request.deadline.clone().unwrap(),
        admission: original("exact-M68-admission"),
        terminal: Some(confirm.original.clone()),
        settlement: Some(original("independent-M68-acceptance-and-custody-ack")),
    };
    let read = named(
        command(Action::Release(r::Action::ReadDuty.into()), "release"),
        "original-M68-settlement",
        done.revision,
    );
    let d = apply(
        &mut s,
        &mut p,
        &read,
        vec![Fact::Duty(admitted.clone().into())],
    );
    let Some(Record::Release(r)) = &d.next else {
        panic!("wrong owner")
    };
    assert_eq!(r.duty, Some(admitted));
    assert!(
        s.outbox().unwrap().is_empty(),
        "original foreign/canonical inputs retain their issuer rather than becoming replacement facts"
    );
}

#[test]
#[trace("FR-1628-AC-2", "FR-1628-AC-4")]
fn release_hold_survives_freeze_and_reassessment_until_exact_resume_evidence() {
    let command = command(Action::Release(r::Action::Authorize.into()), "release");
    let mut held = release(r::State::Accepted);
    held.hold = Some(original("earlier-hold"));
    let q = qualified(
        &command,
        vec![
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    assert_eq!(
        crate::release::select(&command, Some(&held), &q).unwrap_err(),
        Refusal::UnknownEvidence,
        "an intervening freeze and acceptance cannot clear an outstanding hold"
    );
}

#[test]
#[trace("FR-1628-AC-2", "FR-1628-AC-3")]
fn release_new_claim_rechecks_current_authority_and_assessment() {
    let command = command(Action::Release(r::Action::ObserveClaim.into()), "release");
    let mut current = release(r::State::Authorized);
    current.dispatch = None;
    let mut expired = authorization();
    if let r::Authorization::Standing { valid_until, .. } = &mut expired {
        valid_until.observed = valid_until.deadline;
    }
    let q = qualified(
        &command,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::ReleaseAuthority(expired.into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    assert_eq!(
        crate::release::select(&command, Some(&current), &q).unwrap_err(),
        Refusal::Unauthorized
    );

    let mut changed_assessment = assessment();
    changed_assessment.acceptance = original("replacement-assessment-acceptance");
    let q = qualified(
        &command,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(changed_assessment.into()),
        ],
    );
    assert_eq!(
        crate::release::select(&command, Some(&current), &q).unwrap_err(),
        Refusal::WrongCandidate
    );
}

#[test]
#[trace("FR-1628-AC-2")]
fn operating_release_assessment_requires_one_distinct_original_for_each_exact_entry() {
    let mut candidate = candidate();
    let mut second = candidate.entries[0].clone();
    second.repository = id("second-repository");
    second.commit = "b".repeat(40);
    second.tag = "v2.0.0".into();
    candidate.entries.push(second);

    let mut accepted = assessment();
    accepted.candidate = candidate.clone();
    accepted.delivered.push(r::DeliveredEntry {
        entry: candidate.entries[1].clone(),
        original: original("second-merge-review-closure-cut"),
    });

    let mut record = release(r::State::GatheringEvidence);
    record.candidate = candidate;
    record.assessment = None;
    record.authorization = None;
    let mut command = command(Action::Release(r::Action::Assess.into()), "release");
    command.actor = id("assessor");

    let qualified_accepted = qualified(&command, vec![Fact::Assessment(accepted.clone().into())]);
    let decision = crate::release::select(&command, Some(&record), &qualified_accepted).unwrap();
    assert_eq!(decision.row, "M74-T07");
    assert_eq!(decision.refusal, None);
    assert!(
        matches!(decision.next, Some(Record::Release(next)) if next.state == r::State::Accepted)
    );

    let mut duplicate_entry = accepted.clone();
    duplicate_entry.delivered[1].entry = duplicate_entry.delivered[0].entry.clone();
    let mut unrelated_entry = accepted.clone();
    unrelated_entry.delivered[1].entry.repository = id("unrelated-repository");
    let mut reused_original = accepted.clone();
    reused_original.delivered[1].original = reused_original.delivered[0].original.clone();
    let mut overcomplete = accepted.clone();
    overcomplete.delivered.push(r::DeliveredEntry {
        entry: overcomplete.delivered[0].entry.clone(),
        original: original("surplus-receipt"),
    });

    for (case, delivered) in [
        ("missing", accepted.delivered[..1].to_vec()),
        ("duplicate entry", duplicate_entry.delivered),
        ("unrelated entry", unrelated_entry.delivered),
        ("reused original", reused_original.delivered),
        ("surplus receipt", overcomplete.delivered),
    ] {
        let mut invalid = accepted.clone();
        invalid.delivered = delivered;
        let qualified_invalid = qualified(&command, vec![Fact::Assessment(invalid.into())]);
        let decision = crate::release::select(&command, Some(&record), &qualified_invalid).unwrap();
        assert_eq!(decision.row, "M74-T08", "{case} must refuse acceptance");
        assert_eq!(
            decision.refusal,
            Some(Refusal::IncompleteCoverage),
            "{case}"
        );
        assert!(
            matches!(decision.next, Some(Record::Release(next)) if next.state == r::State::GatheringEvidence),
            "{case} must remain unaccepted"
        );
    }
}

#[test]
#[trace("FR-1628-AC-2", "FR-1628-AC-3", "FR-1628-AC-4", "FR-1628-AC-7")]
fn operating_release_guards_hold_on_missing_current_assessment_wrong_timer_or_unproved_absence() {
    let mut r = release(r::State::Accepted);
    r.dispatch = None;
    let c = command(Action::Release(r::Action::Authorize.into()), "release");
    let q = qualified(&c, vec![Fact::ReleaseAuthority(authorization().into())]);
    assert_eq!(
        crate::release::select(&c, Some(&r), &q),
        Err(Refusal::UnknownEvidence),
        "stored earlier acceptance cannot substitute for current owner readback"
    );
    r.state = r::State::Authorized;
    let mut c = command(Action::Release(r::Action::ObserveClaim.into()), "release");
    c.actor = id("current-native-handler");
    let mut q = qualified(
        &c,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    if let Fact::Authority(a) = &mut q.cut.observations[0].fact {
        a.capabilities = BTreeSet::from([Capability::NativeHandle]);
    }
    let d = crate::release::select(&c, Some(&r), &q).unwrap();
    assert!(
        d.effects.is_empty(),
        "retaining the original spent claim grants no new provider action"
    );
    let Some(Record::Release(publishing)) = d.next else {
        panic!("wrong machine")
    };
    let c = command(Action::Release(r::Action::Uncertain.into()), "release");
    let mut wrong = dispatch().clock;
    wrong.deadline += 1;
    let q = qualified(
        &c,
        vec![
            Fact::ReleaseClaim(dispatch().into()),
            Fact::Clock(wrong.into()),
        ],
    );
    assert_eq!(
        crate::release::select(&c, Some(&publishing), &q),
        Err(Refusal::WrongScope),
        "a new deadline cannot settle or rearm the original K31-3"
    );
    let mut held = release(r::State::Held);
    held.dispatch = None;
    let c = command(Action::Release(r::Action::Authorize.into()), "release");
    let q = qualified(
        &c,
        vec![
            Fact::ReleaseAuthority(authorization().into()),
            Fact::Assessment(assessment().into()),
        ],
    );
    assert_eq!(
        crate::release::select(&c, Some(&held), &q),
        Err(Refusal::UnknownEvidence),
        "current authority alone cannot clear an unverified hold cause"
    );
    let c = command(Action::Release(r::Action::Withdraw.into()), "release");
    let q = qualified(&c, vec![Fact::Candidate(candidate().into())]);
    assert_eq!(
        crate::release::select(&c, Some(&held), &q),
        Err(Refusal::UnknownEvidence),
        "no local attempt is not authoritative provider absence"
    );
    held.publications.push(provider());
    let mut replacement = candidate();
    replacement.revision.revision = "2".into();
    replacement.entries[0].commit = "b".repeat(40);
    let c = command(
        Action::Release(
            r::Action::Freeze {
                candidate: replacement.clone(),
            }
            .into(),
        ),
        "release",
    );
    let q = qualified(&c, vec![Fact::Candidate(replacement.into())]);
    assert_eq!(
        crate::release::select(&c, Some(&held), &q),
        Err(Refusal::Conflict),
        "replacement cannot alter the immutable published prefix"
    );
}

#[test]
#[trace("FR-1693-AC-2", "FR-1695-AC-4", "FR-1628-AC-6")]
fn operating_owner_refuses_foreign_schema_without_installing_or_rewriting_tables() {
    let connection = Connection::open_in_memory().unwrap();
    connection.execute_batch("CREATE TABLE operating_meta(version INTEGER PRIMARY KEY); INSERT INTO operating_meta VALUES(2);").unwrap();
    assert_eq!(
        store::Store::from_connection(connection)
            .err()
            .unwrap()
            .code,
        ErrorCode::UnsupportedVersion
    );
    let connection = Connection::open_in_memory().unwrap();
    connection
        .execute_batch("CREATE TABLE unrelated_records(id INTEGER PRIMARY KEY);")
        .unwrap();
    assert_eq!(
        store::Store::from_connection(connection)
            .err()
            .unwrap()
            .code,
        ErrorCode::UnsupportedVersion
    );
}

#[test]
#[trace("FR-1693-AC-1", "FR-1693-AC-3", "FR-1693-AC-5")]
fn operating_approved_workflow_bindings_use_the_existing_case_cut_without_native_identity_aliases()
{
    let mut s = store::Store::from_connection(Connection::open_in_memory().unwrap()).unwrap();
    let mut p = Sources::default();
    let declaration = named(
        command(
            Action::Cadence(j::Action::Declare { declaration: job() }.into()),
            "job",
        ),
        "workflow-declaration",
        0,
    );
    p.allow(&declaration, vec![Fact::Job(job().into())]);
    let cut = p.cuts.get_mut(&declaration.id).unwrap();
    let observation = &mut cut.observations[0];
    let Fact::Authority(authority) = &mut observation.fact else {
        panic!("missing authority")
    };
    let mut current = case_scope();
    current.declarations.role = rev("independently-approved-new-role");
    authority.basis = AuthorityBasis::Workflow {
        current: Box::new(current),
    };
    observation.original.bytes =
        serde_json::to_vec(&(&cut.subject, cut.revision, &observation.fact)).unwrap();
    let d = s.execute(&declaration, &mut p).unwrap();
    assert_eq!(d.row, "M57-T01");
    let due_command = named(
        command(Action::Cadence(j::Action::EvaluateDue.into()), "job"),
        "workflow-scheduler",
        d.revision,
    );
    p.allow(
        &due_command,
        vec![Fact::Due(
            j::DueEvaluation::Window {
                due: due(),
                previous_receipt: None,
                observed: 100,
            }
            .into(),
        )],
    );
    let cut = p.cuts.get_mut(&due_command.id).unwrap();
    let observation = &mut cut.observations[0];
    let Fact::Authority(authority) = &mut observation.fact else {
        panic!("missing authority")
    };
    authority.basis = AuthorityBasis::Workflow {
        current: Box::new(case_scope()),
    };
    observation.original.bytes =
        serde_json::to_vec(&(&cut.subject, cut.revision, &observation.fact)).unwrap();
    let d = s.execute(&due_command, &mut p).unwrap();
    assert_eq!(d.row, "M57-T04");
    assert_eq!(d.publications.len(), 1);
    let mut r = job_record(j::State::Running);
    r.enabled = false;
    let mut completion_command = command(
        Action::Cadence(
            j::Action::Finish {
                completion: completion(),
            }
            .into(),
        ),
        "job",
    );
    completion_command.actor = id("current-native-completion-handler");
    let mut q = qualified(
        &completion_command,
        vec![Fact::Completion(completion().into())],
    );
    let Fact::Authority(authority) = &mut q.cut.observations[0].fact else {
        panic!("missing authority")
    };
    authority.capabilities = BTreeSet::from([Capability::NativeHandle]);
    let d = transition::select(&completion_command, Some(&r), &q).unwrap();
    assert_eq!(d.row, "M57-T15");
    let Some(Record::Cadence(after)) = d.next else {
        panic!("wrong owner")
    };
    assert!(!after.enabled);
    assert_eq!(after.run, Some(run()));
}
