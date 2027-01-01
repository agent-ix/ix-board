// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M05. A queue projection may narrow its lanes, never add authority.

use super::*;
use crate::{automation::Queue, program_review::ProgramScope};
use ix_trace_rs::implements;

#[implements("FR-061-AC-1", "FR-061-AC-2")]
pub(crate) fn permits(program: &ProgramScope, proposed: &Queue, lane: &str) -> bool {
    if program.protected() {
        // A verified-empty activation carries no M04 commitment or M12 spend.
        return false;
    }
    let Some(planner) = program.planner.as_deref() else {
        return false;
    };
    if planner.trim().is_empty()
        || !planner.eq_ignore_ascii_case(&proposed.approved_by)
        || !program.assignment.is_ready_queue()
        || proposed.approval_id.trim().is_empty()
        || !proposed.lanes.iter().any(|l| l.eq_ignore_ascii_case(lane))
    {
        return false;
    }
    let mut matches = program
        .automation
        .queues
        .iter()
        .filter(|q| q.name == proposed.name);
    let Some(grant) = matches.next() else {
        return false;
    };
    matches.next().is_none()
        && grant.approval_id == proposed.approval_id
        && grant.tickets == proposed.tickets
        && grant.target_inventory == proposed.target_inventory
        && grant.approved_by == proposed.approved_by
        && grant.lanes.iter().any(|l| l.eq_ignore_ascii_case(lane))
}

mod custody {
    mod route;
    use super::*;
    #[cfg(test)]
    pub(crate) use route::assigned;
    pub(crate) use route::{Record, assign, spent};
    use std::collections::BTreeSet;

    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(in crate::plan::authority) struct Grant {
        pub(in crate::plan::authority) program: String,
        pub(in crate::plan::authority) revision: u64,
        pub(in crate::plan::authority) plan: Original,
        pub(in crate::plan::authority) approval: Original,
        pub(in crate::plan::authority) predecessor: Original,
        pub(in crate::plan::authority) members: BTreeSet<String>,
        pub(in crate::plan::authority) lanes: BTreeSet<String>,
    }
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(in crate::plan::authority) struct Claim {
        pub(in crate::plan::authority) grant: Grant,
        pub(in crate::plan::authority) ticket: String,
        pub(in crate::plan::authority) lane: String,
        pub(in crate::plan::authority) reservation: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    pub(in crate::plan::authority) struct Spend {
        pub(in crate::plan::authority) claim: Claim,
        pub(in crate::plan::authority) assignment: Original,
        pub(in crate::plan::authority) epoch: u64,
        pub(in crate::plan::authority) e036: Original,
    }
    impl Claim {
        #[implements("FR-1572-AC-1", "FR-061-AC-2")]
        pub(in crate::plan::authority) fn qualify(
            &self,
            p: &crate::program_registry::ProgramDefinition,
            rows: &[journal::Record],
        ) -> Result<(), Hold> {
            let index = p
                .scope()
                .originals
                .as_ref()
                .ok_or(Hold::Unverified("M04 publication"))?;
            if Record::conflicts(rows, self)
                || index.finished()
                || index.governing_id() != self.grant.plan.id
                || self.grant.program != p.name()
                || self.grant.approval.issuer != "M05"
                || self.grant.plan.issuer != "M04"
                || self.grant.predecessor.issuer != "M04"
                || self.reservation.issuer != "M12"
                || self.grant.revision > p.revision()
                || rows
                    .iter()
                    .filter(|r| r.stage == "E029")
                    .filter_map(|r| match &r.fact {
                        journal::Fact::Plan(record) => {
                            record.member(&self.grant.plan, &self.ticket)
                        }
                        _ => None,
                    })
                    .filter(|(_, verification)| **verification == self.grant.predecessor)
                    .count()
                    != 1
            {
                return Err(Hold::Stale);
            }
            State {
                enabled: self.grant.clone(),
                claim: None,
                spent: BTreeMap::new(),
            }
            .reserve(self)?;
            Ok(())
        }
        #[implements("FR-1572-AC-1", "FR-061-AC-2")]
        pub(in crate::plan::authority) fn spend(
            &self,
            assignment: &Original,
            epoch: u64,
        ) -> Result<Spend, Hold> {
            let spend = Spend {
                claim: self.clone(),
                assignment: assignment.clone(),
                epoch,
                e036: journal::key("M05", &self.reservation)?,
            };
            State {
                enabled: self.grant.clone(),
                claim: Some(self.clone()),
                spent: BTreeMap::new(),
            }
            .consume(&spend)?;
            Ok(spend)
        }
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    struct State {
        enabled: Grant,
        claim: Option<Claim>,
        spent: BTreeMap<String, Spend>,
    }

    impl State {
        #[implements("FR-061-AC-2")]
        fn reserve(&self, claim: &Claim) -> Result<Decision<Claim>, Hold> {
            let grant = &self.enabled;
            if grant != &claim.grant {
                return Err(Hold::Stale);
            }
            if !grant.approval.valid()
                || !grant.plan.valid()
                || !grant.predecessor.valid()
                || !claim.reservation.valid()
                || grant.program.trim().is_empty()
                || grant.revision == 0
            {
                return Err(Hold::Unverified(
                    "grant, governing plan, predecessor or M12 reservation",
                ));
            }
            if !grant.members.contains(&claim.ticket)
                || !grant.lanes.contains(&claim.lane)
                || self.spent.contains_key(&claim.ticket)
                || self
                    .spent
                    .values()
                    .any(|s| s.claim.reservation == claim.reservation)
            {
                return Err(Hold::Refused(
                    "unavailable grant member, lane or reservation",
                ));
            }
            match &self.claim {
                Some(prior) if prior == claim => Ok(Decision::Replay(prior.clone())),
                Some(_) => Err(Hold::Conflict),
                None => Ok(Decision::Commit(claim.clone())),
            }
        }
        /// Proposal for the joint epoch/spend write. Return and E085 never remove spend.
        fn consume(&self, spend: &Spend) -> Result<Decision<Spend>, Hold> {
            if let Some(prior) = self.spent.get(&spend.claim.ticket) {
                return if prior == spend {
                    Ok(Decision::Replay(prior.clone()))
                } else {
                    Err(Hold::Conflict)
                };
            }
            if self.claim.as_ref() != Some(&spend.claim) || spend.claim.grant != self.enabled {
                return Err(Hold::Stale);
            }
            if !spend.e036.valid()
                || !spend.assignment.valid()
                || spend.epoch == 0
                || self
                    .spent
                    .values()
                    .any(|prior| prior.e036 == spend.e036 || prior.assignment == spend.assignment)
            {
                return Err(Hold::Unverified("joint assignment and grant commit"));
            }
            Ok(Decision::Commit(spend.clone()))
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use ix_trace_rs::trace;
        #[test]
        #[trace("FR-061-AC-2")]
        fn claim_is_exclusive_and_return_cannot_restore_a_spent_member() {
            let id = |v: &str| Original {
                issuer: "test".into(),
                id: v.into(),
            };
            let grant = Grant {
                program: "p".into(),
                revision: 1,
                plan: id("plan"),
                approval: id("approved"),
                predecessor: id("complete"),
                members: ["x".into()].into(),
                lanes: ["a".into(), "b".into()].into(),
            };
            let claim = Claim {
                grant: grant.clone(),
                ticket: "x".into(),
                lane: "a".into(),
                reservation: id("m12"),
            };
            let mut state = State {
                enabled: grant,
                claim: None,
                spent: BTreeMap::new(),
            };
            let mut other = claim.clone();
            other.grant.revision += 1;
            assert_eq!(state.reserve(&other), Err(Hold::Stale));
            other = claim.clone();
            other.lane = "c".into();
            assert!(state.reserve(&other).is_err());
            assert_eq!(state.reserve(&claim), Ok(Decision::Commit(claim.clone())));
            state.claim = Some(claim.clone());
            other.lane = "b".into();
            assert_eq!(state.reserve(&other), Err(Hold::Conflict));
            let spend = Spend {
                claim: claim.clone(),
                assignment: id("assigned"),
                epoch: 1,
                e036: id("E036"),
            };
            assert_eq!(state.consume(&spend), Ok(Decision::Commit(spend.clone())));
            state.spent.insert("x".into(), spend.clone());
            state.claim = None;
            assert_eq!(state.consume(&spend), Ok(Decision::Replay(spend)));
            assert!(state.reserve(&other).is_err());
        }
    }
}
#[cfg(test)]
pub(super) use custody::Grant;
#[cfg(test)]
pub(crate) use custody::assigned;
pub(super) use custody::{Claim, Spend};
pub(crate) use custody::{Record, assign, spent};
