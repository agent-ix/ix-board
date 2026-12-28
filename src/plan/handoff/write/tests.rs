// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::flow::FlowError;
use crate::flow::fsl::{Evaluation, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};
use crate::plan::edit::Editor;
use crate::plan::handoff::{Missing, Operation};
use crate::plan::rules::{PackDirs, RuleRunner};

const OWNER: &str = "host:demo:owner";
const VERIFIER: &str = "host:demo:verifier";
const LANE: &str = "host:demo:worker";

struct GuardRunner;

impl RuleRunner for GuardRunner {
    fn run(&self, _: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        Ok(jobs
            .iter()
            .map(|job| {
                let verdict = match (job.rule.clause.as_str(), job.facts.get("checked")) {
                    ("FinishOnlyChecked", None) => Verdict::CannotTell,
                    ("FinishOnlyChecked", Some(FactValue::Boolean(false))) => Verdict::Broken,
                    _ => Verdict::Holds,
                };
                Evaluation {
                    verdict,
                    witness: Vec::new(),
                    cause: None,
                }
            })
            .collect())
    }
}

fn rules() -> Rules {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs");
    Rules::load(
        &PackDirs {
            change_pack: Some(root.join("change")),
            batch_pack: Some(root.join("batch")),
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(GuardRunner),
    )
    .unwrap()
}

fn plan() -> Plan {
    let change = |ticket, state| {
        json!({"ticket":ticket,"repository":"example/repo",
        "status":{"lifecycle":"EXAMPLE-JOB","state":state,"since_ms":0}})
    };
    serde_json::from_value(
        json!({"changes":[change("EX-1","Making"),change("EX-2","Taken"),change("EX-3","Listed")]}),
    )
    .unwrap()
}

fn path(change: &str) -> ForwardPath {
    ForwardPath {
        change: change.to_owned(),
        lifecycle: String::new(),
        operations: [
            ("Listed", "clear", "Cleared"),
            ("Cleared", "assign", "Taken"),
            ("Taken", "begin", "Making"),
            ("Making", "present", "Checking"),
            ("Checking", "finish", "Done"),
        ]
        .into_iter()
        .map(|(from, operation, to)| Operation {
            change: change.to_owned(),
            from: from.to_owned(),
            operation: operation.to_owned(),
            to: to.to_owned(),
        })
        .collect(),
    }
}

fn input() -> Input {
    let process = path("EX-1");
    let session = path("EX-2");
    let (agreed, landed, proof) = (
        process.operations[0].clone(),
        session.operations[3].clone(),
        session.operations[4].clone(),
    );
    let output = |output: &str, produced_at: Operation, scope| Output {
        id: OutputId {
            provider: produced_at.change.clone(),
            output: output.to_owned(),
        },
        produced_at: Some(produced_at),
        owner: OWNER.to_owned(),
        issuer: VERIFIER.to_owned(),
        scope,
    };
    let outputs = vec![
        output(
            "contract",
            agreed,
            Scope::AgreedInterface {
                contract: "api-2".to_owned(),
            },
        ),
        output(
            "landed",
            landed,
            Scope::LandedCode {
                contract: "api-2".to_owned(),
                repository: "example/repo".to_owned(),
                target: "main".to_owned(),
                revision: "a".repeat(40),
            },
        ),
        output(
            "proof",
            proof,
            Scope::WitnessedProof {
                criterion: "restart".to_owned(),
                candidate: "case-v2".to_owned(),
                case: "failure".to_owned(),
                policy: "site-1".to_owned(),
                environment: "test".to_owned(),
                executor: LANE.to_owned(),
            },
        ),
    ];
    let uses = [
        session.operations[2].clone(),
        process.operations[3].clone(),
        process.operations[4].clone(),
    ]
    .into_iter()
    .zip(&outputs)
    .map(|(operation, out)| Use {
        operation,
        input: out.id.clone(),
    })
    .collect();
    Input {
        paths: vec![process, session, path("EX-3")],
        outputs,
        uses,
        replace_legacy: Vec::new(),
    }
}

fn apply(plan: &mut Plan, edits: Vec<Edit>) {
    for (_, after) in edits {
        after.apply(plan);
    }
}

fn claim(plan: &Plan, output: &str) -> Claim {
    let out = plan
        .handoffs
        .outputs
        .iter()
        .find(|out| out.output.id.output == output)
        .unwrap();
    Claim {
        output: out.output.id.clone(),
        revision: out.revision,
        scope: out.output.scope.clone(),
        reference: format!("evidence/{output}/1"),
        expires_at_ms: None,
    }
}

fn accept(plan: &mut Plan, output: &str, at: i64) {
    let edits = attest(plan, VERIFIER, claim(plan, output), at).unwrap();
    assert_eq!(edits.len(), 1);
    apply(plan, edits);
}

fn graph<'a>(plan: &'a Plan, rules: &'a Rules, at: i64) -> Graph<'a> {
    Graph::new(
        plan,
        &plan.handoffs,
        Some(&rules.of(Kind::Change).unwrap().lifecycle),
        at,
    )
}

#[test]
#[trace("FR-075-AC-30", "FR-081-AC-9", "FR-090-AC-15")]
fn handoff_stages_release_even_when_predecessor_tickets_are_open() {
    let rules = rules();
    let mut plan = plan();
    plan.batches = serde_json::from_value(json!([{
        "name":"together", "repository":"example/repo", "members":["EX-1","EX-2"],
        "status":{"lifecycle":"EXAMPLE-CRATE", "state":"Named", "since_ms":0}
    }]))
    .unwrap();
    let edits = declarations(&plan, &rules, input(), 4).unwrap();
    apply(&mut plan, edits);
    assert!(
        graph(&plan, &rules, 1).cycle().is_none(),
        "opposite directions at different operations are valid"
    );
    let phase = |ticket: &str, position: usize| path(ticket).operations[position].clone();
    let start = phase("EX-2", 2);
    let integration = phase("EX-1", 3);
    let close = phase("EX-1", 4);
    let initial = graph(&plan, &rules, 1);
    assert_eq!(
        initial.holds(&start)[0].input.as_ref().unwrap().output,
        "contract"
    );
    assert!(initial.holds(&phase("EX-3", 0)).is_empty());
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 1);
    assert_eq!(
        editor.move_item("EX-2", "begin", None).unwrap_err().code,
        PlanCode::Handoff
    );
    assert_eq!(editor.plan, plan);
    accept(&mut plan, "contract", 1);
    assert!(graph(&plan, &rules, 1).holds(&start).is_empty());
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 1);
    editor.move_item("EX-2", "begin", None).unwrap();
    plan = editor.plan;
    assert_eq!(
        graph(&plan, &rules, 1).holds(&integration)[0]
            .input
            .as_ref()
            .unwrap()
            .output,
        "landed"
    );
    accept(&mut plan, "landed", 2);
    let landed = graph(&plan, &rules, 2);
    assert!(landed.holds(&integration).is_empty());
    assert_eq!(
        landed.holds(&close)[0].input.as_ref().unwrap().output,
        "proof"
    );
    let projection = landed.projection();
    let row = |op: &Operation| {
        projection
            .operations
            .iter()
            .find(|row| &row.operation == op)
            .unwrap()
    };
    assert!(row(&integration).wave < row(&close).wave);
    assert_eq!(row(&integration).batch.as_deref(), Some("together"));
    assert_eq!(row(&close).batch.as_deref(), Some("together"));
    assert!(!plan.change("EX-2").unwrap().status.ended);
    accept(&mut plan, "proof", 3);
    assert!(graph(&plan, &rules, 3).holds(&close).is_empty());
    // A redo or return to a stage follows the lifecycle without creating a reverse graph edge.
    let mut editor = Editor::new(plan, &rules, "move", LANE, 3);
    editor.move_item("EX-1", "present", None).unwrap();
    let closure = editor.move_item("EX-1", "finish", None).unwrap_err();
    assert_ne!(closure.code, PlanCode::Handoff);
    assert!(closure.message.contains("FinishOnlyChecked"), "{closure}");
    assert_eq!(editor.plan.status("EX-1").unwrap().state, "Checking");
    editor.move_item("EX-1", "redo", None).unwrap();
    assert_eq!(editor.plan.status("EX-1").unwrap().state, "Making");
}

#[test]
#[trace("FR-075-AC-30", "FR-081-AC-9")]
fn handoff_batch_and_change_waits_refuse_a_real_cycle_at_publication() {
    use crate::program_store::{MemoryStore, ProgramStore};
    let rules = rules();
    let mut plan = plan();
    plan.batches = serde_json::from_value(json!([
        {"name":"p","repository":"example/repo","members":["EX-1"],"waits_on":["q"],"status":{"lifecycle":"EXAMPLE-BATCH","state":"Listed","since_ms":0}},
        {"name":"q","repository":"example/repo","members":["EX-2"],"status":{"lifecycle":"EXAMPLE-BATCH","state":"Listed","since_ms":0}}
    ])).unwrap();
    let edits = declarations(&plan, &rules, input(), 2).unwrap();
    let mut store = MemoryStore::default();
    let mut scope = crate::program_review::ProgramScope::new("DEMO");
    scope.plan = plan;
    crate::program_registry::create(&mut store, &scope, OWNER).unwrap();
    let prior = store.get("DEMO").unwrap().unwrap();
    let events = journal(edits, OWNER, "DEMO", 1).unwrap();
    let write = Write {
        program: "DEMO",
        command: JOURNAL,
        by: OWNER,
        revision: Some(1),
        events: true,
    };
    let error = write_plan(&mut store, &rules, &write, |editor| {
        for event in &events {
            apply_activity(&mut editor.plan, event, true);
            editor.plan.history.push(event.clone());
        }
        Ok(())
    })
    .unwrap_err();
    assert_eq!(error.code, PlanCode::Refused);
    for part in ["cycle", "batch p start", "batch q end", "EX-1/contract"] {
        assert!(
            error.message.contains(part),
            "{} missing {part}",
            error.message
        );
    }
    assert_eq!(store.get("DEMO").unwrap().unwrap().body, prior.body);
    assert_eq!(store.get("DEMO").unwrap().unwrap().revision, prior.revision);
}

#[test]
#[trace("FR-075-AC-31", "FR-075-AC-32", "FR-081-AC-9")]
fn handoff_authority_expiry_conflict_and_withdrawal_hold_only_descendants() {
    let rules = rules();
    let mut plan = plan();
    let mut initial = input();
    initial.uses.push(Use {
        operation: initial.paths[2].operations[1].clone(),
        input: initial.outputs[0].id.clone(),
    });
    let edits = declarations(&plan, &rules, initial, 2).unwrap();
    apply(&mut plan, edits);
    let affected = |plan: &Plan, at| graph(plan, &rules, at).holds(&path("EX-2").operations[2]);
    let mut agreement = claim(&plan, "contract");
    agreement.expires_at_ms = Some(20);
    assert!(attest(&plan, OWNER, agreement.clone(), 10).is_err());
    let mut old = agreement.clone();
    old.revision = 1;
    assert!(attest(&plan, VERIFIER, old, 10).is_err());
    plan.status_mut("EX-2").unwrap().lane = Some(VERIFIER.to_owned());
    assert!(attest(&plan, VERIFIER, claim(&plan, "proof"), 10).is_err());
    plan.status_mut("EX-2").unwrap().lane = None;
    let edits = attest(&plan, VERIFIER, agreement.clone(), 10).unwrap();
    apply(&mut plan, edits);
    assert!(affected(&plan, 19).is_empty());
    assert_eq!(affected(&plan, 20)[0].reason, Missing::Expired);
    assert!(
        attest(&plan, VERIFIER, agreement.clone(), 19)
            .unwrap()
            .is_empty()
    );
    agreement.reference.push_str("-different");
    let edits = attest(&plan, VERIFIER, agreement.clone(), 19).unwrap();
    apply(&mut plan, edits);
    assert_eq!(affected(&plan, 19)[0].reason, Missing::Conflicting);
    let downstream = graph(&plan, &rules, 19).downstream(&agreement.output);
    for consumer in ["EX-2", "EX-3"] {
        assert!(
            downstream
                .iter()
                .any(|path| path.last().unwrap().change == consumer)
        );
    }
    let edits = revoke(&plan, VERIFIER, false, agreement.output).unwrap();
    apply(&mut plan, edits);
    assert_eq!(affected(&plan, 19)[0].reason, Missing::Withdrawn);
    assert!(
        graph(&plan, &rules, 19)
            .holds(&path("EX-3").operations[0])
            .is_empty()
    );
}

#[test]
#[trace("FR-075-AC-30", "FR-081-AC-9")]
fn handoff_replaces_legacy_wait_atomically_and_external_input_has_no_forecast() {
    let rules = rules();
    let mut plan = plan();
    plan.changes[1].radius = Some(Radius {
        depends_on: vec!["EXT-4".to_owned()],
        ..Radius::default()
    });
    assert!(
        serde_json::to_value(&plan)
            .unwrap()
            .get("handoffs")
            .is_none()
    );
    let mut input = input();
    let external = OutputId {
        provider: "EXT-4".to_owned(),
        output: "contract".to_owned(),
    };
    input.outputs.push(Output {
        id: external.clone(),
        produced_at: None,
        owner: OWNER.to_owned(),
        issuer: VERIFIER.to_owned(),
        scope: Scope::AgreedInterface {
            contract: "spec-3".to_owned(),
        },
    });
    input.uses.push(Use {
        operation: input.paths[1].operations[2].clone(),
        input: external.clone(),
    });
    input.replace_legacy.push(ReplaceLegacy {
        provider: "EXT-4".to_owned(),
        consumer: "EX-2".to_owned(),
    });
    let old = plan.clone();
    let edits = declarations(&plan, &rules, input, 2).unwrap();
    let log = journal(edits, OWNER, "DEMO", 1).unwrap();
    for event in &log {
        apply_activity(&mut plan, event, true);
    }
    assert!(plan.change("EX-2").unwrap().radius.is_none());
    let rows = graph(&plan, &rules, 2).projection().operations;
    let start = rows
        .iter()
        .find(|row| row.operation == path("EX-2").operations[2])
        .unwrap();
    assert_eq!(start.wave, None);
    assert!(
        start
            .holds
            .iter()
            .any(|hold| hold.input.as_ref() == Some(&external))
    );
    for event in log.iter().rev() {
        apply_activity(&mut plan, event, false);
    }
    assert_eq!(plan, old);
}

#[test]
#[trace("FR-075-AC-31", "FR-088-AC-25", "FR-090-AC-15")]
fn handoff_replay_uses_the_observation_cut_and_refuses_a_late_discovery_after_revocation() {
    use crate::factory::event::{
        ActivityRecorded, EventId, Moved, NewEvent, Origin, Payload, PullMerged,
    };
    use crate::factory::fold::{Cut, FoldKind, FoldRules, Replay, replay};
    use crate::factory::model::{
        CommitId, ItemId, ProgramId, PullRequestRef, Repository, Source, Subject, Ticket,
        TimeQuality, Timestamp,
    };
    use crate::factory::view::{Section, SectionResult, derive};

    let timestamp = |ms| Timestamp::from_millis(ms).unwrap();
    let rules = rules();
    let mut change_rules = rules.of(Kind::Change).unwrap().clone();
    change_rules.pack.late_discovery.push(serde_json::from_value(json!({
        "operation":"observed_completion", "from":["Listed"], "to":"Done", "on":["repo.pull_merged"], "sets":{"merged":true}
    })).unwrap());
    let fold_rules = FoldRules::new().with(FoldKind::Change, change_rules);
    let mut plan = plan();
    plan.status_mut("EX-1").unwrap().state = "Checking".to_owned();
    let mut input = input();
    input.outputs.remove(0);
    input.outputs.remove(0);
    input.uses.remove(0);
    input.uses.remove(0);
    let mut facts = Vec::new();
    let publish = |facts: &mut Vec<_>, plan: &mut Plan, edits: Vec<Edit>, at, revision| {
        for (index, activity) in journal(edits, OWNER, "DEMO", at)
            .unwrap()
            .into_iter()
            .enumerate()
        {
            apply_activity(plan, &activity, true);
            facts.push(crate::factory::event::Event {
                fact: NewEvent {
                    id: EventId::new(Source::Plan, &format!("DEMO:{revision}:{index}")).unwrap(),
                    subject: Subject::Program(ProgramId::new("DEMO").unwrap()),
                    related: Vec::new(),
                    host: None,
                    event_time: Some(timestamp(at)),
                    time_quality: TimeQuality::Exact,
                    payload: Payload::PlanActivityRecorded(ActivityRecorded { revision, activity }),
                },
                observed_time: timestamp(at),
            });
        }
    };
    let edits = declarations(&plan, &rules, input, 2).unwrap();
    publish(&mut facts, &mut plan, edits, 2, 2);
    let proof = claim(&plan, "proof");
    let edits = attest(&plan, VERIFIER, proof.clone(), 3).unwrap();
    publish(&mut facts, &mut plan, edits, 3, 3);
    let edits = revoke(&plan, VERIFIER, false, proof.output).unwrap();
    publish(&mut facts, &mut plan, edits, 5, 4);
    let replay_input = Replay {
        rules: &fold_rules,
        plan: &plan,
        program: "DEMO",
        plan_revision: 4,
        runner: &GuardRunner,
    };
    let close = |at| crate::factory::event::Event {
        fact: NewEvent {
            id: EventId::new(Source::Repo, &format!("observe:{at}")).unwrap(),
            subject: Subject::PullRequest(PullRequestRef {
                repository: Repository::new("example/repo").unwrap(),
                number: 1,
            }),
            related: vec![Subject::Change(Ticket::new("EX-1").unwrap())],
            host: None,
            event_time: Some(timestamp(at)),
            time_quality: TimeQuality::Exact,
            payload: Payload::RepoPullMerged(PullMerged {
                merge_commit: CommitId::new("merged").unwrap(),
                head: CommitId::new("head").unwrap(),
            }),
        },
        observed_time: timestamp(at),
    };
    let mut earlier = facts.clone();
    earlier.push(close(4));
    let old = replay(
        &replay_input,
        &earlier,
        Cut {
            at: Some(timestamp(4)),
            known_at: None,
        },
    );
    assert!(
        old.moves
            .iter()
            .any(|step| step.item.id == "EX-1" && step.operation == "observed_completion")
    );
    facts.push(close(6));
    let current = replay(&replay_input, &facts, Cut::default());
    assert!(
        current
            .disagreements
            .iter()
            .any(|row| row.item.id == "EX-1" && row.observed.contains("Withdrawn"))
    );
    assert!(!current.moves.iter().any(|step| step.item.id == "EX-1"));
    let view_at = |at| {
        derive(
            &replay_input,
            &facts,
            Cut {
                at: Some(timestamp(at)),
                known_at: None,
            },
            &[Section::Waves, Section::WhyNotMoving],
        )
    };
    let old = view_at(4);
    assert_eq!(old.revision, Some(3));
    let view = view_at(6);
    assert_eq!(view.revision, Some(4));
    let Some(SectionResult::Available { data, .. }) = view.waves else {
        panic!("missing waves")
    };
    let closure = data
        .plan
        .handoffs
        .operations
        .iter()
        .find(|row| row.operation == path("EX-1").operations[4])
        .unwrap();
    assert_eq!(closure.holds[0].reason, Missing::Withdrawn);
    let Some(SectionResult::Available { data, .. }) = view.why_not_moving else {
        panic!("missing why")
    };
    assert!(data["EX-1"].iter().any(|hold| matches!(hold, crate::factory::view::Hold::NamedHandoff { handoff } if handoff.as_ref() == &closure.holds[0])));

    let mut refreshed = plan.clone();
    let mut fresh = claim(&refreshed, "proof");
    fresh.reference = "evidence/proof/fresh".to_owned();
    let edits = attest(&refreshed, VERIFIER, fresh, 8).unwrap();
    publish(&mut facts, &mut refreshed, edits, 8, 5);
    let mut reconciliation = close(9);
    reconciliation.fact.id = EventId::new(Source::Plan, "DEMO:6:0").unwrap();
    reconciliation.fact.subject = Subject::Change(Ticket::new("EX-1").unwrap());
    reconciliation.fact.payload = Payload::PlanMoved(Moved {
        revision: 6,
        item: ItemId::new("EX-1").unwrap(),
        operation: "observed_completion".to_owned(),
        from: "Listed".to_owned(),
        to: "Done".to_owned(),
        guard_not_checked: None,
        r#final: true,
        origin: Origin::Command,
        source: None,
    });
    facts.push(reconciliation);
    let replay_input = Replay {
        plan: &refreshed,
        plan_revision: 6,
        ..replay_input
    };
    let resumed = replay(&replay_input, &facts, Cut::default());
    let item = resumed.items.iter().find(|item| item.id == "EX-1").unwrap();
    assert_eq!(item.state, "Done");
    assert_eq!(item.facts.get("merged"), Some(&true));
}

#[test]
#[trace("FR-055-AC-27", "FR-090-AC-15")]
fn handoff_refusal_cannot_be_downgraded_to_optional_assignment_warning() {
    use crate::plan::assign::{self, Observed, Wanted};
    use crate::program_store::{MemoryStore, ProgramStore};

    let rules = rules();
    let mut plan = plan();
    let edits = declarations(&plan, &rules, input(), 1).unwrap();
    apply(&mut plan, edits);
    let mut scope = crate::program_review::ProgramScope::new("DEMO");
    scope.plan = plan.clone();
    let mut store = MemoryStore::default();
    let program = crate::program_registry::create(&mut store, &scope, OWNER).unwrap();
    let before = store.get("DEMO").unwrap().unwrap();
    let wanted = Wanted {
        tickets: vec!["EX-2".to_owned()],
        lane: LANE.to_owned(),
        ..Wanted::default()
    };
    let outcome = assign::record_with(&mut store, "DEMO", &rules, OWNER, &wanted, true);
    let error = outcome.as_ref().unwrap_err();
    assert_eq!(error.code, PlanCode::Handoff);
    assert!(error.message.contains("EX-1/contract"), "{error}");
    assert!(assign::observe_checked(outcome, false).is_err());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs");
    let packs = PackDirs {
        change_pack: Some(root.join("change")),
        batch_pack: Some(root.join("batch")),
        landing_pack: None,
        fsl: "fsl".into(),
    };
    let scope_refs = BTreeSet::from(["EX-2".to_owned(), "EX-3".to_owned()]);
    assert_eq!(
        assign::check_handoff_scope(&mut store, &program, &packs, LANE, &scope_refs)
            .unwrap_err()
            .code,
        PlanCode::Handoff
    );
    let queue = crate::plan::queue::next(&plan, &rules, LANE).unwrap();
    assert!(queue.handoffs.operations.iter().any(|row| row.next
        && row.operation.change == "EX-2"
        && row.holds[0].input.as_ref().unwrap().output == "contract"));
    assert_eq!(
        store.get("DEMO").unwrap().unwrap().revision,
        before.revision
    );
    let ordinary = Err(PlanError::refused("ordinary recording issue"));
    assert!(matches!(
        assign::observe_checked(ordinary, false),
        Ok(Observed::NotRecorded(_))
    ));
}
