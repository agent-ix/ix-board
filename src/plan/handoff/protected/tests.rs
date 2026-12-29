// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    fs::{self, Permissions},
    io::{Read, Write},
    net::Shutdown,
    os::unix::fs::PermissionsExt,
};

use ix_trace_rs::trace;
use sha2::{Digest, Sha256};

use super::*;
use crate::{
    host_socket::{FRAME_TIMEOUT, tests::current_peer},
    plan::{
        document::{Radius, Status},
        edit::Editor,
        handoff::Use,
    },
    program_review::ProgramScope,
};

const VERIFIER: &str = "host:demo:verifier";
const OWNER: &str = "host:demo:owner";
const LANE: &str = "host:demo:worker";
const REVISION: u64 = 7;
const NOW: i64 = 1_000;

struct Fixture {
    _exports: tempfile::TempDir,
    packs: PackDirs,
    change: Governing,
    batch: Governing,
}

/// Writes a change and a batch lifecycle whose moves the protected runtime checks.
fn fixture() -> Fixture {
    let exports = tempfile::tempdir().unwrap();
    let root = exports.path();
    let mut sources = BTreeMap::new();
    let mut write = |file: &str, data: Value| {
        let bytes = serde_json::to_vec(&data).unwrap();
        fs::create_dir_all(root.join(file).parent().unwrap()).unwrap();
        fs::write(root.join(file), &bytes).unwrap();
        sources.insert(file.to_owned(), format!("{:x}", Sha256::digest(bytes)));
    };
    let moves = [
        ("Ready", "assign", "Assigned"),
        ("Assigned", "start_build", "InReview"),
        ("InReview", "merge", "Merged"),
        ("Merged", "close", "Closed"),
    ];
    let step = |(from, operation, to): (&str, &str, &str)| json!({"from":from,"to":to,"operation":operation,"guard":null});
    write(
        "change/lifecycle.json",
        json!({"format":"lifecycle/1","id":"EX-CHANGE","title":"Example change",
            "states":["Ready","Assigned","InReview","Merged","Closed"],"moves":moves.map(step)}),
    );
    let on = |event: &str| json!({"on":[event]});
    write(
        "change/pack.json",
        json!({"format":"flow-rule-pack/2","lifecycle":"EX-CHANGE","lifecycle_file":"lifecycle.json",
            "process":"Example","domain":"Example","operations":{
                "assign":on("plan.item_assigned"),"start_build":on("build.started"),
                "merge":on("repository.merged"),"close":on("tracker.ticket_closed")}}),
    );
    write(
        "batch/lifecycle.json",
        json!({"format":"lifecycle/1","id":"EX-BATCH","title":"Example batch",
            "states":["Named","Coding"],"moves":[step(("Named","code","Coding"))]}),
    );
    write(
        "batch/pack.json",
        json!({"format":"flow-rule-pack/2","lifecycle":"EX-BATCH","lifecycle_file":"lifecycle.json",
            "process":"Example","domain":"Example","operations":{
                "code":{"on":[{"event":"plan.dispatch_recorded","payload":{"stage":"code"}}]}}}),
    );
    let run =
        json!({"bindings":[{"role":"lead","command_or_producer":"runner","evidence":"receipt"}]});
    write(
        "lifecycle-execution.json",
        json!({"format":"lifecycle-execution/1","lifecycles":{
            "EX-CHANGE":{"operations":{"assign":run,"start_build":run,"merge":run,"close":{"bindings":[]}}},
            "EX-BATCH":{"operations":{"code":{"bindings":[]}}}}}),
    );
    let runtime = json!({"authority":"protected_runtime","entrypoint":"case_reservation",
        "execution":{"role":"lead","command_or_producer":"runner"}});
    let binding = |(from, operation, to): (&str, &str, &str), before: &str, checks: Value| {
        json!({"subject":"change","lifecycle":"EX-CHANGE","from":from,"operation":operation,"to":to,
            "before":before,"evidence":["agreed_interface","landed_code"],"checks":checks})
    };
    let board = |entry: &str| json!({"authority":"board","entrypoint":entry});
    let bindings = json!([
        binding(moves[0], "assign", json!([board("plan_assignment"), runtime])),
        binding(moves[1], "start_build", json!([board("build_dispatch"), runtime])),
        binding(moves[2], "merge", json!([runtime])),
        binding(moves[3], "close", json!([board("tracker_close")])),
        {"subject":"batch_member","lifecycle":"EX-BATCH","from":"Named","operation":"code","to":"Coding",
            "before":"dispatch","evidence":["agreed_interface"],"checks":[board("batch_admission"),
            {"authority":"protected_runtime","entrypoint":"case_reservation"}]},
    ]);
    fs::write(
        root.join("lifecycle-handoffs.json"),
        serde_json::to_vec(&json!({
            "format":"lifecycle-handoffs/1","flow_pack_format":"flow-rule-pack/2",
            "lifecycle_format":"lifecycle/1","execution_format":"lifecycle-execution/1",
            "sources":sources,"bindings":bindings
        }))
        .unwrap(),
    )
    .unwrap();
    let packs = PackDirs {
        change_pack: Some(root.join("change")),
        batch_pack: Some(root.join("batch")),
        landing_pack: None,
        fsl: "fsl".into(),
    };
    let rules = Rules::load(&packs, Box::new(Fsl("fsl".into()))).unwrap();
    let governing = |kind| {
        let kind = rules.of(kind).unwrap();
        Governing {
            handoffs: Bindings::load(kind).unwrap().revision,
            lifecycle: kind.lifecycle.fingerprint().to_owned(),
        }
    };
    Fixture {
        change: governing(Kind::Change),
        batch: governing(Kind::Batch),
        packs,
        _exports: exports,
    }
}

fn operation(change: &str, from: &str, operation: &str, to: &str) -> Operation {
    Operation {
        change: change.into(),
        subject: OperationSubject::Change,
        from: from.into(),
        operation: operation.into(),
        to: to.into(),
    }
}

fn start_build() -> Operation {
    operation("EX-1", "Assigned", "start_build", "InReview")
}

fn merge() -> Operation {
    operation("EX-1", "InReview", "merge", "Merged")
}

/// An operation of another change that needs nothing.
fn unrelated() -> Operation {
    operation("EX-3", "Ready", "assign", "Assigned")
}

fn member() -> Operation {
    Operation {
        subject: OperationSubject::BatchMember,
        ..operation("EX-4", "Named", "code", "Coding")
    }
}

fn agreement() -> Value {
    json!({"kind":"agreed_interface","contract":"v1"})
}

fn landed() -> Value {
    json!({"kind":"landed_code","contract":"v1","repository":"example/repo","revision":"a".repeat(40),"target":"main"})
}

fn observed(output: &str, scope: Value, source: Value) -> Value {
    json!({"claim":{"output":{"provider":"outside","output":output},"revision":2,"scope":scope,
        "reference":format!("record-{output}"),"source":source,"occurred_at":"1970-01-01T00:00:00.100Z"},
        "issuer":VERIFIER,"at_ms":200})
}

fn agreed() -> Value {
    observed(
        "agreement",
        agreement(),
        json!({"kind":"decision","record":"DEC-1"}),
    )
}

/// EX-1 builds on an agreement and merges on landed code. EX-4 is admitted on the agreement.
fn plan(fixture: &Fixture, observations: Value) -> Plan {
    let change = |ticket: &str, state: &str| {
        json!({"ticket":ticket,"repository":"example/repo",
            "status":{"lifecycle":"EX-CHANGE","state":state,"since_ms":0}})
    };
    let path = |ticket: &str| {
        json!({"change":ticket,"lifecycle":fixture.change.lifecycle,
            "change_binding_revision":fixture.change.handoffs,"operations":[
                operation(ticket, "Ready", "assign", "Assigned"),
                operation(ticket, "Assigned", "start_build", "InReview"),
                operation(ticket, "InReview", "merge", "Merged"),
                operation(ticket, "Merged", "close", "Closed")]})
    };
    let mut admitted = path("EX-4");
    admitted["admissions"] = json!([member()]);
    admitted["admission_revision"] = json!(fixture.batch.handoffs);
    let output = |name: &str, scope: Value| {
        json!({"output":{"id":{"provider":"outside","output":name},"owner":OWNER,
            "issuer":VERIFIER,"scope":scope},"revision":2})
    };
    let usage = |name: &str, operation: Operation| json!({"input":{"provider":"outside","output":name},"operation":operation});
    serde_json::from_value(json!({
        "changes":[change("EX-1","Assigned"),change("EX-3","Ready"),change("EX-4","Ready")],
        "batches":[{"name":"b1","repository":"example/repo","members":["EX-4"],
            "status":{"lifecycle":"EX-BATCH","state":"Named","since_ms":0}}],
        "handoffs":{"operation_model":true,"paths":[path("EX-1"),path("EX-3"),admitted],
            "outputs":[output("agreement", agreement()),output("code", landed())],
            "uses":[usage("agreement", start_build()),usage("code", merge()),usage("agreement", member())],
            "observations":observations}
    }))
    .unwrap()
}

fn scope(fixture: &Fixture) -> Scope {
    Scope {
        tenant: "tenant-1".into(),
        case: CaseId::new("case-1").unwrap(),
        program: ProgramId::new("DEMO").unwrap(),
        governing: Approved {
            change: Some(fixture.change.clone()),
            batch_member: Some(fixture.batch.clone()),
        },
        operations: vec![
            start_build(),
            merge(),
            unrelated(),
            member(),
            operation("EX-1", "Merged", "close", "Closed"),
            operation("EX-9", "Ready", "assign", "Assigned"),
            operation("EX-4", "Ready", "assign", "Assigned"),
            operation("EX-4", "Assigned", "start_build", "InReview"),
            operation("EX-4", "InReview", "merge", "Merged"),
        ],
    }
}

fn request(fixture: &Fixture, operation: &Operation, before: &str) -> Value {
    let mut request = json!({"schema":1,"challenge":"challenge-1","request":{
        "kind":"evaluate_named_prerequisites","program":"DEMO","expected_plan_revision":REVISION,
        "cut":{"at":"1970-01-01T00:00:00.500Z"},"operation":operation,"before":before,
        "governing":fixture.change,"correlation":"reservation-1"}});
    if matches!(before, "assign" | "dispatch") {
        request["request"]["lane"] = json!(LANE);
    }
    if !operation.subject.is_change() {
        request["request"]["governing"] = json!(fixture.batch);
        request["request"]["batch"] = json!("b1");
    }
    request
}

fn definition(plan: Plan) -> ProgramDefinition {
    let mut scope = ProgramScope::new("DEMO");
    scope.plan = plan;
    ProgramDefinition::new(REVISION, scope)
}

fn ask_at(fixture: &Fixture, plan: &Plan, request: &Value, now: i64) -> Option<Value> {
    answer(
        &serde_json::to_vec(request).unwrap(),
        &scope(fixture),
        &Sources {
            program: &|_| Some(definition(plan.clone())),
            rules: &|| Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).ok(),
            clock: &|| Timestamp::from_millis(now).ok(),
        },
    )
}

fn decision(fixture: &Fixture, plan: &Plan, request: &Value) -> Value {
    ask_at(fixture, plan, request, NOW).unwrap()["result"]["decision"].clone()
}

#[test]
#[trace("FR-094-AC-3", "FR-094-AC-7")]
fn satisfied_names_each_direct_and_earlier_input_and_the_first_expiry() {
    let fixture = fixture();
    let mut agreed = agreed();
    agreed["claim"]["expires_at_ms"] = json!(5_000);
    let mut code = observed(
        "code",
        landed(),
        json!({"kind":"repository","pull_request":{"repository":"example/repo","number":5},"revision":"a".repeat(40)}),
    );
    code["claim"]["expires_at_ms"] = json!(4_000);
    let mut plan = plan(&fixture, json!([agreed, code]));
    let answer = ask_at(
        &fixture,
        &plan,
        &request(&fixture, &start_build(), "start_build"),
        NOW,
    )
    .unwrap();
    assert_eq!(answer["schema"], 1);
    assert_eq!(answer["challenge"], "challenge-1");
    let result = &answer["result"];
    for (field, expected) in [
        ("correlation", json!("reservation-1")),
        ("tenant", json!("tenant-1")),
        ("case", json!("case-1")),
        ("program", json!("DEMO")),
        ("operation", json!(start_build())),
        ("before", json!("start_build")),
        ("governing", json!(fixture.change)),
        ("plan_revision", json!(REVISION)),
        ("evaluated_at", json!(Timestamp::from_millis(NOW).unwrap())),
    ] {
        assert_eq!(result[field], expected, "{field}");
    }
    assert_eq!(
        result["decision"],
        json!({"verdict":"satisfied","expires_at_ms":5_000,"inputs":[{
            "input":{"provider":"outside","output":"agreement"},"declared_at":2,"scope":agreement(),
            "issuer":VERIFIER,"reference":"record-agreement","source":{"kind":"decision","record":"DEC-1"},
            "occurred_at":Timestamp::from_millis(100).unwrap(),"recorded_at_ms":200,"expires_at_ms":5_000
        }]})
    );
    plan.changes[0].status.state = "InReview".into();
    let later = decision(&fixture, &plan, &request(&fixture, &merge(), "merge"));
    assert_eq!(later["verdict"], "satisfied");
    assert_eq!(later["expires_at_ms"], 4_000);
    assert_eq!(later["inputs"].as_array().unwrap().len(), 2);
    assert_eq!(
        decision(&fixture, &plan, &request(&fixture, &unrelated(), "assign")),
        json!({"verdict":"satisfied","inputs":[]})
    );
    let member = ask_at(
        &fixture,
        &plan,
        &request(&fixture, &member(), "dispatch"),
        NOW,
    )
    .unwrap();
    assert_eq!(member["result"]["batch"], "b1");
    assert_eq!(member["result"]["decision"]["verdict"], "satisfied");
}

#[test]
#[trace("FR-094-AC-4", "FR-094-AC-6")]
fn each_unmet_input_holds_only_its_dependants_as_plan_commands_do() {
    let fixture = fixture();
    let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
    let edited = |edit: &dyn Fn(&mut Value)| {
        let mut one = agreed();
        edit(&mut one);
        one
    };
    let cases = [
        (json!([agreed()]), None),
        (json!([]), Some("unobserved")),
        (
            json!([edited(&|o| o["claim"]["expires_at_ms"] = json!(NOW))]),
            Some("expired"),
        ),
        (
            json!([edited(&|o| o["withdrawn"] = json!(true))]),
            Some("withdrawn"),
        ),
        (
            json!([
                agreed(),
                edited(&|o| o["claim"]["reference"] = json!("other"))
            ]),
            Some("conflicting"),
        ),
        (
            json!([edited(&|o| o["issuer"] = json!("host:demo:stranger"))]),
            Some("unverified"),
        ),
        (
            json!([edited(&|o| o["claim"]["revision"] = json!(1))]),
            Some("unverified"),
        ),
    ];
    for (observations, reason) in cases {
        let plan = plan(&fixture, observations);
        let given = decision(
            &fixture,
            &plan,
            &request(&fixture, &start_build(), "start_build"),
        );
        let gate = super::super::check(&plan, &rules, &start_build(), NOW);
        assert_eq!(gate.is_ok(), given["verdict"] == "satisfied", "{reason:?}");
        if let Some(reason) = reason {
            assert_eq!(given["verdict"], "held");
            assert_eq!(given["holds"].as_array().unwrap().len(), 1);
            let hold = &given["holds"][0];
            assert_eq!(hold["reason"], reason);
            assert_eq!(hold["owner"], OWNER);
            assert_eq!(hold["declared_at"], 2);
            assert_eq!(hold["expected"], agreement());
            assert_eq!(
                hold["input"],
                json!({"provider":"outside","output":"agreement"})
            );
        }
        let member = decision(&fixture, &plan, &request(&fixture, &member(), "dispatch"));
        assert_eq!(member["verdict"], given["verdict"]);
        let other = decision(&fixture, &plan, &request(&fixture, &unrelated(), "assign"));
        assert_eq!(other["verdict"], "satisfied");
    }
}

#[test]
#[trace("FR-094-AC-5")]
fn each_reason_no_decision_can_be_made_is_named() {
    let fixture = fixture();
    let ready = plan(&fixture, json!([agreed()]));
    let build = request(&fixture, &start_build(), "start_build");
    let unavailable = |plan: &Plan, request: &Value, reason: &str| {
        assert_eq!(
            decision(&fixture, plan, request),
            json!({"verdict":"unavailable","reason":reason})
        );
    };
    let missing = answer(
        &serde_json::to_vec(&build).unwrap(),
        &scope(&fixture),
        &Sources {
            program: &|_| None,
            rules: &|| None,
            clock: &|| Timestamp::from_millis(NOW).ok(),
        },
    )
    .unwrap();
    assert_eq!(missing["result"]["plan_revision"], Value::Null);
    assert_eq!(missing["result"]["decision"]["reason"], "plan_unavailable");

    let mut request_at = build.clone();
    request_at["request"]["expected_plan_revision"] = json!(REVISION - 1);
    unavailable(&ready, &request_at, "plan_revision_changed");
    for (at, known_at) in [
        ("1970-01-01T00:00:01.001Z", None),
        ("1970-01-01T00:00:00.500Z", Some("1970-01-01T00:00:00.400Z")),
        ("1970-01-01T00:00:00.199Z", None),
        ("1970-01-01T00:00:00.099Z", Some("1970-01-01T00:00:00.500Z")),
    ] {
        let mut request = build.clone();
        request["request"]["cut"] = json!({"at":at});
        if let Some(known_at) = known_at {
            request["request"]["cut"]["known_at"] = json!(known_at);
        }
        unavailable(&ready, &request, "cut_unusable");
    }
    let mut apart = build.clone();
    apart["request"]["cut"] =
        json!({"at":"1970-01-01T00:00:00.100Z","known_at":"1970-01-01T00:00:00.200Z"});
    assert_eq!(decision(&fixture, &ready, &apart)["verdict"], "satisfied");

    for edit in [
        (|plan: &mut Plan| plan.handoffs.paths[0].change_binding_revision = None) as fn(&mut Plan),
        |plan| plan.handoffs.paths[0].change_binding_revision = Some("another".into()),
        |plan| plan.handoffs.paths[0].lifecycle = "another".into(),
    ] {
        let mut plan = ready.clone();
        edit(&mut plan);
        unavailable(&plan, &build, "model_unverified");
    }
    unavailable(
        &ready,
        &request(&fixture, &start_build(), "merge"),
        "operation_unbound",
    );
    let mut closing = ready.clone();
    closing.changes[0].status.state = "Merged".into();
    unavailable(
        &closing,
        &request(
            &fixture,
            &operation("EX-1", "Merged", "close", "Closed"),
            "close",
        ),
        "operation_unbound",
    );
    unavailable(
        &ready,
        &request(
            &fixture,
            &operation("EX-9", "Ready", "assign", "Assigned"),
            "assign",
        ),
        "operation_undeclared",
    );
    let mut dropped = ready.clone();
    dropped.handoffs.paths[0]
        .operations
        .retain(|step| *step != start_build());
    unavailable(&dropped, &build, "operation_undeclared");
    let admit = request(&fixture, &member(), "dispatch");
    for edit in [
        (|plan: &mut Plan| plan.handoffs.paths[2].admission_revision = Some("another".into()))
            as fn(&mut Plan),
        |plan| plan.batches[0].status.lifecycle = "ANOTHER".into(),
        |plan| plan.changes[2].status.lifecycle = "ANOTHER".into(),
    ] {
        let mut plan = ready.clone();
        edit(&mut plan);
        unavailable(&plan, &admit, "model_unverified");
    }
    let mut other = admit.clone();
    other["request"]["batch"] = json!("b2");
    unavailable(&ready, &other, "batch_changed");
    let mut left = ready.clone();
    left.batches[0].members.clear();
    unavailable(&left, &admit, "batch_changed");

    let mut moved = ready.clone();
    moved.changes[0].status.state = "Ready".into();
    unavailable(&moved, &build, "operation_not_current");
    moved.changes[0].status.state = "InReview".into();
    assert_eq!(decision(&fixture, &moved, &build)["verdict"], "satisfied");
    moved.changes[0].status.state = "Merged".into();
    unavailable(&moved, &build, "operation_not_current");
    let mut ended = ready.clone();
    ended.changes[0].status.ended = true;
    unavailable(&ended, &build, "operation_not_current");
    let wait: Status = serde_json::from_value(json!({"lifecycle":"EX-CHANGE","state":"Assigned",
        "since_ms":0,"wait":{"reason":"example","since_ms":0,"by":"host:demo:lead","resumes_to":"Assigned"}}))
    .unwrap();
    let mut waiting = ready.clone();
    waiting.changes[0].status.wait.clone_from(&wait.wait);
    unavailable(&waiting, &build, "operation_not_current");
    for edit in [
        (|plan: &mut Plan, _| plan.changes[2].status.ended = true) as fn(&mut Plan, &Status),
        |plan, wait| plan.changes[2].status.wait.clone_from(&wait.wait),
        |plan, wait| plan.batches[0].status.wait.clone_from(&wait.wait),
    ] {
        let mut plan = ready.clone();
        edit(&mut plan, &wait);
        unavailable(&plan, &admit, "operation_not_current");
    }
    let mut coding = ready.clone();
    coding.batches[0].status.state = "Coding".into();
    unavailable(&coding, &admit, "operation_not_current");
    coding.handoffs.admitted.push(member());
    assert_eq!(decision(&fixture, &coding, &admit)["verdict"], "satisfied");

    // The checks run in the order of the table: each plan also fails every later one.
    let mut late = build.clone();
    late["request"]["cut"] = json!({"at":"1970-01-01T00:00:00.100Z"});
    unavailable(&moved, &late, "operation_not_current");
    dropped.changes[0].status.state = "Merged".into();
    unavailable(&dropped, &late, "operation_undeclared");
    late["request"]["before"] = json!("merge");
    unavailable(&dropped, &late, "operation_unbound");
    dropped.handoffs.paths[0].change_binding_revision = None;
    unavailable(&dropped, &late, "model_unverified");
    late["request"]["expected_plan_revision"] = json!(REVISION + 1);
    unavailable(&dropped, &late, "plan_revision_changed");
    let mut late = other.clone();
    late["request"]["cut"] = json!({"at":"1970-01-01T00:00:00.100Z"});
    left.changes[2].status.ended = true;
    unavailable(&left, &late, "batch_changed");

    // The export on disk is read for each request.
    let export = fixture
        .packs
        .change_pack
        .as_ref()
        .unwrap()
        .join("pack.json");
    let text = fs::read_to_string(&export).unwrap();
    fs::write(&export, format!("{text}\n")).unwrap();
    unavailable(&ready, &build, "model_unverified");
}

#[test]
#[trace("FR-094-AC-5", "FR-094-AC-6", "FR-081-AC-9")]
fn an_unread_batch_export_never_drops_the_inputs_of_an_admission() {
    let mut fixture = fixture();
    let mut plan = plan(
        &fixture,
        json!([observed(
            "code",
            landed(),
            json!({"kind":"repository",
        "pull_request":{"repository":"example/repo","number":5},"revision":"a".repeat(40)})
        )]),
    );
    plan.handoffs
        .uses
        .retain(|usage| usage.operation != start_build());
    let steps = [
        (
            operation("EX-4", "Assigned", "start_build", "InReview"),
            "start_build",
        ),
        (operation("EX-4", "InReview", "merge", "Merged"), "merge"),
        // EX-1 depends on EX-4, and through it on the admission.
        (merge(), "merge"),
    ];
    let radius: Radius = serde_json::from_value(json!({"depends_on":["EX-4"]})).unwrap();
    plan.changes[0].radius = Some(radius);
    let verdicts = |fixture: &Fixture| {
        let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
        steps.clone().map(|(step, before)| {
            let mut plan = plan.clone();
            plan.status_mut(&step.change)
                .unwrap()
                .state
                .clone_from(&step.from);
            assert!(super::super::check(&plan, &rules, &step, NOW).is_err());
            decision(fixture, &plan, &request(fixture, &step, before))
        })
    };
    for given in verdicts(&fixture) {
        assert_eq!(given["verdict"], "held");
        assert_eq!(given["holds"][0]["reason"], "unobserved");
    }
    fixture.packs.batch_pack = None;
    for given in verdicts(&fixture) {
        assert_eq!(
            given,
            json!({"verdict":"unavailable","reason":"model_unverified"})
        );
    }
}

#[test]
#[trace("FR-094-AC-4", "FR-094-AC-6")]
fn a_member_is_held_with_the_members_dispatched_beside_it() {
    let fixture = fixture();
    let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
    let mut plan = plan(&fixture, json!([agreed()]));
    let beside = Operation {
        change: "EX-3".into(),
        ..member()
    };
    plan.batches[0].members.push("EX-3".into());
    plan.handoffs.paths[1].admissions = vec![beside.clone()];
    plan.handoffs.paths[1].admission_revision = Some(fixture.batch.handoffs.clone());
    let compare = |plan: &Plan| {
        let given = decision(&fixture, plan, &request(&fixture, &member(), "dispatch"));
        let gate = super::super::check_members(plan, &rules, &plan.batches[0].members, NOW, |op| {
            op.operation == "code"
        });
        assert_eq!(gate.is_ok(), given["verdict"] == "satisfied");
        given
    };
    assert_eq!(compare(&plan)["verdict"], "satisfied");
    let usage = |input: &str, operation: Operation| Use {
        input: OutputId {
            provider: "outside".into(),
            output: input.into(),
        },
        operation,
    };
    plan.handoffs.uses.push(usage("code", beside.clone()));
    let given = compare(&plan);
    assert_eq!(given["holds"][0]["operation"], json!(beside));
    assert_eq!(given["holds"][0]["reason"], "unobserved");
}

#[test]
#[trace("FR-094-AC-4")]
fn a_witness_cannot_be_given_the_work_its_own_proof_releases() {
    let fixture = fixture();
    let proof = json!({"kind":"witnessed_proof","criterion":"criterion","candidate":"candidate",
        "case":"case-7","policy":"policy","environment":"example","executor":"host:demo:other"});
    let mut plan = plan(
        &fixture,
        json!([observed(
            "proof",
            proof.clone(),
            json!({"kind":"case","case":"case-7","revision":1,"generation":1,"record":"record-7"})
        )]),
    );
    let id = json!({"provider":"outside","output":"proof"});
    plan.handoffs.outputs.push(
        serde_json::from_value(json!({"output":{"id":id,"owner":OWNER,"issuer":VERIFIER,
            "scope":proof},"revision":2}))
        .unwrap(),
    );
    plan.handoffs
        .uses
        .push(serde_json::from_value(json!({"input":id,"operation":unrelated()})).unwrap());
    let mut request = request(&fixture, &unrelated(), "assign");
    assert_eq!(decision(&fixture, &plan, &request)["verdict"], "satisfied");
    request["request"]["lane"] = json!(VERIFIER);
    assert_eq!(
        decision(&fixture, &plan, &request)["holds"][0]["reason"],
        "unverified"
    );
}

#[test]
#[trace("FR-094-AC-5", "FR-094-AC-6")]
fn an_assignment_is_held_by_the_admission_still_ahead_as_its_gate_is() {
    let mut fixture = fixture();
    let assign = operation("EX-4", "Ready", "assign", "Assigned");
    let request = request(&fixture, &assign, "assign");
    let compare = |fixture: &Fixture, plan: &Plan| {
        let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
        let editor = Editor::new(plan.clone(), &rules, "assign", OWNER, NOW);
        let gate = editor.check_handoff_assignment("EX-4", LANE);
        let given = decision(fixture, plan, &request);
        assert_eq!(gate.is_ok(), given["verdict"] == "satisfied", "{gate:?}");
        given
    };
    let given = compare(&fixture, &plan(&fixture, json!([])));
    assert_eq!(given["holds"][0]["operation"], json!(member()));
    assert_eq!(given["holds"][0]["reason"], "unobserved");
    let ready = plan(&fixture, json!([agreed()]));
    assert_eq!(compare(&fixture, &ready)["verdict"], "satisfied");
    let mut admitted = plan(&fixture, json!([]));
    admitted.batches[0].status.state = "Coding".into();
    assert_eq!(compare(&fixture, &admitted)["verdict"], "satisfied");
    fixture.packs.batch_pack = None;
    assert_eq!(
        compare(&fixture, &ready),
        json!({"verdict":"unavailable","reason":"model_unverified"})
    );
}

#[test]
#[trace("FR-094-AC-5")]
fn a_member_needs_the_change_export_that_links_admissions_to_builds() {
    let fixture = fixture();
    let mut plan = plan(&fixture, json!([agreed()]));
    for path in &mut plan.handoffs.paths {
        path.change_binding_revision = None;
    }
    let request = request(&fixture, &member(), "dispatch");
    let given = |rules: &Rules| {
        let question: Question = serde_json::from_value({
            let mut fields = request["request"].clone();
            fields.as_object_mut().unwrap().remove("kind");
            fields
        })
        .unwrap();
        question.decide(&plan, rules, Timestamp::from_millis(NOW).unwrap())
    };
    let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
    assert!(matches!(given(&rules), Ok(Decision::Satisfied { .. })));
    let packs = PackDirs {
        change_pack: None,
        ..fixture.packs.clone()
    };
    let rules = Rules::load(&packs, Box::new(Fsl("fsl".into()))).unwrap();
    assert_eq!(given(&rules).unwrap_err(), Reason::ModelUnverified);
}

#[test]
#[trace("FR-094-AC-4", "FR-094-AC-6")]
fn a_dispatch_is_judged_on_the_lanes_of_every_member_now_and_after() {
    let fixture = fixture();
    let proof = json!({"kind":"witnessed_proof","criterion":"criterion","candidate":"candidate",
        "case":"case-7","policy":"policy","environment":"example","executor":"host:demo:other"});
    let mut plan = plan(
        &fixture,
        json!([agreed(), {"claim":{
        "output":{"provider":"EX-3","output":"proof"},"revision":2,"scope":proof,"reference":"record-7",
        "source":{"kind":"case","case":"case-7","revision":1,"generation":1,"record":"record-7"},
        "occurred_at":"1970-01-01T00:00:00.100Z"},"issuer":VERIFIER,"at_ms":200}]),
    );
    let id = json!({"provider":"EX-3","output":"proof"});
    plan.handoffs.outputs.push(
        serde_json::from_value(json!({"output":{"id":id,"owner":OWNER,"issuer":VERIFIER,
            "scope":proof},"revision":2}))
        .unwrap(),
    );
    plan.handoffs
        .uses
        .push(serde_json::from_value(json!({"input":id,"operation":member()})).unwrap());
    // EX-3 has no admission of its own, and it supplies the proof.
    plan.batches[0].members.push("EX-3".into());
    let mut request = request(&fixture, &member(), "dispatch");
    let rules = Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).unwrap();
    let gate = |plan: &Plan| {
        super::super::check_members(plan, &rules, &plan.batches[0].members, NOW, |op| {
            op.operation == "code"
        })
    };
    assert!(gate(&plan).is_ok());
    assert_eq!(decision(&fixture, &plan, &request)["verdict"], "satisfied");
    request["request"]["lane"] = json!(VERIFIER);
    assert_eq!(
        decision(&fixture, &plan, &request)["holds"][0]["reason"],
        "unverified"
    );
    // The supplier already works on the witness's lane, and a dispatch leaves it there.
    request["request"]["lane"] = json!(LANE);
    plan.status_mut("EX-3").unwrap().lane = Some(VERIFIER.into());
    assert!(gate(&plan).is_err());
    assert_eq!(
        decision(&fixture, &plan, &request)["holds"][0]["reason"],
        "unverified"
    );
}

#[test]
#[trace("FR-094-AC-2")]
fn a_request_outside_the_host_scope_reads_nothing() {
    let fixture = fixture();
    let reads = Cell::new(0);
    let good = request(&fixture, &start_build(), "start_build");
    let edits: [(&str, Value); 9] = [
        ("/schema", json!(2)),
        ("/challenge", json!("")),
        ("/request/program", json!("OTHER")),
        ("/request/operation/change", json!("EX-2")),
        ("/request/operation/to", json!("Merged")),
        ("/request/governing/handoffs", json!("other")),
        ("/request/governing/lifecycle", json!("other")),
        ("/request/correlation", json!("two words")),
        ("/request/kind", json!("approve")),
    ];
    let mut refused: Vec<Value> = edits
        .into_iter()
        .map(|(field, value)| {
            let mut request = good.clone();
            *request.pointer_mut(field).unwrap() = value;
            request
        })
        .collect();
    for (at, extra) in [
        ("", "tenant"),
        ("/request", "issuer"),
        ("/request/cut", "now"),
        ("/request", "batch"),
    ] {
        let mut request = good.clone();
        request.pointer_mut(at).unwrap()[extra] = json!("b1");
        refused.push(request);
    }
    let mut laned = good.clone();
    laned["request"]["lane"] = json!(LANE);
    refused.push(laned);
    for lane in [Value::Null, json!("someone")] {
        let mut request = request(&fixture, &unrelated(), "assign");
        request["request"]["lane"] = lane;
        refused.push(request);
    }
    let mut unnamed = request(&fixture, &member(), "dispatch");
    unnamed["request"]["batch"] = Value::Null;
    refused.push(unnamed);
    for request in refused {
        let given = answer(
            &serde_json::to_vec(&request).unwrap(),
            &scope(&fixture),
            &Sources {
                program: &|_| {
                    reads.set(reads.get() + 1);
                    None
                },
                rules: &|| None,
                clock: &|| Timestamp::from_millis(NOW).ok(),
            },
        );
        assert!(given.is_none(), "{request}");
    }
    assert_eq!(reads.get(), 0);
}

fn exchange(mut client: UnixStream, request: &Value) -> String {
    let mut bytes = serde_json::to_vec(request).unwrap();
    bytes.push(b'\n');
    client.set_read_timeout(Some(FRAME_TIMEOUT)).unwrap();
    client.write_all(&bytes).unwrap();
    client.shutdown(Shutdown::Write).unwrap();
    let mut response = String::new();
    client.read_to_string(&mut response).unwrap();
    response
}

#[test]
#[trace("FR-094-AC-1", "FR-094-AC-2", "FR-094-AC-7")]
fn service_outlives_a_refused_request_and_never_repeats_an_answer() {
    let fixture = fixture();
    let config = Config {
        schema: SCHEMA,
        socket: PathBuf::new(),
        runtime: current_peer(),
        scope: scope(&fixture),
    };
    let mut withdrawn = agreed();
    withdrawn["withdrawn"] = json!(true);
    let plans = RefCell::new(vec![
        plan(&fixture, json!([withdrawn])),
        plan(&fixture, json!([agreed()])),
        plan(&fixture, json!([agreed()])),
    ]);
    let clock = Cell::new(NOW);
    let good = request(&fixture, &start_build(), "start_build");
    let mut outside = good.clone();
    outside["request"]["program"] = json!("OTHER");
    let (clients, servers): (Vec<_>, Vec<_>) = (0..5).map(|_| UnixStream::pair().unwrap()).unzip();
    let mut clients = clients.into_iter();
    // The first caller leaves without a request.
    drop(clients.next());
    let answers = std::thread::scope(|threads| {
        let asked = threads.spawn(|| {
            [&outside, &good, &good, &good]
                .into_iter()
                .zip(clients)
                .map(|(request, client)| exchange(client, request))
                .collect::<Vec<_>>()
        });
        let ended = serve_connections(
            servers.into_iter().map(Ok),
            &config,
            &Sources {
                program: &|_| plans.borrow_mut().pop().map(definition),
                rules: &|| Rules::load(&fixture.packs, Box::new(Fsl("fsl".into()))).ok(),
                clock: &|| {
                    clock.set(clock.get() + 1);
                    Timestamp::from_millis(clock.get()).ok()
                },
            },
        );
        assert_eq!(ended, Err(host_socket::Error::Socket));
        asked.join().unwrap()
    });
    assert_eq!(answers[0], "");
    let results: Vec<Value> = answers[1..]
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["result"].clone())
        .collect();
    assert_eq!(results[0]["decision"]["verdict"], "satisfied");
    assert_eq!(results[1]["decision"]["verdict"], "satisfied");
    assert_ne!(results[0]["evaluated_at"], results[1]["evaluated_at"]);
    assert_eq!(results[2]["decision"]["holds"][0]["reason"], "withdrawn");
}

#[test]
#[trace("FR-094-AC-1")]
fn another_process_gets_no_answer_and_no_plan_is_read() {
    let fixture = fixture();
    let mut runtime = current_peer();
    runtime.pid += 1;
    let config = Config {
        schema: SCHEMA,
        socket: PathBuf::new(),
        runtime,
        scope: scope(&fixture),
    };
    let (client, server) = UnixStream::pair().unwrap();
    std::thread::scope(|threads| {
        let asked = threads.spawn(move || {
            let mut response = String::new();
            let mut client = client;
            let _ = client.read_to_string(&mut response);
            response
        });
        let ended = serve_connections(
            [Ok(server)],
            &config,
            &Sources {
                program: &|_| panic!("the plan was read"),
                rules: &|| None,
                clock: &|| None,
            },
        );
        assert_eq!(ended, Err(host_socket::Error::Socket));
        assert_eq!(asked.join().unwrap(), "");
    });
}

#[test]
#[trace("FR-094-AC-7")]
fn an_expiry_between_two_requests_changes_the_answer() {
    let fixture = fixture();
    let mut short = agreed();
    short["claim"]["expires_at_ms"] = json!(2_000);
    let plan = plan(&fixture, json!([short]));
    let request = request(&fixture, &start_build(), "start_build");
    let verdict = |now| {
        ask_at(&fixture, &plan, &request, now).unwrap()["result"]["decision"]["verdict"].clone()
    };
    assert_eq!(verdict(1_999), "satisfied");
    assert_eq!(verdict(2_000), "held");
}

#[test]
#[trace("FR-094-AC-1")]
fn configuration_is_private_complete_and_names_one_launch() {
    let fixture = fixture();
    let peer = current_peer();
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    fs::set_permissions(&root, Permissions::from_mode(0o700)).unwrap();
    let path = root.join("config.json");
    let good = json!({"schema":1,"socket":root.join(format!("handoff-{}.sock", "0".repeat(32))),
        "runtime":{"pid":peer.pid,"start_ticks":peer.start_ticks,
            "executable_device":peer.executable_device,"executable_inode":peer.executable_inode},
        "scope":{"tenant":"tenant-1","case":"case-1","program":"DEMO",
            "governing":{"change":fixture.change},"operations":[start_build()]}});
    let read = |config: &Value, mode| {
        let _ = fs::remove_file(&path);
        fs::write(&path, serde_json::to_vec(config).unwrap()).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
        Config::read(&path).map(|_| ())
    };
    assert_eq!(read(&good, 0o600), Ok(()));
    assert_eq!(read(&good, 0o640), Err(host_socket::Error::Config));
    for (field, value) in [
        ("/schema", json!(2)),
        ("/socket", json!(root.join("handoff-1.sock"))),
        ("/runtime/pid", json!(0)),
        ("/scope/tenant", json!("")),
        ("/scope/operations", json!([])),
        ("/scope/operations", json!([member()])),
        ("/scope/governing/change", Value::Null),
    ] {
        let mut config = good.clone();
        *config.pointer_mut(field).unwrap() = value;
        assert_eq!(
            read(&config, 0o600),
            Err(host_socket::Error::Config),
            "{field}"
        );
    }
    let mut extra = good.clone();
    extra["scope"]["issuer"] = json!("anyone");
    assert_eq!(read(&extra, 0o600), Err(host_socket::Error::Config));
    assert_eq!(read(&good, 0o600), Ok(()));
    fs::set_permissions(&root, Permissions::from_mode(0o750)).unwrap();
    assert!(Config::read(&path).is_err());
}
