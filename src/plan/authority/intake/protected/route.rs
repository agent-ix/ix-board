// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::{
    problem_report::{Filing as ResultKind, ProblemReport, ProblemReportOutcome},
    program_registry::ProgramDefinition,
    program_store::ProgramStore,
};
use journal::{Fact, Journal};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record(Action);
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
enum Action {
    Duplicate(Acceptance),
    Intent(Filing),
    Reserved(Filing, Original),
    CreateCase(Filed),
    Planned(Box<crate::plan::authority::outcomes::Planned>),
}

/// Qualify and retain the original M01 T12 linkage at the exact governing cut.
#[implements("FR-1701-AC-1")]
pub(in crate::plan::authority) fn planned(
    journal: &mut Journal<'_>,
    wanted: &crate::plan::authority::outcomes::Planned,
) -> Result<bool, Hold> {
    use crate::plan::authority::governing;
    governing::planned_member(journal, wanted)?;
    let original = crate::plan::authority::journal::key(
        "M01",
        &(
            &wanted.binding.request,
            &wanted.binding.intake,
            &wanted.e026,
        ),
    )?;
    if wanted.planned.subject.issuer != original.issuer
        || wanted.planned.subject.issued_id != original.id
        || wanted.planned.revision != wanted.binding.request.revision
    {
        return Err(Hold::Conflict);
    }
    if let Some(prior) = journal.get(&original, "Planned") {
        return if prior == &Fact::Intake(Record(Action::Planned(Box::new(wanted.clone())))) {
            Ok(true)
        } else {
            Err(Hold::Conflict)
        };
    }
    let accepted = journal.rows.iter().any(|row| {
        let Fact::Intake(Record(Action::CreateCase(filed))) = &row.fact else {
            return false;
        };
        let request = &filed.filing.accepted.intake.request;
        request.issuer == wanted.binding.intake.issuer
            && request.id == wanted.binding.intake.issued_id
            && wanted.binding.request.subject.issued_id == request.id
            && filed.ticket == wanted.binding.ticket.issued_id
            && filed.filing.accepted.project.id == wanted.binding.project.issued_id
            && filed.filing.operation.id == wanted.accepted.subject.issued_id
    });
    if !accepted {
        return Err(Hold::Unverified("M01 original accepted tracker linkage"));
    }
    journal.append(
        &original,
        "Planned",
        Fact::Intake(Record(Action::Planned(Box::new(wanted.clone())))),
    )?;
    Ok(false)
}

trait Sources {
    fn acceptance(
        &mut self,
        request: &Intake,
        scope: &Original,
        project: &str,
    ) -> Result<Acceptance, Hold>;
    fn reserve(&mut self, filing: &Filing) -> Result<Original, Hold>;
    fn dispatch(
        &mut self,
        filing: &Filing,
        permit: &Original,
        report: &ProblemReport,
    ) -> Result<(), Hold>;
    fn original(&mut self, filing: &Filing, permit: &Original) -> Result<Option<Filed>, Hold>;
}

impl Sources for journal::Unavailable {
    fn acceptance(&mut self, _: &Intake, _: &Original, _: &str) -> Result<Acceptance, Hold> {
        Err(Hold::Unverified(
            "M01 scoped existing work and M69 evidence",
        ))
    }
    fn reserve(&mut self, _: &Filing) -> Result<Original, Hold> {
        Err(Hold::Unverified("M31 filing reservation"))
    }
    fn dispatch(&mut self, _: &Filing, _: &Original, _: &ProblemReport) -> Result<(), Hold> {
        Err(Hold::Unverified("M31 original dispatch"))
    }
    fn original(&mut self, _: &Filing, _: &Original) -> Result<Option<Filed>, Hold> {
        Err(Hold::Unverified("M31 readback"))
    }
}
pub(crate) fn file(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    report: &ProblemReport,
) -> Result<ProblemReportOutcome, Hold> {
    route(store, p, report, &mut journal::Unavailable)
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
            let accepted = source.acceptance(&current, &selected, project)?;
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
            let permit = source.reserve(&filing)?;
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
            permit
        }
    };
    let readback = source.original(&filing, &permit)?;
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
            })
        }
        fn reserve(&mut self, f: &Filing) -> Result<Original, Hold> {
            self.reserved += 1;
            journal::key("M31", &f.operation)
        }
        fn dispatch(&mut self, _: &Filing, _: &Original, _: &ProblemReport) -> Result<(), Hold> {
            self.sent += 1;
            Err(Hold::Unverified("lost reply"))
        }
        fn original(&mut self, f: &Filing, permit: &Original) -> Result<Option<Filed>, Hold> {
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
