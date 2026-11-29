// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;

fn idle() -> Input {
    Input {
        host_probe: Observation::known(true),
        workers: Observation::known(Vec::new()),
        pane: Observation::known(Pane {
            prompt: true,
            stale: Some(true),
            unchanged_secs: Some(14 * 3600),
            ..Pane::default()
        }),
        builds: Observation::known(Builds::default()),
        branch: Observation::known(Branch {
            name: "ticket-a".into(),
            last_commit: 1,
            ahead: 0,
            has_pr: Observation::known(false),
            last_merge: Observation::known(None),
        }),
        last_report: Observation::known(None),
        flags: Vec::new(),
        ..Input::default()
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-26", "FR-034-AC-27")]
fn real_codex_captures_distinguish_working_waiting_and_idle() {
    let captures = [
        (
            include_str!("../../../tests/fixtures/fleet-activity/codex-captured-1.txt"),
            crate::fleet::ClassKind::Waiting,
            Verdict::Waiting,
        ),
        (
            include_str!("../../../tests/fixtures/fleet-activity/codex-captured-2.txt"),
            crate::fleet::ClassKind::Waiting,
            Verdict::Waiting,
        ),
        (
            include_str!("../../../tests/fixtures/fleet-activity/codex-captured-3.txt"),
            crate::fleet::ClassKind::Working,
            Verdict::Working,
        ),
        (
            include_str!("../../../tests/fixtures/fleet-activity/codex-captured-4.txt"),
            crate::fleet::ClassKind::Idle,
            Verdict::Idle,
        ),
    ];
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    for (index, (capture, class, verdict)) in captures.into_iter().enumerate() {
        for now in [9999, 10000] {
            let mut input = idle();
            input.pane = Observation::known(
                store
                    .observe(
                        &format!("host:team:lane-{index}"),
                        capture,
                        "Example title",
                        now,
                    )
                    .unwrap(),
            );
            let pane = input.pane.value.clone().unwrap();
            let report = report(input);
            assert_eq!(
                report.rows[0].class, class,
                "capture {index}, poll {now}: {pane:?}"
            );
            let verdict = if class == crate::fleet::ClassKind::Working {
                // Lane class accepts the live timer. The evidence verdict still
                // requires independent pane progress between polls.
                if now == 9999 {
                    Verdict::Unknown
                } else {
                    Verdict::Suspect
                }
            } else {
                verdict
            };
            assert_eq!(
                report.rows[0].activity.as_ref().unwrap().verdict,
                verdict,
                "capture {index}, poll {now}"
            );
        }
    }
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-27")]
fn idle_blockers_name_each_unreadable_source_in_row_evidence() {
    for source in ["pane", "builds", "workers", "worker_partial"] {
        let mut input = idle();
        match source {
            "pane" => input.pane = Observation::unknown("fixture failure"),
            "builds" => input.builds = Observation::unknown("fixture failure"),
            "workers" => input.workers = Observation::unknown("fixture failure"),
            _ => input.worker_partial.push("fixture failure".into()),
        }
        assert!(!input.idle_proven());
        let report = report(input);
        assert!(
            report.rows[0]
                .evidence
                .iter()
                .any(|e| e.item.contains(&format!("{source}: fixture failure"))),
            "{source}"
        );
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25")]
fn codex_terminal_wait_must_own_the_current_command_row() {
    let wait = "• Waiting for background terminal (1s • esc to interrupt) · 1 background terminal running · /ps to view · /stop to close";
    for tail in [
        format!("```\n{wait}\n```\n›\n└ unrelated result"),
        format!("{wait}\n└ original command\nDone\n└ unrelated result\n›"),
        format!("{wait}\n└ original command\nPermission required\n›"),
    ] {
        assert!(!store::parse(&tail).background_work, "{tail}");
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-26")]
fn empty_main_prompt_with_background_shell_footer_is_waiting() {
    for footer in [
        "general-purpose waiting on 1 shell ...",
        "4 shells · ↓ to manage",
        "1 shell · ↓ to manage",
    ] {
        let mut input = idle();
        input.pane = Observation::known(super::store::parse(&format!("❯\n{footer}")));
        assert!(!input.idle_proven(), "{footer}");
        assert_eq!(
            decide(input, &Policy::default(), 10000).verdict,
            Verdict::Waiting,
            "{footer}"
        );
    }
    let mut input = idle();
    input.workers = Observation::unknown("background work unavailable");
    assert_eq!(
        decide(input, &Policy::default(), 10000).verdict,
        Verdict::Unknown
    );
    for footer in [
        "0 shells · ↓ to manage",
        "I started 4 shells yesterday",
        "All agents completed",
        "general-purpose is no longer running a shell",
        "```\n4 shells · ↓ to manage\n```\nDone",
    ] {
        assert!(
            !super::store::parse(&format!("{footer}\n❯")).waiting,
            "{footer}"
        );
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-26")]
fn captured_background_footers_remain_waiting_through_fleet_report() {
    let captures = [
        include_str!("../../../tests/fixtures/fleet-activity/background-captured-1.txt"),
        include_str!("../../../tests/fixtures/fleet-activity/background-captured-2.txt"),
        include_str!("../../../tests/fixtures/fleet-activity/background-captured-3.txt"),
        include_str!("../../../tests/fixtures/fleet-activity/background-captured-4.txt"),
    ];
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    for (index, capture) in captures.into_iter().enumerate() {
        let lane = format!("host-a:team:lane-{index}");
        for now in [9999, 10000] {
            let mut input = idle();
            let pane = store.observe(&lane, capture, "", now).unwrap();
            assert!(pane.background_work, "capture {index}, poll {now}");
            assert!(pane.prompt, "capture {index} retains the empty prompt");
            input.pane = Observation::known(pane);
            assert!(!input.idle_proven(), "capture {index}, poll {now}");
            let report = report(input);
            assert_eq!(report.rows[0].class, crate::fleet::ClassKind::Waiting);
            assert_eq!(
                report.rows[0].activity.as_ref().unwrap().verdict,
                Verdict::Waiting
            );
            let json = serde_json::to_value(&report).unwrap();
            assert_eq!(json["rows"][0]["activity"]["verdict"], "WAITING");
            let table = crate::fleet::render_text(&report);
            assert!(table.contains("WAITING"), "{table}");
            assert!(!table.contains("IDLE"), "{table}");
        }
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-26")]
fn background_controls_scan_the_whole_unfenced_current_footer() {
    for controls in [
        "  ⏵⏵ auto mode on · 29 shells, 1 monitor · ↓ to manage",
        "  ⏵⏵ auto mode on · 2 shells · ↓ to manage",
        "  1 shell · ↓ to manage",
        "  0 shells, 1 monitor · ↓ to manage",
        "  1 monitor · ↓ to manage",
        "  ⏵⏵ auto mode on · 5 background tasks · ↓ to manage",
        "  ⏵⏵ auto mode on · 1 background task · ↓ to manage",
        "  ⏵⏵ auto mode on · 5 background tasks, 1 monitor · ↓ to manage",
        "  ⏵⏵ auto mode on · 1 background task, 2 monitors · ↓ to manage",
        "  ⏵⏵ auto mode on · 0 background tasks, 1 monitor · ↓ to manage",
        "  ◯ reviewer  waiting on 1 shell · Assigned work · since 5:21 AM",
        "  ◯ code specialist  waiting on another agent · Assigned work",
        "~~~text\nquoted output\n~~~~\n  ◯ reviewer  waiting on 1 shell",
        "````text\nquoted output\n`````\n  ◯ reviewer  waiting on 1 shell",
    ] {
        let tail = format!(
            "❯\n────────────────\n{controls}\n\n  ● main\n{}",
            "  ⎿  Allowed by auto mode\n".repeat(10)
        );
        let mut input = idle();
        input.pane = Observation::known(store::parse(&tail));
        assert_eq!(
            decide(input, &Policy::default(), 10000).verdict,
            Verdict::Waiting,
            "{controls}"
        );
    }
    for tail in [
        "4 shells · ↓ to manage\n❯\n  ● main",
        "◯ reviewer  waiting on 1 shell\n❯\n  ● main",
        "❯\n4 shells · ↓ to manage\n❯\n  ● main",
        "❯\n4 shells · ↓ to manage\n❯ Explain the footer",
        "❯\n```\n4 shells · ↓ to manage\n◯ reviewer  waiting on 1 shell\n```\nDone",
        "~~~\n❯\n4 shells · ↓ to manage\n◯ reviewer  waiting on 1 shell\n~~~",
        "~~~\n```\n❯\n4 shells · ↓ to manage\n```\n~~~",
        "````\n```\n❯\n4 shells · ↓ to manage\n```\n````",
        "❯\n~~~text\n```\n◯ reviewer  waiting on 1 shell\n```\n~~~",
        "❯\n````text\n```\n◯ reviewer  waiting on 1 shell\n```\n````",
        "❯\n~~~\n~~~not a closing fence\n4 shells · ↓ to manage\n~~~",
        "❯\nThe footer used to show 4 shells · ↓ to manage",
        "❯\nI saw ◯ reviewer  waiting on 1 shell",
        "❯\n0 shells, 0 monitors · ↓ to manage",
        "❯\n  ⏵⏵ auto mode on · 0 background tasks · ↓ to manage",
        "❯\n  ⏵⏵ auto mode on · 0 background task · ↓ to manage",
        "❯\n  ⏵⏵ auto mode on · 0 background tasks, 0 monitors · ↓ to manage",
        "  ⏵⏵ auto mode on · 5 background tasks · ↓ to manage\n❯",
        "❯\n```\n  ⏵⏵ auto mode on · 5 background tasks, 1 monitor · ↓ to manage\n```",
        "❯\n◯ reviewer  waiting on ",
    ] {
        assert!(!store::parse(tail).background_work, "{tail}");
    }
}

#[test]
#[trace("FR-018-AC-20", "FR-034-AC-25", "FR-034-AC-28")]
fn partial_worker_coverage_cannot_prove_idle_but_non_repo_is_readable() {
    let mut input = idle();
    input.branch = Observation {
        value: None,
        unknown: None,
    };
    input.git_not_a_repo = true;
    assert!(input.readable());
    assert_eq!(
        decide(input.clone(), &Policy::default(), 10000).verdict,
        Verdict::Idle
    );
    for reason in ["record_size_limit", "collection_timeout"] {
        let mut input = input.clone();
        input.worker_partial.push(reason.into());
        assert!(input.readable());
        assert!(!input.complete());
        assert!(!input.idle_proven());
        let activity = decide(input, &Policy::default(), 10000);
        assert_eq!(activity.verdict, Verdict::Unknown);
        assert!(
            activity.required_failures().is_empty(),
            "named bounds are partial coverage, not unreadable sources"
        );
    }
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-26", "FR-034-AC-28")]
fn activity_verdict_matrix_has_handwritten_expected_values() {
    let mut cases = Vec::new();
    cases.push(("fourteen hour prompt", idle(), Verdict::Idle, false));
    let mut running = idle();
    running.builds.value.as_mut().unwrap().running = 1;
    cases.push((
        "idle with owned running request",
        running,
        Verdict::Waiting,
        false,
    ));
    let mut queued = idle();
    queued.builds.value.as_mut().unwrap().queued = 1;
    cases.push(("idle with queued request", queued, Verdict::Waiting, false));
    let mut dead = idle();
    dead.pane.value.as_mut().unwrap().build_claim = true;
    cases.push((
        "root filters still running with dead request",
        dead,
        Verdict::Suspect,
        false,
    ));
    let mut working = idle();
    working.pane = Observation::known(Pane {
        working_secs: Some(2700),
        stale: Some(false),
        ..Pane::default()
    });
    cases.push((
        "working at threshold",
        working.clone(),
        Verdict::Working,
        false,
    ));
    working.pane.value.as_mut().unwrap().working_secs = Some(2701);
    cases.push((
        "working past threshold",
        working.clone(),
        Verdict::Suspect,
        false,
    ));
    working.pane.value.as_mut().unwrap().working_secs = Some(60);
    working.pane.value.as_mut().unwrap().stale = Some(true);
    cases.push((
        "repeated working tail",
        working.clone(),
        Verdict::Suspect,
        false,
    ));
    working.pane.value.as_mut().unwrap().stale = None;
    cases.push((
        "first working poll is uncertain",
        working.clone(),
        Verdict::Unknown,
        false,
    ));
    working.pane.value.as_mut().unwrap().stale = Some(false);
    working.builds = Observation::unknown("status failed");
    cases.push((
        "missing requests cannot verify pane",
        working,
        Verdict::Unknown,
        false,
    ));
    let mut wait = idle();
    wait.pane = Observation::known(Pane {
        waiting: true,
        wait_secs: Some(3600),
        stale: Some(false),
        ..Pane::default()
    });
    cases.push((
        "waiting exactly one hour",
        wait.clone(),
        Verdict::Unknown,
        false,
    ));
    wait.pane.value.as_mut().unwrap().wait_secs = Some(3601);
    cases.push((
        "waiting over one hour",
        wait.clone(),
        Verdict::Suspect,
        true,
    ));
    wait.pane.value.as_mut().unwrap().wait_secs = Some(11 * 3600);
    wait.pane.value.as_mut().unwrap().stale = Some(true);
    cases.push((
        "completed background shells still shown for eleven hours",
        wait,
        Verdict::Suspect,
        true,
    ));
    let mut branch = idle();
    branch.branch.value.as_mut().unwrap().ahead = 3;
    branch.branch.value.as_mut().unwrap().last_commit = 6400;
    cases.push((
        "unreported branch exactly threshold",
        branch.clone(),
        Verdict::Idle,
        false,
    ));
    branch.branch.value.as_mut().unwrap().last_commit = 6399;
    cases.push((
        "unreported branch over threshold",
        branch.clone(),
        Verdict::Suspect,
        false,
    ));
    branch.last_report = Observation::known(Some(9999));
    cases.push((
        "recent attributed report",
        branch.clone(),
        Verdict::Idle,
        false,
    ));
    branch.last_report = Observation::unknown("Linear unavailable");
    cases.push((
        "unknown report does not fabricate overdue report",
        branch,
        Verdict::Idle,
        false,
    ));
    cases.push((
        "all sources unavailable",
        Input::default(),
        Verdict::Unknown,
        false,
    ));
    for (name, input, verdict, long_wait) in cases {
        let actual = decide(input, &Policy::default(), 10_000);
        assert_eq!(actual.verdict, verdict, "{name}: {:?}", actual.phrases);
        assert_eq!(actual.long_wait, long_wait, "{name}");
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-26")]
fn pane_fixtures_and_persistent_fingerprints_do_not_store_transcripts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("activity.sqlite3");
    let working = include_str!("../../../tests/fixtures/fleet-activity/working.txt");
    let prompt = include_str!("../../../tests/fixtures/fleet-activity/prompt.txt");
    let wait = include_str!("../../../tests/fixtures/fleet-activity/waiting.txt");
    assert!(store::parse(prompt).prompt);
    assert_eq!(store::parse(working).working_secs, Some(2700));
    assert!(
        !store::parse(working).prompt,
        "Working timer supersedes the always-present input footer"
    );
    assert_eq!(store::parse(wait).wait_secs, Some(39600));
    let mut state = store::Store::open(&path).unwrap();
    assert_eq!(
        state
            .observe("host-a:team:lane", working, "", 100)
            .unwrap()
            .stale,
        None
    );
    drop(state);
    let mut state = store::Store::open(&path).unwrap();
    let repeat = state.observe("HOST-A:team:lane", working, "", 160).unwrap();
    assert_eq!(repeat.stale, Some(true));
    assert_eq!(repeat.unchanged_secs, Some(60));
    assert_eq!(
        state
            .observe("host-a:team:lane", working, "", 160)
            .unwrap()
            .stale,
        Some(true)
    );
    let ticking = working.replace("45m 0s", "45m 1s");
    assert_eq!(
        state
            .observe("host-a:team:lane", &ticking, "", 161)
            .unwrap()
            .unchanged_secs,
        Some(61)
    );
    let changed = state.observe("host-a:team:lane", prompt, "", 200).unwrap();
    assert_eq!(changed.stale, Some(false));
    assert_eq!(changed.unchanged_secs, Some(0));
    drop(state);
    assert!(
        !std::fs::read(path)
            .unwrap()
            .windows(b"root filters".len())
            .any(|bytes| bytes == b"root filters")
    );
}

#[test]
#[trace("FR-034-AC-29")]
fn activity_policy_defaults_overrides_and_refusals() {
    let defaults = FleetConfig::from_toml(None, None).unwrap().activity;
    assert_eq!(
        (
            defaults.working_without_progress_secs,
            defaults.long_wait_secs,
            defaults.recent_build_secs,
            defaults.extended_build_secs,
            defaults.unreported_branch_secs
        ),
        (2700, 3600, 1800, 3600, 3600)
    );
    let value: toml::Value = toml::from_str("[fleet.activity]\nworking_without_progress_secs=7\nlong_wait_secs=8\nrecent_build_secs=9\nextended_build_secs=10\nunreported_branch_secs=11\nrecipient='host-a:team:arch'\n[fleet.activity.hosts]\nhost-a='local'\n").unwrap();
    let policy = FleetConfig::from_toml(Some(&value), None).unwrap().activity;
    assert_eq!(
        (
            policy.working_without_progress_secs,
            policy.long_wait_secs,
            policy.recent_build_secs,
            policy.extended_build_secs,
            policy.unreported_branch_secs
        ),
        (7, 8, 9, 10, 11)
    );
    for text in [
        "[fleet.activity]\nlong_wait_secs=0",
        "[fleet.activity]\nrecent_build_secs=-1",
        "[fleet.activity]\nrecipient='arch'",
        "[fleet.activity]\ntypo=5",
        "[fleet.activity]\nextended_build_secs=10",
    ] {
        let value = toml::from_str(text).unwrap();
        assert!(
            FleetConfig::from_toml(Some(&value), None).is_err(),
            "{text}"
        );
    }
}

use crate::fleet::{FleetConfig, FleetReport};
fn report(input: Input) -> FleetReport {
    let mut report = crate::fleet::build_report(
        &FleetConfig::default(),
        &crate::fleet::Sources {
            relay: Err(crate::fleet::SourceError("fixture".into())),
            series: None,
            receipts: &crate::fleet::live::ReadReceipts(Ok(crate::fleet::ReceiptRead::default())),
            weak: &crate::fleet::live::NoWeakSignals,
        },
        10_000_000,
    );
    report.run_ms = 10_000_000;
    enrich(
        &mut report,
        &FleetConfig::default(),
        BTreeMap::from([("host-a:team:lane".into(), input)]),
    );
    report
}

#[test]
#[trace("FR-034-AC-27", "FR-034-AC-29")]
fn stale_registry_and_interim_mode_survive_positive_or_idle_evidence_in_json_and_table() {
    let mut input = idle();
    input
        .flags
        .push("interim_mode: configured interim build-slot limit".into());
    let report = report(input);
    assert!(!report.complete);
    assert_eq!(report.hosts[0].working, 0);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["schema_version"], 2);
    assert_eq!(json["rows"][0]["activity"]["verdict"], "IDLE-CONFIRMED");
    let table = crate::fleet::render_text(&report);
    assert!(table.contains("IDLE-CONFIRMED"));
    assert!(table.contains("stale_host_registry"));
    assert!(table.contains("interim_mode"));
    assert_eq!(
        table
            .lines()
            .filter(|line| line.starts_with("host-a:team:lane "))
            .count(),
        1
    );
}

#[test]
#[trace("FR-034-AC-30")]
fn self_test_agreement_mismatch_missing_and_notification_failure() {
    let policy = Policy {
        recipient: Some("host-a:team:arch".into()),
        ..Policy::default()
    };
    let mut report = report(idle());
    report.rows[0]
        .activity
        .as_mut()
        .unwrap()
        .sources
        .flags
        .clear();
    let agreed = compare(
        &report,
        BTreeMap::from([("host-a:team:lane".into(), idle())]),
        &policy,
        |_, _| panic!("agreement must not notify"),
    );
    assert_eq!(agreed.exit_code, 0);
    let mut working = idle();
    working.builds.value.as_mut().unwrap().running = 1;
    let truth = BTreeMap::from([("host-a:team:lane".into(), working)]);
    let mismatch = compare(&report, truth.clone(), &policy, |recipient, text| {
        assert_eq!(recipient, "host-a:team:arch");
        assert!(text.contains("IDLE-CONFIRMED -> WAITING"));
        Ok(())
    });
    assert_eq!(mismatch.exit_code, 1);
    assert_eq!(mismatch.mismatches.len(), 1);
    assert_eq!(
        compare(&report, truth, &policy, |_, _| Err("offline".into())).exit_code,
        2
    );
    assert_eq!(
        compare(&report, BTreeMap::new(), &policy, |_, _| Ok(())).exit_code,
        2
    );
    assert_eq!(
        compare(
            &report,
            BTreeMap::new(),
            &Policy::default(),
            |_, _| panic!()
        )
        .exit_code,
        2
    );
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-28")]
fn ticket_regressions_dead_claim_and_three_commits_without_report() {
    let mut input = idle();
    input.pane = Observation::known(store::parse(include_str!(
        "../../../tests/fixtures/fleet-activity/dead-run.txt"
    )));
    let dead = decide(input, &Policy::default(), 10_000);
    assert_eq!(dead.verdict, Verdict::Suspect);
    assert!(dead.phrases.iter().any(|p| p.contains("dead run")));
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Case {
        branch: String,
        ahead: u64,
        last_commit: u64,
        has_pr: bool,
        last_report: Option<u64>,
        observed_at: u64,
        expected: Verdict,
    }
    let fixture: Case = serde_json::from_str(include_str!(
        "../../../tests/fixtures/fleet-activity/unreported-branch.json"
    ))
    .unwrap();
    let mut input = idle();
    input.branch = Observation::known(Branch {
        name: fixture.branch,
        last_commit: fixture.last_commit,
        ahead: fixture.ahead,
        has_pr: Observation::known(fixture.has_pr),
        last_merge: Observation::known(None),
    });
    input.last_report = Observation::known(fixture.last_report);
    let result = decide(input, &Policy::default(), fixture.observed_at);
    assert_eq!(result.verdict, fixture.expected);
    assert!(
        result
            .phrases
            .iter()
            .any(|p| p == "branch ahead of main with no PR and no lane report")
    );
}

#[test]
#[trace("FR-034-AC-26")]
fn missing_sources_never_verify_execution() {
    let mut input = idle();
    input.builds.value.as_mut().unwrap().running = 1;
    let mut cases = Vec::new();
    let mut case = input.clone();
    case.pane = Observation::unknown("unavailable");
    cases.push((case, Verdict::Waiting));
    let mut case = input.clone();
    case.builds = Observation::unknown("unavailable");
    cases.push((case, Verdict::Unknown));
    let mut case = input.clone();
    case.branch = Observation::unknown("unavailable");
    cases.push((case, Verdict::Waiting));
    let mut case = input.clone();
    case.last_report = Observation::unknown("unavailable");
    cases.push((case, Verdict::Waiting));
    let mut case = input;
    case.branch.value.as_mut().unwrap().has_pr = Observation::unknown("unavailable");
    cases.push((case, Verdict::Waiting));
    for (case, expected) in cases {
        let result = decide(case, &Policy::default(), 10_000);
        assert_eq!(result.verdict, expected, "{:?}", result.phrases);
    }
}

#[test]
#[trace("FR-034-AC-28", "FR-034-AC-29")]
fn shared_linear_users_are_refused_instead_of_attributing_another_lanes_report() {
    let value = toml::from_str("[fleet.activity.linear_users]\n'host-a:team:lane-a'='same-user'\n'host-a:team:lane-b'='same-user'\n").unwrap();
    assert!(FleetConfig::from_toml(Some(&value), None).is_err());
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-26")]
fn stale_title_claims_are_negative_evidence_at_a_live_prompt() {
    let directory = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&directory.path().join("activity.sqlite3")).unwrap();
    let prompt = include_str!("../../../tests/fixtures/fleet-activity/prompt.txt");
    let pane = store
        .observe(
            "host-a:team:lane",
            prompt,
            "root filters still running",
            100,
        )
        .unwrap();
    let mut input = idle();
    input.pane = Observation::known(pane);
    assert_eq!(
        decide(input, &Policy::default(), 100).verdict,
        Verdict::Suspect
    );
    store
        .observe("host-a:team:wait", prompt, "waiting on 4 shells", 100)
        .unwrap();
    let pane = store
        .observe("host-a:team:wait", prompt, "waiting on 4 shells", 3701)
        .unwrap();
    assert_eq!(pane.wait_secs, Some(3601));
    let mut input = idle();
    input.pane = Observation::known(pane);
    let result = decide(input, &Policy::default(), 3701);
    assert_eq!(result.verdict, Verdict::Suspect);
    assert!(result.long_wait);
    let pane = store
        .observe("host-a:team:title", prompt, "Working (1m 0s)", 100)
        .unwrap();
    assert_eq!(pane.working_secs, None, "title alone cannot verify working");
}

#[test]
#[trace("FR-034-AC-28")]
fn new_commits_do_not_hide_an_overdue_lane_report() {
    let mut input = idle();
    let branch = input.branch.value.as_mut().unwrap();
    branch.ahead = 3;
    branch.last_commit = 9999;
    input.last_report = Observation::known(Some(6399));
    let result = decide(input, &Policy::default(), 10_000);
    assert_eq!(result.verdict, Verdict::Suspect);
    assert!(
        result
            .phrases
            .iter()
            .any(|phrase| phrase == "branch ahead of main with no PR and no lane report")
    );
}

#[test]
#[trace("FR-034-AC-5", "FR-034-AC-9", "FR-034-AC-25", "FR-034-AC-27")]
fn measured_stale_build_wait_and_loop_rows_have_handwritten_classes() {
    use crate::fleet::ClassKind;
    let mut cases = Vec::new();
    let mut running = idle();
    running.builds.value.as_mut().unwrap().running = 1;
    cases.push((
        "old registry, current running lease",
        running,
        ClassKind::Unknown,
        ClassKind::Waiting,
    ));
    let mut queued = idle();
    queued.builds.value.as_mut().unwrap().queued = 3;
    cases.push((
        "2055 second parent silence, three queued requests",
        queued,
        ClassKind::Idle,
        ClassKind::Waiting,
    ));
    let mut commit = idle();
    commit.branch.value.as_mut().unwrap().ahead = 1;
    commit.branch.value.as_mut().unwrap().last_commit = 9999;
    cases.push((
        "113000 second state age with new commit",
        commit,
        ClassKind::Unknown,
        ClassKind::Working,
    ));
    let mut completed = idle();
    completed.builds.value.as_mut().unwrap().finished_recent = 1;
    cases.push((
        "old registry with recent completed lease",
        completed,
        ClassKind::Unknown,
        ClassKind::Working,
    ));
    let mut merge = idle();
    merge.pane = Observation::known(store::parse("Waiting on merge #123\n› "));
    cases.push((
        "prompt waiting on named merge",
        merge,
        ClassKind::Loop,
        ClassKind::Waiting,
    ));
    cases.push((
        "repeated stops without progress",
        idle(),
        ClassKind::Loop,
        ClassKind::Loop,
    ));
    let failed = Input {
        host_probe: Observation {
            value: Some(false),
            unknown: Some("fresh topology command failed".into()),
        },
        ..Input::default()
    };
    cases.push((
        "fresh probe actually failed",
        failed,
        ClassKind::Unknown,
        ClassKind::Unreachable,
    ));
    cases.push((
        "source unreadable, no failed live probe",
        Input::default(),
        ClassKind::Idle,
        ClassKind::Unknown,
    ));
    for (name, input, original, expected) in cases {
        let mut row = report(idle()).rows.remove(0);
        row.class = original;
        row.state_age_secs = Some(113_000);
        reconcile(&mut row, &input, &Policy::default(), 10_000);
        assert_eq!(row.class, expected, "{name}: {:?}", row.reason);
    }
}

#[test]
#[trace("FR-034-AC-31")]
fn every_block_clears_with_owned_work_or_changed_execution_only() {
    use crate::fleet::ClassKind;
    let mut cases = Vec::new();
    let mut running = idle();
    running.builds.value.as_mut().unwrap().running = 1;
    cases.push(("running owner build", running, ClassKind::Waiting));
    let mut queued = idle();
    queued.builds.value.as_mut().unwrap().queued = 1;
    cases.push(("queued owner build", queued, ClassKind::Waiting));
    let mut commit = idle();
    commit.branch.value.as_mut().unwrap().ahead = 1;
    commit.branch.value.as_mut().unwrap().last_commit = 9999;
    cases.push(("recent branch commit", commit, ClassKind::Working));
    let mut completed = idle();
    completed.builds.value.as_mut().unwrap().finished_recent = 1;
    cases.push(("recent build completion", completed, ClassKind::Working));
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    let banner = "■ You've hit your usage limit. Upgrade or try again at 4am.\n›";
    let first = store.observe("host-a:team:lane", banner, "", 9998).unwrap();
    let mut first_input = idle();
    first_input.pane = Observation::known(first);
    cases.push(("first notice poll", first_input, ClassKind::Blocked));
    let mut repeated = idle();
    repeated.pane =
        Observation::known(store.observe("host-a:team:lane", banner, "", 9999).unwrap());
    cases.push(("unchanged notice", repeated, ClassKind::Blocked));
    let mut changed = idle();
    changed.pane = Observation::known(
        store
            .observe(
                "host-a:team:lane",
                "• Working (1s • esc to interrupt)",
                "",
                10_000,
            )
            .unwrap(),
    );
    cases.push(("new execution output", changed, ClassKind::Working));
    let mut wait = idle();
    wait.pane = Observation::known(
        store
            .observe("host-a:team:lane", "Waiting on merge #123\n›", "", 10_001)
            .unwrap(),
    );
    cases.push((
        "new named dependency wait",
        wait.clone(),
        ClassKind::Waiting,
    ));
    wait.pane.value.as_mut().unwrap().stale = Some(true);
    cases.push(("unchanged dependency text", wait, ClassKind::Blocked));
    for (old_output, title) in [
        ("Waiting on merge #123", "waiting on 4 shells"),
        ("• Working (10s • esc to interrupt)", "Working (10s)"),
    ] {
        store
            .observe("host-a:team:banner", old_output, title, 9998)
            .unwrap();
        let mut notice = idle();
        notice.pane = Observation::known(
            store
                .observe(
                    "host-a:team:banner",
                    &format!("{old_output}\n{banner}"),
                    title,
                    9999,
                )
                .unwrap(),
        );
        cases.push((
            "new banner after old wait/execution",
            notice,
            ClassKind::Blocked,
        ));
    }
    let mut prompt = idle();
    prompt.pane.value.as_mut().unwrap().stale = Some(false);
    cases.push(("changed prompt alone", prompt, ClassKind::Blocked));
    cases.push((
        "no available evidence",
        Input::default(),
        ClassKind::Blocked,
    ));
    for (name, input, expected) in cases {
        for reason in [
            "usage_limit",
            "dialog",
            "permission",
            "login",
            "question",
            "queued_question",
        ] {
            let mut row = report(idle()).rows.remove(0);
            row.class = ClassKind::Blocked;
            row.reason = Some(reason.into());
            reconcile(&mut row, &input, &Policy::default(), 10_002);
            assert_eq!(row.class, expected, "{name} / {reason}");
        }
        let mut row = report(idle()).rows.remove(0);
        row.class = ClassKind::StaleOrder;
        row.reason = Some("ack_expired".into());
        reconcile(&mut row, &input, &Policy::default(), 10_002);
        assert_eq!(row.class, ClassKind::StaleOrder, "{name}");
    }
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-31")]
fn live_subagents_and_internal_monitors_prevent_idle() {
    use crate::agents::{AgentId, EvidenceSource, WorkerObservation, WorkerRole, WorkerState};
    for role in [WorkerRole::Worker, WorkerRole::Internal] {
        let mut input = idle();
        input.workers = Observation::known(vec![WorkerObservation {
            id: AgentId("child-session".into()),
            parent_id: Some(AgentId("parent-session".into())),
            agent_path: None,
            declared_depth: Some(1),
            role,
            state: WorkerState::Running,
            last_activity_at: Some(9999),
            state_changed_at: Some(9990),
            timestamp_unavailable_reason: None,
            observed_at: 10_000,
            source: EvidenceSource::Codex,
            provenance: Vec::new(),
            descendants_complete: true,
            issues: Vec::new(),
        }]);
        let actual = report(input.clone());
        assert_eq!(actual.rows[0].class, crate::fleet::ClassKind::Waiting);
        let mut blocked = actual.rows[0].clone();
        blocked.class = crate::fleet::ClassKind::Blocked;
        blocked.reason = Some("usage_limit".into());
        reconcile(&mut blocked, &input, &Policy::default(), 10_000);
        assert_eq!(blocked.class, crate::fleet::ClassKind::Waiting);
        assert_eq!(
            actual.rows[0].activity.as_ref().unwrap().verdict,
            Verdict::Waiting
        );
        for at in [Some(1), None] {
            let mut uncertain = input.clone();
            uncertain.workers.value.as_mut().unwrap()[0].last_activity_at = at;
            let actual = report(uncertain);
            assert_eq!(actual.rows[0].class, crate::fleet::ClassKind::Unknown);
            assert_eq!(
                actual.rows[0].activity.as_ref().unwrap().verdict,
                Verdict::Unknown
            );
        }
    }
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-29")]
fn admission_held_queue_exposes_counts_hook_age_and_worker_activity() {
    let mut input = idle();
    let builds = input.builds.value.as_mut().unwrap();
    builds.queued = 3;
    builds.diagnostics.unknown_fields = BTreeMap::from([("request".into(), 99)]);
    builds.admission_reasons = vec!["capacity".into()];
    let mut row = report(idle()).rows.remove(0);
    row.state_age_secs = Some(2055);
    reconcile(&mut row, &input, &Policy::default(), 10_000);
    assert_eq!(row.class, crate::fleet::ClassKind::Waiting);
    let reason = row.reason.unwrap();
    assert!(reason.contains("build_admission_wait"));
    assert!(reason.contains("hook_silence_secs=2055"));
    assert!(reason.contains("running=0 queued=3"));
    assert!(reason.contains("admission_reasons=[\"capacity\"]"));
    assert!(reason.contains("active_workers=0"));
    assert!(!reason.contains("unknown_fields"));
    assert!(!reason.contains("diagnostics"));
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-27")]
fn incomplete_or_unreadable_idle_sources_never_leave_a_lane_idle() {
    let mut missing_pane = idle();
    missing_pane.pane = Observation::unknown("pane unreadable");
    let mut incomplete_workers = idle();
    incomplete_workers.workers.unknown = Some("discovery incomplete".into());
    let mut incomplete_builds = idle();
    incomplete_builds.builds.unknown = Some("request list incomplete".into());
    for input in [missing_pane, incomplete_workers, incomplete_builds] {
        let mut row = report(idle()).rows.remove(0);
        row.class = crate::fleet::ClassKind::Idle;
        reconcile(&mut row, &input, &Policy::default(), 10_000);
        assert_eq!(row.class, crate::fleet::ClassKind::Unknown);
        assert_ne!(
            decide(input, &Policy::default(), 10_000).verdict,
            Verdict::Idle
        );
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-31")]
fn each_blocked_prompt_retains_live_state_and_clears_after_resumed_execution() {
    use crate::fleet::ClassKind;
    let fixtures: Vec<(String, String)> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/blocked-current/prompts.json"
    ))
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    for (reason, prompt) in fixtures {
        let lane = format!("host-a:team:{reason}");
        let old = "• Working (10s • esc to interrupt)\nWaiting on compilation";
        store.observe(&lane, old, "", 9990).unwrap();
        let current = format!("{old}\n{prompt}");
        for at in [9998, 9999] {
            let mut input = idle();
            input.pane =
                Observation::known(store.observe(&lane, &current, "Working (10s)", at).unwrap());
            let mut row = report(idle()).rows.remove(0);
            row.class = ClassKind::Blocked;
            row.reason = Some(reason.clone());
            reconcile(&mut row, &input, &Policy::default(), at);
            assert_eq!(row.class, ClassKind::Blocked, "live {reason}");
        }
        let mut input = idle();
        input.pane = Observation::known(
            store
                .observe(
                    &lane,
                    &format!("{current}\n• Working (1s • esc to interrupt)"),
                    "",
                    10000,
                )
                .unwrap(),
        );
        let mut row = report(idle()).rows.remove(0);
        row.class = ClassKind::Blocked;
        row.reason = Some(reason.clone());
        reconcile(&mut row, &input, &Policy::default(), 10000);
        assert_eq!(row.class, ClassKind::Working, "resumed {reason}");
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-31")]
fn current_activity_survives_harness_chrome_and_old_timers_do_not_hide_a_wait() {
    use crate::fleet::ClassKind;
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    for (tail, expected) in [
        (
            include_str!("../../../tests/fixtures/fleet-activity/working.txt"),
            ClassKind::Working,
        ),
        (
            "• Working (10s • esc to interrupt)\nWaiting on merge #123\n›",
            ClassKind::Waiting,
        ),
    ] {
        store
            .observe(
                "host-a:team:lane",
                "Which option should I use?\n›",
                "",
                9998,
            )
            .unwrap();
        let mut input = idle();
        input.pane = Observation::known(store.observe("host-a:team:lane", tail, "", 9999).unwrap());
        let mut row = report(idle()).rows.remove(0);
        row.class = ClassKind::Blocked;
        row.reason = Some("question".into());
        reconcile(&mut row, &input, &Policy::default(), 10000);
        assert_eq!(row.class, expected, "{tail}");
    }
}

#[test]
#[trace("FR-034-AC-25", "FR-034-AC-29")]
fn only_required_failed_sources_create_activity_defects() {
    let mut optional = idle();
    optional.last_report = Observation {
        value: None,
        unknown: None,
    };
    optional.git_not_a_repo = true;
    optional.branch = Observation {
        value: None,
        unknown: None,
    };
    let mut failed_optional = idle();
    failed_optional.branch = Observation::unknown("git unavailable");
    failed_optional.last_report = Observation::unknown("Linear unavailable");
    let mut working = failed_optional.clone();
    working.pane.value.as_mut().unwrap().working_secs = Some(1);
    working.pane.value.as_mut().unwrap().stale = Some(false);
    working.pane.value.as_mut().unwrap().prompt = false;
    let mut missing_pane = idle();
    missing_pane.pane = Observation::unknown("pane timeout");
    let mut positive_build = missing_pane.clone();
    positive_build.builds.value.as_mut().unwrap().running = 1;
    let mut partial = idle();
    partial.worker_partial.push("record_size_limit".into());
    let mut unknown_child = idle();
    unknown_child.workers.value = Some(vec![crate::agents::WorkerObservation {
        id: crate::agents::AgentId("child-session".into()),
        parent_id: Some(crate::agents::AgentId("parent-session".into())),
        agent_path: None,
        declared_depth: None,
        role: crate::agents::WorkerRole::Worker,
        state: crate::agents::WorkerState::Unknown,
        last_activity_at: None,
        state_changed_at: None,
        timestamp_unavailable_reason: Some("child_unknown".into()),
        observed_at: 10000,
        source: crate::agents::EvidenceSource::Codex,
        provenance: Vec::new(),
        descendants_complete: false,
        issues: vec!["child_unknown".into()],
    }]);
    let mut finished_child = unknown_child.clone();
    let worker = &mut finished_child.workers.value.as_mut().unwrap()[0];
    worker.state = crate::agents::WorkerState::Completed;
    worker.descendants_complete = true;
    worker.issues = vec!["execution_without_active_assignment".into()];
    let mut stopped_child = finished_child.clone();
    stopped_child.workers.value.as_mut().unwrap()[0].state = crate::agents::WorkerState::Stopped;
    let mut incomplete_descendants = finished_child.clone();
    incomplete_descendants.workers.value.as_mut().unwrap()[0].descendants_complete = false;
    for (name, input, verdict, failures) in [
        ("unconfigured and nonrepo", optional, Verdict::Idle, 0),
        ("failed optional", failed_optional, Verdict::Idle, 0),
        ("working without optional", working, Verdict::Working, 0),
        ("required pane failed", missing_pane, Verdict::Unknown, 1),
        (
            "owned work makes failed pane unnecessary",
            positive_build,
            Verdict::Waiting,
            0,
        ),
        ("partial worker coverage", partial, Verdict::Unknown, 0),
        ("unknown child", unknown_child, Verdict::Unknown, 0),
        (
            "finished child with historical warning",
            finished_child,
            Verdict::Idle,
            0,
        ),
        (
            "stopped child with historical warning",
            stopped_child,
            Verdict::Idle,
            0,
        ),
        (
            "finished child with incomplete descendants",
            incomplete_descendants,
            Verdict::Unknown,
            0,
        ),
    ] {
        let report = report(input);
        let activity = report.rows[0].activity.as_ref().unwrap();
        assert_eq!(activity.verdict, verdict, "{name}");
        let defects = report
            .defects
            .iter()
            .filter(|defect| defect.source == "fleet.activity")
            .collect::<Vec<_>>();
        assert_eq!(defects.len(), failures, "{name}: {defects:?}");
        for defect in &defects {
            assert_eq!(defect.lane.as_deref(), Some(report.rows[0].lane.as_str()));
            assert_eq!(defect.host.as_deref(), Some(report.rows[0].host.as_str()));
            assert!(defect.reason.contains("pane timeout"));
        }
        for phrase in activity.phrases.iter().chain(report.rows[0].reason.iter()) {
            assert!(
                !phrase.contains("not_a_repo")
                    && !phrase.contains("Linear unavailable")
                    && !phrase.contains("unknown_fields"),
                "{name}: {phrase}"
            );
        }
        if name == "unconfigured and nonrepo" {
            assert_eq!(activity.diagnostics["git"], ["not_a_repo"]);
            assert_eq!(
                activity.diagnostics["Linear"],
                ["unconfigured_optional_source"]
            );
        }
        if name == "unknown child" {
            assert!(
                activity.diagnostics["workers"]
                    .iter()
                    .any(|reason| reason.contains("child_unknown"))
            );
        }
        if name == "required pane failed" {
            assert!(defects[0].reason.contains("pane timeout"));
            assert!(!defects[0].reason.contains("owner_builds"));
        }
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-31")]
fn working_footer_outranks_blocks_even_with_queued_input_and_unchanged_tail() {
    use crate::fleet::ClassKind;
    let tail = include_str!("../../../tests/fixtures/blocked-current/codex-working-queued.txt");
    let dir = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&dir.path().join("pane.db")).unwrap();
    for at in [9999, 10000] {
        let pane = store.observe("host-a:team:lane", tail, "", at).unwrap();
        assert_eq!(pane.working_secs, Some(32820));
        assert!(!pane.prompt);
        for reason in ["question", "dialog", "login", "usage_limit"] {
            let mut input = idle();
            input.pane = Observation::known(pane.clone());
            let mut row = report(idle()).rows.remove(0);
            row.class = ClassKind::Blocked;
            row.reason = Some(reason.into());
            reconcile(&mut row, &input, &Policy::default(), at);
            assert_eq!(row.class, ClassKind::Working, "{reason} at {at}");
        }
    }
}

#[test]
#[trace("FR-034-AC-24", "FR-034-AC-31")]
fn quoted_fenced_and_prompt_working_text_does_not_clear_blocks() {
    for tail in [
        "> Working (9h 07m)",
        "› Explain Working (9h 07m)",
        "```text\n• Working (9h 07m • esc to interrupt)\n",
        "~~~text\n• Working (9h 07m • esc to interrupt)\n",
    ] {
        let pane = store::parse(tail);
        assert_eq!(pane.working_secs, None, "{tail}");
        for stale in [None, Some(true)] {
            let mut input = idle();
            input.pane = Observation::known(Pane {
                stale,
                ..pane.clone()
            });
            let mut row = report(idle()).rows.remove(0);
            row.class = crate::fleet::ClassKind::Blocked;
            row.reason = Some("question".into());
            reconcile(&mut row, &input, &Policy::default(), 10_000);
            assert_eq!(row.class, crate::fleet::ClassKind::Blocked, "{tail}");
        }
    }
}
