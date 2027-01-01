// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

//! M32 keeps occurrence identity, owner evidence and continuing custody together.
//! An unavailable external owner interface supplies a hold, never permission.
use super::*;
use ix_factory_contracts::{Validate, identity::SubjectRevision, scope::OriginalEvidence};
use std::sync::OnceLock;

pub(super) const CODEC: &str = "board.coordination.divergence.v1";
const MODEL: &str = include_str!("../../../../spec/machines/divergence/machine_m32.md");

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Phase {
    Detected,
    Classified,
    Contained,
    Reconciling,
    AwaitingEvidence,
    Routed,
    Resolved,
    Closed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub(super) enum Kind {
    Authority,
    Scope,
    Evidence,
    Effect,
    State,
    Timing,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    pub(super) occurrence: Original,
    pub(super) original: OriginalEvidence,
    pub(super) scope: intervention::InvestigationScope,
    pub(super) mutator: SubjectRevision,
    pub(super) obligation: Original,
    pub(super) protected_effect: Option<OriginalEvidence>,
    pub(super) original_read: Option<Original>,
    pub(super) read_clock: Option<ix_factory_contracts::identity::QualifiedRef>,
    pub(super) provider: ix_factory_contracts::identity::QualifiedRef,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Control {
    pub(super) kind: Kind,
    pub(super) subject: SubjectRevision,
    pub(super) qualification: OriginalEvidence,
    pub(super) receipt: OriginalEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Read {
    pub(super) claim: OriginalEvidence,
    pub(super) principal: SubjectRevision,
    pub(super) source: SubjectRevision,
    pub(super) obligation: Original,
    pub(super) attempt: Original,
    pub(super) ordinal: u64,
    pub(super) maximum: u64,
    pub(super) containment: Vec<OriginalEvidence>,
    pub(super) authorization: OriginalEvidence,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadExpiry {
    occurrence: Original,
    attempt: Original,
    source: SubjectRevision,
    clock: ix_factory_contracts::identity::QualifiedRef,
    expired_at: i64,
    observed_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ControlQualification {
    occurrence: Original,
    scope: intervention::InvestigationScope,
    control: SubjectRevision,
    kind: Kind,
    producer: SubjectRevision,
    build: SubjectRevision,
    policy: SubjectRevision,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ControlReceipt {
    occurrence: Original,
    scope: intervention::InvestigationScope,
    control: SubjectRevision,
    qualification: SubjectRevision,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadAuthorization {
    occurrence: Original,
    scope: intervention::InvestigationScope,
    source: SubjectRevision,
    principal: SubjectRevision,
    claim: SubjectRevision,
    attempt: Original,
    clock: ix_factory_contracts::identity::QualifiedRef,
    controls: Vec<SubjectRevision>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopedRelease {
    occurrence: Original,
    scope: intervention::InvestigationScope,
    control: SubjectRevision,
    expected_revision: u64,
    committed_revision: u64,
    operation: Original,
    remaining: BTreeSet<Original>,
}

#[implements("FR-1593-AC-2")]
fn verify_control(state: &Occurrence, control: &Control) -> Result<(), Hold> {
    valid(&control.qualification)?;
    valid(&control.receipt)?;
    let q: ControlQualification = serde_json::from_slice(&control.qualification.bytes)
        .map_err(|_| Hold::Unverified("M76 exact qualification"))?;
    let r: ControlReceipt = serde_json::from_slice(&control.receipt.bytes)
        .map_err(|_| Hold::Unverified("current control receipt"))?;
    for value in [&q.producer, &q.build, &q.policy] {
        value.validate().map_err(|_| Hold::Conflict)?;
    }
    if q.occurrence != state.observation.occurrence
        || q.scope != state.observation.scope
        || q.control != control.subject
        || q.kind != control.kind
        || r.occurrence != q.occurrence
        || r.scope != q.scope
        || r.control != q.control
        || r.qualification != control.qualification.source
        || control.qualification.source.subject.issuer != "M76"
        || control.qualification.source.subject.kind != "qualification"
        || q.producer.subject.issuer != control.subject.subject.issuer
        || control.receipt.source.subject.issuer != control.subject.subject.issuer
    {
        return Err(Hold::Conflict);
    }
    if control.receipt.source.subject.kind != "control_receipt"
        || control.receipt.source.subject.issued_id != control.subject.subject.issued_id
        || control.receipt.source.revision != control.subject.revision
    {
        return Err(Hold::Conflict);
    }
    Ok(())
}

#[implements("FR-1593-AC-2")]
fn verify_read_scope(state: &Occurrence, read: &Read) -> Result<(), Hold> {
    valid(&read.authorization)?;
    let a: ReadAuthorization = serde_json::from_slice(&read.authorization.bytes)
        .map_err(|_| Hold::Unverified("exact provider read authorization"))?;
    if read.source.subject != state.observation.provider {
        return Err(Hold::Conflict);
    }
    a.clock.validate().map_err(|_| Hold::Conflict)?;
    if read.containment
        != state
            .controls
            .iter()
            .map(|c| c.receipt.clone())
            .collect::<Vec<_>>()
    {
        return Err(Hold::Conflict);
    }
    if a.occurrence != state.observation.occurrence
        || a.scope != state.observation.scope
        || a.source != read.source
        || a.principal != read.principal
        || a.claim != read.claim.source
        || a.attempt != read.attempt
        || a.controls
            != state
                .controls
                .iter()
                .map(|c| c.receipt.source.clone())
                .collect::<Vec<_>>()
        || read.authorization.source.subject.issuer != read.source.subject.issuer
        || read.authorization.source.subject.kind != "read_authorization"
    {
        return Err(Hold::Conflict);
    }
    for c in &state.controls {
        verify_control(state, c)?;
    }
    Ok(())
}

#[implements("FR-1593-AC-3")]
fn verify_release(
    state: &Occurrence,
    control: &Control,
    receipt: &OriginalEvidence,
) -> Result<ScopedRelease, Hold> {
    valid(receipt)?;
    let r: ScopedRelease = serde_json::from_slice(&receipt.bytes)
        .map_err(|_| Hold::Unverified("scoped control release receipt"))?;
    if r.occurrence != state.observation.occurrence
        || r.scope != state.observation.scope
        || r.control != control.subject
        || r.expected_revision.checked_add(1) != Some(r.committed_revision)
        || r.remaining.contains(&r.occurrence)
        || r.operation
            != journal::key(
                "ScopedRelease",
                &(&r.occurrence, &r.scope, &r.control, r.expected_revision),
            )?
        || receipt.source.subject.kind != "scoped_release"
        || receipt.source.subject.issuer != control.subject.subject.issuer
        || receipt.source.subject.issued_id != r.operation.id
        || receipt.source.revision != r.committed_revision.to_string()
    {
        return Err(Hold::Conflict);
    }
    Ok(r)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Outcome {
    pub(super) source: SubjectRevision,
    pub(super) claim: OriginalEvidence,
    pub(super) effect: OriginalEvidence,
    pub(super) proof: OriginalEvidence,
    pub(super) reconciled: BTreeSet<Kind>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum RouteCause {
    Deadline {
        due: OriginalEvidence,
        investigation: Box<intervention::Investigation>,
    },
    Correction {
        outcome: Outcome,
        authorization: OriginalEvidence,
    },
    Refusal {
        source: SubjectRevision,
        claim: OriginalEvidence,
        refusal: OriginalEvidence,
        no_dispatch: OriginalEvidence,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Route {
    pub(super) cause: RouteCause,
    pub(super) recipient: SubjectRevision,
    pub(super) eligibility: OriginalEvidence,
    pub(super) duty: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NoDispatch {
    source: SubjectRevision,
    claim: OriginalEvidence,
    attempt: Original,
    observation: SubjectRevision,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Closure {
    Negative {
        source: SubjectRevision,
        proof: OriginalEvidence,
    },
    Administrative {
        authorization: OriginalEvidence,
        investigation: Box<intervention::Investigation>,
    },
    Resolved {
        releases: Vec<OriginalEvidence>,
    },
}

/// Each variant carries owner-attributable facts, not a caller's guard booleans.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Evidence {
    Admit {
        observation: Box<Observation>,
        investigation: Box<intervention::Investigation>,
    },
    Classify {
        kinds: BTreeSet<Kind>,
        proof: OriginalEvidence,
    },
    Contain {
        controls: Vec<Control>,
        observe_only: BTreeSet<Kind>,
    },
    Read(Box<Read>),
    Provider {
        source: SubjectRevision,
        claim: OriginalEvidence,
        proof: OriginalEvidence,
    },
    Due {
        investigation: Box<intervention::Investigation>,
        proof: OriginalEvidence,
    },
    Expired(OriginalEvidence),
    Membership {
        cut: Box<StopCut>,
        investigations: Vec<intervention::Investigation>,
    },
    Route(Box<Route>),
    Outcome(Box<Outcome>),
    Close(Box<Closure>),
    Retain(OriginalEvidence),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Request {
    pub(super) occurrence: Original,
    pub(super) revision: u64,
    pub(super) operation: String,
    pub(super) actor: String,
    pub(super) event: Original,
    pub(super) evidence: Evidence,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Occurrence {
    pub(super) observation: Observation,
    pub(super) revision: u64,
    pub(super) phase: Phase,
    pub(super) kinds: BTreeSet<Kind>,
    pub(super) controls: Vec<Control>,
    pub(super) observe_only: BTreeSet<Kind>,
    pub(super) read: Option<Read>,
    pub(super) reconciled: BTreeSet<Kind>,
    pub(super) investigation: intervention::Investigation,
    pub(super) retained: Vec<OriginalEvidence>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Effect {
    ReadProvider(Box<Read>),
    RecordOutcome(Box<Outcome>),
    RetainInvestigation(Original),
    PublishRoute { key: Original, bytes: Vec<u8> },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Transition {
    pub(super) request: Request,
    pub(super) state: Occurrence,
    pub(super) effects: Vec<Effect>,
    pub(super) events: Vec<Original>,
    pub(super) closure_receipt: Option<OriginalEvidence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) membership: Option<ProtectedMembership>,
}

impl Transition {
    pub(in crate::plan::authority) fn identities(&self) -> (Original, Original) {
        (
            self.state.observation.occurrence.clone(),
            self.state.investigation.id.clone(),
        )
    }
}

/// Only an installed Board codec or control owner can construct its receipts.
trait Owners {
    fn contain(&mut self, controls: &[Control], observe_only: &BTreeSet<Kind>) -> Result<(), Hold>;
    fn read(&mut self, read: &Read) -> Result<(), Hold>;
    fn outcome(&mut self, outcome: &Outcome) -> Result<(), Hold>;
    fn route(&mut self, key: &Original, route: &Route) -> Result<Vec<u8>, Hold>;
    fn closure(&mut self, state: &Occurrence, closure: &Closure) -> Result<OriginalEvidence, Hold>;
    fn release(
        &mut self,
        occurrence: &Original,
        control: &Control,
        receipt: &OriginalEvidence,
    ) -> Result<OriginalEvidence, Hold>;
}

struct Unqualified;
impl Owners for Unqualified {
    fn contain(&mut self, _: &[Control], _: &BTreeSet<Kind>) -> Result<(), Hold> {
        Err(Hold::Unverified("M76 qualified control owner adapter"))
    }
    fn read(&mut self, _: &Read) -> Result<(), Hold> {
        Err(Hold::Unverified("M32 exact provider read adapter"))
    }
    fn outcome(&mut self, _: &Outcome) -> Result<(), Hold> {
        Err(Hold::Unverified("M31/provider verified outcome adapter"))
    }
    fn route(&mut self, _: &Original, _: &Route) -> Result<Vec<u8>, Hold> {
        Err(Hold::Unverified("E393 v1 owner codec"))
    }
    fn closure(&mut self, _: &Occurrence, _: &Closure) -> Result<OriginalEvidence, Hold> {
        Err(Hold::Unverified("E394 v1 owner codec"))
    }
    fn release(
        &mut self,
        _: &Original,
        _: &Control,
        _: &OriginalEvidence,
    ) -> Result<OriginalEvidence, Hold> {
        Err(Hold::Unverified("M26/M27 scoped release"))
    }
}

trait Delivery {
    fn readback(&mut self, key: &Original) -> Result<Option<OriginalEvidence>, Hold>;
    fn publish(&mut self, key: &Original, bytes: &[u8]) -> Result<OriginalEvidence, Hold>;
}

impl Delivery for Unqualified {
    fn readback(&mut self, _: &Original) -> Result<Option<OriginalEvidence>, Hold> {
        Err(Hold::Unverified("E393 qualified delivery readback"))
    }
    fn publish(&mut self, _: &Original, _: &[u8]) -> Result<OriginalEvidence, Hold> {
        Err(Hold::Unverified("E393 qualified delivery adapter"))
    }
}

#[implements("FR-1593-AC-2")]
pub(super) fn publish(j: &mut Journal<'_>, op: &Original, route: &Original) -> Result<(), Hold> {
    publish_on(j, op, route, &mut Unqualified)
}

#[implements("FR-1593-AC-2")]
fn publish_on(
    j: &mut Journal<'_>,
    op: &Original,
    route: &Original,
    delivery: &mut impl Delivery,
) -> Result<(), Hold> {
    if *op != journal::key("Board", &("E393-published", route))? {
        return Err(Hold::Conflict);
    }
    if records(&j.rows).any(|(_, r)| matches!(&r.movement, Movement::DivergenceDelivery { route: original, .. } if original == route)) { return Ok(()); }
    let bytes = originals(&j.rows)
        .flat_map(|(_, t)| &t.effects)
        .find_map(|e| match e {
            Effect::PublishRoute { key, bytes } if key == route => Some(bytes.clone()),
            _ => None,
        })
        .ok_or(Hold::Unverified("durable E393 outbox"))?;
    let receipt = match delivery.readback(route)? {
        Some(receipt) => receipt,
        None => delivery.publish(route, &bytes)?,
    };
    valid(&receipt)?;
    if receipt.source.subject.kind != "E393"
        || receipt.source.subject.issued_id != route.id
        || receipt.bytes != bytes
    {
        return Err(Hold::Conflict);
    }
    commit(
        j,
        op,
        Movement::DivergenceDelivery {
            route: route.clone(),
            receipt,
        },
    )
}

#[derive(Clone, Debug)]
struct Binding {
    row: u8,
    from: Phase,
    to: Phase,
    actor: String,
    event: String,
}

fn phase(value: &str) -> Result<Phase, Hold> {
    match value {
        "Detected" => Ok(Phase::Detected),
        "Classified" => Ok(Phase::Classified),
        "Contained" => Ok(Phase::Contained),
        "Reconciling" => Ok(Phase::Reconciling),
        "AwaitingEvidence" => Ok(Phase::AwaitingEvidence),
        "Routed" => Ok(Phase::Routed),
        "Resolved" => Ok(Phase::Resolved),
        "Closed" => Ok(Phase::Closed),
        _ => Err(Hold::Conflict),
    }
}

/// Read the compiled, pinned owner artifact; commands cannot alter its rows.
#[implements("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn bindings() -> Result<&'static BTreeMap<String, Binding>, Hold> {
    static ROWS: OnceLock<Result<BTreeMap<String, Binding>, Hold>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let yaml = MODEL.split("---").nth(1).ok_or(Hold::Conflict)?;
        let model: serde_yaml::Value = serde_yaml::from_str(yaml).map_err(|_| Hold::Conflict)?;
        let transitions = model["operating_contract"]["transitions"]
            .as_sequence()
            .ok_or(Hold::Conflict)?;
        let mut rows = BTreeMap::new();
        for line in MODEL.lines().filter(|line| line.starts_with("| ")) {
            let columns: Vec<_> = line.split('|').map(str::trim).collect();
            let [_, from, to, operation, _, _, _] = columns.as_slice() else {
                continue;
            };
            if !operation.starts_with("m32_t") {
                continue;
            }
            let metadata = transitions
                .iter()
                .find(|v| v["operation"].as_str() == Some(operation))
                .ok_or(Hold::Conflict)?;
            let number = operation
                .get(5..7)
                .and_then(|s| s.parse().ok())
                .ok_or(Hold::Conflict)?;
            rows.insert(
                (*operation).to_owned(),
                Binding {
                    row: number,
                    from: phase(from)?,
                    to: phase(to)?,
                    actor: metadata["actor"].as_str().ok_or(Hold::Conflict)?.to_owned(),
                    event: metadata["event"]
                        .as_str()
                        .and_then(|s| s.rsplit('/').next())
                        .ok_or(Hold::Conflict)?
                        .to_owned(),
                },
            );
        }
        if rows.len() != transitions.len() {
            return Err(Hold::Conflict);
        }
        Ok(rows)
    })
    .as_ref()
    .map_err(|e| *e)
}

fn originals(
    rows: &[journal::Record],
) -> impl DoubleEndedIterator<Item = (&Original, &Transition)> {
    records(rows).filter_map(|(id, r)| match &r.movement {
        Movement::Divergence(t) => Some((id, t.as_ref())),
        Movement::DivergentChange { divergence, .. } => Some((id, divergence.as_ref())),
        _ => None,
    })
}

#[implements("FR-1593-AC-1")]
pub(super) fn current<'a>(
    rows: &'a [journal::Record],
    occurrence: &Original,
) -> Option<&'a Occurrence> {
    originals(rows)
        .rev()
        .find_map(|(_, t)| (&t.state.observation.occurrence == occurrence).then_some(&t.state))
}

fn valid(proof: &OriginalEvidence) -> Result<(), Hold> {
    proof
        .validate()
        .map_err(|_| Hold::Unverified("M32 original evidence"))
}

#[implements("FR-1593-AC-2")]
fn same_read(
    state: &Occurrence,
    source: &SubjectRevision,
    claim: &OriginalEvidence,
) -> Result<(), Hold> {
    valid(claim)?;
    let read = state
        .read
        .as_ref()
        .ok_or(Hold::Unverified("M14 independent read"))?;
    if &read.source != source || &read.claim != claim {
        return Err(Hold::Conflict);
    }
    Ok(())
}

#[implements("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn reduce(
    prior: Option<&Occurrence>,
    request: &Request,
    owners: &mut impl Owners,
) -> Result<Transition, Hold> {
    if !request.occurrence.valid() || request.occurrence.issuer != "M32" || !request.event.valid() {
        return Err(Hold::Conflict);
    }
    if request.operation == "M32-T01" {
        if prior.is_some()
            || request.revision != 0
            || !matches!(request.actor.as_str(), "board" | "runtime")
            || !matches!(request.event.issuer.as_str(), "E211" | "E003" | "E008")
        {
            return Err(Hold::Conflict);
        }
        let Evidence::Admit {
            observation,
            investigation,
        } = &request.evidence
        else {
            return Err(Hold::Unverified("M32 attributable observation"));
        };
        valid(&observation.original)?;
        if observation.original_read.is_some() != observation.read_clock.is_some()
            || observation
                .original_read
                .as_ref()
                .is_some_and(|id| !id.valid())
        {
            return Err(Hold::Conflict);
        }
        if let Some(clock) = &observation.read_clock {
            clock.validate().map_err(|_| Hold::Conflict)?;
        }
        if let Some(effect) = &observation.protected_effect {
            valid(effect)?;
        }
        if request.event.issuer == "E008" && observation.protected_effect.is_none() {
            return Err(Hold::Unverified("original protected effect"));
        }
        observation.scope.validate()?;
        observation
            .provider
            .validate()
            .map_err(|_| Hold::Conflict)?;
        observation.mutator.validate().map_err(|_| Hold::Conflict)?;
        investigation.validate()?;
        if observation.occurrence != request.occurrence
            || observation.obligation != investigation.id
            || investigation.occurrence != request.occurrence
            || investigation.scope != observation.scope
            || investigation.condition != observation.original.source
        {
            return Err(Hold::Conflict);
        }
        return Ok(Transition {
            request: request.clone(),
            state: Occurrence {
                observation: *observation.clone(),
                revision: 1,
                phase: Phase::Detected,
                kinds: BTreeSet::new(),
                controls: Vec::new(),
                observe_only: BTreeSet::new(),
                read: None,
                reconciled: BTreeSet::new(),
                investigation: *investigation.clone(),
                retained: vec![observation.original.clone()],
            },
            effects: vec![Effect::RetainInvestigation(investigation.id.clone())],
            events: Vec::new(),
            closure_receipt: None,
            membership: None,
        });
    }
    let prior = prior.ok_or(Hold::Unverified("M32 original occurrence"))?;
    if prior.revision != request.revision {
        return Err(Hold::Stale);
    }
    let row = bindings()?
        .get(&request.operation)
        .ok_or(Hold::Refused("M32 unsupported operation"))?;
    if prior.phase != row.from || request.actor != row.actor || request.event.issuer != row.event {
        return Err(Hold::Refused("M32 state, event or actor"));
    }
    let mut next = prior.clone();
    let mut effects = Vec::new();
    let mut events = Vec::new();
    let mut closure_receipt = None;
    let mut membership = None;
    match (row.row, &request.evidence) {
        (3 | 7 | 19, Evidence::Classify { kinds, proof }) => {
            valid(proof)?;
            if kinds.is_empty() {
                return Err(Hold::Unverified("confirmed discrepancy"));
            }
            next.kinds.extend(kinds);
            next.reconciled.clear();
            next.retained.push(proof.clone());
        }
        (
            6,
            Evidence::Contain {
                controls,
                observe_only,
            },
        ) => {
            for control in controls {
                verify_control(&next, control)?;
                control.subject.validate().map_err(|_| Hold::Conflict)?;
            }
            let covered: BTreeSet<_> = controls
                .iter()
                .map(|c| c.kind)
                .chain(observe_only.iter().copied())
                .collect();
            if covered != next.kinds
                || controls
                    .iter()
                    .any(|c| !matches!(c.subject.subject.issuer.as_str(), "M26" | "M27"))
            {
                return Err(Hold::Unverified("qualified containment"));
            }
            for control in controls {
                if !next.controls.contains(control) {
                    next.controls.push(control.clone());
                }
            }
            next.observe_only.extend(observe_only);
            owners.contain(controls, observe_only)?;
        }
        (8 | 11, Evidence::Read(read)) => {
            verify_read_scope(&next, read)?;
            valid(&read.claim)?;
            read.principal.validate().map_err(|_| Hold::Conflict)?;
            read.source.validate().map_err(|_| Hold::Conflict)?;
            if read.principal.subject == next.observation.mutator.subject
                || read.claim.source.subject.kind != "E086"
                || read.claim.source.subject.issuer != "Board"
                || read.ordinal == 0
                || read.ordinal > read.maximum
                || next
                    .read
                    .as_ref()
                    .is_some_and(|old| read.ordinal <= old.ordinal || read.attempt == old.attempt)
            {
                return Err(Hold::Unverified("independent read claim and budget"));
            }
            next.read = Some(*read.clone());
            owners.read(read)?;
            effects.push(Effect::ReadProvider(read.clone()));
        }
        (
            9 | 10,
            Evidence::Provider {
                source,
                claim,
                proof,
            },
        ) => {
            if request.event.issuer == "E002" {
                return Err(Hold::Unverified("E002 exact read expiry"));
            }
            same_read(&next, source, claim)?;
            valid(proof)?;
            next.retained.push(proof.clone());
        }
        (5 | 10 | 23, Evidence::Expired(proof)) => {
            valid(proof)?;
            let expired: ReadExpiry = serde_json::from_slice(&proof.bytes)
                .map_err(|_| Hold::Unverified("E002 original read expiry"))?;
            let (attempt, source, clock) = if let Some(read) = &next.read {
                let authorization: ReadAuthorization =
                    serde_json::from_slice(&read.authorization.bytes)
                        .map_err(|_| Hold::Unverified("original read clock"))?;
                (
                    read.attempt.clone(),
                    read.source.clone(),
                    authorization.clock,
                )
            } else {
                (
                    next.observation
                        .original_read
                        .clone()
                        .ok_or(Hold::Unverified("original source read attempt"))?,
                    next.observation.original.source.clone(),
                    next.observation
                        .read_clock
                        .clone()
                        .ok_or(Hold::Unverified("original source read clock"))?,
                )
            };
            if request.event.issuer != "E002"
                || proof.source.subject.kind != "E002"
                || request.event.id != proof.source.subject.issued_id
                || expired.occurrence != request.occurrence
                || expired.attempt != attempt
                || expired.source != source
                || expired.clock != clock
                || proof.source.subject.issuer != clock.issuer
                || expired.expired_at > expired.observed_at
                || expired.expired_at < 0
            {
                return Err(Hold::Conflict);
            }
            next.retained.push(proof.clone());
            effects.push(Effect::RetainInvestigation(next.investigation.id.clone()));
        }
        (
            5 | 23 | 26,
            Evidence::Due {
                investigation: duty,
                proof,
            },
        ) => {
            if duty.as_ref() != &next.investigation || !duty.active() {
                return Err(Hold::Conflict);
            }
            if request.event.issuer != "E085" {
                return Err(Hold::Conflict);
            }
            intervention::verify_investigation_due(duty, proof)?;
            if request.event.id != proof.source.subject.issued_id
                || request.event.issuer != proof.source.subject.kind
            {
                return Err(Hold::Conflict);
            }
            effects.push(Effect::RetainInvestigation(duty.id.clone()));
        }
        (12 | 14 | 15, Evidence::Route(route)) => {
            route.recipient.validate().map_err(|_| Hold::Conflict)?;
            valid(&route.eligibility)?;
            if route.recipient.subject == next.observation.mutator.subject
                || route.duty != next.investigation.id
                || !next.investigation.active()
            {
                return Err(Hold::Unverified("independent route recipient"));
            }
            match (row.row, &route.cause) {
                (12, RouteCause::Deadline { due, investigation }) => {
                    valid(due)?;
                    intervention::verify_investigation_due(investigation, due)?;
                    if investigation.as_ref() != &next.investigation
                        || due.source.subject.kind != "E085"
                        || request.event.id != due.source.subject.issued_id
                    {
                        return Err(Hold::Conflict);
                    }
                }
                (
                    14,
                    RouteCause::Correction {
                        outcome,
                        authorization,
                    },
                ) => {
                    check_outcome(&next, outcome)?;
                    valid(authorization)?;
                    if next.observation.protected_effect.as_ref() != Some(&outcome.effect)
                        || outcome.proof.source.subject.kind != "E009"
                        || request.event.id != outcome.proof.source.subject.issued_id
                    {
                        return Err(Hold::Conflict);
                    }
                }
                (
                    15,
                    RouteCause::Refusal {
                        source,
                        claim,
                        refusal,
                        no_dispatch,
                    },
                ) => {
                    same_read(&next, source, claim)?;
                    valid(refusal)?;
                    valid(no_dispatch)?;
                    let absence: NoDispatch = serde_json::from_slice(&no_dispatch.bytes)
                        .map_err(|_| Hold::Unverified("original no-dispatch evidence"))?;
                    let read = next
                        .read
                        .as_ref()
                        .ok_or(Hold::Unverified("original independent read"))?;
                    if no_dispatch.source.subject.kind != "no_dispatch"
                        || request.event.id != refusal.source.subject.issued_id
                        || absence.source != *source
                        || absence.claim != *claim
                        || absence.attempt != read.attempt
                        || absence.observation != next.observation.original.source
                    {
                        return Err(Hold::Conflict);
                    }
                }
                _ => return Err(Hold::Conflict),
            }
            let key = journal::key("E393", &(&request.occurrence, request.revision, route))?;
            let bytes = owners.route(&key, route)?;
            if bytes.is_empty() {
                return Err(Hold::Unverified("E393 immutable readback"));
            }
            events.push(key.clone());
            effects.push(Effect::PublishRoute { key, bytes });
        }
        (13 | 16, Evidence::Outcome(outcome)) => {
            check_outcome(&next, outcome)?;
            owners.outcome(outcome)?;
            next.reconciled.extend(&outcome.reconciled);
            effects.push(Effect::RecordOutcome(outcome.clone()));
        }
        (4 | 18 | 24, Evidence::Close(closure)) => {
            match (row.row, closure.as_ref()) {
                (4, Closure::Negative { source, proof }) => {
                    valid(proof)?;
                    if source != &next.observation.original.source
                        || proof.source.subject != source.subject
                    {
                        return Err(Hold::Conflict);
                    }
                }
                (
                    24,
                    Closure::Administrative {
                        authorization,
                        investigation,
                    },
                ) => {
                    valid(authorization)?;
                    if investigation.as_ref() != &next.investigation || !investigation.active() {
                        return Err(Hold::Conflict);
                    }
                    effects.push(Effect::RetainInvestigation(investigation.id.clone()));
                }
                (18, Closure::Resolved { releases }) => {
                    if next.reconciled != next.kinds || releases.len() != next.controls.len() {
                        return Err(Hold::Unverified("all types reconciled"));
                    }
                    for (control, receipt) in next.controls.iter().zip(releases) {
                        verify_release(&next, control, receipt)?;
                        let actual = owners.release(&request.occurrence, control, receipt)?;
                        if actual != *receipt {
                            return Err(Hold::Conflict);
                        }
                    }
                }
                _ => return Err(Hold::Conflict),
            }
            closure_receipt = Some(owners.closure(&next, closure)?);
        }
        (
            25,
            Evidence::Membership {
                cut,
                investigations,
            },
        ) => {
            if !next.investigation.active()
                || cut.scopes.is_empty()
                || !investigations.contains(&next.investigation)
            {
                return Err(Hold::Unverified("T25 exact live membership"));
            }
            membership = Some(ProtectedMembership {
                cut: *cut.clone(),
                retained: investigations.clone(),
            });
        }
        (17 | 20 | 21 | 23, Evidence::Retain(proof)) => {
            if request.event.issuer == "E002" {
                return Err(Hold::Unverified("E002 exact read expiry"));
            }
            valid(proof)?;
            next.retained.push(proof.clone());
        }
        _ => return Err(Hold::Unverified("M32 exact guard evidence")),
    }
    next.phase = row.to;
    next.revision = next.revision.checked_add(1).ok_or(Hold::Stale)?;
    Ok(Transition {
        request: request.clone(),
        state: next,
        effects,
        events,
        closure_receipt,
        membership,
    })
}

#[implements("FR-1593-AC-2", "FR-1593-AC-3")]
fn check_outcome(state: &Occurrence, outcome: &Outcome) -> Result<(), Hold> {
    same_read(state, &outcome.source, &outcome.claim)?;
    valid(&outcome.effect)?;
    valid(&outcome.proof)?;
    if state
        .observation
        .protected_effect
        .as_ref()
        .is_some_and(|original| original != &outcome.effect)
        || outcome.reconciled.is_empty()
        || !outcome.reconciled.is_subset(&state.kinds)
    {
        return Err(Hold::Conflict);
    }
    Ok(())
}

#[implements("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
pub(super) fn accept(j: &mut Journal<'_>, op: &Original, request: Request) -> Result<(), Hold> {
    accept_on(j, op, request, &mut Unqualified)
}

#[implements("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn prepare(
    j: &mut Journal<'_>,
    op: &Original,
    request: &Request,
    owners: &mut impl Owners,
) -> Result<Transition, Hold> {
    if let Some((_, prior)) = originals(&j.rows).find(|(id, _)| *id == op) {
        return if prior.request == *request {
            Ok(prior.clone())
        } else {
            Err(Hold::Conflict)
        };
    }
    if let Evidence::Read(read) = &request.evidence {
        intervention::verify_divergence_read(j, &request.occurrence, read)?;
    }
    if let Evidence::Admit {
        observation,
        investigation,
    } = &request.evidence
    {
        if originals(&j.rows)
            .any(|(_, t)| t.state.observation.original.source == observation.original.source)
        {
            return Err(Hold::Conflict);
        }
        if let Some(prior) = current(&j.rows, &request.occurrence) {
            return if prior.observation == **observation {
                Err(Hold::Refused("M32 original observation already recorded"))
            } else {
                Err(Hold::Conflict)
            };
        }
        intervention::prepare_investigation(j, op, request, investigation)?;
    }
    for owner in ["Case", "Reconciliation", "Custody"] {
        ingress::require(j, owner, &(op, request))?;
    }
    if matches!(&request.evidence, Evidence::Read(_) | Evidence::Route(_)) {
        ingress::require(j, "Seat", &(op, request))?;
    }
    if matches!(
        request.evidence,
        Evidence::Contain { .. } | Evidence::Read(_)
    ) {
        ingress::require(j, "Runtime", &(op, request))?;
    }
    if matches!(request.evidence, Evidence::Read(_)) {
        ingress::require(j, "Declaration", &(op, request))?;
    }
    let mut prior = current(&j.rows, &request.occurrence).cloned();
    if let Some(state) = &mut prior {
        state.investigation =
            intervention::read_investigation(&j.rows, &state.investigation.id)?.clone();
        if matches!(
            request.evidence,
            Evidence::Read(_) | Evidence::Contain { .. }
        ) {
            match &state.observation.scope {
                intervention::InvestigationScope::Assigned(cut) => {
                    assignment::qualify(&j.rows, cut, true)?;
                }
                intervention::InvestigationScope::Change(case) => {
                    if super::super::change::assignment::current_case(j, case)?.0 != *case {
                        return Err(Hold::Stale);
                    }
                }
                intervention::InvestigationScope::Source(scope) => {
                    scope.validate().map_err(|_| Hold::Conflict)?;
                }
            }
        }
    }
    if let Evidence::Membership {
        cut,
        investigations,
    } = &request.evidence
    {
        for owner in ["Runtime", "Declaration"] {
            ingress::require(j, owner, &(op, request))?;
        }
        if membership_on(j, cut)?.retained != *investigations {
            return Err(Hold::Conflict);
        }
    }
    let deadline = match &request.evidence {
        Evidence::Due {
            investigation,
            proof,
        } if request.event.issuer == "E085" => Some((&investigation.id, proof)),
        Evidence::Route(route) => match &route.cause {
            RouteCause::Deadline { investigation, due } => Some((&investigation.id, due)),
            _ => None,
        },
        _ => None,
    };
    if let Some((duty, proof)) = deadline
        && intervention::investigation_deadline(&j.rows, duty) != Some(proof)
    {
        return Err(Hold::Unverified("M14 original recorded deadline"));
    }
    reduce(prior.as_ref(), request, owners)
}

#[implements("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn accept_on(
    j: &mut Journal<'_>,
    op: &Original,
    request: Request,
    owners: &mut impl Owners,
) -> Result<(), Hold> {
    if originals(&j.rows).any(|(_, prior)| {
        prior.request == request && matches!(request.evidence, Evidence::Admit { .. })
    }) {
        return Ok(());
    }
    let transition = prepare(j, op, &request, owners)?;
    commit(j, op, Movement::Divergence(Box::new(transition)))
}

#[implements("FR-1593-AC-1", "FR-1593-AC-3", "FR-1593-AC-4")]
pub(in crate::plan::authority) fn prepare_change(
    j: &mut Journal<'_>,
    op: &Original,
    closure: &super::super::change::assignment::PrematureClosure,
    successor: &super::super::Case,
) -> Result<Transition, Hold> {
    let request = closure
        .investigation
        .as_ref()
        .ok_or(Hold::Unverified("M14 premature closure investigation"))?;
    let Evidence::Admit {
        observation,
        investigation,
    } = &request.evidence
    else {
        return Err(Hold::Unverified("M14 premature closure investigation"));
    };
    if investigation.scope != intervention::InvestigationScope::Change(successor.clone())
        || observation.original.source.subject.issued_id != closure.tracker_receipt.id
        || observation.original.source.subject.issuer != closure.tracker_receipt.issuer
        || current(&j.rows, &request.occurrence).is_some()
        || originals(&j.rows)
            .any(|(_, t)| t.state.observation.original.source == observation.original.source)
        || investigation.revision != 1
        || investigation.disposition.is_some()
    {
        return Err(Hold::Conflict);
    }
    ingress::require(j, "Seat", &(op, closure))?;
    intervention::fresh_investigation(j, investigation)?;
    reduce(None, request, &mut Unqualified)
}

pub(super) fn investigations(
    rows: &[journal::Record],
) -> impl DoubleEndedIterator<Item = &intervention::Investigation> {
    originals(rows).map(|(_, t)| &t.state.investigation)
}

/// The Board cut against which a dependent Stop append must serialize.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct MembershipFence {
    program: String,
    revision: u64,
    owner_tip: Option<String>,
    snapshot: Option<crate::program_store::CoordinationSnapshot>,
    valid_until: Option<i64>,
}

impl MembershipFence {
    #[implements("FR-1593-AC-3")]
    fn unprotected(p: &ProgramDefinition) -> Self {
        Self {
            program: p.name().into(),
            revision: p.revision(),
            owner_tip: p.scope().owner_tip.clone(),
            snapshot: None,
            valid_until: None,
        }
    }
    /// Assignment facts and the membership decision must name the same program revision.
    #[implements("FR-1593-AC-3")]
    pub(crate) fn at_revision(&self, revision: u64) -> bool {
        self.revision == revision
    }
    #[implements("FR-1593-AC-3")]
    fn verify_sources(
        &self,
        snapshot: &crate::program_store::CoordinationSnapshot,
        now: i64,
    ) -> Result<(), &'static str> {
        if self.valid_until.is_none_or(|until| until <= now) {
            return Err("M32 source cut expired");
        }
        if self.snapshot.as_ref() != Some(snapshot) {
            return Err("M32 source cut changed");
        }
        Ok(())
    }
    #[implements("FR-1593-AC-3")]
    fn verify(&self, revision: Option<u64>, body: Option<&str>) -> Result<(), &'static str> {
        let body: serde_json::Value =
            serde_json::from_str(body.ok_or("M32 Stop program body unavailable")?)
                .map_err(|_| "M32 Stop program body unreadable")?;
        let scope = crate::program_review::ProgramScope::from_body(&self.program, &body)
            .map_err(|_| "M32 Stop program body unqualified")?;
        if revision != Some(self.revision)
            || scope.owner_tip != self.owner_tip
            || scope.protected() != self.snapshot.is_some()
        {
            return Err("M32 Stop membership changed before append");
        }
        Ok(())
    }
    #[implements("FR-1593-AC-3")]
    pub(crate) fn watch(
        &self,
        connection: &mut redis::Connection,
        prefix: &str,
    ) -> Result<(), &'static str> {
        if self.snapshot.is_some() {
            let snapshot = crate::factory::stream::RelayStream::watch_coordination(
                connection,
                prefix,
                &self.program,
            )?;
            self.verify_sources(&snapshot, crate::work_scope::now_ms())?;
        }
        let key = format!("{prefix}program:{}", self.program);
        redis::cmd("WATCH")
            .arg(&key)
            .exec(connection)
            .map_err(|_| "M32 Stop program fence unavailable")?;
        let revision: Option<u64> = redis::cmd("HGET")
            .arg(&key)
            .arg("revision")
            .query(connection)
            .map_err(|_| "M32 Stop program fence unavailable")?;
        let body: Option<String> = redis::cmd("HGET")
            .arg(&key)
            .arg("body")
            .query(connection)
            .map_err(|_| "M32 Stop program body unavailable")?;
        self.verify(revision, body.as_deref())
    }
}

/// The case owner and Runtime independently seal this current Stop selection.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StopCut {
    program: String,
    revision: u64,
    owner_tip: Option<String>,
    lane: String,
    session: String,
    generation: SubjectRevision,
    scopes: Vec<intervention::InvestigationScope>,
}

/// Exact independently readable membership, separate from the inquiry's phase and clock.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProtectedMembership {
    cut: StopCut,
    retained: Vec<intervention::Investigation>,
}

#[implements("FR-1593-AC-3")]
fn qualify_cut(j: &Journal<'_>, cut: &StopCut) -> Result<(), Hold> {
    if cut.program != j.program.name()
        || cut.revision != j.program.revision()
        || cut.owner_tip != j.program.scope().owner_tip
        || cut.lane.trim().is_empty()
        || cut.session.trim().is_empty()
    {
        return Err(Hold::Stale);
    }
    cut.generation
        .validate()
        .map_err(|_| Hold::Unverified("Stop generation"))?;
    for scope in &cut.scopes {
        scope.validate()?;
        match scope {
            intervention::InvestigationScope::Assigned(assigned) => {
                assignment::qualify(&j.rows, assigned, true)?;
                if assigned.native_session.issued_id != cut.session
                    || assigned.native_generation != cut.generation.subject
                {
                    return Err(Hold::Conflict);
                }
            }
            intervention::InvestigationScope::Change(case) => {
                if super::super::change::assignment::current_case(j, case)?.0 != *case {
                    return Err(Hold::Stale);
                }
            }
            intervention::InvestigationScope::Source(_) => {}
        }
    }
    Ok(())
}

#[implements("FR-1593-AC-3")]
fn scope_selected(
    j: &Journal<'_>,
    original: &intervention::InvestigationScope,
    cut: &StopCut,
) -> bool {
    use intervention::InvestigationScope::{Assigned, Change, Source};
    cut.scopes.iter().any(|current| match (original, current) {
        (Source(a), Source(b)) => a.subject == b.subject,
        (Assigned(a), Assigned(b)) => a.program.subject == b.program.subject && a.case == b.case,
        (Change(a), Change(b)) => a.program == b.program && a.ticket == b.ticket,
        (Assigned(a), Change(b)) | (Change(b), Assigned(a)) => {
            assignment::change_identity(&j.rows, &a.case)
                .is_some_and(|bound| bound.program == b.program && bound.ticket == b.ticket)
        }
        _ => false,
    })
}

#[implements("FR-1593-AC-3", "FR-1593-AC-4")]
fn membership_on(j: &Journal<'_>, cut: &StopCut) -> Result<ProtectedMembership, Hold> {
    qualify_cut(j, cut)?;
    for (_, record) in records(&j.rows) {
        if let Movement::ChangeRevision(change) = &record.movement {
            let (occurrence, obligation, case) = change.custody();
            if !scope_selected(
                j,
                &intervention::InvestigationScope::Change(case.clone()),
                cut,
            ) {
                continue;
            }
            let state = current(&j.rows, occurrence)
                .ok_or(Hold::Unverified("M32 legacy closure custody"))?;
            if state.investigation.id != *obligation
                || state.investigation.scope
                    != intervention::InvestigationScope::Change(case.clone())
            {
                return Err(Hold::Conflict);
            }
            intervention::read_investigation(&j.rows, obligation)?;
        }
    }
    let mut retained = Vec::new();
    for (_, t) in originals(&j.rows) {
        if current(&j.rows, &t.request.occurrence) != Some(&t.state) {
            continue;
        }
        let investigation = intervention::read_investigation(&j.rows, &t.state.investigation.id)?;
        if !scope_selected(j, &investigation.scope, cut) {
            continue;
        }
        if investigation.active() {
            retained.push(investigation.clone());
        }
    }
    Ok(ProtectedMembership {
        cut: cut.clone(),
        retained,
    })
}

#[implements("FR-1593-AC-3")]
fn stop_read_on(
    j: &mut Journal<'_>,
    lane: &str,
    session: &str,
) -> Result<(ProtectedMembership, MembershipFence), Hold> {
    let cut: StopCut = ingress::selected(j, "Case")?;
    if cut.lane != lane || cut.session != session {
        return Err(Hold::Conflict);
    }
    for owner in ["Runtime", "Custody", "Declaration"] {
        ingress::require(j, owner, &cut)?;
    }
    let membership = membership_on(j, &cut)?;
    let snapshot = j.pin()?.clone();
    let fence = MembershipFence {
        program: j.program.name().into(),
        revision: j.program.revision(),
        owner_tip: j.program.scope().owner_tip.clone(),
        snapshot: Some(snapshot),
        valid_until: j.valid_until,
    };
    Ok((membership, fence))
}

/// A protected Stop must see the current owner chain, including closed inquiries.
#[implements("FR-1593-AC-3")]
#[cfg(test)]
pub(crate) fn stop_membership_on(
    store: &mut dyn crate::program_store::ProgramStore,
    p: &ProgramDefinition,
    lane: &str,
    session: &str,
) -> Result<u64, Hold> {
    stop_membership_from(store, p, lane, session).map(|fence| fence.revision)
}

#[implements("FR-1593-AC-3")]
pub(crate) fn stop_membership(
    program: &str,
    lane: &str,
    session: &str,
) -> Result<MembershipFence, Hold> {
    let mut db =
        crate::program_registry::connect().map_err(|_| Hold::Unverified("M32 Stop membership"))?;
    let p = crate::program_registry::fetch(&mut db, program)
        .map_err(|_| Hold::Unverified("M32 Stop program"))?;
    stop_membership_from(&mut db, &p, lane, session)
}

/// Read the decision proof from the same program store used by its caller.
#[implements("FR-1593-AC-3")]
pub(crate) fn stop_membership_from(
    store: &mut dyn crate::program_store::ProgramStore,
    p: &ProgramDefinition,
    lane: &str,
    session: &str,
) -> Result<MembershipFence, Hold> {
    if !p.scope().protected() {
        return Ok(MembershipFence::unprotected(p));
    }
    let mut j = Journal::recover(store, p)?;
    let (membership, fence) = stop_read_on(&mut j, lane, session)?;
    if !membership.retained.is_empty() {
        return Err(Hold::Refused("M32 active investigation membership"));
    }
    Ok(fence)
}

#[cfg(test)]
pub(super) mod tests;
