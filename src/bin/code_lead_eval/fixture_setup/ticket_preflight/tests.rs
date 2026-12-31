// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{cell::Cell, fs, os::unix::fs::PermissionsExt};

use ix_board::WorkspaceSource;
use ix_trace_rs::trace;
use sha2::{Digest, Sha256};

use super::{
    tickets::{FIXTURE_PROJECT, PARENT},
    *,
};
use crate::code_lead_eval::fixture_setup::{
    Launch,
    run::{Execution, admit_before_launch},
    runtime,
};

const DECLARATION: &str = "bd-declaration";
const HELD: &str = "a14baa50-60fc-4571-be45-bd0a80d1449e";
const DUE: &str = "e590f1d8-0c39-4614-84a4-405ab5524287";
const WORKSPACE: &str = "9bb050ed-ba34-4af6-bdeb-94fb77a27daa";
const STATE: &str = "c0719ad7-20dd-4718-a06a-4b913ea33191";
const COMMENT: &str = "c4f35410-7888-45cc-98ee-25f6822db902";
const OWNER: &str = "4ba79bb5-9c97-4517-8efe-762d20d34d0d";
const DRY: &str = "2c0ec6b4-f30b-4bcb-8d7a-ae5de369db47";
const CREATED: &str = "2026-01-01T00:00:01Z";

struct Provider {
    held: Value,
    due: Value,
    parent: Value,
    dry: Value,
    exact_reads: Cell<usize>,
}

impl GraphQl for Provider {
    fn call(&self, query: &str, vars: Value) -> std::result::Result<Value, String> {
        if query.contains("FixtureIssueAuthority") {
            let expected = r#"query FixtureIssueAuthority($identifier: String!) {
                organization { id }
                issue(id: $identifier) {
                    id identifier title description priority sortOrder createdAt updatedAt
                    startedAt completedAt archivedAt trashed state { id name type }
                    team { key } project { id } parent { id } assignee { id name }
                    attachments(first: 50) { nodes { url sourceType metadata } pageInfo { hasNextPage endCursor } }
                    relations(first: 50) { nodes { type issue { id } relatedIssue { id } } pageInfo { hasNextPage endCursor } }
                    inverseRelations(first: 50) { nodes { type issue { id } relatedIssue { id } } pageInfo { hasNextPage endCursor } }
                }
            }"#;
            if !query.split_whitespace().eq(expected.split_whitespace()) {
                return Err("unsupported exact issue operation".into());
            }
            let key = vars["identifier"]
                .as_str()
                .ok_or("missing identifier variable")?;
            if vars != json!({"identifier": key}) {
                return Err("unexpected exact issue variables".into());
            }
            self.exact_reads.set(self.exact_reads.get() + 1);
            let issue = [&self.held, &self.due, &self.parent, &self.dry]
                .into_iter()
                .find(|row| row["identifier"] == key);
            return Ok(json!({"organization":{"id":WORKSPACE},"issue":issue}));
        }
        if query.contains("FixtureBlockerComment") && vars["id"] == COMMENT {
            return Ok(
                json!({"comment":{"id":COMMENT,"issue":{"id":HELD},"createdAt":CREATED,
                "body":"Waiting on SWM-1500, owned by Peter Krenesky"}}),
            );
        }
        if query.contains("ApprovalHistory") {
            let issue = [&self.held, &self.due, &self.dry]
                .into_iter()
                .find(|row| row["id"] == vars["id"])
                .ok_or("unknown history issue")?;
            return Ok(json!({"organization":{"id":WORKSPACE},"issue":{
                "id":issue["id"],"identifier":issue["identifier"],"state":{"id":STATE},
                "archivedAt":null,"trashed":false,"updatedAt":CREATED,
                "history":{"nodes":[],"pageInfo":{"hasNextPage":false,"endCursor":null}}
            }}));
        }
        Err(format!("unexpected provider request: {query}"))
    }
}

#[derive(Clone)]
struct Seed(WorkspaceSnapshot);

impl WorkspaceSource for Seed {
    fn fetch_workspace(&self) -> std::result::Result<WorkspaceSnapshot, ix_board::Error> {
        Ok(self.0.clone())
    }
}

fn issue(id: &str, key: &str) -> Value {
    let empty = json!({"nodes":[],"pageInfo":{"hasNextPage":false,"endCursor":null}});
    json!({
        "id":id,"identifier":key,"title":"Native fixture work","description":format!(
            "<!-- swm1500-fixture-run: {DECLARATION} -->"),
        "state":{"id":STATE,"name":"Specced","type":"unstarted"},"priority":0,"sortOrder":0,
        "createdAt":CREATED,"updatedAt":CREATED,"startedAt":null,"completedAt":null,
        "archivedAt":null,"trashed":false,"assignee":null,"team":{"key":"SWM"},
        "project":{"id":FIXTURE_PROJECT},"parent":{"id":PARENT},"attachments":empty,
        "relations":empty,"inverseRelations":empty
    })
}

fn fixture() -> (Provider, Opener) {
    let checkout = Path::new(env!("CARGO_MANIFEST_DIR"));
    let git = |arg: &str| {
        evidence::stdout(
            "read local test fixture object",
            Command::new("git")
                .current_dir(checkout)
                .args(["rev-parse", arg])
                .output()
                .unwrap(),
        )
        .unwrap()
        .trim()
        .to_owned()
    };
    let work: d2::Work = serde_json::from_value(json!({
        "repository":REPO,"head":git("HEAD"),"path":"Cargo.toml",
        "baseline":git("HEAD:Cargo.toml"),"replacement":git("HEAD:README.md")
    }))
    .unwrap();
    let mut held = issue(HELD, "SWM-1601");
    held["inverseRelations"]["nodes"] =
        json!([{"type":"blocks","issue":{"id":PARENT},"relatedIssue":{"id":HELD}}]);
    let mut parent = issue(PARENT, "SWM-1500");
    parent["assignee"] = json!({"id":OWNER,"name":"Peter Krenesky"});
    let mut due = issue(DUE, "SWM-1602");
    stamp_work(&mut due, &work);
    let opener = serde_json::from_value(json!({
        "cases":[
            {"ticket":"SWM-1601","issue_id":HELD,"state":"Blocked",
                "evidence":["linear:SWM-1500", format!("linear:{COMMENT}")]},
            {"ticket":"SWM-1602","issue_id":DUE,"state":"Assigned","evidence":["linear:SWM-1602"]}
        ],
        "blocker":{"ticket":"SWM-1601","cause":"Waiting","owner":"Peter Krenesky",
            "evidence":format!("linear:{COMMENT}")},
        "d2_work":work
    }))
    .unwrap();
    (
        Provider {
            held,
            due,
            parent,
            dry: issue(DRY, "SWM-1603"),
            exact_reads: Cell::new(0),
        },
        opener,
    )
}

fn stamp_work(issue: &mut Value, work: &d2::Work) {
    let digest = format!("{:x}", Sha256::digest(serde_json::to_vec(work).unwrap()));
    issue["description"] = format!(
        "<!-- swm1500-fixture-run: {DECLARATION} -->\n<!-- swm1500-fixture-work: {digest} -->"
    )
    .into();
}

fn launch_input(root: &Path, tag: &str) -> Value {
    json!({
        "root":root,"tag":tag,"ticket_declaration":DECLARATION,"scenario":"blocked",
        "measured_fixture":"d2","fleet_case_input":"approved.json","tickets":["SWM-1601","SWM-1602"],
        "checkout":".","checkout_revision":"unused","board":"ix-board","board_sha256":"unused",
        "policy_sha256":"unused"
    })
}

fn prove(
    root: &Path,
    tracker: &LinearTracker<Provider>,
    opener: &Opener,
    snapshot: Option<&WorkspaceSnapshot>,
    launch: bool,
) -> Result<Vec<tickets::VerifiedTicket>> {
    let plan = Plan {
        tag: DECLARATION.into(),
        created_not_before: "2026-01-01T00:00:00Z".parse().unwrap(),
    };
    verify_provider(
        &plan,
        &["SWM-1601".into(), "SWM-1602".into()],
        opener,
        Some(MeasuredFixture::D2),
        &Inputs {
            root,
            cache: root,
            checkout: Path::new(env!("CARGO_MANIFEST_DIR")),
            require_runtime_cache: launch,
        },
        snapshot,
        tracker,
        || panic!("D2 must not need GitHub"),
    )
}

#[test]
#[trace("FR-057-AC-28")]
fn ordered_d2_preflight_and_real_launch_gate_share_authority_and_single_use_claims() {
    let (provider, opener) = fixture();
    let tracker = LinearTracker(provider);
    let directory = tempfile::tempdir().unwrap();
    let private = directory.path().canonicalize().unwrap();
    fs::set_permissions(&private, fs::Permissions::from_mode(0o700)).unwrap();
    let warm = WorkspaceSnapshot {
        fetched_at: chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).timestamp(),
        ..Default::default()
    };
    let mut native = warm.clone();
    for key in ["SWM-1601", "SWM-1602", "SWM-1500"] {
        native
            .issues
            .push(ticket_authority::read(&tracker.0, None, key).unwrap().issue);
    }
    let cache = private.join("native.sqlite3");
    let mut runtime_cache = ReadService::open(Seed(native), &cache).unwrap();
    runtime_cache.workspace_snapshot().unwrap();
    let native = runtime_cache.cached_workspace_snapshot().unwrap().unwrap();
    let launch_count = Cell::new(0);
    let delivery_count = Cell::new(0);
    let run = |mode: &str, tag: &str, snapshot: &WorkspaceSnapshot, opener: &Opener| {
        let root = private.join(tag);
        runtime::verify_unused_root(&root)?;
        fs::create_dir(&root)?;
        let launch: Launch = serde_json::from_value(launch_input(&root, tag))?;
        let execution = Execution::select(mode, &launch)?;
        execution.verify_fixture_shape(&launch)?;
        let proof = prove(
            &root,
            &tracker,
            opener,
            Some(snapshot),
            execution != Execution::Preflight,
        );
        admit_before_launch(
            execution,
            proof,
            |tickets| tickets::check_unspent_at(&private, tickets).map_err(Into::into),
            |tickets| {
                tickets::claim_at_with_execution(&private, DECLARATION, tag, tickets)
                    .map_err(Into::into)
            },
            |_| Ok(()),
            || {
                launch_count.set(launch_count.get() + 1);
                if execution.delivers() {
                    delivery_count.set(delivery_count.get() + 1);
                }
                Ok(())
            },
        )
    };

    run("preflight", "bd-proof", &warm, &opener).unwrap();
    assert_eq!(launch_count.get(), 0);
    assert!(!private.join("fixture-ticket-claims").exists());
    assert!(
        run("preflight", "bd-proof", &warm, &opener)
            .unwrap_err()
            .to_string()
            .contains("unused private run root")
    );
    assert!(
        run("run", "bd-no-cache", &warm, &opener)
            .unwrap_err()
            .to_string()
            .contains("fixture_tracker_runtime_cache")
    );
    assert_eq!(launch_count.get(), 0);
    assert!(!private.join("fixture-ticket-claims").exists());

    run("fleet-preflight", "bd-held", &native, &opener).unwrap();
    assert_eq!(launch_count.get(), 1);
    assert_eq!(delivery_count.get(), 0);
    assert!(!private.join("fixture-ticket-claims").exists());
    run("run", "bd-measured", &native, &opener).unwrap();
    assert_eq!(launch_count.get(), 2);
    assert_eq!(delivery_count.get(), 1);
    assert_eq!(
        fs::read_dir(private.join("fixture-ticket-claims"))
            .unwrap()
            .count(),
        2
    );

    assert!(
        run("run", "bd-replay", &native, &opener)
            .unwrap_err()
            .to_string()
            .contains("already consumed")
    );
    assert!(
        run("preflight", "bd-spent", &warm, &opener)
            .unwrap_err()
            .to_string()
            .contains("already consumed")
    );
    assert_eq!(launch_count.get(), 2);
    assert_eq!(delivery_count.get(), 1);
}

#[test]
#[trace("FR-057-AC-28")]
fn provider_drift_and_ineligible_second_issue_never_reach_claim_or_launch() {
    let (provider, opener) = fixture();
    let tracker = LinearTracker(provider);
    let mut warm = WorkspaceSnapshot::default();
    warm.issues.push(
        ticket_authority::read(&tracker.0, None, "SWM-1602")
            .unwrap()
            .issue,
    );
    let directory = tempfile::tempdir().unwrap();
    let mut tracker = tracker;
    tracker.0.due["assignee"] = json!({"id":OWNER,"name":"Peter Krenesky"});
    for (snapshot, refusal) in [
        (Some(&warm), "differ from the warm snapshot"),
        (None, "assignee or linked work"),
    ] {
        let proof = prove(directory.path(), &tracker, &opener, snapshot, false);
        let failure = admit_before_launch(
            Execution::Measured,
            proof,
            |_| panic!("must refuse before registry check"),
            |_| panic!("must refuse before claim"),
            |_| panic!("must refuse before receipt"),
            || panic!("must refuse before launch"),
        )
        .unwrap_err();
        assert!(failure.to_string().contains(refusal), "{failure}");
        fs::remove_file(directory.path().join("tracker-blocker-comment.json")).unwrap();
    }
    assert_eq!(tracker.0.exact_reads.get(), 7);
}

#[test]
#[trace("FR-057-AC-28")]
fn d2_refuses_unapproved_owner_and_incomplete_provider_data() {
    let (mut provider, opener) = fixture();
    provider.parent["assignee"]["id"] = "b22fe12e-1f00-447d-9aee-73c9dfc83570".into();
    let mut tracker = LinearTracker(provider);
    let directory = tempfile::tempdir().unwrap();
    let verify = |tracker: &LinearTracker<Provider>, opener: &Opener| {
        prove(directory.path(), tracker, opener, None, false)
            .unwrap_err()
            .to_string()
    };
    assert!(verify(&tracker, &opener).contains("approved SWM-1500 blocker and owner"));
    tracker.0.parent["assignee"]["id"] = OWNER.into();
    tracker.0.due["attachments"]["pageInfo"]["hasNextPage"] = true.into();
    assert!(verify(&tracker, &opener).contains("incomplete relation or attachment coverage"));
}

#[test]
#[trace("FR-057-AC-28")]
fn wait_dry_uses_the_consuming_path_and_rejects_legacy_mode_overrides() {
    let mut input = launch_input(Path::new("/tmp/bd-wait"), "bd-wait");
    input["scenario"] = "due".into();
    input["measured_fixture"] = Value::Null;
    input["tickets"] = json!(["SWM-1603"]);
    input["wait"] = json!({"wait_check":"short"});
    let mut config: Launch = serde_json::from_value(input).unwrap();
    let dry = Execution::select("dry", &config).unwrap();
    assert!(dry.delivers());
    dry.verify_fixture_shape(&config).unwrap();
    assert_eq!(dry, Execution::Dry);
    let (provider, _) = fixture();
    let native = WorkspaceSnapshot {
        fetched_at: chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).timestamp(),
        issues: vec![
            ticket_authority::read(&provider, None, "SWM-1603")
                .unwrap()
                .issue,
        ],
        ..Default::default()
    };
    let tracker = LinearTracker(provider);
    let opener = serde_json::from_value(json!({
        "cases":[{"ticket":"SWM-1603","issue_id":DRY,"state":"Assigned","evidence":["linear:SWM-1603"]}]
    })).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let private = directory.path().canonicalize().unwrap();
    fs::set_permissions(&private, fs::Permissions::from_mode(0o700)).unwrap();
    let plan = Plan {
        tag: DECLARATION.into(),
        created_not_before: "2026-01-01T00:00:00Z".parse().unwrap(),
    };
    let launches = Cell::new(0);
    let run = |tag| -> Result<()> {
        let root = private.join(tag);
        runtime::verify_unused_root(&root)?;
        fs::create_dir(&root)?;
        let proof = verify_provider(
            &plan,
            &config.tickets,
            &opener,
            None,
            &Inputs {
                root: &root,
                cache: &root,
                checkout: &root,
                require_runtime_cache: true,
            },
            Some(&native),
            &tracker,
            || panic!("assigned wait case must not need GitHub"),
        );
        admit_before_launch(
            dry,
            proof,
            |tickets| tickets::check_unspent_at(&private, tickets).map_err(Into::into),
            |tickets| {
                tickets::claim_at_with_execution(&private, DECLARATION, tag, tickets)
                    .map_err(Into::into)
            },
            |_| Ok(()),
            || {
                let receipt = evidence::read_json(
                    &private
                        .join("fixture-ticket-claims")
                        .join(format!("{DRY}.json")),
                )?;
                assert_eq!(receipt["issue_id"], DRY);
                assert_eq!(receipt["execution"], tag);
                launches.set(launches.get() + 1);
                Ok(())
            },
        )
    };
    run("bd-dry").unwrap();
    assert!(
        run("bd-dry-replay")
            .unwrap_err()
            .to_string()
            .contains("already consumed")
    );
    assert_eq!(launches.get(), 1);
    assert_eq!(
        Execution::select("preflight", &config).unwrap(),
        Execution::Preflight
    );
    config.wait.as_mut().unwrap().dry = true;
    assert!(Execution::select("run", &config).is_err());
}

#[test]
#[trace("FR-057-AC-28")]
fn exact_issue_reads_the_point_lookup_and_rejects_the_identifier_filter() {
    let (provider, _) = fixture();
    let rejected = r#"query FixtureIssueAuthority($identifier: String!) {
        organization { id }
        issues(first: 2, filter: { identifier: { eq: $identifier } }) {
            nodes { id identifier }
        }
    }"#;
    assert_eq!(
        provider
            .call(rejected, json!({"identifier":"SWM-1601"}))
            .unwrap_err(),
        "unsupported exact issue operation"
    );
    let result = ticket_authority::read(&provider, None, "SWM-1601").unwrap();
    assert_eq!(result.issue.identifier, "SWM-1601");
    assert_eq!(result.issue.id.0, HELD);
    assert_eq!(result.workspace, WORKSPACE);
    assert_eq!(result.state_id, STATE);
    assert_eq!(result.issue.blocked_by, [ix_board::IssueId(PARENT.into())]);
    assert!(result.issue.attachments_complete);
    assert!(ticket_authority::read(&provider, None, "SWM-1609").is_err());
}

#[test]
#[trace("FR-057-AC-28")]
fn d2_matching_work_digest_still_requires_the_exact_checkout_baseline() {
    let (mut provider, mut opener) = fixture();
    let mut work = serde_json::to_value(opener.d2_work.take().unwrap()).unwrap();
    work["baseline"] = "0".repeat(40).into();
    let work = serde_json::from_value(work).unwrap();
    stamp_work(&mut provider.due, &work);
    opener.d2_work = Some(work);
    let tracker = LinearTracker(provider);
    let directory = tempfile::tempdir().unwrap();
    let failure = admit_before_launch(
        Execution::Measured,
        prove(directory.path(), &tracker, &opener, None, false),
        |_| panic!("wrong checkout must refuse before registry check"),
        |_| panic!("wrong checkout must refuse before claim"),
        |_| panic!("wrong checkout must refuse before receipt"),
        || panic!("wrong checkout must refuse before launch"),
    )
    .unwrap_err();
    assert!(
        failure
            .to_string()
            .contains("exact declared D2 work is unavailable at the checkout"),
        "{failure}"
    );
}
