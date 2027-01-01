// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::plan::authority::outcomes::Planned;
use crate::{
    problem_report::{Filing as ResultKind, ProblemReport, ProblemReportOutcome},
    program_registry::ProgramDefinition,
    program_store::ProgramStore,
};
use ix_factory_contracts::identity::SubjectRevision;
use journal::{Fact, Journal};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record(Action);
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
enum Action {
    Duplicate(Acceptance),
    Intent(Filing),
    Reserved(Filing, Original),
    CreateCase(Filed),
    Planned(Box<Planned>),
    Rework(Box<Rework>),
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rework {
    previous: Planned,
    verdict: SubjectRevision,
    linkage: Planned,
}

/// Qualify and retain the original M01 T12 linkage at the exact governing cut.
#[implements("FR-1701-AC-1")]
pub(in crate::plan::authority) fn planned(
    journal: &mut Journal<'_>,
    wanted: &Planned,
    rework: Option<(&Planned, &SubjectRevision)>,
) -> Result<bool, Hold> {
    use crate::plan::authority::governing;
    let original = planned_key(wanted)?;
    if wanted.planned.subject.issuer != original.issuer
        || wanted.planned.subject.issued_id != original.id
        || wanted.planned.revision != wanted.binding.request.revision
    {
        return Err(Hold::Conflict);
    }
    let accepted = match rework {
        None => accepted_initial(journal, wanted),
        Some((previous, verdict)) => {
            if journal.get(&planned_key(previous)?, "Planned")
                != Some(&Fact::Intake(Record(Action::Planned(Box::new(
                    previous.clone(),
                )))))
                || previous.accepted == wanted.accepted
                || previous.e026 == wanted.e026
            {
                return Err(Hold::Unverified(
                    "original prior M01 intake and rework decision",
                ));
            }
            let receipt = journal::key("M01", &(&wanted.binding.request, &wanted.accepted))?;
            let linkage = Fact::Intake(Record(Action::Rework(Box::new(Rework {
                previous: previous.clone(),
                verdict: verdict.clone(),
                linkage: wanted.clone(),
            }))));
            match journal.get(&receipt, "rework") {
                Some(exact) if exact == &linkage => true,
                Some(_) => return Err(Hold::Conflict),
                None => {
                    journal.append(&receipt, "rework", linkage)?;
                    return Ok(false);
                }
            }
        }
    };
    if !accepted {
        return Err(Hold::Unverified("M01 original accepted tracker linkage"));
    }
    governing::planned_member(
        journal,
        wanted,
        rework.map(|(previous, _)| &previous.governing),
    )?;
    if let Some(prior) = journal.get(&original, "Planned") {
        return if prior == &Fact::Intake(Record(Action::Planned(Box::new(wanted.clone())))) {
            Ok(true)
        } else {
            Err(Hold::Conflict)
        };
    }
    journal.append(
        &original,
        "Planned",
        Fact::Intake(Record(Action::Planned(Box::new(wanted.clone())))),
    )?;
    Ok(false)
}

fn planned_key(wanted: &Planned) -> Result<Original, Hold> {
    journal::key(
        "M01",
        &(
            &wanted.binding.request,
            &wanted.binding.intake,
            &wanted.e026,
        ),
    )
}

fn accepted_initial(journal: &Journal<'_>, wanted: &Planned) -> bool {
    journal.rows.iter().any(|row| {
        let Fact::Intake(Record(Action::CreateCase(filed))) = &row.fact else {
            return false;
        };
        let request = &filed.filing.accepted.intake.request;
        request.issuer == wanted.binding.intake.issuer
            && request.id == wanted.binding.intake.issued_id
            && wanted.binding.request.subject.issued_id == request.id
            && filed.ticket == wanted.binding.ticket.issued_id
            && filed.filing.accepted.project.id == wanted.binding.project.issued_id
            && filed.tracker.issuer == wanted.binding.ticket.issuer
            && filed
                .filing
                .accepted
                .qualification
                .as_ref()
                .is_some_and(|evidence| evidence.planner == wanted.accepted)
    })
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Probe {
    Intake {
        request: Intake,
        scope: Original,
        project: String,
    },
    Reservation {
        filing: Filing,
    },
    Readback {
        filing: Filing,
        permit: Original,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DeclaredEvidence {
    requester: Original,
    payload: String,
    program: String,
    project: Original,
    criterion: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PlannerAnswer {
    original: SubjectRevision,
    owner: Original,
    criteria: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Qualification {
    planner: SubjectRevision,
    declaration: Original,
    tracker: Original,
    evidence: DeclaredEvidence,
}

pub(in crate::plan::authority) fn publication(
    owner: &str,
    program: &str,
    subject: &serde_json::Value,
) -> bool {
    match serde_json::from_value::<Probe>(subject.clone()) {
        Ok(Probe::Intake { request, .. }) => {
            request.program == program && matches!(owner, "Planner" | "Tracker" | "Declaration")
        }
        Ok(Probe::Reservation { filing } | Probe::Readback { filing, .. }) => {
            owner == "Tracker" && filing.accepted.intake.program == program
        }
        Err(_) => false,
    }
}

trait Sources {
    fn stages_separately(&self) -> bool {
        false
    }
    fn acceptance(
        &mut self,
        journal: &mut Journal<'_>,
        request: &Intake,
        scope: &Original,
        project: &str,
    ) -> Result<Acceptance, Hold>;
    fn reserve(&mut self, journal: &mut Journal<'_>, filing: &Filing) -> Result<Original, Hold>;
    fn dispatch(
        &mut self,
        filing: &Filing,
        permit: &Original,
        report: &ProblemReport,
    ) -> Result<(), Hold>;
    fn original(
        &mut self,
        journal: &mut Journal<'_>,
        filing: &Filing,
        permit: &Original,
    ) -> Result<Option<Filed>, Hold>;
}

struct Native;

impl Sources for Native {
    fn stages_separately(&self) -> bool {
        true
    }

    fn acceptance(
        &mut self,
        journal: &mut Journal<'_>,
        request: &Intake,
        scope: &Original,
        project: &str,
    ) -> Result<Acceptance, Hold> {
        use crate::plan::authority::coordination::ingress;
        use ix_factory_contracts::Validate;
        let query = Probe::Intake {
            request: request.clone(),
            scope: scope.clone(),
            project: project.into(),
        };
        let planner: PlannerAnswer = ingress::attestation(journal, "Planner", &query)?;
        let existing: Existing = ingress::attestation(journal, "Tracker", &query)?;
        let evidence: DeclaredEvidence = ingress::attestation(journal, "Declaration", &query)?;
        let project = Original {
            issuer: "M31".into(),
            id: project.into(),
        };
        if evidence.requester != request.requester
            || evidence.payload != request.payload
            || evidence.program != request.program
            || evidence.project != project
            || evidence.criterion != planner.criteria
            || planner.owner != request.planner
            || planner.original.subject.kind != "E012"
            || planner.original.subject.issuer != "Planner"
            || planner.original.validate().is_err()
        {
            return Err(Hold::Unverified(
                "exact original M69 intake evidence and E012",
            ));
        }
        let qualification = Qualification {
            planner: planner.original,
            declaration: ingress::require_delivery(journal, "Declaration", &query)?,
            tracker: ingress::require_delivery(journal, "Tracker", &query)?,
            evidence,
        };
        Ok(Acceptance {
            intake: request.clone(),
            scope: scope.clone(),
            existing,
            evidence: journal::key("M69", &qualification)?,
            criteria: planner.criteria,
            project,
            owner: planner.owner,
            qualification: Some(qualification),
        })
    }

    fn reserve(&mut self, journal: &mut Journal<'_>, filing: &Filing) -> Result<Original, Hold> {
        crate::plan::authority::coordination::ingress::attestation(
            journal,
            "Tracker",
            &Probe::Reservation {
                filing: filing.clone(),
            },
        )
    }
    fn dispatch(&mut self, _: &Filing, _: &Original, _: &ProblemReport) -> Result<(), Hold> {
        // The protected reservation is the M31 dispatch outbox. The provider owns the write.
        Ok(())
    }
    fn original(
        &mut self,
        journal: &mut Journal<'_>,
        filing: &Filing,
        permit: &Original,
    ) -> Result<Option<Filed>, Hold> {
        crate::plan::authority::coordination::ingress::attestation(
            journal,
            "Tracker",
            &Probe::Readback {
                filing: filing.clone(),
                permit: permit.clone(),
            },
        )
    }
}
pub(crate) fn file(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    report: &ProblemReport,
) -> Result<ProblemReportOutcome, Hold> {
    route(store, p, report, &mut Native)
}

#[implements("FR-068-AC-2", "FR-068-AC-3")]
fn route(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    report: &ProblemReport,
    source: &mut impl Sources,
) -> Result<ProblemReportOutcome, Hold> {
    let mut j = Journal::open(store, p)?;
    let scope = p.scope();
    let project = scope
        .feedback_project
        .as_deref()
        .filter(|x| !x.trim().is_empty())
        .ok_or(Hold::Unverified("feedback project"))?;
    let requester = report
        .reporter
        .as_ref()
        .filter(|s| crate::relay_address::is_valid(s))
        .ok_or(Hold::Unverified("verified requester"))?;
    let fingerprint = report.fingerprint();
    let selected = journal::key("M03", &(p.name(), &scope.scope, project))?;
    let operation = journal::key("M01", &(&selected, &fingerprint))?;
    let outcome = |ticket: String, filing| ProblemReportOutcome {
        filing,
        ticket,
        url: None,
        project: project.into(),
        fingerprint: fingerprint.clone(),
        note_id: None,
    };
    if let Some(Fact::Intake(Record(Action::CreateCase(case)))) = j.get(&operation, "E330") {
        return Ok(outcome(case.ticket.clone(), ResultKind::Linked));
    }
    if let Some(Fact::Intake(Record(Action::Duplicate(a)))) = j.get(&operation, "duplicate") {
        let Existing::Matched(matched) = &a.existing else {
            return Err(Hold::Conflict);
        };
        return Ok(outcome(matched.id.clone(), ResultKind::Linked));
    }
    let payload = journal::digest(report)?;
    let filing = match j.get(&operation, "filing") {
        Some(Fact::Intake(Record(Action::Intent(f)))) if f.accepted.intake.payload == payload => {
            f.clone()
        }
        Some(_) => return Err(Hold::Conflict),
        None => {
            let current = Intake {
                requester: Original {
                    issuer: "Relay".into(),
                    id: requester.clone(),
                },
                request: operation.clone(),
                program: p.name().into(),
                revision: p.revision(),
                planner: Original {
                    issuer: "Relay".into(),
                    id: scope.planner.clone().ok_or(Hold::Stale)?,
                },
                payload,
            };
            let accepted = source.acceptance(&mut j, &current, &selected, project)?;
            if accepted.scope != selected
                || accepted.project.id != project
                || accepted.project.issuer != "M31"
                || accepted.owner != current.planner
                || accepted.criteria.issuer != "planner"
                || matches!(&accepted.existing,Existing::Absent(id) if id.issuer!="M31")
                || accepted.evidence.issuer != "M69"
                || !accepted.evidence.valid()
                || accepted.intake != current
            {
                return Err(Hold::Conflict);
            }
            match decide(&current, None, &Input::Accept(accepted.clone()))? {
                Step::Duplicate(ticket)
                    if ticket.issuer == "M31"
                        && crate::work_scope::is_ticket_identifier(&ticket.id) =>
                {
                    j.append(
                        &operation,
                        "duplicate",
                        Fact::Intake(Record(Action::Duplicate(accepted))),
                    )?;
                    return Ok(outcome(ticket.id, ResultKind::Linked));
                }
                Step::Reserve(f) => {
                    j.append(
                        &operation,
                        "filing",
                        Fact::Intake(Record(Action::Intent(f.clone()))),
                    )?;
                    if source.stages_separately() {
                        return Err(Hold::Unverified("M31 filing reservation pending"));
                    }
                    f
                }
                _ => return Err(Hold::Conflict),
            }
        }
    };
    let permit = match j.get(&operation, "M31") {
        Some(Fact::Intake(Record(Action::Reserved(f, permit)))) if f == &filing => permit.clone(),
        Some(_) => return Err(Hold::Conflict),
        None => {
            let permit = source.reserve(&mut j, &filing)?;
            if !permit.valid() || permit.issuer != "M31" {
                return Err(Hold::Unverified("M31 original reservation"));
            }
            j.append(
                &operation,
                "M31",
                Fact::Intake(Record(Action::Reserved(filing.clone(), permit.clone()))),
            )?;
            // The sealed reservation fences every retry, including a lost dispatch reply.
            let _reply = source.dispatch(&filing, &permit, report);
            if source.stages_separately() {
                return Err(Hold::Unverified("M31 original filing pending"));
            }
            permit
        }
    };
    let readback = source.original(&mut j, &filing, &permit)?;
    let Step::CreateCase(case) = decide(
        &filing.accepted.intake,
        Some(&Step::Reserve(filing.clone())),
        &Input::Readback(readback),
    )?
    else {
        return Err(Hold::Unverified("M31 original filing pending"));
    };
    if case.permit != permit
        || case.tracker.issuer != "M31"
        || !crate::work_scope::is_ticket_identifier(&case.ticket)
    {
        return Err(Hold::Conflict);
    }
    let result = outcome(case.ticket.clone(), ResultKind::Filed);
    j.append(
        &operation,
        "E330",
        Fact::Intake(Record(Action::CreateCase(case))),
    )?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    struct Later {
        duplicate: bool,
        missing: bool,
        reserved: usize,
        sent: usize,
        readable: bool,
    }
    impl Sources for Later {
        fn acceptance(
            &mut self,
            _: &mut Journal<'_>,
            current: &Intake,
            scope: &Original,
            project: &str,
        ) -> Result<Acceptance, Hold> {
            if self.missing {
                return Err(Hold::Unverified("M69"));
            }
            Ok(Acceptance {
                intake: current.clone(),
                scope: scope.clone(),
                existing: if self.duplicate {
                    Existing::Matched(Original {
                        issuer: "M31".into(),
                        id: "T-4".into(),
                    })
                } else {
                    Existing::Absent(journal::key("M31", scope)?)
                },
                evidence: journal::key("M69", scope)?,
                criteria: journal::key("planner", &current.request)?,
                project: Original {
                    issuer: "M31".into(),
                    id: project.into(),
                },
                owner: current.planner.clone(),
                qualification: None,
            })
        }
        fn reserve(&mut self, _: &mut Journal<'_>, f: &Filing) -> Result<Original, Hold> {
            self.reserved += 1;
            journal::key("M31", &f.operation)
        }
        fn dispatch(&mut self, _: &Filing, _: &Original, _: &ProblemReport) -> Result<(), Hold> {
            self.sent += 1;
            Err(Hold::Unverified("lost reply"))
        }
        fn original(
            &mut self,
            _: &mut Journal<'_>,
            f: &Filing,
            permit: &Original,
        ) -> Result<Option<Filed>, Hold> {
            Ok(self.readable.then(|| Filed {
                filing: f.clone(),
                permit: if self.missing {
                    journal::key("M31", &"other").unwrap()
                } else {
                    permit.clone()
                },
                ticket: "T-3".into(),
                tracker: Original {
                    issuer: "M31".into(),
                    id: "stored".into(),
                },
            }))
        }
    }
    #[test]
    #[trace("FR-068-AC-2", "FR-068-AC-3")]
    fn scoped_intake_restarts_after_lost_filing_reply_without_a_second_send() {
        let (mut db, p) = journal::active();
        let mut later = Later {
            duplicate: false,
            missing: true,
            reserved: 0,
            sent: 0,
            readable: false,
        };
        let mut report = ProblemReport {
            kind: crate::problem_report::ProblemKind::Tool,
            tool: "fixture".into(),
            invocation: "check".into(),
            expected: "ready".into(),
            actual: "held".into(),
            symptom: "missing".into(),
            reporter: Some("host:work:lane".into()),
        };
        assert!(route(&mut db, &p, &report, &mut later).is_err());
        later.missing = false;
        assert!(route(&mut db, &p, &report, &mut later).is_err());
        let p = crate::program_registry::fetch(&mut db, p.name()).unwrap();
        later.readable = true;
        later.missing = true;
        assert!(route(&mut db, &p, &report, &mut later).is_err());
        later.missing = false;
        assert_eq!(
            route(&mut db, &p, &report, &mut later).unwrap().ticket,
            "T-3"
        );
        let p = crate::program_registry::fetch(&mut db, p.name()).unwrap();
        assert_eq!(
            route(&mut db, &p, &report, &mut later).unwrap().filing,
            ResultKind::Linked
        );
        report.symptom = "other".into();
        later.duplicate = true;
        assert_eq!(
            route(&mut db, &p, &report, &mut later).unwrap().ticket,
            "T-4"
        );
        assert_eq!((later.reserved, later.sent), (1, 1));
        let p = crate::program_registry::fetch(&mut db, p.name()).unwrap();
        let j = Journal::open(&mut db, &p).unwrap();
        assert_eq!(j.rows.iter().filter(|r| r.stage == "E330").count(), 1);
    }
}
