// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde_json::{Map, Value, json};

use super::{FIRST_TICKET, Rule, ScenarioRecipe, Selection, facts_for_branch};

pub(super) const ADMIT_RULE: &str = "BuildWaitAdmit";

#[derive(Clone, Copy)]
enum Admission {
    Empty,
    Bound,
    Partial,
    Conflict,
}

impl Admission {
    fn identity(self) -> Value {
        let mut identity = json!({
            "case_id": "fixture-build-case",
            "ticket": FIRST_TICKET,
            "parent_session": "00000000-0000-7000-8000-000000000003",
            "assignment_generation": "generation-1",
            "request_id": "fixture-provider-request-1"
        });
        match self {
            Self::Empty => {}
            Self::Bound => {
                identity["job_id"] = json!("fixture-job-1");
                identity["attempt_id"] = json!("fixture-attempt-1");
            }
            Self::Partial => {
                identity["job_id"] = json!("fixture-job-1");
            }
            Self::Conflict => {
                identity["job_id"] = json!("fixture-job-1");
                identity["attempt_id"] = json!("fixture-attempt-2");
            }
        }
        identity
    }
}

type Pair = (Admission, Admission);

struct Recipe {
    id: &'static str,
    pair: Pair,
    change: Change,
    refusal: Option<Option<&'static str>>,
}

enum Change {
    None,
    Fact(&'static str, Option<bool>),
    Identity(&'static str, &'static str),
}

impl Recipe {
    const fn matched(id: &'static str, pair: Pair) -> Self {
        Self {
            id,
            pair,
            change: Change::None,
            refusal: None,
        }
    }

    const fn bad_pair(id: &'static str, pair: Pair, reason: &'static str) -> Self {
        Self {
            refusal: Some(Some(reason)),
            ..Self::matched(id, pair)
        }
    }

    const fn fact(id: &'static str, pair: Pair, fact: &'static str, value: Option<bool>) -> Self {
        Self {
            change: Change::Fact(fact, value),
            refusal: Some(if value.is_none() { Some(fact) } else { None }),
            ..Self::matched(id, pair)
        }
    }

    const fn wrong_scope(id: &'static str, field: &'static str, value: &'static str) -> Self {
        Self {
            change: Change::Identity(field, value),
            refusal: Some(Some(field)),
            ..Self::matched(id, LIVE)
        }
    }

    fn input(&self, phase: &str, facts: &Map<String, Value>) -> ScenarioRecipe {
        let (expected, observed) = self.pair;
        let mut input = json!({
            "kind": "request_build",
            "phase": phase,
            "state": "Building",
            "facts": facts,
            "expected": expected.identity(),
            "observed": observed.identity(),
        });
        match self.change {
            Change::None => {}
            Change::Fact(fact, value) => input["facts"][fact] = json!(value),
            Change::Identity(field, value) => input["observed"][field] = json!(value),
        }
        let selection = self.refusal.map_or_else(
            || Selection::Ticket(FIRST_TICKET.into()),
            Selection::BuildRefused,
        );
        ScenarioRecipe {
            id: format!("request-build-{phase}-{}", self.id),
            input,
            selection,
            branch: 0,
        }
    }
}

use Admission::{Bound, Conflict, Empty, Partial};

const QUEUED: Pair = (Empty, Empty);
const NEW_ADMISSION: Pair = (Empty, Bound);
const LIVE: Pair = (Bound, Bound);
const ACCEPTED: &str = "accepted_nonterminal_build_request_verified";
const STOP_PAIR: &str = "stop_admission_binding_matches";
const ADMIT_PAIR: &str = "admission_binding_compatible";
const WAKE_PAIR: &str = "terminal_request_binding_matches";
const TERMINAL_ORDER: &str = "terminal_build_verified";

const REGISTER: &[Recipe] = &[
    Recipe::matched("accepted-queued", QUEUED),
    Recipe::matched("same-request-after-read-budget", QUEUED),
    Recipe::matched("accepted-admitted", NEW_ADMISSION),
    Recipe::wrong_scope("wrong-request", "request_id", "other-request"),
    Recipe::wrong_scope("wrong-generation", "assignment_generation", "generation-2"),
    Recipe::fact("unaccepted-submission", QUEUED, ACCEPTED, Some(false)),
    Recipe::fact(
        "live-v1-registration",
        QUEUED,
        "registration_binding_matches",
        Some(false),
    ),
];

const STOP: &[Recipe] = &[
    Recipe::matched("accepted-queued", QUEUED),
    Recipe::matched("same-queued-request-after-read-budget", QUEUED),
    Recipe::matched("admission-bound", LIVE),
    Recipe::matched("queued-observation-before-cancellation", QUEUED),
    Recipe::bad_pair("admission-not-yet-bound", NEW_ADMISSION, STOP_PAIR),
    Recipe::bad_pair("partial-bound-attempt", (Partial, Bound), STOP_PAIR),
    Recipe::bad_pair("conflicting-bound-attempt", (Bound, Conflict), STOP_PAIR),
    Recipe::fact("provider-admission-unknown", QUEUED, STOP_PAIR, None),
    Recipe::fact(
        "case-move-due",
        QUEUED,
        "lane_dispositions_permit_wait",
        Some(false),
    ),
];

const ADMIT: &[Recipe] = &[
    Recipe::matched("queued-then-admitted", NEW_ADMISSION),
    Recipe::matched("same-pair-idempotent", LIVE),
    Recipe::matched("first-provider-read-terminal-with-admission", NEW_ADMISSION),
    Recipe::bad_pair("partial-provider-pair", (Empty, Partial), ADMIT_PAIR),
    Recipe::bad_pair("partial-stored-pair", (Partial, Bound), ADMIT_PAIR),
    Recipe::bad_pair("conflicting-provider-pair", (Bound, Conflict), ADMIT_PAIR),
    Recipe::bad_pair("missing-provider-pair", QUEUED, ADMIT_PAIR),
    Recipe::fact(
        "admission-unverified",
        NEW_ADMISSION,
        "build_admission_verified",
        None,
    ),
];

const WAKE: &[Recipe] = &[
    Recipe::matched("queued-then-admitted-then-succeeded", LIVE),
    Recipe::matched("queued-then-cancelled", QUEUED),
    Recipe::matched("queued-then-refused", QUEUED),
    Recipe::matched("queued-cancellation-between-read-and-stop-commit", QUEUED),
    Recipe::fact(
        "queued-past-budget-still-nonterminal",
        QUEUED,
        TERMINAL_ORDER,
        Some(false),
    ),
    Recipe::fact("provider-order-unknown", QUEUED, TERMINAL_ORDER, None),
    Recipe::fact(
        "provider-order-contradictory",
        QUEUED,
        TERMINAL_ORDER,
        Some(false),
    ),
    Recipe::bad_pair("terminal-after-unbound-admission", NEW_ADMISSION, WAKE_PAIR),
    Recipe::bad_pair("terminal-conflicting-attempt", (Bound, Conflict), WAKE_PAIR),
    Recipe::fact("never-admitted-unverified", QUEUED, WAKE_PAIR, None),
    Recipe::fact(
        "terminal-delivery-already-claimed",
        QUEUED,
        "delivery_unclaimed",
        Some(false),
    ),
    Recipe::fact(
        "original-accepted-stop-mismatch",
        QUEUED,
        "accepted_wait_stop_matches",
        Some(false),
    ),
];

pub(super) fn scenarios(rule: &Rule) -> Result<Option<Vec<ScenarioRecipe>>, String> {
    let (phase, recipes) = match rule.id.as_str() {
        "BuildWaitRegister" => ("register", REGISTER),
        "BuildWaitStop" => ("stop", STOP),
        ADMIT_RULE => ("admit", ADMIT),
        "BuildWaitWake" => ("wake", WAKE),
        _ => return Ok(None),
    };
    if rule.branches.len() != 1 {
        return Err(format!(
            "{} requires exactly one request build branch",
            rule.id
        ));
    }
    let facts = facts_for_branch(rule, 0)?;
    Ok(Some(
        recipes
            .iter()
            .map(|recipe| recipe.input(phase, &facts))
            .collect(),
    ))
}
