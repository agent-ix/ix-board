// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::super::{
    Event, HaltMode, decide_with_workers, project_halt_facts, read_stop_reviews_with,
    tests::{LANE, NOW, pr_fixture},
};
use super::*;
use ix_trace_rs::trace;

fn initial() -> String {
    format!(
        "<!-- reviewer repo=agent-ix/example id=SR-001 method=code-review pr=example#5769 head={} -->\n\n**SR-001 · Package contract ownership · FAIL**",
        "a".repeat(40)
    )
}

#[test]
#[trace("FR-064-AC-1")]
fn real_review_and_disposition_layout_supersede_on_the_same_head_only() {
    let (_, _, data, mut pulls) = pr_fixture(5769);
    let i = &data.issues[1];
    let first = initial();
    let passed = format!(
        "<!-- reviewer-dispositions repo=agent-ix/example id=SR-001 round=4 head={} mergeable=yes -->\n\n**#5769 · SR-001 round 4 · PASS**",
        "a".repeat(40)
    );
    assert_eq!(review(i, &[(1, &first)], &pulls, NOW), Some(true));
    assert_eq!(
        review(i, &[(1, &first), (2, &passed)], &pulls, NOW),
        Some(false)
    );
    assert_eq!(review(i, &[(1, &first), (1, &passed)], &pulls, NOW), None);
    for body in [
        passed.replace("mergeable=yes", "mergeable=no"),
        first.replace("#5769", "#5770"),
        first.replace("agent-ix", "elsewhere"),
        first.replace("FAIL", "PASS · FAIL"),
        "FAIL #5769".into(),
    ] {
        assert_eq!(review(i, &[(1, &body)], &pulls, NOW), None);
    }
    pulls.values_mut().next().unwrap().head = "b".repeat(40);
    assert_eq!(review(i, &[(1, &first)], &pulls, NOW), None);
}

#[test]
#[trace("FR-057-AC-18", "FR-064-AC-4")]
fn ordinary_stop_uses_the_exact_cached_review_without_replacing_protected_authority() {
    let (program, work, mut data, mut pulls) = pr_fixture(5769);
    let ticket = "QSL-2";
    let mut report = decide_with_workers(
        LANE,
        &program,
        &work,
        &data,
        NOW,
        (&pulls, &Records::default()),
        None,
    )
    .unwrap();
    report.assigned.retain(|assigned| assigned == ticket);
    data.issues[1].state_type = WorkflowStateType::Completed;
    data.issues[1].pull_requests[0].status = PullRequestStatus::Merged;
    pulls.values_mut().next().unwrap().state = "MERGED".into();
    let issue = &data.issues[1];
    let pr = &issue.pull_requests[0];
    let epoch = report.scope_set_at_ms;
    let comment = |body| Comment {
        id: "review-1".into(),
        created_at: chrono::DateTime::from_timestamp_millis(NOW - 1)
            .unwrap()
            .to_rfc3339(),
        issue: Ticket {
            id: issue.id.0.clone(),
            identifier: ticket.into(),
        },
        body,
    };
    let record = |body, at, since| Observation {
        at,
        session: work.binding.session.clone(),
        binding: json!(null),
        entries: signals(&[comment(body)], &[(issue, since)], false, &pulls, NOW),
        links: vec![],
    };
    let raw_event = json!({
        "hook_event_name":"Stop","session_id":work.binding.session,"stop_hook_active":false,
        "last_assistant_message":format!("HALT {}", json!({
            "ticket":ticket,"state":"done","evidence":format!("{}@{}",pr.url,"a".repeat(40))
        }))
    });
    let event: Event = serde_json::from_value(raw_event.clone()).unwrap();
    let raw_event = serde_json::to_vec(&raw_event).unwrap();
    let mode = HaltMode {
        authority: Some(std::path::Path::new("fixture-controller")),
        deadline: std::time::Instant::now(),
        raw_event: &raw_event,
        managed_code_lead: false,
        stop_attempt: None,
    };
    let context = crate::halt::Context {
        program: "QSL",
        lane: LANE,
        session: &work.binding.session,
        child: None,
    };
    let cache_key = format!("board:lead:records:v1:QSL:draco:qsl:code:{epoch}");
    let check = |current_work: &Snapshot,
                 current_pulls: &evidence::Pulls,
                 row: Option<Observation>,
                 protected: bool,
                 answer: &str| {
        let cached = row.map(|record| serde_json::to_string(&record).unwrap());
        let (review, decided_at) = read_stop_reviews_with(
            &program,
            current_work,
            &report,
            (protected.then_some(&mode), Some(&event)),
            false,
            |requested_key| {
                assert!(
                    !protected,
                    "selected protected authority may not read ordinary evidence"
                );
                assert_eq!(
                    requested_key,
                    format!(
                        "board:lead:records:v1:QSL:draco:qsl:code:{}",
                        current_work.scope.as_ref().unwrap().set_at_ms
                    )
                );
                (requested_key == cache_key).then_some(cached).flatten()
            },
            |_, _, _| {
                assert!(
                    protected,
                    "ordinary Stop may not read the protected controller"
                );
                None
            },
            || NOW,
        );
        let facts = project_halt_facts(
            &program,
            current_work,
            &data,
            &report,
            &review,
            current_pulls,
            decided_at,
        );
        let reason = event
            .halt
            .check_with_journal(&context, Ok(&facts), None, |events| {
                assert_eq!(events.last().unwrap()["answer"], answer);
                assert_eq!(events[0]["source_evidence"]["kind"], "completion");
                Ok(())
            });
        assert_eq!(reason.is_none(), answer == "allow");
    };
    let pass = initial().replace("FAIL", "PASS");
    for (row, answer) in [
        (Some(record(pass.clone(), NOW, epoch)), "allow"),
        (
            Some(record(
                pass.replace(&"a".repeat(40), &"b".repeat(40)),
                NOW,
                epoch,
            )),
            "refuse",
        ),
        (Some(record(pass.clone(), NOW - 60_000, epoch)), "refuse"),
        (Some(record(pass.clone(), NOW, epoch - 1)), "refuse"),
        (
            Some(record(pass.replace("#5769", "#5770"), NOW, epoch)),
            "refuse",
        ),
        (Some(record(initial(), NOW, epoch)), "refuse"),
        (None, "refuse"),
    ] {
        check(&work, &pulls, row, false, answer);
    }

    let mut foreign_session = record(pass.clone(), NOW, epoch);
    foreign_session.session = "replaced-session".into();
    check(&work, &pulls, Some(foreign_session), false, "refuse");
    let mut foreign_binding = record(pass.clone(), NOW, epoch);
    foreign_binding.binding = json!({"role":"reviewer"});
    check(&work, &pulls, Some(foreign_binding), false, "refuse");
    let mut changed_scope = work.clone();
    changed_scope.scope.as_mut().unwrap().set_at_ms += 1;
    check(
        &changed_scope,
        &pulls,
        Some(record(pass.clone(), NOW, epoch)),
        false,
        "refuse",
    );
    check(
        &work,
        &pulls,
        Some(record(pass.clone(), NOW, epoch)),
        true,
        "refuse",
    );

    let (_, _, _, mut contradictory) = pr_fixture(5769);
    let pull = contradictory.values_mut().next().unwrap();
    pull.state = "MERGED".into();
    for (checks, review) in [
        ("FAILURE", "APPROVED"),
        ("ERROR", "APPROVED"),
        ("SUCCESS", "CHANGES_REQUESTED"),
    ] {
        let pull = contradictory.values_mut().next().unwrap();
        pull.checks = Some(checks.into());
        pull.review = Some(review.into());
        check(
            &work,
            &contradictory,
            Some(record(pass.clone(), NOW - 1, epoch)),
            false,
            "refuse",
        );
    }
}

#[test]
#[trace("FR-064-AC-2")]
fn returned_and_landed_cancel_ready_and_reposts_get_distinct_epochs() {
    let sha = "a".repeat(40);
    let row = format!("READY #42 {sha} risk=normal tests=parser");
    let mut records = vec![(1, row.as_str()), (2, row.as_str())];
    assert_eq!(queue_rows(&records), vec![(42, sha.clone(), 1)]);
    records.push((3, "RETURNED #42 old head"));
    assert!(queue_rows(&records).is_empty());
    records.push((4, &row));
    assert_eq!(queue_rows(&records), vec![(42, sha, 4)]);
    records.push((5, "LANDED train 1: #41 ff, #42 0123"));
    assert!(queue_rows(&records).is_empty());
    assert!(
        queue_rows(&[
            (1, "READY #42 aaaaaaa risk=normal tests=x"),
            (1, "prose\nREADY #42")
        ])
        .is_empty()
    );
}

#[test]
#[trace("FR-064-AC-2", "FR-064-AC-3")]
fn train_requires_explicit_queue_current_open_head_and_no_negative_checks() {
    let (mut p, _, _, mut pulls) = pr_fixture(42);
    let lane = &mut p.lanes[0];
    assert!(queue(lane).is_none());
    lane.binding=Some(serde_json::from_value(json!({"role":"integrator","domain":"agent-ix/example","request":{"ticket":"QSL-2","id":"train-queue","scope_set_at_ms":42}})).unwrap());
    let b = queue(lane).unwrap();
    let r = b.request.as_ref().unwrap();
    let rows = vec![(42, "a".repeat(40), 100)];
    let check = |pulls: &evidence::Pulls| ready_tasks(r, &b.domain, &rows, pulls, NOW);
    assert_eq!(check(&pulls).unwrap().0[0].action, "RESUME_BATCH");
    pulls.values_mut().next().unwrap().draft = true;
    assert!(check(&pulls).is_err());
    pulls.values_mut().next().unwrap().draft = false;
    pulls.values_mut().next().unwrap().checks = Some("FAILURE".into());
    assert!(check(&pulls).is_err());
    pulls.values_mut().next().unwrap().checks = None;
    pulls.values_mut().next().unwrap().head = "b".repeat(40);
    assert!(check(&pulls).is_err());
    lane.binding.as_mut().unwrap().request.as_mut().unwrap().pr = Some(42);
    assert!(queue(lane).is_none());
}

#[test]
#[trace("FR-064-AC-1", "FR-064-AC-3", "FR-064-AC-4")]
fn verdict_is_assignment_scoped_expires_and_does_not_override_running_work() {
    let (p, mut w, data, pulls) = pr_fixture(5769);
    let i = &data.issues[1];
    let at = NOW - 1;
    let c = Comment {
        id: "1".into(),
        created_at: chrono::DateTime::from_timestamp_millis(at)
            .unwrap()
            .to_rfc3339(),
        issue: Ticket {
            id: i.id.0.clone(),
            identifier: i.identifier.clone(),
        },
        body: initial(),
    };
    assert!(signals(std::slice::from_ref(&c), &[(i, NOW)], false, &pulls, NOW).is_empty());
    let entries = signals(&[c], &[(i, 42)], false, &pulls, NOW);
    let Signal::Review {
        url, head, failed, ..
    } = &entries["QSL-2"]
    else {
        panic!()
    };
    let pr = &i.pull_requests[0];
    assert!(review_label(pr, &pulls, head, *failed, NOW).is_some());
    assert!(review_label(pr, &pulls, head, *failed, NOW + 60_000).is_none());
    assert!(review_label(pr, &pulls, &"b".repeat(40), *failed, NOW).is_none());
    let mut records = Records::default();
    records.duties.insert(
        i.identifier.clone(),
        Ok(vec![Task {
            ticket: i.identifier.clone(),
            action: "RESOLVE_FINDINGS",
            subject: format!("{url}@{head}"),
        }]),
    );
    let decide = |w: &Snapshot| {
        decide_with_workers(LANE, &p, w, &data, NOW, (&pulls, &records), None).unwrap()
    };
    assert_eq!(decide(&w).action, Some("RESOLVE_FINDINGS"));
    w.assignments.push(serde_json::from_value(json!({"agent_id":"c","name":"coder","ticket":"QSL-2","role":"coder","status":"running","reported_at_ms":NOW})).unwrap());
    assert_eq!(decide(&w).status, "FULL");
    assert_eq!(decide(&w).action, None);
}

#[test]
#[trace("FR-064-AC-1", "FR-064-AC-3")]
fn spent_review_preserves_merge_and_worker_duties_without_double_counting_findings() {
    use super::super::recovery::{fingerprint, project};
    let (p, mut w, data, mut pulls) = pr_fixture(5769);
    let subject = format!("{}@{}", data.issues[1].pull_requests[0].url, "a".repeat(40));
    let mut records = Records::default();
    let duty = |action| Task {
        ticket: "QSL-2".into(),
        action,
        subject: subject.clone(),
    };
    records
        .duties
        .insert("QSL-2".into(), Ok(vec![duty("CHECK_REVIEW")]));
    pulls.values_mut().next().unwrap().review = Some("APPROVED".into());
    w.assignments.push(serde_json::from_value(json!({"agent_id":"c","name":"coder","ticket":"QSL-2","role":"coder","status":"done","reported_at_ms":NOW})).unwrap());
    let mut report =
        decide_with_workers(LANE, &p, &w, &data, NOW, (&pulls, &records), None).unwrap();
    assert_eq!(report.action, Some("CHECK_REVIEW"));
    let spent = fingerprint(&report).unwrap();
    project(&mut report, Some(vec![spent.clone()]));
    assert_eq!(report.action, Some("CHECK_MERGE"));
    let merge = fingerprint(&report).unwrap();
    let mut report =
        decide_with_workers(LANE, &p, &w, &data, NOW, (&pulls, &records), None).unwrap();
    project(&mut report, Some(vec![spent, merge]));
    assert_eq!(report.action, Some("CHECK_WORK"));
    records
        .duties
        .insert("QSL-2".into(), Ok(vec![duty("RESOLVE_FINDINGS")]));
    pulls.values_mut().next().unwrap().review = Some("CHANGES_REQUESTED".into());
    let mut report =
        decide_with_workers(LANE, &p, &w, &data, NOW, (&pulls, &records), None).unwrap();
    assert_eq!(report.action, Some("RESOLVE_FINDINGS"));
    assert!(report.advance());
    assert_eq!(report.action, Some("CHECK_WORK"));
}

#[test]
#[trace("FR-064-AC-2", "FR-064-AC-3")]
fn spent_first_ready_advances_past_blocked_pr_to_next_verified_head() {
    use super::super::recovery::{fingerprint, project};
    let (mut p, w, mut data, mut pulls) = pr_fixture(42);
    p.lanes[0].binding=Some(serde_json::from_value(json!({"role":"integrator","domain":"agent-ix/example","request":{"ticket":"QSL-2","id":"train-queue","scope_set_at_ms":42}})).unwrap());
    let b = queue(&p.lanes[0]).unwrap();
    let r = b.request.as_ref().unwrap();
    for (n, idx) in [(43, 2), (44, 0)] {
        let (_, _, mut next, extra) = pr_fixture(n);
        data.issues[idx].state_type = WorkflowStateType::Started;
        data.issues[idx]
            .pull_requests
            .append(&mut next.issues[1].pull_requests);
        pulls.extend(extra);
    }
    let blocker = data.issues[0].id.clone();
    data.issues[2].blocked_by.push(blocker);
    let rows = vec![
        (42, "a".repeat(40), 100),
        (43, "a".repeat(40), 101),
        (44, "a".repeat(40), 102),
    ];
    let members = p.scope.as_ref().unwrap().members(&data);
    let links = train_links(&b.domain, &rows, &data, &members);
    assert_eq!(
        links.iter().map(|(_, pr)| pr.number).collect::<Vec<_>>(),
        vec![42, 44]
    );
    pulls.retain(|url, _| links.iter().any(|(_, pr)| pr.url == *url));
    let (tasks, label) = ready_tasks(r, &b.domain, &rows, &pulls, NOW).unwrap();
    assert_eq!(label, "2 READY (#42)");
    let mut records = Records::default();
    records.duties.insert("QSL-2".into(), Ok(tasks));
    let mut report =
        decide_with_workers(LANE, &p, &w, &data, NOW, (&pulls, &records), None).unwrap();
    assert!(report.subject.as_ref().unwrap().contains("/42@"));
    let spent = fingerprint(&report).unwrap();
    project(&mut report, Some(vec![spent]));
    assert!(report.subject.as_ref().unwrap().contains("/44@"));
    assert_eq!(report.candidates.len(), 2);
}

#[test]
#[trace("FR-066-AC-9")]
fn a_reviewer_record_that_lost_its_sr_id_is_ignored() {
    let (_, _, data, pulls) = pr_fixture(5769);
    let i = &data.issues[1];
    let comment = |id: &str, at: i64, body: String| Comment {
        id: id.into(),
        created_at: chrono::DateTime::from_timestamp_millis(at)
            .unwrap()
            .to_rfc3339(),
        issue: Ticket {
            id: i.id.0.clone(),
            identifier: i.identifier.clone(),
        },
        body,
    };
    let winner = || comment("w", NOW - 2_000, initial());
    // A concurrent post that took the same SR id: later, so it loses and is ignored.
    let loser = || comment("l", NOW - 1_000, initial().replace("FAIL", "PASS"));
    let failed = |comments: &[Comment]| match &signals(comments, &[(i, 42)], false, &pulls, NOW)["QSL-2"]
    {
        Signal::Review { failed, .. } => *failed,
        Signal::Train(_) => panic!(),
    };
    assert!(failed(&[winner(), loser()]));
    assert!(failed(&[loser(), winner()]));
    let alone = comment("p", NOW - 1_000, initial().replace("FAIL", "PASS"));
    assert!(!failed(&[alone]));
}

#[test]
#[trace("FR-031-AC-8", "FR-064-AC-1", "FR-034-AC-28", "FR-088-AC-6")]
fn parsed_tracker_lead_and_activity_operations_reach_their_exact_transports() {
    use crate::source::operation::with_parsed;
    use clap::{Arg, ArgAction, Command};
    let leaf = |top: &'static str, name: &'static str, args: &[&str]| {
        Command::new("ix-board")
            .subcommand(
                Command::new(top).subcommand(
                    Command::new(name)
                        .arg(Arg::new("sources").long("source").action(ArgAction::Append)),
                ),
            )
            .get_matches_from(
                ["ix-board", top, name]
                    .into_iter()
                    .chain(args.iter().copied()),
            )
    };
    let page = json!({"nodes":[],"pageInfo":{"hasNextPage":false,"endCursor":null}});
    let comments = json!({"data":{"comments":page}});
    let (endpoint, server) = crate::linear::mock_linear_http(vec![
        (
            200,
            vec![],
            json!({"data":{"issue0":{"id":"one","history":page}}}),
        ),
        (
            200,
            vec![],
            json!({"data":{"comments":{"nodes":[],"pageInfo":{"hasNextPage":false}}}}),
        ),
        (200, vec![], comments),
    ]);
    let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
    with_parsed(&leaf("factory", "ingest", &["--source", "repo"]), || {
        assert!(source.fetch_factory_issue_histories(&["one"]).is_err())
    });
    with_parsed(&leaf("factory", "ingest", &["--source", "tracker"]), || {
        assert_eq!(
            source
                .fetch_factory_issue_histories(&["one"])
                .unwrap()
                .len(),
            1
        )
    });
    let (_, _, data, _) = pr_fixture(5769);
    with_parsed(&leaf("lead", "check", &[]), || {
        assert!(
            fetch(&source, &[(&data.issues[1], NOW - 1000)], NOW)
                .unwrap()
                .is_empty()
        )
    });
    with_parsed(&leaf("fleet", "status", &[]), || {
        assert_eq!(source.latest_author_comment("author").unwrap(), None)
    });
    let sent = server.join().unwrap();
    assert_eq!(sent[0]["variables"]["id0"], "one");
    assert_eq!(sent[1]["variables"]["ids"], json!([data.issues[1].id.0]));
    assert_eq!(sent[2]["variables"]["author"], "author");
}
