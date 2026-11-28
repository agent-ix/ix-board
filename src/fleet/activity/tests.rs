// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;

fn idle() -> Input {
    Input {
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
        Verdict::Working,
        false,
    ));
    let mut queued = idle();
    queued.builds.value.as_mut().unwrap().queued = 1;
    cases.push(("idle with queued request", queued, Verdict::Suspect, false));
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
        assert!(text.contains("IDLE-CONFIRMED -> VERIFIED-WORKING"));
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
    cases.push(case);
    let mut case = input.clone();
    case.builds = Observation::unknown("unavailable");
    cases.push(case);
    let mut case = input.clone();
    case.branch = Observation::unknown("unavailable");
    cases.push(case);
    let mut case = input.clone();
    case.last_report = Observation::unknown("unavailable");
    cases.push(case);
    let mut case = input;
    case.branch.value.as_mut().unwrap().has_pr = Observation::unknown("unavailable");
    cases.push(case);
    for case in cases {
        let result = decide(case, &Policy::default(), 10_000);
        assert_eq!(result.verdict, Verdict::Unknown, "{:?}", result.phrases);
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
