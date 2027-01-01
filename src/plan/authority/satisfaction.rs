// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M04-T15 requests one protected disposition. T16 projects it without effects.

use super::*;
use crate::plan::{delivery, document::Plan};

/// A terminal projection is a reason to ask for the original decision.
/// The ordinary editor has neither the protected E029 nor M06 receipts.
/// Even complete delivery records cannot supply those originals.
#[implements("FR-097-AC-8")]
pub(crate) fn pending(plan: &Plan) -> Option<&'static str> {
    if plan.delivery.ticket_delivery.is_empty()
        || plan.changes.is_empty()
        || !plan.changes.iter().all(|change| change.status.ended)
    {
        return None;
    }
    if !delivery::anchored(plan) {
        return Some("M04 requires exact governing ticket delivery declarations");
    }
    Some(
        "M04-CommitSatisfaction requires the governing E029 and each original M06 terminal receipt before E326",
    )
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Outcome {
    case: Case,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lineage: Option<Lineage>,
    terminal: Terminal,
    receipt: Original,
}

/// A terminal case can advance beyond the member adopted by E029. The
/// owner's original E040 ties that later revision to this assignment.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Lineage {
    pub(super) start: Original,
    pub(super) terminal: Case,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Governing {
    program: String,
    revision: u64,
    committed: Original,
    members: BTreeMap<String, Case>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Cut {
    governing: Governing,
    outcomes: BTreeMap<String, Outcome>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Satisfied {
    request: Original,
    cut: Cut,
    e326: Original,
}

#[implements("FR-097-AC-8")]
fn commit(
    current: &Governing,
    request: &Original,
    cut: &Cut,
    event: &Original,
    prior: Option<&Satisfied>,
) -> Result<Decision<Satisfied>, Hold> {
    if let Some(result) = prior {
        return if result.request == *request && result.cut == *cut && result.e326 == *event {
            Ok(Decision::Replay(result.clone()))
        } else {
            Err(Hold::Conflict)
        };
    }
    if current != &cut.governing {
        return Err(Hold::Stale);
    }
    if !request.valid()
        || !event.valid()
        || !current.committed.valid()
        || current.revision == 0
        || current.members.is_empty()
        || !current.members.keys().eq(cut.outcomes.keys())
    {
        return Err(Hold::Unverified(
            "governing M04 membership and complete M06 outcome cut",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (ticket, case) in &current.members {
        let outcome = &cut.outcomes[ticket];
        if !case.valid()
            || case.program != current.program
            || case.ticket != *ticket
            || *case != outcome.case
            || !outcome.receipt.valid()
            || !seen.insert(&outcome.receipt)
        {
            return Err(Hold::Unverified("original M06 terminal receipt for member"));
        }
    }
    Ok(Decision::Commit(Satisfied {
        request: request.clone(),
        cut: cut.clone(),
        e326: event.clone(),
    }))
}

fn project<'a>(
    governing: &Governing,
    e326: &Original,
    original: Option<&'a Satisfied>,
) -> Result<&'a Cut, Hold> {
    let receipt = original.ok_or(Hold::Unverified("M04-CommitSatisfaction"))?;
    if receipt.cut.governing != *governing || receipt.e326 != *e326 {
        return Err(Hold::Conflict);
    }
    Ok(&receipt.cut)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-097-AC-8")]
    fn satisfaction_binds_each_terminal_original_and_replays_without_reevaluation() {
        let id = |s: &str| Original {
            issuer: "test".into(),
            id: s.into(),
        };
        let members = ["A", "B"]
            .into_iter()
            .map(|ticket| {
                (
                    ticket.to_owned(),
                    Case {
                        program: "p".into(),
                        ticket: ticket.into(),
                        revision: 3,
                        epoch: 1,
                    },
                )
            })
            .collect();
        let plan = Governing {
            program: "p".into(),
            revision: 5,
            committed: id("commit"),
            members,
        };
        let mut cut = Cut {
            governing: plan.clone(),
            outcomes: BTreeMap::new(),
        };
        let request = id("request");
        let event = id("E326");
        assert!(commit(&plan, &request, &cut, &event, None).is_err());
        for (ticket, terminal) in [("A", Terminal::Closed), ("B", Terminal::Cancelled)] {
            cut.outcomes.insert(
                ticket.into(),
                Outcome {
                    case: plan.members[ticket].clone(),
                    lineage: None,
                    terminal,
                    receipt: id(ticket),
                },
            );
        }
        let Decision::Commit(receipt) = commit(&plan, &request, &cut, &event, None).unwrap() else {
            panic!()
        };
        let mut newer = plan.clone();
        newer.revision += 1;
        assert_eq!(
            commit(&newer, &request, &cut, &event, None),
            Err(Hold::Stale)
        );
        assert_eq!(
            commit(&newer, &request, &cut, &event, Some(&receipt)),
            Ok(Decision::Replay(receipt.clone()))
        );
        cut.outcomes.get_mut("A").unwrap().case.epoch += 1;
        assert!(commit(&plan, &request, &cut, &event, None).is_err());
        assert_eq!(
            commit(&plan, &request, &cut, &event, Some(&receipt)),
            Err(Hold::Conflict)
        );
        assert_eq!(
            project(&plan, &event, Some(&receipt)).unwrap(),
            &receipt.cut
        );
        assert!(project(&newer, &event, Some(&receipt)).is_err());
        assert!(project(&plan, &event, None).is_err());
    }
}

pub(super) mod store;
pub(crate) use store::{Index, Record, controller};
