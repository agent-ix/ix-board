// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;
use std::path::PathBuf;

use ix_trace_rs::trace;

use super::*;
use crate::flow::batch_report::BatchReportArgs;
use crate::plan::document::{Actuals, Batch, Change, Event, Radius, Risk, Status};

fn status(state: &str, ended: bool) -> Status {
    Status {
        lifecycle: "EXAMPLE-JOB".to_owned(),
        state: state.to_owned(),
        since_ms: 0,
        lane: None,
        wait: None,
        ended,
    }
}

fn change(ticket: &str, time_s: Option<u64>) -> Change {
    Change {
        ticket: ticket.to_owned(),
        repository: "o/r".to_owned(),
        radius: Some(Radius {
            risk: Some(Risk {
                level: "high".to_owned(),
                reason: "why".to_owned(),
            }),
            actuals: time_s.map(|time_s| Actuals {
                time_s: Some(time_s),
                ..Actuals::default()
            }),
            ..Radius::default()
        }),
        status: status("Done", true),
    }
}

fn event(at_s: i64, item: &str, to: &str) -> Event {
    Event {
        at_ms: at_s * 1000,
        item: item.to_owned(),
        to: Some(to.to_owned()),
        ..Event::default()
    }
}

/// Finished tickets, each making, then asking (a wait), in one batch.
fn plan(times: &[(&str, u64)]) -> Plan {
    let entries: Vec<(&str, Option<u64>, i64)> =
        times.iter().map(|(t, s)| (*t, Some(*s), 300)).collect();
    plan_with(&entries)
}

/// Like [`plan`], with each ticket's time (none: no actual and no stay recorded) and the seconds
/// it waited in Asked.
fn plan_with(times: &[(&str, Option<u64>, i64)]) -> Plan {
    let mut history = Vec::new();
    for (ticket, time, wait) in times {
        if time.is_none() {
            continue;
        }
        history.push(event(100, ticket, "Making"));
        history.push(event(400, ticket, "Asked"));
        history.push(event(400 + wait, ticket, "Checking"));
        history.push(event(500 + wait, ticket, "Done"));
    }
    Plan {
        changes: times.iter().map(|(t, s, _)| change(t, *s)).collect(),
        batches: vec![Batch {
            name: "B".to_owned(),
            repository: "o/r".to_owned(),
            other_repositories: Vec::new(),
            members: times.iter().map(|(t, _, _)| (*t).to_owned()).collect(),
            facts: BTreeMap::new(),
            heads: BTreeMap::new(),
            waits_on: Vec::new(),
            builds: Vec::new(),
            dispatch: None,
            planning: Default::default(),
            verification: None,
            status: status("Done", true),
        }],
        history,
        ..Plan::default()
    }
}

fn sources() -> SourceArgs {
    SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: Some(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change"),
        ),
        builds: Vec::new(),
        tokens: Vec::new(),
        live_since: None,
        reviews: false,
    }
}

fn round(plan: &Plan, history: &[Round], now: i64) -> Round {
    let report = batch_report::report_of(
        &BatchReportArgs {
            program: "p".to_owned(),
            batches: Vec::new(),
            sources: sources(),
        },
        plan,
    )
    .unwrap();
    compute("p", plan, &report, history, now).unwrap()
}

fn slow() -> Plan {
    plan(&[("T-1", 600)])
}

#[test]
#[trace("FR-087-AC-7")]
fn a_change_merged_outside_the_plan_is_finished_though_the_plan_holds_it_planned() {
    let mut held = slow();
    held.changes[0].status.state = "Planned".to_owned();
    held.changes[0].status.ended = false;
    let report = batch_report::report_of(
        &BatchReportArgs {
            program: "p".to_owned(),
            batches: Vec::new(),
            sources: sources(),
        },
        &held,
    )
    .unwrap();
    let mut line = report.batches[0].tickets[0].clone();
    line.ended = false;
    assert!(!finished(&held, &line));
    line.ended = true;
    assert!(finished(&held, &line));
    assert!(finished(
        &slow(),
        &TicketLine {
            ended: false,
            ..line
        }
    ));
}

#[test]
#[trace("FR-087-AC-7")]
fn setting_a_radius_does_not_finish_a_planned_change() {
    let mut held = slow();
    held.changes[0].status.state = "Planned".to_owned();
    held.changes[0].status.ended = false;
    held.history = vec![Event {
        at_ms: 1_000_000,
        item: "T-1".to_owned(),
        command: "radius set".to_owned(),
        to: Some("{\"risk\":{\"level\":\"high\",\"reason\":\"why\"}}".to_owned()),
        ..Event::default()
    }];
    let report = batch_report::report_of(
        &BatchReportArgs {
            program: "p".to_owned(),
            batches: Vec::new(),
            sources: sources(),
        },
        &held,
    )
    .unwrap();
    let line = &report.batches[0].tickets[0];
    assert!(!line.ended);
    assert!(!finished(&held, line));
}

fn flow_config(text: &str) -> toml::Value {
    toml::from_str(text).unwrap()
}

#[test]
#[trace("FR-087-AC-8")]
fn the_sources_the_caller_left_out_come_from_the_configuration_then_where_the_tools_write() {
    let home = Path::new("/h");
    let bare = SourceArgs {
        change_pack: None,
        ..sources()
    };

    let kept = SourceArgs {
        log: Some("/mine.jsonl".into()),
        builds: vec!["/mine-builds".into()],
        tokens: vec!["/mine-tokens".into()],
        change_pack: Some("/mine-pack".into()),
        ..bare.clone()
    };
    let config = flow_config("[flow]\nlog = \"/c/{program}.jsonl\"\nbuilds = \"/c/b\"\n");
    let filled = with_defaults(kept.clone(), "FPC", Some(&config), Some(home)).unwrap();
    assert_eq!(filled.log, kept.log);
    assert_eq!(filled.builds, kept.builds);
    assert_eq!(filled.tokens, kept.tokens);
    assert_eq!(filled.change_pack, kept.change_pack);

    let config = flow_config(
        "[flow]\nlog = \"/c/flow-{program}.jsonl\"\nbuilds = \"/c/b\"\npack = \"/c/pack\"\n",
    );
    let filled = with_defaults(bare.clone(), "FPC", Some(&config), Some(home)).unwrap();
    assert_eq!(filled.log, Some("/c/flow-FPC.jsonl".into()));
    assert_eq!(filled.builds, vec![PathBuf::from("/c/b")]);
    assert_eq!(
        filled.tokens,
        vec![PathBuf::from(
            "/h/.local/state/ix-team-exporter/session-cost.json"
        )]
    );
    assert_eq!(filled.change_pack, Some("/c/pack".into()));

    let filled = with_defaults(bare.clone(), "FPC", None, Some(home)).unwrap();
    assert_eq!(filled.log, None);
    assert_eq!(
        filled.builds,
        vec![PathBuf::from("/h/.ix/ix-build/state/builds.jsonl")]
    );
    assert_eq!(filled.change_pack, None);

    let wrong = flow_config("[flow]\nlog = 3\n");
    let error = with_defaults(bare, "FPC", Some(&wrong), Some(home)).unwrap_err();
    assert!(error.message.contains("[flow] log"), "{error}");
}

#[test]
#[trace("FR-087-AC-1")]
fn the_first_round_has_no_previous_and_says_effects_are_not_yet_measurable() {
    let first = round(&slow(), &[], 1_000);
    assert_eq!(first.number, 1);
    assert_eq!(first.previous_round, None);
    assert!(first.effects.is_empty());
    assert!(first.effects_note.contains("not yet measurable"));
    assert_eq!(first.measures[0].level, "high");
    assert_eq!(first.measures[0].time_seconds.delta, None);
    // The wait in Asked is the logjam, and the proposal built on it carries its figures.
    assert_eq!(first.logjams[0].state, "Asked");
    assert_eq!(first.logjams[0].waiting_seconds, 300);
    assert!(!first.rule_changes.is_empty());
    assert!(!first.rule_changes[0].evidence.is_empty());
}

#[test]
#[trace("FR-087-AC-2", "FR-087-AC-5")]
fn the_second_round_judges_the_first_rounds_items_and_shows_the_delta() {
    let first = round(&slow(), &[], 1_000);
    let times: Vec<(String, u64)> = (1..=1 + MIN_SAMPLES)
        .map(|n| (format!("T-{n}"), if n == 1 { 600 } else { 300 }))
        .collect();
    let refs: Vec<(&str, u64)> = times.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    let second = round(&plan(&refs), std::slice::from_ref(&first), 2_000);

    assert_eq!(second.number, 2);
    assert_eq!(second.previous_round, Some(1));
    let rule = &first.rule_changes[0].id;
    let effect = second.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.samples, MIN_SAMPLES);
    assert_eq!(effect.verdict, Verdict::Helped);
    // mean(600, 300 x3) = 375 against 600.
    assert!((second.measures[0].time_seconds.delta.unwrap() + 225.0).abs() < 1e-9);
    // The batch gained members: re-planned, judged by the same rule once enough finished.
    let replan = &second.replanned[0];
    assert_eq!(replan.change, ReplanKind::Changed);
    assert!(!second.effects.iter().any(|e| e.item == replan.id));
}

#[test]
#[trace("FR-087-AC-2")]
fn too_few_tickets_since_is_not_yet_measurable_and_a_slower_one_did_not_help() {
    let first = round(&slow(), &[], 1_000);
    let few = round(
        &plan(&[("T-1", 600), ("T-2", 300)]),
        std::slice::from_ref(&first),
        2_000,
    );
    let rule = &first.rule_changes[0].id;
    let effect = few.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.samples, 1);
    assert_eq!(effect.verdict, Verdict::NotYetMeasurable);

    let times: Vec<(String, u64)> = (1..=1 + MIN_SAMPLES)
        .map(|n| (format!("T-{n}"), if n == 1 { 600 } else { 900 }))
        .collect();
    let refs: Vec<(&str, u64)> = times.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    let worse = round(&plan(&refs), std::slice::from_ref(&first), 2_000);
    let effect = worse.effects.iter().find(|e| &e.item == rule).unwrap();
    assert_eq!(effect.verdict, Verdict::DidNot);
}

#[test]
#[trace("FR-087-AC-3")]
fn a_proposal_without_evidence_is_refused_and_never_stored() {
    let target = Target {
        measure: MeasureName::Builds,
        risk_level: "high".to_owned(),
        baseline: Figure::missing("none"),
    };
    let refused = RuleChange::new(
        "r1-rule-1".to_owned(),
        "rule".to_owned(),
        "do it".to_owned(),
        Vec::new(),
        target,
    )
    .unwrap_err();
    assert_eq!(refused.code, FlowCode::Log);
    assert!(refused.message.contains("no evidence"));

    let mut bad = round(&slow(), &[], 1_000);
    bad.rule_changes[0].evidence.clear();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    assert!(store::append(&path, &bad).is_err());
    assert!(!path.exists());
}

#[test]
#[trace("FR-087-AC-4")]
fn the_store_round_trips_and_the_next_round_numbers_from_the_last_line() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state/rounds/rounds.jsonl");
    assert!(store::read(&path, "p").unwrap().is_empty());
    let first = round(&slow(), &[], 1_000);
    store::append(&path, &first).unwrap();
    let read = store::read(&path, "p").unwrap();
    assert_eq!(read, vec![first.clone()]);
    let second = round(&slow(), &read, 2_000);
    store::append(&path, &second).unwrap();
    let read = store::read(&path, "p").unwrap();
    assert_eq!(read.len(), 2);
    assert_eq!(read[1].number, 2);
    std::fs::write(&path, "not json\n").unwrap();
    let error = store::read(&path, "p").unwrap_err();
    assert!(error.message.contains("line 1"), "{}", error.message);
}

#[test]
#[trace("FR-092-AC-7")]
fn flow_round_two_carries_stalls_and_round_trips_without_unknown_fields() {
    let json = serde_json::to_value(round(&slow(), &[], 1_000)).unwrap();
    for key in [
        "format",
        "program",
        "number",
        "at",
        "measures",
        "logjams",
        "replanned",
        "rule_changes",
        "stalls",
        "effects",
        "effects_note",
        "plan",
        "finished_tickets",
        "unavailable",
    ] {
        assert!(json.get(key).is_some(), "round lacks {key}");
    }
    assert_eq!(json["format"], "flow-round/2");
    assert_eq!(json["stalls"], serde_json::json!([]));
    assert_eq!(json["at"], "1970-01-01T00:16:40Z");
    let rule = &json["rule_changes"][0];
    for key in ["id", "rule", "proposal", "evidence", "target"] {
        assert!(rule.get(key).is_some(), "rule change lacks {key}");
    }
    for key in [
        "level",
        "finished",
        "time_seconds",
        "builds",
        "review_rounds",
        "findings",
    ] {
        assert!(json["measures"][0].get(key).is_some(), "row lacks {key}");
    }
    assert_eq!(
        json["measures"][0]["builds"]["figure"]["status"],
        "not_recorded"
    );
    let round: Round = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&round).unwrap(), json);
    let mut unknown = json;
    unknown["unexpected"] = serde_json::json!(true);
    assert!(serde_json::from_value::<Round>(unknown).is_err());
}

#[test]
#[trace("FR-092-AC-7")]
fn flow_round_two_preserves_live_stall_details_in_the_store() {
    let mut round = round(&slow(), &[], 1_000);
    round.stalls.push(crate::factory::view::stalls::Stall {
        item: crate::factory::fold::ItemKey {
            kind: crate::factory::fold::FoldKind::Change,
            id: "T-1".to_owned(),
        },
        state: "Building".to_owned(),
        cause: crate::logjam::Cause::NotRecorded,
        evidence: Vec::new(),
        owner: "not recorded".to_owned(),
        action: "not recorded".to_owned(),
        quiet_seconds: 301,
    });
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    store::append(&path, &round).unwrap();
    assert_eq!(store::read(&path, "p").unwrap(), vec![round]);
}

fn times(first: u64, rest: &[u64]) -> Plan {
    let mut entries = vec![("T-1".to_owned(), first)];
    entries.extend(
        rest.iter()
            .enumerate()
            .map(|(n, s)| (format!("T-{}", n + 2), *s)),
    );
    let refs: Vec<(&str, u64)> = entries.iter().map(|(t, s)| (t.as_str(), *s)).collect();
    plan(&refs)
}

fn measured(mean: f64) -> Measured {
    Measured {
        figure: Figure::Recorded {
            value: Mean { samples: 4, mean },
        },
        delta: None,
    }
}

fn row(review_rounds: f64) -> RiskRow {
    RiskRow {
        level: "high".to_owned(),
        finished: 4,
        time_seconds: measured(10.0),
        builds: measured(1.0),
        review_rounds: measured(review_rounds),
        findings: measured(3.0),
    }
}

#[test]
#[trace("FR-087-AC-4")]
fn without_record_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    let first = round(&slow(), &[], 1_000);
    save(&path, false, &first).unwrap();
    assert!(!path.exists());
    save(&path, true, &first).unwrap();
    assert_eq!(store::read(&path, "p").unwrap(), vec![first]);
}

#[test]
#[trace("FR-087-AC-4")]
fn a_store_holding_another_programs_round_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    store::append(&path, &round(&slow(), &[], 1_000)).unwrap();
    let error = store::read(&path, "other").unwrap_err();
    assert_eq!(error.code, FlowCode::Log);
    assert_eq!(error.code.exit(), 4);
    assert!(error.message.contains("program p"), "{}", error.message);
}

#[test]
#[trace("FR-087-AC-5")]
fn logjams_list_the_longest_wait_first() {
    let plan = plan_with(&[
        ("T-1", Some(1), 100),
        ("T-2", Some(1), 500),
        ("T-3", Some(1), 300),
    ]);
    let found = round(&plan, &[], 1_000).logjams;
    let order: Vec<u64> = found.iter().map(|j| j.waiting_seconds).collect();
    assert_eq!(order, vec![500, 300, 100]);
    assert_eq!(found[0].ticket, "T-2");
}

#[test]
#[trace("FR-087-AC-5")]
fn a_batch_whose_state_changed_is_re_planned() {
    let first = round(&slow(), &[], 1_000);
    let mut moved = slow();
    moved.batches[0].status.state = "Making".to_owned();
    let second = round(&moved, std::slice::from_ref(&first), 2_000);
    assert_eq!(second.replanned.len(), 1);
    assert_eq!(second.replanned[0].change, ReplanKind::Changed);
    assert!(second.replanned[0].detail.contains("state Done to Making"));
}

#[test]
#[trace("FR-087-AC-5")]
fn a_review_rounds_proposal_is_made_at_the_threshold_and_not_below() {
    let at = proposals(1, &[row(REVIEW_ROUNDS_FLAG)], &[]).unwrap();
    assert_eq!(at.len(), 1);
    assert_eq!(at[0].target.measure, MeasureName::ReviewRounds);
    assert!(at[0].evidence.len() >= 2);
    assert!(
        proposals(1, &[row(REVIEW_ROUNDS_FLAG - 0.1)], &[])
            .unwrap()
            .is_empty()
    );
}

#[test]
#[trace("FR-087-AC-2")]
fn a_judged_item_is_not_judged_again_but_a_not_yet_measurable_one_is() {
    let first = round(&slow(), &[], 1_000);
    let rule = first.rule_changes[0].id.clone();
    let few = round(&times(600, &[300]), std::slice::from_ref(&first), 2_000);
    assert_eq!(few.effects[0].verdict, Verdict::NotYetMeasurable);
    let third = round(&times(600, &[300, 300, 300]), &[first.clone(), few], 3_000);
    let judged = third.effects.iter().find(|e| e.item == rule).unwrap();
    assert_eq!(judged.verdict, Verdict::Helped);
    let fourth = round(
        &times(600, &[300, 300, 300, 300]),
        &[first, round(&slow(), &[], 1_500), third],
        4_000,
    );
    assert!(fourth.effects.iter().all(|e| e.item != rule));
}

#[test]
#[trace("FR-087-AC-2")]
fn samples_count_tickets_with_the_figure_recorded() {
    let first = round(&slow(), &[], 1_000);
    let plan = plan_with(&[
        ("T-1", Some(600), 300),
        ("T-2", Some(300), 300),
        ("T-3", Some(300), 300),
        ("T-4", None, 300),
    ]);
    let second = round(&plan, std::slice::from_ref(&first), 2_000);
    let effect = &second.effects[0];
    assert_eq!(effect.samples, 2);
    assert_eq!(effect.verdict, Verdict::NotYetMeasurable);
}

#[test]
#[trace("FR-087-AC-2")]
fn an_item_with_no_baseline_is_judged_once_and_not_carried() {
    let mut first = round(&slow(), &[], 1_000);
    let rule = first.rule_changes[0].id.clone();
    first.rule_changes[0].target.baseline = Figure::missing("none recorded");
    let second = round(&times(600, &[300]), std::slice::from_ref(&first), 2_000);
    let effect = second.effects.iter().find(|e| e.item == rule).unwrap();
    assert_eq!(effect.verdict, Verdict::NoBaseline);
    let third = round(&times(600, &[300]), &[first, second], 3_000);
    assert!(third.effects.iter().all(|e| e.item != rule));
}

#[test]
#[trace("FR-087-AC-6")]
fn the_json_carries_the_fields_of_effects_replans_logjams_and_plan() {
    let first = round(&slow(), &[], 1_000);
    let second = round(
        &times(600, &[300, 300, 300]),
        std::slice::from_ref(&first),
        2_000,
    );
    let json = serde_json::to_value(&second).unwrap();
    let has = |value: &serde_json::Value, keys: &[&str]| {
        for key in keys {
            assert!(value.get(key).is_some(), "{value} lacks {key}");
        }
    };
    has(
        &json["effects"][0],
        &[
            "item",
            "from_round",
            "kind",
            "target",
            "now",
            "samples",
            "minimum",
            "verdict",
        ],
    );
    has(
        &json["replanned"][0],
        &["id", "batch", "change", "detail", "target"],
    );
    has(
        &json["replanned"][0]["target"],
        &["measure", "risk_level", "baseline"],
    );
    has(&json["logjams"][0], &["ticket", "state", "waiting_seconds"]);
    has(&json["plan"][0], &["name", "state", "members", "level"]);
}

#[test]
#[trace("FR-087-AC-8")]
fn builds_and_tokens_in_the_configuration_may_be_lists_one_per_host() {
    let home = Path::new("/h");
    let bare = SourceArgs {
        change_pack: None,
        ..sources()
    };
    let config = flow_config(
        "[flow]\nbuilds = [\"/titan/{program}.jsonl\", \"/gone/b.jsonl\"]\ntokens = \"/t/one.json\"\n",
    );
    let filled = with_defaults(bare.clone(), "FPC", Some(&config), Some(home)).unwrap();
    assert_eq!(
        filled.builds,
        vec![
            PathBuf::from("/titan/FPC.jsonl"),
            PathBuf::from("/gone/b.jsonl")
        ]
    );
    assert_eq!(filled.tokens, vec![PathBuf::from("/t/one.json")]);

    let wrong = flow_config("[flow]\ntokens = [\"/a\", 3]\n");
    let error = with_defaults(bare, "FPC", Some(&wrong), Some(home)).unwrap_err();
    assert!(error.message.contains("[flow] tokens"), "{error}");
}

fn host_fetch(host: &str, tail: &str) -> Result<String, String> {
    if host == "down" {
        return Err("unreachable".to_owned());
    }
    Ok(format!("{host} {tail}\n"))
}

#[test]
#[trace("FR-087-AC-9")]
fn host_files_are_added_per_kind_unless_a_flag_names_that_kind() {
    let home = tempfile::tempdir().unwrap();
    let config = flow_config("[flow]\nhosts = [\"titan\", \"down\"]\n");
    let cache = home.path().join(".cache/ix-board/hosts");

    let mut filled = sources();
    add_host_files(
        &mut filled,
        &sources(),
        Some(&config),
        Some(home.path()),
        &host_fetch,
    )
    .unwrap();
    assert_eq!(filled.builds, vec![cache.join("titan/builds.jsonl")]);
    assert_eq!(filled.tokens, vec![cache.join("titan/session-cost.json")]);

    let flagged = SourceArgs {
        builds: vec!["/mine".into()],
        ..sources()
    };
    let mut filled = flagged.clone();
    add_host_files(
        &mut filled,
        &flagged,
        Some(&config),
        Some(home.path()),
        &host_fetch,
    )
    .unwrap();
    assert_eq!(filled.builds, vec![PathBuf::from("/mine")]);
    assert_eq!(filled.tokens, vec![cache.join("titan/session-cost.json")]);
}

#[test]
#[trace("FR-087-AC-9")]
fn no_host_is_contacted_when_both_kinds_are_flagged_or_there_is_no_home() {
    let home = tempfile::tempdir().unwrap();
    let config = flow_config("[flow]\nhosts = [\"titan\"]\n");
    let refuse = |_: &str, _: &str| -> Result<String, String> { panic!("a host was contacted") };
    let both = SourceArgs {
        builds: vec!["/b".into()],
        tokens: vec!["/t".into()],
        ..sources()
    };
    let mut filled = both.clone();
    add_host_files(
        &mut filled,
        &both,
        Some(&config),
        Some(home.path()),
        &refuse,
    )
    .unwrap();
    let mut filled = sources();
    add_host_files(&mut filled, &sources(), Some(&config), None, &refuse).unwrap();
    assert!(filled.builds.is_empty() && filled.tokens.is_empty());
    assert!(!home.path().join(".cache").exists());
}

#[test]
#[trace("FR-087-AC-9")]
fn a_bad_hosts_entry_is_an_error() {
    let home = tempfile::tempdir().unwrap();
    for text in ["hosts = 3", "hosts = [\"..\"]"] {
        let config = flow_config(&format!("[flow]\n{text}\n"));
        let error = add_host_files(
            &mut sources(),
            &sources(),
            Some(&config),
            Some(home.path()),
            &host_fetch,
        )
        .unwrap_err();
        assert!(error.message.contains("hosts"), "{error}");
    }
}

#[trace("FR-084-AC-6")]
#[test]
fn a_report_leaves_out_a_default_file_the_host_does_not_have_and_needs_a_program_for_config() {
    let home = tempfile::tempdir().unwrap();
    let builds = home.path().join(".ix/ix-build/state/builds.jsonl");
    let bare = SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: None,
        builds: Vec::new(),
        tokens: Vec::new(),
        live_since: None,
        reviews: false,
    };
    let none = report_sources_in(bare.clone(), Some("FPC"), None, Some(home.path())).unwrap();
    assert!(none.builds.is_empty() && none.tokens.is_empty());

    std::fs::create_dir_all(builds.parent().unwrap()).unwrap();
    std::fs::write(&builds, "").unwrap();
    let found = report_sources_in(bare.clone(), Some("FPC"), None, Some(home.path())).unwrap();
    assert_eq!(found.builds, vec![builds]);

    let config = flow_config("[flow]\nlog = \"/c/flow-{program}.jsonl\"\n");
    let with = report_sources_in(bare.clone(), Some("FPC"), Some(&config), None).unwrap();
    assert_eq!(with.log, Some("/c/flow-FPC.jsonl".into()));
    let without = report_sources_in(bare, None, None, None).unwrap();
    assert_eq!(without.log, None);
}

#[trace("FR-084-AC-5")]
#[trace("FR-084-AC-6")]
#[test]
fn a_report_keeps_a_named_or_configured_file_that_is_missing_and_drops_only_the_home_default() {
    let home = tempfile::tempdir().unwrap();
    let bare = SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: None,
        builds: Vec::new(),
        tokens: Vec::new(),
        live_since: None,
        reviews: false,
    };

    let named = SourceArgs {
        builds: vec!["/no/such/builds.jsonl".into()],
        tokens: vec!["/no/such/tokens.json".into()],
        ..bare.clone()
    };
    let kept = report_sources_in(named, Some("FPC"), None, Some(home.path())).unwrap();
    assert_eq!(
        kept.builds,
        vec![std::path::PathBuf::from("/no/such/builds.jsonl")]
    );
    assert_eq!(
        kept.tokens,
        vec![std::path::PathBuf::from("/no/such/tokens.json")]
    );

    let config = flow_config(
        "[flow]\nbuilds = [\"/no/such/configured-builds.jsonl\"]\ntokens = [\"/no/such/configured-tokens.json\"]\n",
    );
    let configured =
        report_sources_in(bare, Some("FPC"), Some(&config), Some(home.path())).unwrap();
    assert_eq!(
        configured.builds,
        vec![std::path::PathBuf::from("/no/such/configured-builds.jsonl")]
    );
    assert_eq!(
        configured.tokens,
        vec![std::path::PathBuf::from("/no/such/configured-tokens.json")]
    );
}

fn intervention_args(fall: f64) -> InterventionArgs {
    InterventionArgs {
        intervene: Some("give Asked an owner".to_owned()),
        owner: Some("code-lead".to_owned()),
        measure: Some(MeasureName::TimeSeconds),
        level: Some("high".to_owned()),
        expect_fall: Some(fall),
    }
}

fn with_intervention(fall: f64) -> Round {
    let mut first = round(&slow(), &[], 1_000);
    first.intervene(&intervention_args(fall)).unwrap();
    first
}

#[test]
#[trace("FR-087-AC-10")]
fn an_intervention_records_action_owner_baseline_and_expected_fall() {
    let first = with_intervention(200.0);
    let made = &first.interventions[0];
    assert_eq!(made.id, "r1-intervention-1");
    assert_eq!(made.owner, "code-lead");
    assert_eq!(made.expected_fall, 200.0);
    assert_eq!(made.target.measure, MeasureName::TimeSeconds);
    assert_eq!(
        made.target.baseline,
        Figure::Recorded {
            value: Mean {
                samples: 1,
                mean: 600.0
            }
        }
    );
    assert!(first.render_text().contains("owner code-lead"));

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    store::append(&path, &first).unwrap();
    assert_eq!(store::read(&path, "p").unwrap(), vec![first]);
}

#[test]
#[trace("FR-087-AC-10", "FR-092-AC-6")]
fn an_incomplete_intervention_is_refused() {
    let mut first = round(&slow(), &[], 1_000);
    for bad in [
        InterventionArgs {
            expect_fall: Some(0.0),
            ..intervention_args(1.0)
        },
        InterventionArgs {
            owner: Some(" ".to_owned()),
            ..intervention_args(1.0)
        },
        InterventionArgs {
            intervene: Some(" ".to_owned()),
            ..intervention_args(1.0)
        },
    ] {
        assert!(first.intervene(&bad).is_err());
    }
    first.intervene(&InterventionArgs::default()).unwrap();
    assert!(first.interventions.is_empty());
}

#[test]
#[trace("FR-087-AC-10", "FR-092-AC-6")]
fn a_later_round_judges_the_intervention_against_its_expected_fall_or_lacks_evidence() {
    let first = with_intervention(200.0);
    let id = &first.interventions[0].id;
    let judge = |rest: &[u64]| {
        let later = round(&times(600, rest), std::slice::from_ref(&first), 2_000);
        later.effects.into_iter().find(|e| &e.item == id).unwrap()
    };

    let helped = judge(&[300, 300, 300]);
    assert_eq!(helped.kind, ItemKind::Intervention);
    assert_eq!(helped.verdict, Verdict::Helped);

    // A fall of 100 is a fall, but not the 200 expected.
    assert_eq!(judge(&[500, 500, 500]).verdict, Verdict::DidNot);

    let thin = judge(&[300]);
    assert_eq!(thin.verdict, Verdict::NotYetMeasurable);
    let later = round(&times(600, &[300]), std::slice::from_ref(&first), 2_000);
    assert!(later.render_text().contains("insufficient evidence"));
}

#[test]
#[trace("FR-092-AC-5")]
fn recorded_interventions_append_application_and_judgement_events() {
    use crate::factory::event::{InterventionVerdict, Payload};
    use crate::factory::log::FactoryLog;
    use crate::factory::model::ProgramId;
    use crate::program_store::ProgramStore;

    let first = with_intervention(200.0);
    let mut store = crate::program_store::MemoryStore::default();
    store
        .put("p", None, &serde_json::json!({}), "test")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    let preview_path = dir.path().join("preview.jsonl");
    let mut preview_store = crate::program_store::MemoryStore::default();
    save_and_append_intervention_events(
        &preview_path,
        false,
        "p",
        &first,
        None,
        Some(&mut preview_store),
    )
    .unwrap();
    assert!(!preview_path.exists());
    assert!(
        FactoryLog::new(&mut preview_store, &ProgramId::new("p").unwrap())
            .read()
            .unwrap()
            .is_empty()
    );

    // A failed round write publishes no event; retrying the saved round records it once.
    let blocked_parent = dir.path().join("not-a-directory");
    std::fs::write(&blocked_parent, "file").unwrap();
    let failed_path = blocked_parent.join("rounds.jsonl");
    assert!(
        save_and_append_intervention_events(
            &failed_path,
            true,
            "p",
            &first,
            None,
            Some(&mut store),
        )
        .is_err()
    );
    assert!(
        FactoryLog::new(&mut store, &ProgramId::new("p").unwrap())
            .read()
            .unwrap()
            .is_empty()
    );

    // The local round is committed, then the publish loses its connection. Recovery consumes
    // that saved round and retries the same idempotent events.
    store.fail_next_append_events();
    assert!(
        save_and_append_intervention_events(&path, true, "p", &first, None, Some(&mut store),)
            .is_err()
    );
    assert_eq!(store::read(&path, "p").unwrap(), vec![first.clone()]);
    assert!(
        FactoryLog::new(&mut store, &ProgramId::new("p").unwrap())
            .read()
            .unwrap()
            .is_empty()
    );
    let saved = store::read(&path, "p").unwrap();
    append_intervention_events_to(&mut store, "p", saved.last().unwrap(), None).unwrap();
    let program = ProgramId::new("p").unwrap();
    let recorded_events = FactoryLog::new(&mut store, &program).read().unwrap();
    assert_eq!(recorded_events.len(), 2);
    assert!(matches!(
        &recorded_events[1].payload,
        Payload::FactoryInterventionApplied(_)
    ));
    assert!(matches!(
        &recorded_events[0].payload,
        Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded { round: 1 })
    ));
    assert_eq!(
        recorded_events[0].id.as_str(),
        "factory:p:r1:round_recorded"
    );
    let saved = store::read(&path, "p").unwrap();
    append_intervention_events_to(&mut store, "p", saved.last().unwrap(), None).unwrap();
    // Recovery from the persisted round retries the exact event, which is idempotent.
    assert_eq!(store::read(&path, "p").unwrap(), vec![first.clone()]);
    let applied = FactoryLog::new(&mut store, &program).read().unwrap();
    assert_eq!(applied.len(), 2);
    assert_eq!(applied[1].id.as_str(), "factory:r1-intervention-1:applied");
    assert!(matches!(
        &applied[1].payload,
        Payload::FactoryInterventionApplied(crate::factory::event::InterventionApplied {
            round: 1,
            baseline_recorded: true
        })
    ));

    // The next round has no interventions, but still advances the round marker.
    let empty = round(&Plan::default(), std::slice::from_ref(&first), 2_000);
    assert_eq!(empty.number, 2);
    assert!(empty.interventions.is_empty());
    let mut progression_store = store.clone();
    let progression_path = dir.path().join("progression.jsonl");
    store::append(&progression_path, &first).unwrap();
    save_and_append_intervention_events(
        &progression_path,
        true,
        "p",
        &empty,
        Some(&first),
        Some(&mut progression_store),
    )
    .unwrap();
    let events = FactoryLog::new(&mut progression_store, &program)
        .read()
        .unwrap();
    assert!(events.iter().any(|event| {
        event.id.as_str() == "factory:p:r2:round_recorded"
            && matches!(
                event.payload,
                Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded { round: 2 })
            )
    }));

    let later = round(
        &times(600, &[300, 300, 300]),
        std::slice::from_ref(&first),
        2_000,
    );
    append_intervention_events_to(&mut store, "p", &later, Some(&first)).unwrap();
    let mut not_yet = later.clone();
    not_yet.number = 3;
    not_yet.at = "1970-01-01T00:33:20Z".to_owned();
    not_yet
        .effects
        .iter_mut()
        .find(|effect| effect.kind == ItemKind::Intervention)
        .unwrap()
        .verdict = Verdict::NotYetMeasurable;
    append_intervention_events_to(&mut store, "p", &not_yet, Some(&first)).unwrap();
    let mut did_not = later.clone();
    did_not.number = 4;
    did_not.at = "1970-01-01T00:50:00Z".to_owned();
    did_not
        .effects
        .iter_mut()
        .find(|effect| effect.kind == ItemKind::Intervention)
        .unwrap()
        .verdict = Verdict::DidNot;
    append_intervention_events_to(&mut store, "p", &did_not, Some(&first)).unwrap();
    let outcome = FactoryLog::new(&mut store, &program).read().unwrap();
    assert_eq!(outcome.len(), 8);
    assert_eq!(
        outcome[3].id.as_str(),
        "factory:r1-intervention-1:outcome:r2"
    );
    assert!(matches!(
        &outcome[3].payload,
        Payload::FactoryInterventionOutcome(crate::factory::event::InterventionOutcome {
            round: 2,
            verdict: InterventionVerdict::Helped
        })
    ));
    assert!(matches!(
        &outcome[5].payload,
        Payload::FactoryInterventionOutcome(crate::factory::event::InterventionOutcome {
            round: 3,
            verdict: InterventionVerdict::NotYetMeasurable
        })
    ));
    assert!(matches!(
        &outcome[7].payload,
        Payload::FactoryInterventionOutcome(crate::factory::event::InterventionOutcome {
            round: 4,
            verdict: InterventionVerdict::DidNot
        })
    ));

    // Replay the persisted application with each stored verdict in isolation, as the lifecycle
    // does: not_yet_measurable leaves the intervention Applied for another judgement.
    let replay_dir = tempfile::tempdir().unwrap();
    std::fs::write(
        replay_dir.path().join("lifecycle.json"),
        serde_json::json!({
            "format": "lifecycle/1",
            "id": "test-intervention",
            "title": "Test intervention",
            "states": ["Applied", "Helped", "DidNotHelp"],
            "moves": [
                {"from": "Applied", "to": "Helped", "operation": "helped", "guard": null},
                {"from": "Applied", "to": "DidNotHelp", "operation": "did_not", "guard": null},
                {"from": "Applied", "to": "Applied", "operation": "not_yet", "guard": null}
            ]
        })
        .to_string(),
    )
    .unwrap();
    std::fs::write(
        replay_dir.path().join("pack.json"),
        serde_json::json!({
            "format": "flow-rule-pack/2",
            "lifecycle": "test-intervention",
            "lifecycle_file": "lifecycle.json",
            "process": "PROC",
            "domain": "test/intervention",
            "operations": {
                "helped": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "helped"}}]},
                "did_not": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "did_not"}}]},
                "not_yet": {"on": [{"event": "factory.intervention_outcome", "payload": {"verdict": "not_yet_measurable"}}]}
            }
        })
        .to_string(),
    )
    .unwrap();
    let pack = crate::flow::pack::Pack::load(replay_dir.path()).unwrap();
    let lifecycle = crate::plan::lifecycle::Lifecycle::load(&pack).unwrap();
    let rules = crate::plan::rules::KindRules { pack, lifecycle };
    let replay_rules = crate::factory::fold::FoldRules::new()
        .with(crate::factory::fold::FoldKind::Intervention, rules);
    let replay_runner = crate::plan::rules::Fsl(PathBuf::new());
    for (verdict, expected) in [
        (InterventionVerdict::Helped, "Helped"),
        (InterventionVerdict::NotYetMeasurable, "Applied"),
        (InterventionVerdict::DidNot, "DidNotHelp"),
    ] {
        let outcome_event = outcome
            .iter()
            .find(|event| {
                matches!(
                    event.payload,
                    Payload::FactoryInterventionOutcome(ref payload) if payload.verdict == verdict
                )
            })
            .unwrap();
        let report = crate::factory::fold::replay(
            &crate::factory::fold::Replay {
                rules: &replay_rules,
                plan: &Plan::default(),
                program: "p",
                plan_revision: 0,
                runner: &replay_runner,
            },
            &[applied[1].clone(), outcome_event.clone()],
            crate::factory::fold::Cut::default(),
        );
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.items[0].state, expected);
    }

    let no_baseline = round(
        &times(600, &[300, 300, 300]),
        std::slice::from_ref(&first),
        2_000,
    );
    let mut no_baseline = no_baseline;
    no_baseline
        .effects
        .iter_mut()
        .find(|effect| effect.kind == ItemKind::Intervention)
        .expect("later round judges the intervention")
        .verdict = Verdict::NoBaseline;
    let (_, _, no_baseline_events) = intervention_events("p", &no_baseline, Some(&first)).unwrap();
    assert_eq!(no_baseline_events.len(), 1);
    assert!(matches!(
        no_baseline_events[0].payload,
        Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded { round: 2 })
    ));
}

#[test]
#[trace("FR-092-AC-5", "FR-092-AC-6")]
fn every_recorded_round_has_an_exact_shared_lookup_and_stable_marker() {
    use crate::factory::event::Payload;
    use crate::factory::log::FactoryLog;
    use crate::factory::model::ProgramId;
    use crate::program_store::{ProgramStore, SharedMemoryStore};

    let round = round(&slow(), &[], 1_000);
    let store = SharedMemoryStore::default();
    let mut writer = store.clone();
    writer
        .put("p", None, &serde_json::json!({}), "test")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("rounds.jsonl");
    save_and_append_intervention_events(&path, true, "p", &round, None, Some(&mut writer)).unwrap();

    let body = serde_json::to_string(&round).unwrap();
    let mut reader = store.clone();
    assert_eq!(
        reader.get_flow_round("p", round.number, &round.at).unwrap(),
        Some(body.clone())
    );
    assert!(
        reader
            .get_flow_round("p", 1, "1970-01-01T00:16:41Z")
            .unwrap()
            .is_none()
    );
    assert!(
        reader
            .get_flow_round("other", 1, &round.at)
            .unwrap()
            .is_none()
    );
    reader
        .put_flow_round("p", round.number, &round.at, &body)
        .unwrap();
    assert!(
        reader
            .put_flow_round("p", round.number, "1970-01-01T00:16:41Z", &body)
            .is_err()
    );
    assert!(
        reader
            .put_flow_round("p", round.number, &round.at, "different body")
            .is_err()
    );

    let events = FactoryLog::new(&mut reader, &ProgramId::new("p").unwrap())
        .read()
        .unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].id.as_str(), "factory:p:r1:round_recorded");
    assert_eq!(
        events[0].event_time,
        Some(Timestamp::parse(&round.at).unwrap())
    );
    assert!(events[0].observed_time > events[0].event_time.unwrap());
    assert_eq!(
        reader
            .get_flow_round("p", 1, &events[0].event_time.unwrap().text())
            .unwrap(),
        Some(body)
    );
    assert!(matches!(
        events[0].payload,
        Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded { round: 1 })
    ));
    assert!(reader.delete("p", 1).unwrap());
    assert!(reader.get_flow_round("p", 1, &round.at).unwrap().is_none());
}

#[test]
#[trace("FR-055-AC-21")]
fn round_write_after_program_deletion_is_refused() {
    use crate::program_store::{MemoryStore, ProgramStore, StoreError};

    let mut store = MemoryStore::default();
    let program = store
        .put("p", None, &serde_json::json!({}), "test")
        .unwrap();
    assert!(store.get("p").unwrap().is_some()); // writer had already read the program
    assert!(store.delete("p", program.revision).unwrap());

    assert_eq!(
        store.put_flow_round("p", 1, "1970-01-01T00:16:40Z", "saved round"),
        Err(StoreError::NotFound)
    );
    assert!(
        store
            .get_flow_round("p", 1, "1970-01-01T00:16:40Z")
            .unwrap()
            .is_none()
    );
}

#[test]
#[trace("FR-087-AC-10")]
fn an_intervention_with_no_baseline_is_refused_not_stored_to_be_lost() {
    let mut first = round(&slow(), &[], 1_000);
    let error = first
        .intervene(&InterventionArgs {
            level: Some("hihg".to_owned()),
            ..intervention_args(100.0)
        })
        .unwrap_err();
    assert!(error.message.contains("no baseline"), "{error}");
    assert!(first.interventions.is_empty());
}
