// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;

fn id(issuer: &str, value: &str) -> Original {
    Original {
        issuer: issuer.into(),
        id: value.into(),
    }
}
fn case() -> Case {
    Case {
        program: "p".into(),
        ticket: "EX-1".into(),
        revision: 9,
        epoch: 2,
    }
}
fn candidate(repo: &str) -> Candidate {
    Candidate {
        repository: repo.into(),
        head: format!("{repo}-head"),
        target: "main".into(),
        pull: 1,
    }
}
fn review() -> Review {
    Review {
        case: case(),
        required: ["a", "b"]
            .into_iter()
            .map(|r| (r.into(), candidate(r)))
            .collect(),
        received: BTreeMap::new(),
        decisions: BTreeMap::new(),
        complete: false,
    }
}
fn fact(repo: &str) -> Merged {
    Merged {
        case: case(),
        candidate: candidate(repo),
        attempt: id("m47-attempt", repo),
        github: id("github", repo),
    }
}
fn judgment(execution: &Merged, permission: Permission) -> Judgment {
    Judgment {
        original: id("m47", &execution.candidate.repository),
        execution: execution.clone(),
        permission,
    }
}
fn record(review: &Review, fact: &Merged, permission: Option<Permission>) -> (Review, Route) {
    let authority = permission.map(|permission| judgment(fact, permission));
    let Decision::Commit(next) = review.merge(fact, authority.as_ref()).unwrap() else {
        panic!()
    };
    assert_eq!(
        next.0.merge(fact, authority.as_ref()),
        Ok(Decision::Replay(next.clone()))
    );
    next
}

#[test]
#[trace("FR-075-AC-21")]
fn partial_merge_refuses_cancellation_and_delivery_is_requested_only_on_the_last_commit() {
    let a = fact("a");
    let b = fact("b");
    let (first, route) = record(&review(), &a, Some(Permission::Authorized));
    assert_eq!(route, Route::Partial);
    assert_eq!(first.cancellation(), Err(Route::RefuseCancellation));
    let mut other = judgment(&b, Permission::Authorized);
    other.execution.case.epoch += 1;
    assert_eq!(first.merge(&b, Some(&other)), Err(Hold::Conflict));
    let (last, route) = record(&first, &b, Some(Permission::Authorized));
    assert_eq!(route, Route::RequestDelivery);
    assert!(last.complete);
    assert_eq!(last.received["a"], a);
    assert_eq!(last.received["b"], b);
}

#[test]
#[trace("FR-075-AC-21")]
fn absent_authorization_is_distinct_from_both_denied_branches() {
    let a = fact("a");
    let (unknown, route) = record(&review(), &a, None);
    assert_eq!(route, Route::AwaitM47);
    assert_eq!(unknown.received["a"], a);
    assert!(unknown.decisions.is_empty());
    assert_eq!(unknown.cancellation(), Err(Route::RefuseCancellation));
    let (partial, route) = record(&unknown, &a, Some(Permission::Denied));
    assert_eq!(route, Route::ReferDivergence);
    assert!(!partial.complete);
    let (full, route) = record(&partial, &fact("b"), Some(Permission::Denied));
    assert_eq!(route, Route::ReferDivergence);
    assert!(full.complete);
}

#[test]
#[trace("FR-057-AC-29")]
fn freeze_and_refreeze_require_original_green_runs_outputs_environment_and_current_policy() {
    let policy = TestPolicy {
        case: case(),
        candidate: candidate("a"),
        environment: "lab".into(),
        revision: id("policy", "7"),
        required: [("suite".into(), ["evidence".into()].into())].into(),
    };
    let green = ResultRecord {
        case: case(),
        candidate: candidate("a"),
        environment: "lab".into(),
        policy: policy.revision.clone(),
        test: "suite".into(),
        run: id("m36", "run"),
        success: true,
        outputs: [("evidence".into(), id("m36", "output"))].into(),
    };
    assert_eq!(
        freeze(
            &policy,
            &policy,
            Freeze::Unchanged,
            false,
            &[],
            Some(&[Finding::Terminal])
        ),
        Ok(())
    );
    assert!(freeze(&policy, &policy, Freeze::Unchanged, false, &[], None).is_err());
    for stage in [Freeze::Initial, Freeze::NewHead] {
        let check = |result: &ResultRecord| {
            freeze(
                &policy,
                &policy,
                stage,
                false,
                std::slice::from_ref(result),
                Some(&[Finding::Terminal]),
            )
        };
        assert_eq!(check(&green), Ok(()));
        let mut failed = green.clone();
        failed.success = false;
        assert!(check(&failed).is_err());
        let mut missing = green.clone();
        missing.outputs.clear();
        assert!(check(&missing).is_err());
        let mut stale = green.clone();
        stale.policy.id = "8".into();
        assert!(check(&stale).is_err());
        let mut changed = green.clone();
        changed.candidate.head = "another".into();
        assert!(check(&changed).is_err());
        let mut wrong = green.clone();
        wrong.environment = "different".into();
        assert!(check(&wrong).is_err());
    }
    assert!(
        freeze(
            &policy,
            &policy,
            Freeze::Unchanged,
            false,
            &[green],
            Some(&[Finding::Answered])
        )
        .is_err()
    );
}

#[test]
#[trace("FR-057-AC-29")]
fn accepted_request_never_resubmits_on_stale_commit_or_lost_ack() {
    let cut = StartCut {
        case: case(),
        program: id("m03", "p"),
        plan: id("m04", "plan"),
        eligible: id("m04", "ready"),
        assignment: id("m12", "assignment"),
        spent_grant: id("m05", "grant"),
        approved_design: id("m02", "approved"),
        adoption: id("m21", "adopted"),
        generation: id("native", "generation"),
        provider: Binding::Accepted {
            case: case(),
            source: "head".into(),
            path: "worktree".into(),
            request: id("build", "req"),
            e163: id("build", "queued"),
            phase: Phase::Queued,
        },
        target: Resume::Building,
    };
    let request = id("m06", "attempt");
    let mut journal = BTreeMap::new();
    let mut changed = cut.clone();
    changed.generation.id = "other".into();
    assert_eq!(
        start(&request, &cut, Some(&changed), &journal),
        Err(Hold::Stale)
    );
    let mut scheduler = cut.clone();
    scheduler.provider = Binding::AdmissionOnly(id("scheduler", "E164"));
    assert!(start(&request, &scheduler, Some(&scheduler), &journal).is_err());
    let Decision::Commit(receipt) = start(&request, &cut, Some(&cut), &journal).unwrap() else {
        panic!()
    };
    journal.insert(request.clone(), (cut.clone(), receipt.clone()));
    assert_eq!(
        start(&request, &cut, None, &journal),
        Ok(Decision::Replay(receipt))
    );
    assert_eq!(
        start(&request, &changed, Some(&changed), &journal),
        Err(Hold::Conflict)
    );
    assert_eq!(journal.len(), 1);
}
