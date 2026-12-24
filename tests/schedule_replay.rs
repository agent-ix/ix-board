// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Replays the recorded cases of `agent-ix/spec-objects-quality` (v0.1.0, FR-004 and FR-001)
//! through `schedule reviews` and compares each answer with the one that module's own tests
//! state. The records are read from a checkout of the module, named by
//! `IX_BOARD_QUALITY_MODULE`, and are linked into a scratch directory for each case: nothing
//! of them is copied into this repository. Without the checkout every test prints SKIPPED.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use ix_board::schedule::records;
use ix_board::schedule::review::{Schedule, evaluate};
use ix_trace_rs::trace;

const TODAY: &str = "2026-07-01";
const ROLE: &str = "ROLE";
const INCIDENT: &str = "INC-001";
const POLICY: &str = "POLICY-1";

fn module() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("IX_BOARD_QUALITY_MODULE")?);
    path.join("tests/fixtures/review-reader")
        .is_dir()
        .then_some(path)
}

macro_rules! module_or_skip {
    () => {
        match module() {
            Some(path) => path,
            None => {
                eprintln!(
                    "SKIPPED: IX_BOARD_QUALITY_MODULE does not name a spec-objects-quality checkout"
                );
                return;
            }
        }
    };
}

/// The file of the record `id` in the module's valid or review-reader corpus.
fn find(module: &Path, id: &str) -> PathBuf {
    let fixtures = module.join("tests/fixtures");
    for corpus in ["valid/quality", "review-reader/quality", "valid/process"] {
        for kind in ["reviews", "corrective-actions", "rubrics"] {
            {
                let file = fixtures
                    .join(corpus)
                    .join("spec")
                    .join(kind)
                    .join(format!("{id}.md"));
                if file.is_file() {
                    return file;
                }
            }
        }
    }
    panic!("no record {id} in the module's corpus");
}

/// A scratch directory holding links to the named records and the rubric.
fn corpus(module: &Path, ids: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("scratch directory");
    for id in ids.iter().chain(&["rubric-synthetic"]) {
        let from = find(module, id);
        std::os::unix::fs::symlink(&from, dir.path().join(format!("{id}.md"))).expect("link");
    }
    dir
}

fn read(dir: &tempfile::TempDir, on: &str) -> Schedule {
    let records = records::load(dir.path()).expect("records");
    assert!(records.unread.is_empty(), "{:?}", records.unread);
    evaluate(
        &records,
        NaiveDate::parse_from_str(on, "%Y-%m-%d").expect("date"),
    )
}

fn status<'a>(
    schedule: &'a Schedule,
    plan: &str,
    record: &str,
) -> &'a ix_board::schedule::review::RecordStatus {
    schedule
        .plans
        .iter()
        .find(|p| p.plan == plan)
        .and_then(|p| p.records.iter().find(|r| r.record == record))
        .unwrap_or_else(|| panic!("{plan} does not cover {record}"))
}

fn last(schedule: &Schedule, plan: &str, record: &str) -> Option<String> {
    status(schedule, plan, record)
        .last_review
        .as_ref()
        .map(|l| l.result.clone())
}

fn due(schedule: &Schedule, plan: &str, record: &str) -> Option<String> {
    status(schedule, plan, record)
        .next_due
        .map(|d| d.to_string())
}

/// The open findings as `RR-001#FND-001`, with ` (not counted)` after those of a result that
/// does not count.
fn open(schedule: &Schedule, plan: &str, record: &str) -> BTreeSet<String> {
    status(schedule, plan, record)
        .open_findings
        .iter()
        .map(|f| {
            format!(
                "{}#{}{}",
                f.result,
                f.finding,
                if f.result_counts {
                    ""
                } else {
                    " (not counted)"
                }
            )
        })
        .collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

const VALID: [&str; 5] = ["RP-001", "RR-001", "RR-002", "RR-003", "RR-004"];

fn with<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    VALID.iter().copied().chain(extra.iter().copied()).collect()
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_which_results_count() {
    let module = module_or_skip!();
    let base = read(&corpus(&module, &VALID), TODAY);
    assert_eq!(last(&base, "RP-001", ROLE).as_deref(), Some("RR-001"));
    assert_eq!(last(&base, "RP-001", INCIDENT), None);
    // Each of these is dated, assessed, planned or roled so that it does not count.
    for id in ["RR-101", "RR-102", "RR-103", "RR-104", "RR-105"] {
        let schedule = read(&corpus(&module, &with(&[id])), TODAY);
        assert_eq!(
            last(&schedule, "RP-001", ROLE).as_deref(),
            Some("RR-001"),
            "{id}"
        );
    }
    let later = read(&corpus(&module, &with(&["RR-104"])), "2026-09-20");
    assert_eq!(last(&later, "RP-001", ROLE).as_deref(), Some("RR-104"));
    let one = read(&corpus(&module, &with(&["RR-106"])), TODAY);
    assert_eq!(last(&one, "RP-001", ROLE).as_deref(), Some("RR-106"));
    // Three results of one day: the later id is the last review, whatever the outcome.
    for (extra, latest) in [
        (["RR-106", "RR-107"], "RR-107"),
        (["RR-107", "RR-109"], "RR-109"),
    ] {
        let schedule = read(&corpus(&module, &with(&extra)), TODAY);
        assert_eq!(last(&schedule, "RP-001", ROLE).as_deref(), Some(latest));
    }
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_due_and_overdue_dates() {
    let module = module_or_skip!();
    let dir = corpus(&module, &["RP-001", "RR-001", "RR-004"]);
    let schedule = read(&dir, TODAY);
    assert_eq!(
        due(&schedule, "RP-001", ROLE).as_deref(),
        Some("2026-07-06")
    );
    assert_eq!(
        due(&schedule, "RP-001", INCIDENT).as_deref(),
        Some("2026-06-15")
    );
    for (on, role, incident) in [
        ("2026-06-16", false, true),
        ("2026-07-06", false, true),
        ("2026-07-07", true, true),
    ] {
        let schedule = read(&dir, on);
        assert_eq!(status(&schedule, "RP-001", ROLE).overdue, role, "{on}");
        assert_eq!(
            status(&schedule, "RP-001", INCIDENT).overdue,
            incident,
            "{on}"
        );
    }
    let on_the_day = read(&dir, "2026-06-15");
    assert!(!status(&on_the_day, "RP-001", INCIDENT).overdue);
    // A next_review later than the review does not put the due date off.
    let late = corpus(&module, &["RP-101", "RR-115"]);
    let schedule = read(&late, TODAY);
    assert_eq!(
        due(&schedule, "RP-101", ROLE).as_deref(),
        Some("2026-06-24")
    );
    assert!(!status(&read(&late, "2026-06-24"), "RP-101", ROLE).overdue);
    assert!(status(&read(&late, "2026-06-25"), "RP-101", ROLE).overdue);
    let none = read(&corpus(&module, &["RP-101"]), TODAY);
    assert_eq!(due(&none, "RP-101", ROLE).as_deref(), Some("2026-12-01"));
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_the_cadence_of_the_plan_governs_and_plans_are_separate() {
    let module = module_or_skip!();
    let dir = corpus(&module, &["RP-001", "RP-003", "RR-003", "RR-005"]);
    let schedule = read(&dir, TODAY);
    assert_eq!(last(&schedule, "RP-001", POLICY).as_deref(), Some("RR-003"));
    assert_eq!(
        due(&schedule, "RP-001", POLICY).as_deref(),
        Some("2026-07-08")
    );
    assert!(open(&schedule, "RP-001", POLICY).is_empty());
    assert_eq!(last(&schedule, "RP-003", POLICY).as_deref(), Some("RR-005"));
    assert_eq!(
        due(&schedule, "RP-003", POLICY).as_deref(),
        Some("2027-06-10")
    );
    assert_eq!(open(&schedule, "RP-003", POLICY), set(&["RR-005#FND-001"]));
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_criteria_not_checked() {
    let module = module_or_skip!();
    for (id, left_out) in [
        ("RR-106", None),
        ("RR-109", Some("rubric-synthetic@1#measures")),
        ("RR-114", Some("Every record names an owner")),
    ] {
        let schedule = read(&corpus(&module, &["RP-001", id]), TODAY);
        assert_eq!(
            last(&schedule, "RP-001", ROLE).as_deref(),
            Some(id),
            "{id} counts"
        );
        let left: Vec<_> = status(&schedule, "RP-001", ROLE)
            .criteria_not_checked
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(left, left_out.into_iter().collect::<Vec<_>>(), "{id}");
    }
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_findings_stay_open_until_followed_up() {
    let module = module_or_skip!();
    let open_with = |extra: &[&str], record: &str| {
        let mut ids = vec!["RP-001", "RR-001"];
        ids.extend(extra);
        open(&read(&corpus(&module, &ids), TODAY), "RP-001", record)
    };
    assert_eq!(open_with(&[], ROLE), set(&["RR-001#FND-001"]));
    assert_eq!(open_with(&["RR-106"], ROLE), set(&["RR-001#FND-001"]));
    assert!(open_with(&["RR-110"], ROLE).is_empty());
    for id in ["RR-112", "RR-113"] {
        assert_eq!(open_with(&[id], ROLE), set(&["RR-001#FND-001"]), "{id}");
    }
    assert_eq!(
        open_with(&["RR-110", "RR-111"], ROLE),
        set(&["RR-001#FND-002", "RR-111#FND-001"])
    );
    let policy = |ids: &[&str]| {
        let mut all = vec!["RP-001"];
        all.extend(ids);
        open(&read(&corpus(&module, &all), TODAY), "RP-001", POLICY)
    };
    assert!(policy(&["RR-003"]).is_empty());
    // RR-108 has FND-001 twice: it stays open.
    assert_eq!(policy(&["RR-108"]), set(&["RR-108#FND-001"]));
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_corrective_actions_close_findings() {
    let module = module_or_skip!();
    let run = |result: &str, actions: &[&str], record: &str, on: &str| {
        let mut ids = vec!["RP-001", result];
        ids.extend(actions);
        open(&read(&corpus(&module, &ids), on), "RP-001", record)
    };
    assert_eq!(run("RR-001", &[], ROLE, TODAY), set(&["RR-001#FND-001"]));
    for closed in ["CA-104", "CA-106"] {
        assert!(run("RR-001", &[closed], ROLE, TODAY).is_empty(), "{closed}");
    }
    assert_eq!(
        run("RR-001", &["CA-104"], ROLE, "2026-06-19"),
        set(&["RR-001#FND-001"])
    );
    // CA-105 is closed on a check older than its action.
    assert_eq!(
        run("RR-001", &["CA-104", "CA-105"], ROLE, TODAY),
        set(&["RR-001#FND-002"])
    );
    // CA-003 is open and names the same finding as CA-104.
    assert_eq!(
        run("RR-001", &["CA-104", "CA-003"], ROLE, TODAY),
        set(&["RR-001#FND-001"])
    );
    assert_eq!(
        run("RR-003", &["CA-101"], POLICY, TODAY),
        set(&["RR-003#FND-002"])
    );
    assert_eq!(
        run("RR-003", &["CA-102"], POLICY, TODAY),
        set(&["RR-003#FND-001", "RR-003#FND-002", "RR-003#FND-003"])
    );
    assert!(run("RR-003", &["CA-103"], POLICY, TODAY).is_empty());
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_a_reference_that_does_not_resolve_keeps_every_finding_open() {
    let module = module_or_skip!();
    let run = |action: &str| {
        let dir = corpus(&module, &["RP-001", "RR-001", "RR-003", "RR-108", action]);
        read(&dir, TODAY)
    };
    let all_of_003 = set(&["RR-003#FND-001", "RR-003#FND-002", "RR-003#FND-003"]);
    let of = |schedule: &Schedule, record: &str, result: &str| -> BTreeSet<String> {
        open(schedule, "RP-001", record)
            .into_iter()
            .filter(|a| a.starts_with(result))
            .collect()
    };
    for action in ["CA-107", "CA-108", "CA-109", "CA-110", "CA-115"] {
        let schedule = run(action);
        assert_eq!(
            schedule.unresolved_references,
            vec![action.to_owned()],
            "{action}"
        );
        assert_eq!(of(&schedule, POLICY, "RR-003"), all_of_003, "{action}");
    }
    for action in ["CA-108", "CA-115"] {
        let schedule = run(action);
        assert_eq!(
            of(&schedule, ROLE, "RR-001"),
            set(&["RR-001#FND-001", "RR-001#FND-002"]),
            "{action}"
        );
    }
    let schedule = run("CA-111");
    assert_eq!(
        of(&schedule, POLICY, "RR-108"),
        set(&["RR-108#FND-001", "RR-108#FND-003"])
    );
    let schedule = run("CA-113");
    assert_eq!(schedule.unresolved_references, vec!["CA-113".to_owned()]);
    assert_eq!(
        of(&schedule, ROLE, "RR-001"),
        set(&["RR-001#FND-001", "RR-001#FND-002"])
    );
    let schedule = run("CA-114");
    assert!(schedule.unresolved_references.is_empty());
    assert!(of(&schedule, ROLE, "RR-001").is_empty());
    assert!(of(&schedule, POLICY, "RR-003").is_empty());
    // A cancelled action has no effect, though its reference does not resolve.
    let schedule = run("CA-112");
    assert!(schedule.unresolved_references.is_empty());
    assert!(of(&schedule, POLICY, "RR-003").is_empty());
    for resolved in ["CA-003", "CA-101", "CA-102", "CA-103", "CA-104", "CA-106"] {
        assert!(run(resolved).unresolved_references.is_empty(), "{resolved}");
    }
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_the_newest_evidence_decides_about_a_finding_found_again() {
    let module = module_or_skip!();
    let run = |results: &[&str], actions: &[&str]| {
        let mut ids = vec!["RP-001"];
        ids.extend(results);
        ids.extend(actions);
        open(&read(&corpus(&module, &ids), TODAY), "RP-001", ROLE)
            .into_iter()
            .filter(|a| a.ends_with("#FND-002"))
            .collect::<BTreeSet<_>>()
    };
    let still_open = set(&["RR-001#FND-002"]);
    assert!(run(&["RR-001"], &[]).is_empty());
    assert_eq!(run(&["RR-001", "RR-111"], &[]), still_open);
    assert!(run(&["RR-001", "RR-111", "RR-117"], &[]).is_empty());
    assert_eq!(
        run(&["RR-001", "RR-111", "RR-117", "RR-119"], &[]),
        still_open
    );
    for later in ["RR-118", "RR-119"] {
        assert_eq!(
            run(&["RR-001", "RR-111", later], &[]),
            still_open,
            "{later}"
        );
    }
    assert!(run(&["RR-001", "RR-111"], &["CA-116"]).is_empty());
    for action in ["CA-106", "CA-117"] {
        assert_eq!(
            run(&["RR-001", "RR-111"], &[action]),
            still_open,
            "{action}"
        );
    }
    let schedule = read(&corpus(&module, &["RP-001", "RR-111", "CA-118"]), TODAY);
    assert_eq!(open(&schedule, "RP-001", ROLE), set(&["RR-111#FND-001"]));
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_findings_of_a_result_that_does_not_count_stay_open() {
    let module = module_or_skip!();
    let open_of =
        |id: &str, on: &str| open(&read(&corpus(&module, &["RP-001", id]), on), "RP-001", ROLE);
    assert_eq!(
        open_of("RR-103", TODAY),
        set(&["RR-103#FND-001 (not counted)"])
    );
    assert_eq!(
        open_of("RR-102", TODAY),
        set(&["RR-102#FND-001 (not counted)"])
    );
    for id in ["RR-101", "RR-104", "RR-105"] {
        assert!(open_of(id, TODAY).is_empty(), "{id}");
    }
    assert_eq!(open_of("RR-104", "2026-09-20"), set(&["RR-104#FND-001"]));
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_a_follow_up_that_names_no_earlier_finding_is_reported() {
    let module = module_or_skip!();
    let ids = [
        "RP-001", "RR-001", "RR-003", "RR-004", "RR-005", "RR-108", "RR-110", "RR-111", "RR-116",
    ];
    let dir = corpus(&module, &ids);
    let schedule = read(&dir, TODAY);
    let rows: BTreeSet<String> = schedule
        .unresolved_follow_ups
        .iter()
        .map(|row| {
            row.split_once(": ")
                .map_or(row.clone(), |(_, check)| check.to_owned())
        })
        .collect();
    assert_eq!(
        rows,
        set(&[
            "RR-001#FND-009",
            "RR-999#FND-001",
            "RR-111#FND-001",
            "RR-004#FND-001",
            "RR-005#FND-001",
            "RR-108#FND-001",
        ])
    );
    assert!(read(&dir, "2026-06-24").unresolved_follow_ups.is_empty());
    assert_eq!(
        open(&schedule, "RP-001", ROLE),
        set(&["RR-001#FND-002", "RR-111#FND-001"])
    );
    assert_eq!(open(&schedule, "RP-001", POLICY), set(&["RR-108#FND-001"]));
    assert_eq!(
        open(&schedule, "RP-001", INCIDENT),
        set(&["RR-004#FND-001 (not counted)"])
    );
    let _ = fs::remove_dir_all(dir.path());
}

/// A scratch directory like [`corpus`], whose plan RP-001 is the one of the module's invalid
/// case `case` (a plan that Quire accepts only without strict validation).
fn corpus_with_case_plan(module: &Path, case: &str, ids: &[&str]) -> tempfile::TempDir {
    let dir = corpus(module, ids);
    let plan = module.join(format!(
        "tests/fixtures/invalid/{case}/quality/spec/reviews/RP-001.md"
    ));
    std::os::unix::fs::symlink(&plan, dir.path().join("RP-001.md")).expect("link");
    dir
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_a_plan_without_a_next_review_has_no_due_date_before_a_review() {
    let module = module_or_skip!();
    let dir = corpus_with_case_plan(&module, "plan-next-review-left-out", &["RR-001"]);
    let schedule = read(&dir, TODAY);
    // RR-001 reviewed the role; nothing reviewed the incident, and there is no date to start from.
    assert_eq!(last(&schedule, "RP-001", INCIDENT), None);
    assert_eq!(due(&schedule, "RP-001", INCIDENT), None);
    assert!(
        status(&schedule, "RP-001", INCIDENT)
            .next_due_unknown
            .is_some()
    );
    assert_eq!(
        due(&schedule, "RP-001", ROLE).as_deref(),
        Some("2026-07-06")
    );
}

#[test]
#[trace("FR-079-AC-17")]
fn replay_a_plan_without_a_cadence_uses_a_later_next_review_or_has_no_due_date() {
    let module = module_or_skip!();
    // next_review is 2026-07-06, later than the review of 2026-06-01 and earlier than the one
    // of 2026-09-20.
    let dir = corpus_with_case_plan(&module, "plan-cadence-left-out", &["RR-001"]);
    let schedule = read(&dir, TODAY);
    assert_eq!(last(&schedule, "RP-001", ROLE).as_deref(), Some("RR-001"));
    assert_eq!(
        due(&schedule, "RP-001", ROLE).as_deref(),
        Some("2026-07-06")
    );
    let both = corpus_with_case_plan(&module, "plan-cadence-left-out", &["RR-001", "RR-104"]);
    let schedule = read(&both, "2026-12-22");
    assert_eq!(last(&schedule, "RP-001", ROLE).as_deref(), Some("RR-104"));
    assert_eq!(due(&schedule, "RP-001", ROLE), None);
}

fn kb() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("IX_BOARD_KB")?);
    path.join("rules/coordinator-obligations/cases")
        .is_dir()
        .then_some(path)
}

/// The declared obligations and the recorded cases of the knowledge base, replayed through
/// `schedule obligations` with the actions written to a file and with each recorded by
/// `schedule record`.
#[test]
#[trace("FR-079-AC-19")]
fn replay_the_recorded_cases_of_the_coordinator_obligations() {
    let Some(kb) = kb() else {
        eprintln!(
            "SKIPPED: IX_BOARD_KB does not name a kb checkout with rules/coordinator-obligations"
        );
        return;
    };
    let declared = kb.join("company/handbook/engineering/Coordinator obligations.md");
    let mut names: Vec<PathBuf> = fs::read_dir(kb.join("rules/coordinator-obligations/cases"))
        .expect("cases")
        .map(|entry| entry.expect("entry").path())
        .collect();
    names.sort();
    assert!(names.len() >= 10, "{} cases", names.len());
    for path in names {
        let case: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("case")).expect("json");
        let name = case["case"].as_str().expect("name").to_owned();
        let now = ix_board::flow::pack::time_seconds(case["checked_at"].as_str().expect("time"))
            .expect("time");
        let actions: Vec<(String, i64)> = case["actions"]
            .as_array()
            .expect("actions")
            .iter()
            .map(|a| {
                let at =
                    ix_board::flow::pack::time_seconds(a["at"].as_str().expect("at")).expect("at");
                (a["obligation"].as_str().expect("id").to_owned(), at)
            })
            .collect();
        let expect_done = case["expect"]["done"].as_object().expect("done");
        let expect_unknown: Vec<String> = case["expect"]["unknown_actions"]
            .as_array()
            .expect("unknown")
            .iter()
            .map(|id| id.as_str().expect("id").to_owned())
            .collect();
        let scratch = tempfile::tempdir().expect("scratch");

        // The actions as a file.
        let file = scratch.path().join("written.jsonl");
        let text: String = actions
            .iter()
            .map(|(id, at)| {
                format!(
                    "{{\"obligation\":\"{id}\",\"at\":\"{}\"}}\n",
                    ix_board::flow::pack::time_text(*at)
                )
            })
            .collect();
        fs::write(&file, text).expect("write");
        // The actions the declaration knows, recorded one by one; one it does not know is refused.
        let recorded = scratch.path().join("deep/recorded.jsonl");
        let known: Vec<_> = actions
            .iter()
            .filter(|(id, _)| !expect_unknown.contains(id))
            .collect();
        for (id, at) in &actions {
            let result = ix_board::schedule::obligations::record(&declared, &recorded, id, *at);
            assert_eq!(
                result.is_ok(),
                known.iter().any(|(k, a)| k == id && a == at),
                "{name}: record {id}"
            );
        }
        for (how, path, wants_unknown) in [("written", &file, true), ("recorded", &recorded, false)]
        {
            let report = ix_board::schedule::obligations::check(&declared, Some(path), now, None)
                .unwrap_or_else(|e| panic!("{name} ({how}): {e}"));
            for (id, wanted) in expect_done {
                let row = report
                    .obligations
                    .iter()
                    .find(|o| &o.id == id)
                    .unwrap_or_else(|| panic!("{name}: no duty {id}"));
                assert_eq!(Some(row.done), wanted.as_bool(), "{name} ({how}): {id}");
            }
            assert_eq!(
                report.obligations.len(),
                expect_done.len(),
                "{name} ({how})"
            );
            // A case from a real run also records when each duty falls due.
            if let Some(due) = case["expect"]["due_at"].as_object() {
                for (id, wanted) in due {
                    let row = report
                        .obligations
                        .iter()
                        .find(|o| &o.id == id)
                        .expect("duty");
                    assert_eq!(
                        row.due_at.as_deref(),
                        wanted.as_str(),
                        "{name} ({how}): due {id}"
                    );
                }
            }
            let unknown = if wants_unknown {
                expect_unknown.clone()
            } else {
                Vec::new()
            };
            assert_eq!(report.unknown_actions, unknown, "{name} ({how})");
        }
    }
}
