// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The program document only points at records written by their respective
//! owners. Neither a plan edit nor replay can supply a terminal original.
use super::*;
use crate::{
    factory::{
        event::{Event, NewEvent, OwnerOriginal, OwnerRecorded, Payload},
        log::candidate,
        model::{ProgramId, Subject, Timestamp},
        stream::EventBatch,
    },
    plan::{PlanError, document::Status},
    program_registry::{ProgramDefinition, fetch},
    program_store::ProgramStore,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Index {
    committed: String,
    outcomes: BTreeMap<String, String>,
    satisfied: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record(Fact);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Fact {
    E029 {
        governing: Governing,
        delivery_digest: String,
    },
    M06 {
        plan_revision: u64,
        commit: Original,
        status: Status,
        outcome: Outcome,
    },
    E326(Satisfied),
}

fn refusal(reason: impl std::fmt::Debug) -> PlanError {
    PlanError::refused(format!("M04 original satisfaction readback: {reason:?}"))
}

fn digest(plan: &Plan) -> Result<String, PlanError> {
    // Only declarations belong to the governing cut. Marks and drops
    // are subsequent observations, never evidence of terminal authority.
    let mut declarations = plan.delivery.clone();
    declarations.marks.clear();
    for row in &mut declarations.delivers {
        row.dropped = false;
    }
    let data = serde_json::to_vec(&(
        &declarations,
        &plan.handoffs.uses,
        plan.batches
            .iter()
            .map(|b| (&b.name, &b.members, &b.waits_on))
            .collect::<Vec<_>>(),
        plan.changes
            .iter()
            .map(|c| (&c.ticket, &c.radius))
            .collect::<Vec<_>>(),
    ))
    .map_err(refusal)?;
    Ok(format!("{:x}", Sha256::digest(data)))
}

struct Journal {
    entries: BTreeMap<String, (u64, String, Fact)>,
    len: usize,
}
impl Journal {
    fn read(store: &mut dyn ProgramStore, p: &ProgramDefinition) -> Result<Self, PlanError> {
        let lines = store.event_lines(p.name()).map_err(refusal)?;
        let mut entries = BTreeMap::new();
        let mut seen = std::collections::BTreeSet::new();
        for line in &lines {
            let event = Event::parse(line).map_err(refusal)?;
            if !seen.insert(event.id.as_str().to_owned()) {
                return Err(refusal("duplicate original identity"));
            }
            let Payload::PlanOwnerRecorded(owner) = &event.payload else {
                continue;
            };
            let OwnerOriginal::Plan(Record(fact)) = &owner.original else {
                continue;
            };
            if event.subject != Subject::Program(ProgramId::new(p.name()).map_err(refusal)?)
                || owner.revision == 0
                || owner.revision > p.revision()
                || event.event_time.is_none()
            {
                return Err(refusal("owner program or revision mismatch"));
            }
            entries.insert(
                event.id.as_str().to_owned(),
                (owner.revision, owner.issuer.clone(), fact.clone()),
            );
        }
        Ok(Self {
            entries,
            len: lines.len(),
        })
    }
    fn get(&self, key: &str, issuer: &str) -> Result<(u64, &Fact), PlanError> {
        let (revision, who, fact) = self
            .entries
            .get(key)
            .ok_or_else(|| refusal("missing original"))?;
        if who != issuer || !key.starts_with(&format!("plan:{issuer}:")) {
            return Err(refusal("wrong issuer"));
        }
        Ok((*revision, fact))
    }
    fn cut(&self, p: &ProgramDefinition, index: &Index) -> Result<Cut, PlanError> {
        let (
            revision,
            Fact::E029 {
                governing,
                delivery_digest,
            },
        ) = self.get(&index.committed, "M04")?
        else {
            return Err(refusal("missing E029"));
        };
        let plan = &p.scope().plan;
        if governing.program != p.name()
            || governing.revision == 0
            || governing.committed.issuer != "M04"
            || governing.committed.id != index.committed
            || governing.members.len() != plan.changes.len()
            || !governing.members.keys().eq(index.outcomes.keys())
            || *delivery_digest != digest(plan)?
            || !delivery::anchored(plan)
        {
            return Err(refusal("governing E029 changed"));
        }
        let mut outcomes = BTreeMap::new();
        for change in &plan.changes {
            let key = index
                .outcomes
                .get(&change.ticket)
                .ok_or_else(|| refusal("member not covered"))?;
            let (
                at,
                Fact::M06 {
                    plan_revision,
                    commit,
                    status,
                    outcome,
                },
            ) = self.get(key, "M06")?
            else {
                return Err(refusal("missing M06"));
            };
            if at < revision
                || *plan_revision != governing.revision
                || commit != &governing.committed
                || status != &change.status
                || !status.ended
                || outcome.receipt.issuer != "M06"
                || outcome.receipt.id != *key
                || governing.members.get(&change.ticket) != Some(&outcome.case)
            {
                return Err(refusal("M06 terminal cut changed"));
            }
            outcomes.insert(change.ticket.clone(), outcome.clone());
        }
        Ok(Cut {
            governing: governing.clone(),
            outcomes,
        })
    }
    fn verify(&self, key: &str, expected: &Satisfied) -> Result<u64, PlanError> {
        let (revision, Fact::E326(original)) = self.get(key, "M04")? else {
            return Err(refusal("missing E326"));
        };
        if original != expected
            || project(&expected.cut.governing, &expected.e326, Some(original)).map_err(refusal)?
                != &expected.cut
        {
            return Err(refusal("conflicting E326"));
        }
        Ok(revision)
    }
}

/// Only a program already carrying the reader-first owner index uses this route.
/// Compare both the current program and stream before publishing the sole E326.
#[implements("FR-097-AC-8")]
pub(crate) fn controller(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    revision: Option<u64>,
) -> Result<Option<(u64, String)>, PlanError> {
    let Some(index) = &p.scope().originals else {
        return Ok(None);
    };
    if index.satisfied.is_none() && !p.scope().plan.changes.iter().all(|c| c.status.ended) {
        return Ok(None);
    }
    if revision.is_some_and(|r| r != p.revision())
        || !super::super::program::same(p, &fetch(store, p.name())?)
    {
        return Err(refusal("stale program revision"));
    }
    let journal = Journal::read(store, p)?;
    let cut = journal.cut(p, index)?;
    if p.scope().owner_tip.is_some()
        || cut
            .outcomes
            .values()
            .any(|outcome| outcome.lineage.is_some())
    {
        let owner = super::super::journal::Journal::open(store, p).map_err(refusal)?;
        for outcome in cut.outcomes.values() {
            change::verify_lineage(
                &owner.rows,
                &cut.governing.committed,
                &outcome.case,
                outcome.lineage.as_ref(),
            )
            .map_err(refusal)?;
        }
    }
    let id = format!("M04:E326:{}:{}", p.name(), cut.governing.revision);
    let event = Original {
        issuer: "M04".into(),
        id: format!("plan:{id}"),
    };
    let request = Original {
        issuer: "Board".into(),
        id: format!("satisfy:{}", index.committed),
    };
    // T16 reads the sealed result before any fresh T15 decision. It never
    // reruns the current delivery policy or creates a replacement receipt.
    if let Some(key) = &index.satisfied {
        let (_, Fact::E326(original)) = journal.get(key, "M04")? else {
            return Err(refusal("missing E326"));
        };
        if key != &event.id
            || original.request != request
            || project(&cut.governing, &event, Some(original)).map_err(refusal)? != &cut
        {
            return Err(refusal("wrong satisfaction identity"));
        }
        return Ok(Some((p.revision(), key.clone())));
    }
    let Decision::Commit(result) =
        commit(&cut.governing, &request, &cut, &event, None).map_err(refusal)?
    else {
        return Err(refusal("unexpected decision"));
    };
    let next = p
        .revision()
        .checked_add(1)
        .ok_or_else(|| refusal("exhausted revision"))?;
    let time = Timestamp::from_millis(crate::work_scope::now_ms()).map_err(refusal)?;
    let fact = NewEvent::exact(
        &id,
        time,
        Subject::Program(ProgramId::new(p.name()).map_err(refusal)?),
        Payload::PlanOwnerRecorded(Box::new(OwnerRecorded {
            revision: next,
            issuer: "M04".into(),
            original: OwnerOriginal::Plan(Record(Fact::E326(result.clone()))),
        })),
    )
    .map_err(refusal)?;
    let batch = EventBatch {
        events: vec![candidate(&fact, time).map_err(refusal)?],
        read_len: Some(journal.len),
    };
    let mut scope = p.scope().clone();
    scope.originals = Some(Index {
        satisfied: Some(event.id.clone()),
        ..index.clone()
    });
    let write = store.put_with_events(
        p.name(),
        Some(p.revision()),
        &scope.to_body().map_err(refusal)?,
        "Board",
        &batch,
    );
    let observed = fetch(store, p.name())?;
    if !super::super::program::same(&ProgramDefinition::new(next, scope), &observed)
        || Journal::read(store, &observed)?.verify(&event.id, &result)? != next
    {
        return Err(refusal(write.err()));
    }
    Ok(Some((next, event.id)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        plan::{
            cli::{Write, controller_transaction},
            rules::{Fsl, Rules},
        },
        program_review::ProgramScope,
        program_store::MemoryStore,
    };
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-097-AC-8")]
    fn controller_pins_originals_and_projects_the_single_satisfaction_commit() {
        use serde_json::json;
        let mut s = ProgramScope::new("DEMO");
        let mut db = MemoryStore::default();
        s.plan = crate::factory::tests::plan();
        let mut members = BTreeMap::new();
        for c in &mut s.plan.changes {
            members.insert(
                c.ticket.clone(),
                Case {
                    program: "DEMO".into(),
                    ticket: c.ticket.clone(),
                    revision: 2,
                    epoch: 5,
                },
            );
            s.plan
                .delivery
                .ticket_delivery
                .push(delivery::TicketDelivery {
                    ticket: c.ticket.clone(),
                    delivers: vec![],
                    needs: vec![],
                });
        }
        let why = json!({"kind":"deliverable","kind_revision":1,"subject":{"deliverable":"guide","level":"in_place"}});
        let d = &mut s.plan.delivery;
        d.deliverables = serde_json::from_value(
            json!([{"name":"guide","title":"Guide","owner":"team","done_when":"published"}]),
        )
        .unwrap();
        d.delivers =
            serde_json::from_value(json!([{"ticket":"T-1","deliverable":"guide"}])).unwrap();
        d.needs = serde_json::from_value(json!([{"ticket":"T-3","deliverable":"guide","why":why}]))
            .unwrap();
        d.ticket_delivery[0].delivers =
            serde_json::from_value(json!([{"ticket":"T-1","deliverable":"guide"}])).unwrap();
        d.ticket_delivery[2].needs =
            serde_json::from_value(json!([{"ticket":"T-3","deliverable":"guide"}])).unwrap();
        d.dependency_edges =
            serde_json::from_value(json!([{"id":"guide-edge","source":{"type":"plan"},
            "waiting_task":{"kind":"change","id":"T-3","revision":2},
            "producing_task":{"kind":"change","id":"T-1","revision":2},"why":why}]))
            .unwrap();
        assert!(delivery::valid_candidate(&s.plan));
        let key = |who: &str, id: &str| Original {
            issuer: who.into(),
            id: format!("plan:{who}:{id}"),
        };
        let governing = Governing {
            program: "DEMO".into(),
            revision: 9,
            committed: key("M04", "E029"),
            members,
        };
        let at = Timestamp::from_millis(1_700_000_000_000).unwrap();
        let row = |id: &Original, fact: Fact| {
            let event = NewEvent::exact(
                id.id.strip_prefix("plan:").unwrap(),
                at,
                Subject::Program(ProgramId::new("DEMO").unwrap()),
                Payload::PlanOwnerRecorded(Box::new(OwnerRecorded {
                    revision: if id.issuer == "M04" { 1 } else { 2 },
                    issuer: id.issuer.clone(),
                    original: OwnerOriginal::Plan(Record(fact)),
                })),
            )
            .unwrap();
            candidate(&event, at).unwrap()
        };
        let events = vec![row(
            &governing.committed,
            Fact::E029 {
                governing: governing.clone(),
                delivery_digest: digest(&s.plan).unwrap(),
            },
        )];
        s.originals = Some(Index {
            committed: governing.committed.id.clone(),
            outcomes: BTreeMap::new(),
            satisfied: None,
        });
        db.put_with_events(
            "DEMO",
            None,
            &s.to_body().unwrap(),
            "fixture",
            &events.into(),
        )
        .unwrap();
        let mut events = vec![];
        let before_cancel = digest(&s.plan).unwrap();
        s.plan.delivery.delivers[0].dropped = true;
        assert_eq!(digest(&s.plan).unwrap(), before_cancel);
        assert!(delivery::edges::complete(&s.plan));
        let mut removed = s.plan.clone();
        removed.delivery.delivers.clear();
        assert_ne!(digest(&removed).unwrap(), before_cancel);
        assert!(!delivery::edges::complete(&removed));
        let mut outcomes = BTreeMap::new();
        for c in &mut s.plan.changes {
            let cancelled = c.ticket == "T-1";
            c.status.ended = true;
            c.status.state = if cancelled { "Cancelled" } else { "Done" }.into();
            let receipt = key("M06", &c.ticket);
            outcomes.insert(c.ticket.clone(), receipt.id.clone());
            events.push(row(
                &receipt,
                Fact::M06 {
                    plan_revision: 9,
                    commit: governing.committed.clone(),
                    status: c.status.clone(),
                    outcome: Outcome {
                        case: governing.members[&c.ticket].clone(),
                        lineage: None,
                        terminal: if cancelled {
                            Terminal::Cancelled
                        } else {
                            Terminal::Closed
                        },
                        receipt: receipt.clone(),
                    },
                },
            ));
        }
        s.originals = Some(Index {
            committed: governing.committed.id,
            outcomes,
            satisfied: None,
        });
        let body = s.to_body().unwrap();
        let run = |db: &mut MemoryStore| {
            let p = fetch(db, "DEMO").unwrap();
            let rules = Rules::from_kinds(BTreeMap::new(), Box::new(Fsl(Default::default())));
            let write = Write {
                program: "DEMO",
                command: "controller",
                revision: Some(p.revision()),
                by: "Board",
                events: true,
            };
            controller_transaction(db, &p, &rules, &write, &[])
        };
        let mut missing = MemoryStore::default();
        missing.put("DEMO", None, &body, "fixture").unwrap();
        assert!(run(&mut missing).is_err());
        db.put_with_events("DEMO", Some(1), &body, "fixture", &events.into())
            .unwrap();
        db.conflicts = 1;
        assert!(run(&mut db).is_err());
        assert_eq!(fetch(&mut db, "DEMO").unwrap().revision(), 3);
        assert_eq!(db.event_lines("DEMO").unwrap().len(), 4);
        let committed = run(&mut db).unwrap();
        assert_eq!(committed.revision, 4);
        assert_eq!(
            committed.satisfaction.as_deref(),
            Some("plan:M04:E326:DEMO:9")
        );
        let before = db.event_lines("DEMO").unwrap();
        assert_eq!(before.len(), 5);
        let replay = run(&mut db).unwrap();
        assert_eq!(committed.satisfaction, replay.satisfaction);
        assert_eq!(db.event_lines("DEMO").unwrap(), before);
        let result = fetch(&mut db, "DEMO").unwrap();
        let holds = delivery::State::new(&result.scope().plan, None).holds("T-3");
        assert!(holds.iter().any(|hold|matches!(hold,delivery::Held::Need(need) if need.missing.iter().any(|gap|matches!(&gap.cause,delivery::Cause::Cancelled{ticket} if ticket=="T-1")))));
    }
}

impl Index {
    pub(crate) fn governing_id(&self) -> &str {
        &self.committed
    }
    pub(crate) fn finished(&self) -> bool {
        self.satisfied.is_some()
    }
    pub(crate) fn terminal_count(&self) -> usize {
        self.outcomes.len()
    }
    pub(crate) fn has_outcome(&self, ticket: &str, id: &str) -> Result<bool, Hold> {
        match self.outcomes.get(ticket) {
            Some(original) if original == id => Ok(true),
            Some(_) => Err(Hold::Conflict),
            None => Ok(false),
        }
    }
}

/// Install the governing index only alongside its exact E029 original.
pub(crate) fn install(
    scope: &mut crate::program_review::ProgramScope,
    revision: u64,
    plan_revision: u64,
    commit: &Original,
    members: BTreeMap<String, Case>,
) -> Result<crate::factory::stream::Candidate, Hold> {
    let governing = Governing {
        program: scope.program.clone(),
        revision: plan_revision,
        committed: commit.clone(),
        members,
    };
    let delivery_digest = digest(&scope.plan).map_err(|_| Hold::Conflict)?;
    let fact = Fact::E029 {
        governing,
        delivery_digest,
    };
    scope.originals = Some(Index {
        committed: commit.id.clone(),
        outcomes: BTreeMap::new(),
        satisfied: None,
    });
    super::super::journal::owner_event(
        &scope.program,
        revision,
        "M04",
        commit.id.strip_prefix("plan:").ok_or(Hold::Conflict)?,
        OwnerOriginal::Plan(Record(fact)),
    )
}

/// A later case owner supplies the entire typed terminal observation, never
/// just a tracker status. Bind its identity to the exact governing commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TerminalRead {
    pub(in crate::plan::authority) lineage: Option<Lineage>,
    pub(crate) commit: Original,
    pub(crate) case: Case,
    pub(crate) plan_revision: u64,
    pub(crate) disposition: Terminal,
    pub(crate) receipt: Original,
    pub(crate) status: Status,
}
pub(crate) fn verify_terminal(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    read: &TerminalRead,
) -> Result<(), Hold> {
    let journal = Journal::read(store, p).map_err(|_| Hold::Conflict)?;
    let (_, original) = journal
        .get(&read.receipt.id, "M06")
        .map_err(|_| Hold::Conflict)?;
    if original != &read.fact() {
        return Err(Hold::Conflict);
    }
    Ok(())
}
impl TerminalRead {
    fn fact(&self) -> Fact {
        Fact::M06 {
            plan_revision: self.plan_revision,
            commit: self.commit.clone(),
            status: self.status.clone(),
            outcome: Outcome {
                case: self.case.clone(),
                lineage: self.lineage.clone(),
                terminal: self.disposition,
                receipt: self.receipt.clone(),
            },
        }
    }
}
pub(crate) fn observe(
    scope: &mut crate::program_review::ProgramScope,
    revision: u64,
    read: &TerminalRead,
) -> Result<crate::factory::stream::Candidate, Hold> {
    let index = scope.originals.as_mut().ok_or(Hold::Stale)?;
    if read.commit.issuer != "M04"
        || read.commit.id != index.committed
        || index.finished()
        || !read.status.ended
        || read.receipt.issuer != "M06"
        || !read.receipt.id.starts_with("plan:M06:")
        || !read.case.valid()
        || read.case.program != scope.program
        || index.outcomes.values().any(|id| id == &read.receipt.id)
        || index
            .outcomes
            .insert(read.case.ticket.clone(), read.receipt.id.clone())
            .is_some()
    {
        return Err(Hold::Conflict);
    }
    let change = scope
        .plan
        .changes
        .iter_mut()
        .find(|c| c.ticket == read.case.ticket)
        .ok_or(Hold::Stale)?;
    if change.status.lifecycle != read.status.lifecycle {
        return Err(Hold::Conflict);
    }
    change.status = read.status.clone();
    if read.disposition == Terminal::Cancelled {
        for row in scope
            .plan
            .delivery
            .delivers
            .iter_mut()
            .filter(|row| row.ticket == read.case.ticket)
        {
            row.dropped = true;
        }
    }
    let fact = read.fact();
    super::super::journal::owner_event(
        &scope.program,
        revision,
        "M06",
        read.receipt
            .id
            .strip_prefix("plan:")
            .ok_or(Hold::Conflict)?,
        OwnerOriginal::Plan(Record(fact)),
    )
}
