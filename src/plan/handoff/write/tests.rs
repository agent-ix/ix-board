// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::{
    flow::{
        FlowError,
        fsl::{Evaluation, Job, Verdict},
        pack::{FactValue, Pack},
    },
    plan::{
        edit::Editor,
        handoff::{Missing, Operation},
        rules::{PackDirs, RuleRunner},
    },
};

const OWNER: &str = "host:demo:owner";
const VERIFIER: &str = "host:demo:verifier";
const LANE: &str = "host:demo:worker";

mod close_recovery;

fn with_member_pack(temp: &tempfile::TempDir) -> Rules {
    use sha2::{Digest, Sha256};
    let root = temp.path();
    std::fs::create_dir(root.join("batch")).unwrap();
    let mut sources = std::collections::BTreeMap::new();
    let mut write = |file: &str, data: serde_json::Value| {
        let bytes = serde_json::to_vec(&data).unwrap();
        std::fs::write(root.join(file), &bytes).unwrap();
        sources.insert(file.to_owned(), format!("{:x}", Sha256::digest(bytes)));
    };
    let steps = [
        ("Named", "design", "Designing"),
        ("Named", "code", "Coding"),
        ("Designing", "code", "Coding"),
    ];
    write(
        "batch/lifecycle.json",
        json!({
            "format":"lifecycle/1","id":"EXAMPLE-MEMBER","title":"Example member",
            "states":["Named","Designing","Coding"],
            "moves":steps.map(|(from,operation,to)| json!({"from":from,"to":to,"operation":operation,"guard":null}))
        }),
    );
    write(
        "batch/pack.json",
        json!({
            "format":"flow-rule-pack/2","lifecycle":"EXAMPLE-MEMBER","lifecycle_file":"lifecycle.json",
            "process":"Example","domain":"Example",
            "operations":{
                "design":{"on":[{"event":"plan.dispatch_recorded","payload":{"stage":"spec"}}]},
                "code":{"on":[{"event":"plan.dispatch_recorded","payload":{"stage":"code"}}]}
            }
        }),
    );
    write(
        "lifecycle-execution.json",
        json!({"format":"lifecycle-execution/1","lifecycles":{}}),
    );
    let bindings = steps.map(|(from, operation, to)| json!({
        "subject":"batch_member","lifecycle":"EXAMPLE-MEMBER",
        "from":from,"operation":operation,"to":to,"before":"dispatch","evidence":["agreed_interface"],
        "checks":[{"authority":"board","entrypoint":"batch_admission"}]
    }));
    std::fs::write(
        root.join("lifecycle-handoffs.json"),
        serde_json::to_vec(&json!({
            "format":"lifecycle-handoffs/1","flow_pack_format":"flow-rule-pack/2",
            "lifecycle_format":"lifecycle/1","execution_format":"lifecycle-execution/1",
            "sources":sources,"bindings":bindings
        }))
        .unwrap(),
    )
    .unwrap();
    let existing = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs");
    Rules::load(
        &PackDirs {
            change_pack: Some(existing.join("change")),
            batch_pack: Some(root.join("batch")),
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(GuardRunner),
    )
    .unwrap()
}

#[test]
#[trace("FR-075-AC-33")]
fn handoff_loads_the_configured_factory_export_set() {
    use crate::plan::observe::Observations;
    use crate::tracker::Completion;
    use std::{cell::Cell, collections::BTreeMap, rc::Rc};

    struct ReferencePull(Rc<Cell<u32>>);
    impl Observations for ReferencePull {
        fn main_head(&self, _: &str) -> Result<String, String> {
            Err("unused".into())
        }

        fn change_facts(&self, _: &str) -> Result<BTreeMap<String, FactValue>, String> {
            Ok(BTreeMap::from([
                ("merged".into(), FactValue::Boolean(true)),
                ("closed".into(), FactValue::Boolean(self.0.get() > 0)),
                ("cancelled".into(), FactValue::Boolean(false)),
            ]))
        }

        fn pull_request_heads(&self, _: &str) -> Result<BTreeMap<String, String>, String> {
            Ok(BTreeMap::new())
        }

        fn closes_ticket(&self, _: &str) -> Result<bool, String> {
            Ok(false)
        }

        fn close_ticket(&self, _: &str) -> Result<Completion, String> {
            self.0.set(self.0.get() + 1);
            Ok(Completion::Now)
        }
    }

    let Some(root) = std::env::var_os("IX_BOARD_TEST_HANDOFF_RULES").map(PathBuf::from) else {
        return;
    };
    let rules = Rules::load(
        &PackDirs {
            change_pack: Some(root.join("code-factory-change")),
            batch_pack: Some(root.join("code-factory-batch")),
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(GuardRunner),
    )
    .unwrap();
    let change = Bindings::load(rules.of(Kind::Change).unwrap()).unwrap();
    let batch = Bindings::load(rules.of(Kind::Batch).unwrap()).unwrap();
    assert_eq!(
        change
            .for_effect(Effect::Close, OperationSubject::Change)
            .count(),
        1
    );
    assert_eq!(
        batch
            .for_effect(Effect::Dispatch, OperationSubject::BatchMember)
            .count(),
        3
    );
    let operation = change
        .for_effect(Effect::Close, OperationSubject::Change)
        .next()
        .unwrap()
        .operation("EX-1");
    let lifecycle = &rules.of(Kind::Change).unwrap().lifecycle;
    let mut plan: Plan = serde_json::from_value(json!({
        "changes":[{"ticket":"EX-1","repository":"example/repo","status":{
            "lifecycle":lifecycle.id,"state":operation.from,"since_ms":0
        }}]
    }))
    .unwrap();
    plan.handoffs.operation_model = true;
    plan.handoffs.paths.push(ForwardPath {
        change: "EX-1".into(),
        lifecycle: lifecycle.fingerprint().into(),
        change_binding_revision: Some(change.revision),
        operations: vec![operation.clone()],
        admissions: vec![],
        admission_revision: None,
    });
    let id = OutputId {
        provider: "outside".into(),
        output: "receipt".into(),
    };
    plan.handoffs.uses.push(Use {
        input: id.clone(),
        operation,
    });
    plan.handoffs.outputs.push(Declaration {
        output: Output {
            id,
            produced_at: None,
            owner: OWNER.into(),
            issuer: VERIFIER.into(),
            scope: Scope::WitnessedProof {
                criterion: "example criterion".into(),
                candidate: "example candidate".into(),
                case: "case-1".into(),
                policy: "example policy".into(),
                environment: "test environment".into(),
                executor: LANE.into(),
            },
        },
        revision: 1,
    });
    let calls = Rc::new(Cell::new(0));
    let mut drifted = rules.of(Kind::Change).unwrap().clone();
    drifted.pack.operations.get_mut("close").unwrap().on.clear();
    let drifted = Rules::from_kinds([(Kind::Change, drifted)].into(), Box::new(GuardRunner))
        .with_observations(Box::new(ReferencePull(calls.clone())));
    let rules = rules.with_observations(Box::new(ReferencePull(calls.clone())));
    use crate::plan::cli::{controller_transaction, idle_controller};
    use crate::program_store::MemoryStore;
    let set_up = |plan: Plan| {
        let mut scope = crate::program_review::ProgramScope::new("DEMO");
        scope.plan = plan;
        let mut store = MemoryStore::default();
        crate::program_registry::create(&mut store, &scope, OWNER).unwrap();
        let program = crate::program_registry::fetch(&mut store, "DEMO").unwrap();
        (store, program)
    };
    let write = Write {
        program: "DEMO",
        command: "controller",
        by: OWNER,
        revision: None,
        events: true,
    };
    let (mut store, program) = set_up(plan.clone());
    controller_transaction(&mut store, &program, &rules, &write, &[]).unwrap();
    assert_eq!(calls.get(), 0);
    let mut evidence = claim(&plan, "receipt");
    assert!(attest(&plan, VERIFIER, evidence.clone(), 11).is_err());
    evidence.occurred_at = Some(Timestamp::EPOCH);
    evidence.source = Some(EvidenceSource::Case {
        case: crate::factory::model::CaseId::new("case-1").unwrap(),
        revision: 1,
        generation: 1,
        record: "record-1".into(),
    });
    let edits = attest(&plan, VERIFIER, evidence, 11).unwrap();
    apply(&mut plan, edits);
    let (mut store, program) = set_up(plan);
    assert!(
        idle_controller(&program, &rules, &write, &[])
            .unwrap()
            .is_none()
    );
    let stale = Write {
        revision: Some(0),
        ..write.clone()
    };
    assert_eq!(
        controller_transaction(&mut store, &program, &rules, &stale, &[])
            .unwrap_err()
            .code,
        PlanCode::StaleRevision
    );
    let drift = controller_transaction(&mut store, &program, &drifted, &write, &[]).unwrap();
    assert!(
        drift
            .skipped
            .iter()
            .any(|skip| skip.operation == "close ticket")
    );
    assert_eq!(calls.get(), 0);
    let program = crate::program_registry::fetch(&mut store, "DEMO").unwrap();
    let log = crate::factory::log::FactoryLog::new(
        &mut store,
        &crate::factory::model::ProgramId::new("DEMO").unwrap(),
    )
    .read()
    .unwrap();
    store.conflicts = 1;
    assert_eq!(
        controller_transaction(&mut store, &program, &rules, &write, &log)
            .unwrap_err()
            .code,
        PlanCode::StaleRevision
    );
    assert_eq!(calls.get(), 0);
    let program = crate::program_registry::fetch(&mut store, "DEMO").unwrap();
    controller_transaction(&mut store, &program, &rules, &write, &log).unwrap();
    assert_eq!(calls.get(), 1);
}

#[test]
#[trace("FR-075-AC-33", "FR-089-AC-9")]
fn handoff_member_admission_survives_split_and_rejects_export_drift() {
    let temp = tempfile::tempdir().unwrap();
    let rules = with_member_pack(&temp);
    let mut plan = plan();
    plan.handoffs.operation_model = true;
    let batch = |name, members: &[&str]| {
        json!({
            "name":name,"repository":"example/repo","members":members,
            "status":{"lifecycle":"EXAMPLE-MEMBER","state":"Named","since_ms":0}
        })
    };
    plan.batches
        .push(serde_json::from_value(batch("both", &["EX-2", "EX-3"])).unwrap());
    let mut data = input();
    data.uses.clear();
    data.outputs.retain(|output| output.id.output == "contract");
    let member = |from: &str, operation: &str, to: &str| Operation {
        change: "EX-2".into(),
        subject: OperationSubject::BatchMember,
        from: from.into(),
        operation: operation.into(),
        to: to.into(),
    };
    let design = member("Named", "design", "Designing");
    let code = member("Designing", "code", "Coding");
    data.paths[1].admissions = vec![design.clone(), code.clone()];
    for operation in [design, code] {
        data.uses.push(Use {
            input: data.outputs[0].id.clone(),
            operation,
        });
    }
    let edit = declarations(&plan, &rules, data, 2).unwrap();
    apply(&mut plan, edit);
    assert!(
        plan.handoffs
            .uses
            .iter()
            .any(|entry| entry.operation == member("Named", "code", "Coding"))
    );
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 20);
    for op in ["design", "code"] {
        assert_eq!(
            editor.move_item("both", op, None).unwrap_err().code,
            PlanCode::Handoff
        );
    }
    plan.batches[0].members.retain(|member| member != "EX-3");
    plan.batches
        .push(serde_json::from_value(batch("independent", &["EX-3"])).unwrap());
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 20);
    editor.move_item("independent", "design", None).unwrap();
    assert_eq!(
        editor.move_item("both", "design", None).unwrap_err().code,
        PlanCode::Handoff
    );
    let mut evidence = claim(&plan, "contract");
    evidence.occurred_at = Some(Timestamp::EPOCH);
    evidence.source = Some(EvidenceSource::Decision {
        record: "DEC-17".into(),
    });
    let edit = attest(&plan, VERIFIER, evidence, 10).unwrap();
    apply(&mut plan, edit);
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 20);
    editor.move_item("both", "design", None).unwrap();
    editor.move_item("both", "code", None).unwrap();
    let execution = temp.path().join("lifecycle-execution.json");
    let content = std::fs::read_to_string(&execution).unwrap();
    std::fs::write(execution, format!("{content}\n")).unwrap();
    let mut editor = Editor::new(plan, &rules, "move", LANE, 20);
    assert_eq!(
        editor.move_item("both", "design", None).unwrap_err().code,
        PlanCode::Handoff
    );
}

#[test]
#[trace("FR-081-AC-9", "FR-088-AC-26")]
fn handoff_code_admission_remains_a_dependency_after_testing_and_rebatching() {
    let Some(root) = std::env::var_os("IX_BOARD_TEST_HANDOFF_RULES").map(PathBuf::from) else {
        return;
    };
    let rules = Rules::load(
        &PackDirs {
            change_pack: Some(root.join("code-factory-change")),
            batch_pack: Some(root.join("code-factory-batch")),
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(GuardRunner),
    )
    .unwrap();
    let change = rules.of(Kind::Change).unwrap();
    let change_binding = Bindings::load(change).unwrap();
    let batch = Bindings::load(rules.of(Kind::Batch).unwrap()).unwrap();
    let code = batch
        .for_effect(Effect::Dispatch, OperationSubject::BatchMember)
        .map(|binding| binding.operation("EX-1"))
        .find(|operation| operation.operation == "start_code" && operation.from == "Planned")
        .unwrap();
    let start = change_binding
        .for_effect(Effect::StartBuild, OperationSubject::Change)
        .next()
        .unwrap()
        .operation("EX-1");
    let mut plan: Plan = serde_json::from_value(json!({
        "changes":[{"ticket":"EX-1","repository":"example/repo","status":{"lifecycle":change.lifecycle.id,
            "state":"Assigned","since_ms":0}}],
        "batches":[{"name":"old","repository":"example/repo","members":["EX-1"],
            "status":{"lifecycle":"SM-CODE-FACTORY-BATCH","state":"Planned","since_ms":0}}]
    })).unwrap();
    let id = OutputId {
        provider: "outside".into(),
        output: "agreement".into(),
    };
    plan.handoffs.operation_model = true;
    plan.handoffs.paths.push(ForwardPath {
        change: "EX-1".into(),
        lifecycle: change.lifecycle.fingerprint().into(),
        change_binding_revision: Some(change_binding.revision),
        operations: vec![start.clone()],
        admissions: vec![code.clone()],
        admission_revision: Some(batch.revision),
    });
    plan.handoffs.outputs.push(Declaration {
        output: Output {
            id: id.clone(),
            produced_at: None,
            owner: OWNER.into(),
            issuer: VERIFIER.into(),
            scope: Scope::AgreedInterface {
                contract: "v1".into(),
            },
        },
        revision: 1,
    });
    plan.handoffs.uses.push(Use {
        input: id.clone(),
        operation: code.clone(),
    });
    let mut observation = claim(&plan, "agreement");
    observation.source = Some(EvidenceSource::Decision {
        record: "decision-1".into(),
    });
    observation.occurred_at = Some(Timestamp::EPOCH);
    let evidence = attest(&plan, VERIFIER, observation, 2).unwrap();
    apply(&mut plan, evidence);
    let mut editor = Editor::new(plan, &rules, "move", OWNER, 3);
    editor.move_item("old", "start_code", None).unwrap();
    editor.move_item("old", "start_test", None).unwrap();
    let mut plan = editor.plan;
    assert_eq!(plan.batches[0].status.state, "Testing");
    assert_eq!(plan.handoffs.admitted, [code.clone()]);
    let mut replacement = plan.batches[0].clone();
    replacement.name = "replacement".into();
    replacement.status.state = "Planned".into();
    plan.batches[0].members.clear();
    plan.batches.push(replacement);
    let withdrawal = revoke(&plan, VERIFIER, false, id).unwrap();
    apply(&mut plan, withdrawal);
    let graph = Graph::new(&plan, &plan.handoffs, Some(&change.lifecycle), 4)
        .with_admissions(rules.of(Kind::Batch).ok(), Some(change));
    assert_eq!(graph.holds(&start)[0].reason, Missing::Withdrawn);
    assert!(
        graph
            .projection()
            .edges
            .iter()
            .any(|edge| edge.from.as_ref() == Some(&code) && edge.to == start)
    );
}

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
        change_binding_revision: None,
        admissions: Vec::new(),
        admission_revision: None,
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
            subject: super::super::OperationSubject::Change,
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
        waves: None,
        environments: None,
        resource_needs: None,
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
        source: None,
        occurred_at: None,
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
#[trace("FR-075-AC-31", "FR-088-AC-25", "FR-088-AC-26", "FR-090-AC-15")]
fn handoff_replay_uses_the_observation_cut_and_refuses_a_late_discovery_after_revocation() {
    use crate::factory::{
        event::{ActivityRecorded, EventId, Moved, NewEvent, Origin, Payload, PullMerged},
        fold::{Cut, FoldKind, FoldRules, Replay, replay},
        model::{
            CommitId, ItemId, ProgramId, PullRequestRef, Repository, Source, Subject, Ticket,
            TimeQuality, Timestamp,
        },
        view::{Section, SectionResult, derive_with_history_at},
    };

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
    let typed = |events: &[crate::factory::event::Event]| {
        events
            .iter()
            .map(|source| {
                let mut event = source.clone();
                if let Payload::PlanActivityRecorded(record) = &source.payload {
                    event.fact.payload = Payload::PlanHandoffRecorded(Box::new(
                        typed_activity(&record.activity, record.revision).unwrap(),
                    ));
                    let line = event.line().unwrap();
                    assert!(line.contains("\"format\":\"factory-event/2\""));
                    return crate::factory::event::Event::parse(&line).unwrap();
                }
                event
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        old,
        replay(
            &replay_input,
            &typed(&earlier),
            Cut {
                at: Some(timestamp(4)),
                known_at: None
            }
        )
    );
    assert_eq!(
        current,
        replay(&replay_input, &typed(&facts), Cut::default())
    );
    let view_at = |at, sections: &[Section]| {
        derive_with_history_at(
            &replay_input,
            &facts,
            Cut {
                at: Some(timestamp(at)),
                known_at: None,
            },
            sections,
            (
                crate::factory::forecast::ArchiveVersion::Operations,
                Ok(&[]),
            ),
            Some(100),
            Some(Err("no tracker snapshot at the historical cut")),
        )
    };
    let both = &[Section::Waves, Section::WhyNotMoving];
    let why = &[Section::WhyNotMoving];
    let old = view_at(4, both);
    let old_only_gantt = view_at(4, why);
    assert_eq!(old.revision, Some(3));
    assert_eq!(old.revision, old_only_gantt.revision);
    let old_operations = old.gantt.unwrap().handoffs;
    assert_eq!(old_operations, old_only_gantt.gantt.unwrap().handoffs);
    let close_operation = path("EX-1").operations[4].clone();
    let old_closure = old_operations
        .operations
        .iter()
        .find(|row| row.operation == close_operation)
        .unwrap();
    assert!(old_closure.holds.is_empty());
    assert_eq!(old_operations.at_ms, 4);
    let typed_events = typed(&facts);
    let typed_before = derive_with_history_at(
        &replay_input,
        &typed_events,
        Cut {
            at: Some(timestamp(4)),
            known_at: None,
        },
        both,
        (
            crate::factory::forecast::ArchiveVersion::Operations,
            Ok(&[]),
        ),
        Some(100),
        Some(Err("historical fixture")),
    );
    assert_eq!(
        typed_before.gantt.unwrap().handoffs.outputs,
        old_operations.outputs
    );
    let view = view_at(6, both);
    let current_only_gantt = view_at(6, why);
    assert_eq!(view.revision, Some(4));
    assert_eq!(view.revision, current_only_gantt.revision);
    assert_eq!(view.gantt, current_only_gantt.gantt);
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
    assert_eq!(view.gantt.unwrap().handoffs, data.plan.handoffs);
    let typed_after = derive_with_history_at(
        &replay_input,
        &typed_events,
        Cut {
            at: Some(timestamp(6)),
            known_at: None,
        },
        why,
        (
            crate::factory::forecast::ArchiveVersion::Operations,
            Ok(&[]),
        ),
        Some(100),
        Some(Err("historical fixture")),
    );
    assert_eq!(
        typed_after.gantt.unwrap().handoffs.outputs,
        data.plan.handoffs.outputs
    );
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
    use crate::{
        plan::assign::{self, Observed, Wanted},
        program_store::{MemoryStore, ProgramStore},
    };

    let rules = rules();
    let mut plan = plan();
    let edits = declarations(&plan, &rules, input(), 1).unwrap();
    apply(&mut plan, edits);
    let mut scope = crate::program_review::ProgramScope::new("DEMO");
    scope.plan = plan.clone();
    let mut store = MemoryStore::default();
    crate::program_registry::create(&mut store, &scope, OWNER).unwrap();
    let before = store.get("DEMO").unwrap().unwrap();
    let counts = std::cell::Cell::new((0, 0));
    let send = || {
        let (sent, ledger) = counts.get();
        counts.set((sent + 1, ledger + 1));
    };
    let scope_request = Wanted {
        covered: BTreeSet::from(["EX-2".to_owned(), "EX-3".to_owned()]),
        lane: LANE.to_owned(),
        ..Wanted::default()
    };
    let explicit_request = Wanted {
        tickets: vec!["EX-2".to_owned()],
        lane: LANE.to_owned(),
        ..Wanted::default()
    };
    let write = Write {
        program: "DEMO",
        command: "fleet assign",
        by: OWNER,
        revision: Some(before.revision),
        events: true,
    };
    let dispatch = |store: &mut MemoryStore, write: &Write<'_>, wanted: &Wanted| {
        let prepared = match assign::record_at(store, &rules, write, wanted) {
            Ok(None) => Ok(None),
            Ok(Some(recorded)) => Ok(Some(Observed::Recorded(Box::new(recorded)))),
            Err(error) => assign::observe_checked(Err(error), false).map(Some),
        };
        assign::dispatch_after_plan(prepared, send)
    };
    for wanted in [&explicit_request, &scope_request] {
        let error = dispatch(&mut store, &write, wanted).unwrap_err();
        assert!(error.contains("EX-1/contract"), "{error}");
        assert_eq!(counts.get(), (0, 0));
    }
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

    accept(&mut plan, "contract", 2);
    scope.plan = plan;
    let authorized = store
        .put(
            "DEMO",
            Some(before.revision),
            &scope.to_body().unwrap(),
            OWNER,
        )
        .unwrap();
    let write = Write {
        revision: Some(authorized.revision),
        ..write
    };
    store.conflicts = 1;
    let error = dispatch(&mut store, &write, &scope_request).unwrap_err();
    assert!(error.contains("nothing was written"), "{error}");
    assert_eq!(counts.get(), (0, 0));
    let current = store.get("DEMO").unwrap().unwrap();
    let write = Write {
        revision: Some(current.revision),
        ..write
    };
    assert!(dispatch(&mut store, &write, &scope_request).is_ok());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
#[trace("FR-055-AC-27", "FR-090-AC-19")]
fn governed_assignment_checks_open_and_final_batch_reservations() {
    let rules = rules();
    let mut plan = plan();
    plan.changes[1].status.state = "Cleared".into();
    for change in &mut plan.changes[..2] {
        change.radius = Some(Radius {
            files: vec!["src/both.rs".into()],
            ..Radius::default()
        });
    }
    plan.batches = serde_json::from_value(json!([{
        "name": "older", "repository": "example/repo", "members": ["EX-1"],
        "status": {"lifecycle": "EXAMPLE-CRATE", "state": "Packing", "since_ms": 0,
            "lane": "host:demo:elsewhere"},
    }]))
    .unwrap();
    let mut ordinary = Editor::new(plan.clone(), &rules, "fleet assign", OWNER, 4);
    ordinary.assign_on("EX-2", LANE).unwrap();
    assert_eq!(ordinary.plan.changes[1].status.lane.as_deref(), Some(LANE));

    let edits = declarations(&plan, &rules, input(), 1).unwrap();
    apply(&mut plan, edits);
    accept(&mut plan, "contract", 2);
    let mut governed = Editor::new(plan.clone(), &rules, "fleet assign", OWNER, 4);
    let error = governed.assign_on("EX-2", LANE).unwrap_err();
    assert_eq!(error.code, PlanCode::Handoff);
    assert!(error.message.contains("FileConflict"), "{error}");
    assert!(governed.plan.changes[1].status.lane.is_none());

    plan.batches[0].status.state = "Shipped".into();
    plan.batches[0].status.since_ms = 3;
    plan.batches[0].facts.insert("landed".into(), true);
    assert!(!plan.batches[0].status.ended);
    let mut governed = Editor::new(plan, &rules, "fleet assign", OWNER, 4);
    governed.assign_on("EX-2", LANE).unwrap();
    assert_eq!(governed.plan.changes[1].status.lane.as_deref(), Some(LANE));
    assert_eq!(governed.plan.changes[0].status.state, "Making");
}

#[test]
#[trace("FR-081-AC-9")]
fn handoff_requires_the_selected_path_or_declared_recovery() {
    let rules = rules();
    let mut plan = plan();
    let edits = declarations(&plan, &rules, input(), 1).unwrap();
    apply(&mut plan, edits);
    let mut editor = Editor::new(plan.clone(), &rules, "move", LANE, 2);
    let error = editor.move_item("EX-1", "drop", None).unwrap_err();
    assert_eq!(error.code, PlanCode::Handoff);
    assert!(error.message.contains("OffPath"));
    assert_eq!(editor.plan, plan);
    editor.plan.status_mut("EX-1").unwrap().state = "Checking".to_owned();
    editor.move_item("EX-1", "redo", None).unwrap();
    assert_eq!(editor.plan.status("EX-1").unwrap().state, "Making");
    let mut change = rules.of(Kind::Change).unwrap().clone();
    change
        .pack
        .operations
        .entry("drop".to_owned())
        .or_default()
        .cancels = true;
    let rules = Rules::from_kinds([(Kind::Change, change)].into(), Box::new(GuardRunner));
    let mut editor = Editor::new(plan, &rules, "move", LANE, 2);
    editor.move_item("EX-1", "drop", None).unwrap();
    assert!(editor.plan.status("EX-1").unwrap().ended);
}

#[test]
#[trace("FR-075-AC-32")]
fn handoff_landed_scope_requires_a_complete_commit_id() {
    let rules = rules();
    let plan = plan();
    for revision in ["main", "HEAD", "a93c120", "refs/tags/v1"] {
        let mut input = input();
        let Scope::LandedCode {
            revision: actual, ..
        } = &mut input.outputs[1].scope
        else {
            unreachable!()
        };
        *actual = revision.to_owned();
        let error = declarations(&plan, &rules, input, 1).err().unwrap();
        assert!(error.message.contains("EX-2/landed"), "{error}");
    }
    for length in [40, 64] {
        let mut input = input();
        let Scope::LandedCode { revision, .. } = &mut input.outputs[1].scope else {
            unreachable!()
        };
        *revision = "b".repeat(length);
        assert!(declarations(&plan, &rules, input, 1).is_ok());
    }
}

#[test]
#[trace("FR-088-AC-25")]
fn handoff_replay_uses_batch_membership_and_terminal_status_at_each_move() {
    use crate::factory::{
        event::{
            ActivityRecorded, Event as FactoryEvent, Moved, NewEvent, Origin, Payload, PullMerged,
        },
        fold::{Cut, FoldKind, FoldRules, Replay, replay},
        model::{
            CommitId, ItemId, ProgramId, PullRequestRef, Repository, Subject, Ticket, Timestamp,
        },
    };

    let rules = rules();
    let mut change = rules.of(Kind::Change).unwrap().clone();
    change.pack.late_discovery.push(
        serde_json::from_value(json!({
            "operation":"observe_finish", "from":["Listed"], "to":"Done", "on":["repo.pull_merged"]
        }))
        .unwrap(),
    );
    change
        .pack
        .operations
        .entry("drop".to_owned())
        .or_default()
        .cancels = true;
    let fold_rules = FoldRules::new().with(FoldKind::Change, change);
    let mut before = plan();
    before.batches = serde_json::from_value(json!([
        {"name":"first", "repository":"example/repo", "members":["EX-1"], "waits_on":["second"], "status":{"lifecycle":"EXAMPLE-CRATE","state":"Named","since_ms":0}},
        {"name":"second", "repository":"example/repo", "members":["EX-2"], "status":{"lifecycle":"EXAMPLE-CRATE","state":"Named","since_ms":0}}
    ])).unwrap();
    let output = OutputId {
        provider: "supplier".to_owned(),
        output: "receipt".to_owned(),
    };
    let data = Input {
        paths: vec![path("EX-1"), path("EX-2")],
        outputs: vec![Output {
            id: output.clone(),
            produced_at: None,
            owner: OWNER.to_owned(),
            issuer: VERIFIER.to_owned(),
            scope: Scope::AgreedInterface {
                contract: "v2".to_owned(),
            },
        }],
        uses: vec![Use {
            input: output,
            operation: path("EX-2").operations[4].clone(),
        }],
        replace_legacy: Vec::new(),
        waves: None,
        environments: None,
        resource_needs: None,
    };
    let edits = declarations(&before, &rules, data, 2).unwrap();
    let initial = journal(edits, OWNER, "DEMO", 2).unwrap();
    for activity in &initial {
        apply_activity(&mut before, activity, true);
    }
    let mut latest = before.clone();
    latest.batches[0].waits_on.clear();
    latest.batches[1].members.clear();
    let changed = topology_events(&before, &latest, OWNER, "DEMO", 6).unwrap();
    let status = latest.status_mut("EX-2").unwrap();
    status.state = "Dropped".to_owned();
    status.ended = true;
    let event = |id: &str, ms, subject, payload| {
        let ts = Timestamp::from_millis(ms).unwrap();
        FactoryEvent {
            fact: NewEvent::exact(id, ts, subject, payload).unwrap(),
            observed_time: ts,
        }
    };
    let mut facts = Vec::new();
    for (revision, edits) in [(2, initial), (3, changed)] {
        for (index, activity) in edits.into_iter().enumerate() {
            facts.push(event(
                &format!("DEMO:{revision}:{index}"),
                activity.at_ms,
                Subject::Program(ProgramId::new("DEMO").unwrap()),
                Payload::PlanActivityRecorded(ActivityRecorded { revision, activity }),
            ));
        }
    }
    let merge = |at| {
        let pr = PullRequestRef {
            repository: Repository::new("example/repo").unwrap(),
            number: 2,
        };
        let mut fact = event(
            &format!("merge-{at}"),
            at,
            Subject::PullRequest(pr),
            Payload::RepoPullMerged(PullMerged {
                merge_commit: CommitId::new("result").unwrap(),
                head: CommitId::new("head").unwrap(),
            }),
        );
        fact.fact
            .related
            .push(Subject::Change(Ticket::new("EX-1").unwrap()));
        fact
    };
    let early = merge(5);
    facts.push(early.clone());
    facts.push(event(
        "DEMO:4:0",
        7,
        Subject::Change(Ticket::new("EX-2").unwrap()),
        Payload::PlanMoved(Moved {
            revision: 4,
            item: ItemId::new("EX-2").unwrap(),
            operation: "drop".to_owned(),
            from: "Listed".to_owned(),
            to: "Dropped".to_owned(),
            guard_not_checked: None,
            r#final: true,
            origin: Origin::Command,
            source: None,
        }),
    ));
    let late = merge(8);
    facts.push(late.clone());
    let input = Replay {
        rules: &fold_rules,
        plan: &latest,
        program: "DEMO",
        plan_revision: 4,
        runner: &GuardRunner,
    };
    let report = replay(&input, &facts, Cut::default());
    assert!(
        report
            .disagreements
            .iter()
            .any(|row| row.event == early.id && row.observed.contains("supplier/receipt"))
    );
    assert!(
        report
            .moves
            .iter()
            .any(|row| row.event == late.id && row.item.id == "EX-1")
    );
    assert!(!report.moves.iter().any(|row| row.event == early.id));
}
