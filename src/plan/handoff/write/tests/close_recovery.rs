// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::{
    factory::{log::FactoryLog, model::ProgramId},
    plan::{cli::controller_transaction, document::Event, observe::Observations},
    program_registry,
    program_review::ProgramScope,
    program_store::MemoryStore,
    tracker::Completion,
};
use sha2::{Digest, Sha256};
use std::{cell::Cell, collections::BTreeMap, rc::Rc};
use tempfile::TempDir;

#[derive(Default)]
struct Tracker {
    calls: Cell<usize>,
    closed: Cell<bool>,
    read_fails: Cell<bool>,
    refs_only: Cell<bool>,
    ambiguous: Cell<Option<bool>>,
}

impl Observations for Rc<Tracker> {
    fn main_head(&self, _: &str) -> Result<String, String> {
        Err("unused".into())
    }

    fn change_facts(&self, _: &str) -> Result<BTreeMap<String, FactValue>, String> {
        Ok(BTreeMap::from([
            ("merged".into(), FactValue::Boolean(true)),
            ("closed".into(), FactValue::Boolean(self.closed.get())),
        ]))
    }

    fn pull_request_heads(&self, _: &str) -> Result<BTreeMap<String, String>, String> {
        Err("unused".into())
    }

    fn closes_ticket(&self, _: &str) -> Result<bool, String> {
        Ok(!self.refs_only.get())
    }

    fn read_close(&self, _: &str) -> Result<bool, String> {
        if self.read_fails.get() {
            Err("tracker read unavailable".into())
        } else {
            Ok(self.closed.get())
        }
    }

    fn close_ticket(&self, _: &str) -> Result<Completion, String> {
        self.calls.set(self.calls.get() + 1);
        if let Some(applied) = self.ambiguous.take() {
            self.closed.set(applied);
            return Err("tracker response was lost".into());
        }
        assert!(!self.closed.replace(true), "a closed ticket was sent again");
        Ok(Completion::Now)
    }
}

fn close_fixture(bound: bool, tracker: &Rc<Tracker>) -> (TempDir, Rules, Plan) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir(root.join("change")).unwrap();
    let definitions = [
        (
            "change/lifecycle.json",
            json!({
                "format":"lifecycle/1","id":"EXAMPLE-CLOSE","title":"Example close",
                "states":["Ready","Integrated","Done"],
                "moves":[
                    {"from":"Ready","to":"Integrated","operation":"integrate","guard":null},
                    {"from":"Integrated","to":"Done","operation":"finish","guard":null}
                ]
            }),
        ),
        (
            "change/pack.json",
            json!({
                "format":"flow-rule-pack/2","lifecycle":"EXAMPLE-CLOSE",
                "lifecycle_file":"lifecycle.json","process":"Example","domain":"Example",
                "closes_ticket":{"merged":true,"closed":false},
                "operations":{"finish":{"on":["tracker.ticket_closed"],
                    "when":{"merged":true,"closed":true},"sets":{"closed":true}}}
            }),
        ),
        (
            "lifecycle-execution.json",
            json!({
                "format":"lifecycle-execution/1","lifecycles":{"EXAMPLE-CLOSE":{
                    "operations":{"finish":{"bindings":[]}}}}
            }),
        ),
    ];
    let sources: BTreeMap<_, _> = definitions
        .into_iter()
        .map(|(path, definition)| {
            let bytes = serde_json::to_vec(&definition).unwrap();
            std::fs::write(root.join(path), &bytes).unwrap();
            (path, format!("{:x}", Sha256::digest(bytes)))
        })
        .collect();
    let bindings = if bound {
        json!([{"subject":"change","lifecycle":"EXAMPLE-CLOSE","from":"Integrated",
            "operation":"finish","to":"Done","before":"close","evidence":["witnessed_proof"],
            "checks":[{"authority":"board","entrypoint":"tracker_close"}]}])
    } else {
        json!([])
    };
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
    let rules = Rules::load(
        &PackDirs {
            change_pack: Some(root.join("change")),
            batch_pack: None,
            landing_pack: None,
            fsl: "fsl".into(),
        },
        Box::new(GuardRunner),
    )
    .unwrap()
    .with_observations(Box::new(Rc::clone(tracker)));
    let kind = rules.of(Kind::Change).unwrap();
    let mut plan: Plan = serde_json::from_value(json!({
        "changes":[{"ticket":"EX-1","repository":"example/repo","status":{
            "lifecycle":kind.lifecycle.id,"state":"Integrated","since_ms":0
        }}],
        "handoffs":{
            "paths":[{"change":"EX-1","lifecycle":kind.lifecycle.fingerprint(),"operations":[
                {"change":"EX-1","from":"Ready","operation":"integrate","to":"Integrated"},
                {"change":"EX-1","from":"Integrated","operation":"finish","to":"Done"}
            ]}],
            "outputs":[{"output":{"id":{"provider":"outside","output":"receipt"},"owner":OWNER,
                "issuer":VERIFIER,"scope":{"kind":"witnessed_proof","criterion":"criterion",
                    "candidate":"candidate","case":"case-1","policy":"policy",
                    "environment":"example","executor":LANE}},"revision":1}],
            "uses":[{"input":{"provider":"outside","output":"receipt"},"operation":{
                "change":"EX-1","from":"Integrated","operation":"finish","to":"Done"}}],
            "observations":[]
        }
    }))
    .unwrap();
    if bound {
        plan.handoffs.operation_model = true;
        plan.handoffs.paths[0].change_binding_revision =
            Some(Bindings::load(kind).unwrap().revision);
    }
    (temp, rules, plan)
}

fn store_with(plan: Plan) -> MemoryStore {
    let mut scope = ProgramScope::new("DEMO");
    scope.plan = plan;
    let mut store = MemoryStore::default();
    program_registry::create(&mut store, &scope, OWNER).unwrap();
    store
}

fn tick(store: &mut MemoryStore, rules: &Rules) -> crate::plan::cli::Changed {
    let program = program_registry::fetch(store, "DEMO").unwrap();
    let events = FactoryLog::new(store, &ProgramId::new("DEMO").unwrap())
        .read()
        .unwrap();
    controller_transaction(
        store,
        &program,
        rules,
        &Write {
            program: "DEMO",
            command: "controller",
            by: OWNER,
            revision: None,
            events: true,
        },
        &events,
    )
    .unwrap()
}

fn named_inputs(plan: &Plan) -> Input {
    Input {
        paths: plan.handoffs.paths.clone(),
        outputs: plan
            .handoffs
            .outputs
            .iter()
            .map(|row| row.output.clone())
            .collect(),
        uses: plan.handoffs.uses.clone(),
        replace_legacy: vec![],
        waves: None,
        environments: None,
        resource_needs: None,
    }
}

#[test]
#[trace("FR-075-AC-33")]
fn handoff_named_result_closes_without_a_close_export_binding() {
    let tracker = Rc::new(Tracker::default());
    tracker.refs_only.set(true);
    let (_temp, rules, mut plan) = close_fixture(false, &tracker);
    let binding = Bindings::load(rules.of(Kind::Change).unwrap()).unwrap();
    assert_eq!(
        binding
            .for_effect(Effect::Close, OperationSubject::Change)
            .count(),
        0
    );
    plan.handoffs.operation_model = true;
    let declared = declarations(&plan, &rules, named_inputs(&plan), 2).unwrap();
    apply(&mut plan, declared);
    assert_eq!(
        plan.handoffs.paths[0].change_binding_revision.as_deref(),
        Some(binding.revision.as_str())
    );
    #[cfg(target_os = "linux")]
    assert_eq!(
        crate::plan::controller::governed_close_operation(&plan, &rules, "EX-1").unwrap(),
        Some(plan.handoffs.uses[0].operation.clone())
    );
    let mut protected = store_with(plan.clone());
    let held = tick(&mut protected, &rules);
    assert!(
        held.skipped
            .iter()
            .any(|skip| skip.reason.contains("Unobserved input outside/receipt"))
    );
    assert_eq!(tracker.calls.get(), 0);

    let mut evidence = claim(&plan, "receipt");
    evidence.occurred_at = Some(Timestamp::EPOCH);
    evidence.source = Some(EvidenceSource::Case {
        case: crate::factory::model::CaseId::new("case-1").unwrap(),
        revision: 1,
        generation: 1,
        record: "example-receipt".into(),
    });
    let accepted = attest(&plan, VERIFIER, evidence, 3).unwrap();
    apply(&mut plan, accepted);

    let mut malformed = plan.clone();
    malformed.handoffs.uses[0].operation.from = "Ready".into();
    let held = tick(&mut store_with(malformed), &rules);
    assert!(
        held.skipped
            .iter()
            .any(|skip| skip.reason.contains("exact plan operation"))
    );
    assert_eq!(tracker.calls.get(), 0);

    tick(&mut store_with(plan), &rules);
    assert_eq!(tracker.calls.get(), 1);
}

#[test]
#[trace("FR-075-AC-30", "FR-075-AC-33", "FR-081-AC-9")]
fn handoff_refuses_unusable_named_close_triggers_before_tracker_effects() {
    let closed = "tracker.ticket_closed";
    let filtered = json!({"event": closed, "payload":{"resolution":"done"}});
    for (trigger, cancels, returns_to_previous, reason) in [
        (
            filtered,
            false,
            false,
            "cannot match the empty close payload",
        ),
        (json!(closed), true, false, "cannot cancel or return"),
        (json!(closed), false, true, "cannot cancel or return"),
    ] {
        let tracker = Rc::new(Tracker::default());
        tracker.refs_only.set(cancels || returns_to_previous);
        let (_temp, rules, plan) = close_fixture(false, &tracker);
        let mut kind = rules.of(Kind::Change).unwrap().clone();
        let rule = kind.pack.operations.get_mut("finish").unwrap();
        rule.on = vec![serde_json::from_value(trigger).unwrap()];
        rule.cancels = cancels;
        rule.returns_to_previous = returns_to_previous;
        let rules = Rules::from_kinds([(Kind::Change, kind)].into(), Box::new(GuardRunner))
            .with_observations(Box::new(Rc::clone(&tracker)));

        let error = declarations(&plan, &rules, named_inputs(&plan), 2).unwrap_err();
        assert!(error.message.contains(reason), "{}", error.message);
        #[cfg(target_os = "linux")]
        assert!(
            crate::plan::controller::governed_close_operation(&plan, &rules, "EX-1")
                .unwrap_err()
                .contains(reason)
        );
        let held = tick(&mut store_with(plan), &rules);
        assert!(held.skipped.iter().any(|skip| skip.reason.contains(reason)));
        assert_eq!(tracker.calls.get(), 0);
    }
}

#[test]
#[trace("FR-075-AC-33")]
fn handoff_review_repair_recovers_pending_close() {
    let tracker = Rc::new(Tracker::default());
    tracker.refs_only.set(true);
    let (_temp, rules, mut plan) = close_fixture(true, &tracker);
    let mut evidence = claim(&plan, "receipt");
    evidence.occurred_at = Some(Timestamp::EPOCH);
    evidence.source = Some(EvidenceSource::Case {
        case: crate::factory::model::CaseId::new("case-1").unwrap(),
        revision: 1,
        generation: 1,
        record: "example-receipt".into(),
    });
    let accepted = attest(&plan, VERIFIER, evidence, 2).unwrap();
    apply(&mut plan, accepted);
    let pending = Event {
        at_ms: 1,
        by: OWNER.into(),
        command: "controller".into(),
        item: "EX-1".into(),
        source: Some("tracker-close-authorized".into()),
        other: Some("finish".into()),
        reason: Some("authorized tracker close".into()),
        ..Event::default()
    };
    plan.history.push(pending.clone());

    let mut no_proof = plan.clone();
    no_proof.handoffs.observations.clear();
    tick(&mut store_with(no_proof), &rules);
    assert_eq!(tracker.calls.get(), 0);
    let mut active = plan.clone();
    active.history[0].at_ms = crate::work_scope::now_ms();
    tick(&mut store_with(active), &rules);
    assert_eq!(tracker.calls.get(), 0);

    let mut interrupted = store_with(plan.clone());
    tracker.read_fails.set(true);
    tick(&mut interrupted, &rules);
    assert_eq!(tracker.calls.get(), 0);
    tracker.read_fails.set(false);
    tracker.ambiguous.set(Some(false));
    tick(&mut interrupted, &rules);
    assert_eq!(tracker.calls.get(), 1);
    assert!(!tracker.closed.get());
    tick(&mut interrupted, &rules);
    assert_eq!(tracker.calls.get(), 2);
    assert!(tracker.closed.replace(false));

    let mut applied = store_with(plan);
    tracker.ambiguous.set(Some(true));
    tick(&mut applied, &rules);
    assert_eq!(tracker.calls.get(), 3);
    assert!(tracker.closed.get());
    let report = tick(&mut applied, &rules);
    assert!(
        report
            .events
            .iter()
            .any(|event| { event.source.as_deref() == Some("tracker-close-reconciled") })
    );
    let program = program_registry::fetch(&mut applied, "DEMO").unwrap();
    assert_eq!(program.scope().plan.changes[0].status.state, "Done");
    assert_eq!(tracker.calls.get(), 3);
}
