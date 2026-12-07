// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::fleet::assign::{AssignReport, AssignResult};
use crate::fleet::report::{DefectKind, HostSummary, LaneRow};
use ix_trace_rs::trace;

const MIN: i64 = 60_000;
const NEXT_VERSION: i64 = VERSION + 1;

fn row(lane: &str, class: ClassKind) -> LaneRow {
    LaneRow {
        activity: None,
        lane: lane.to_owned(),
        session_id: None,
        state_evidence: None,
        host: "mac".to_owned(),
        class,
        reason: None,
        stale_order: false,
        contradictions: Vec::new(),
        state_age_secs: None,
        last_event_ms: None,
        evidence: Vec::new(),
        compile_seconds: None,
        focus: None,
        lane_focus: None,
        pause: None,
        thresholds_defaulted: false,
        schema_version: 1,
    }
}

fn report(at_min: i64, lanes: &[(&str, ClassKind)]) -> FleetReport {
    FleetReport {
        schema_version: 1,
        complete: true,
        run_ms: at_min * MIN,
        rows: lanes.iter().map(|(l, c)| row(l, *c)).collect(),
        hosts: vec![HostSummary {
            host: "mac".to_owned(),
            lanes: lanes.len(),
            working: lanes
                .iter()
                .filter(|(_, c)| *c == ClassKind::Working)
                .count(),
            not_working: lanes
                .iter()
                .filter(|(_, c)| *c != ClassKind::Working)
                .count(),
        }],
        defects: Vec::new(),
        notices: Vec::new(),
        host_busy: BTreeMap::new(),
        relay_unavailable: false,
    }
}

fn defect(source: &str, at_min: i64) -> Defect {
    Defect {
        kind: DefectKind::UnreadableSource,
        source: source.to_owned(),
        host: None,
        lane: None,
        reason: "down".to_owned(),
        observed_ms: at_min * MIN,
        first_seen_ms: None,
    }
}

fn path() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.sqlite3");
    (dir, path)
}

/// Makes `root` a git work tree root: a `.git` directory holding repository metadata. An empty
/// `.git` directory alone is not a repository (FR-025-AC-3).
fn work_tree(root: &Path) {
    let git = root.join(".git");
    std::fs::create_dir(&git).unwrap();
    std::fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

fn open(path: &Path) -> Ledger {
    Ledger::open(path, &FleetConfig::default()).unwrap()
}

fn rows(path: &Path, view: &str) -> Vec<serde_json::Map<String, serde_json::Value>> {
    query(path, view, None).unwrap().rows
}

fn count(path: &Path, sql: &str) -> i64 {
    Connection::open(path)
        .unwrap()
        .query_row(sql, [], |r| r.get(0))
        .unwrap()
}

#[test]
fn working_idle_idle_working_gives_ten_idle_minutes() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for (at, class) in [
        (0, ClassKind::Working),
        (5, ClassKind::Idle),
        (10, ClassKind::Idle),
        (15, ClassKind::Working),
    ] {
        ledger.record_status(&report(at, &[("a", class)])).unwrap();
    }
    let idle = rows(&path, "idle_minutes");
    assert_eq!(idle.len(), 1);
    assert_eq!(idle[0]["class"], "IDLE");
    assert_eq!(idle[0]["minutes"], 10.0);
    assert_eq!(idle[0]["minutes_with_ready_work"], 0.0);
}

#[trace("FR-039-AC-15")]
#[test]
fn time_to_action_uses_the_start_of_the_nonworking_episode() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for (at, class) in [
        (0, ClassKind::Working),
        (5, ClassKind::Idle),
        (10, ClassKind::Idle),
        (15, ClassKind::Working),
    ] {
        ledger.record_status(&report(at, &[("a", class)])).unwrap();
    }
    drop(ledger);
    let p90 = rows(&path, "time_to_action_p90");
    assert_eq!(p90.len(), 1);
    assert_eq!(p90[0]["p90_minutes"], 10.0);
    assert_eq!(p90[0]["sample_count"], 1);
    assert_eq!(p90[0]["unbounded_count"], 0);
}

#[trace("FR-039-AC-2")]
#[test]
fn a_span_longer_than_twice_the_tick_interval_yields_no_minutes() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for (at, class) in [
        (0, ClassKind::Idle),
        (5, ClassKind::Idle),
        (25, ClassKind::Idle),
        (30, ClassKind::Working),
    ] {
        ledger.record_status(&report(at, &[("a", class)])).unwrap();
    }
    // 0-5 and 25-30 count; the 20 minute span from 5 to 25 is a gap.
    assert_eq!(rows(&path, "idle_minutes")[0]["minutes"], 10.0);
}

#[trace("FR-039-AC-3")]
#[test]
fn concurrent_writers_serialize_with_increasing_sequences() {
    let (_dir, path) = path();
    let handles: Vec<_> = (0..2)
        .map(|worker| {
            let path = path.clone();
            std::thread::spawn(move || {
                let config = FleetConfig {
                    ledger_lock_wait: Duration::from_secs(20),
                    ..FleetConfig::default()
                };
                for n in 0..5 {
                    let mut ledger = Ledger::open(&path, &config).unwrap();
                    ledger
                        .record_status(&report(worker * 100 + n, &[]))
                        .unwrap();
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    let connection = Connection::open(&path).unwrap();
    let mut statement = connection
        .prepare("SELECT sequence FROM run ORDER BY rowid")
        .unwrap();
    let sequences: Vec<i64> = statement
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(sequences, (1..=10).collect::<Vec<_>>());
}

#[test]
#[trace("FR-039-AC-19")]
fn version_five_ledger_adds_planner_action_columns_without_losing_rows() {
    let (_dir, path) = path();
    let ledger = open(&path);
    ledger
        .connection
        .execute(
            "INSERT INTO action(kind,lane,emitted_at) VALUES('push_next_ticket','a',42)",
            [],
        )
        .unwrap();
    drop(ledger);
    let connection = Connection::open(&path).unwrap();
    for view in schema::QUERYABLE {
        if *view == "cycle_missed" {
            continue;
        }
        connection
            .execute_batch(&format!("DROP VIEW {view}"))
            .unwrap();
    }
    connection
        .execute_batch(
            "ALTER TABLE action_send DROP COLUMN sender_role;
             DROP INDEX action_send_receipt_unique;
             ALTER TABLE assignment_history DROP COLUMN sender_role;
             ALTER TABLE assignment_history DROP COLUMN sender_addr;
             ALTER TABLE cycle_missed DROP COLUMN at_ms;
             ALTER TABLE session_turn DROP COLUMN transcript_id;
             DROP TABLE lane_lead;
             DROP TABLE failed_probe_tick;
             DROP TABLE relay_order;
             DROP TABLE relay_order_snapshot;
             DROP TABLE host_build_pause_interval;
             ALTER TABLE action DROP COLUMN project;
             ALTER TABLE action DROP COLUMN requested_count;
             DROP TABLE capacity_throttle_sample;
             DROP TABLE session_turn_stream_state;
             DROP TABLE session_turn_session_role;
             DROP TABLE cadence_job_run;
             ALTER TABLE capacity_event DROP COLUMN source_basis;
             ALTER TABLE host_output_sample DROP COLUMN source_basis;
             PRAGMA user_version=5;",
        )
        .unwrap();

    drop(open(&path));
    let connection = Connection::open(&path).unwrap();
    let row: (String, String, i64) = connection
        .query_row(
            "SELECT kind,lane,emitted_at FROM action WHERE id=1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(row, ("push_next_ticket".to_owned(), "a".to_owned(), 42));
    assert_eq!(user_version(&connection).unwrap(), VERSION);
    let columns = connection
        .prepare("PRAGMA table_info(action)")
        .unwrap()
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(columns.contains(&"project".to_owned()));
    assert!(columns.contains(&"requested_count".to_owned()));
}

#[test]
fn fresh_ledger_exposes_every_queryable_capacity_view() {
    let (_dir, path) = path();
    drop(open(&path));
    for view in QUERYABLE {
        query(&path, view, None).unwrap_or_else(|error| panic!("{view}: {error}"));
    }
}

#[trace("FR-039-AC-3")]
#[test]
fn a_writer_that_cannot_take_the_lock_fails_without_writing() {
    let (_dir, path) = path();
    let mut holder = open(&path);
    holder
        .record_status(&report(0, &[("a", ClassKind::Idle)]))
        .unwrap();
    let config = FleetConfig {
        ledger_lock_wait: Duration::from_millis(150),
        ..FleetConfig::default()
    };
    let error = Ledger::open(&path, &config).err().unwrap();
    assert!(matches!(error, LedgerError::LockTimeout { .. }), "{error}");
    drop(holder);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM run"), 1);
}

#[trace("FR-039-AC-4")]
#[test]
fn a_crash_before_commit_leaves_the_previous_committed_state() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    let mut first = report(0, &[("a", ClassKind::Idle)]);
    first.defects.push(defect("relay", 0));
    ledger.record_status(&first).unwrap();
    let mut second = report(5, &[("a", ClassKind::Working), ("b", ClassKind::Idle)]);
    second.defects.push(defect("prometheus", 5));
    assert!(ledger.record_inner(&second, true).is_err());
    drop(ledger);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM run"), 1);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM lane_tick"), 1);
    assert_eq!(
        count(&path, "SELECT COUNT(*) FROM defect WHERE closed_at IS NULL"),
        1
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM defect"), 1);
}

#[trace("FR-039-AC-5")]
#[test]
fn a_ledger_path_inside_a_git_work_tree_is_refused_and_reported() {
    let dir = tempfile::tempdir().unwrap();
    work_tree(dir.path());
    let inside = dir.path().join("sub").join("ledger.sqlite3");
    let error = Ledger::open(&inside, &FleetConfig::default())
        .err()
        .unwrap();
    assert!(matches!(error, LedgerError::InsideGit { .. }), "{error}");
    assert!(!inside.exists());
    let config = FleetConfig {
        ledger_path: Some(inside),
        ..FleetConfig::default()
    };
    let mut live = report(0, &[("a", ClassKind::Idle)]);
    record_status(&config, &mut live);
    assert!(!live.complete);
    assert_eq!(live.rows.len(), 1);
    let unwritable: Vec<_> = live
        .defects
        .iter()
        .filter(|d| d.kind == DefectKind::LedgerUnwritable)
        .collect();
    assert_eq!(unwritable.len(), 1);
    assert_eq!(unwritable[0].source, "ledger");
}

#[test]
fn query_returns_idle_minutes_in_json_and_text_without_writing() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for (at, class) in [
        (0, ClassKind::Idle),
        (5, ClassKind::Idle),
        (10, ClassKind::Working),
    ] {
        ledger.record_status(&report(at, &[("a", class)])).unwrap();
    }
    drop(ledger);
    let before = std::fs::read(&path).unwrap();
    let result = query(&path, "idle_minutes", None).unwrap();
    let json = serde_json::to_value(&result).unwrap();
    assert_eq!(json["view"], "idle_minutes");
    assert_eq!(json["rows"][0]["lane"], "a");
    assert_eq!(json["rows"][0]["minutes"], 10.0);
    assert!(result.render_text().contains("minutes=10.0"));
    let recent = query(&path, "idle_minutes", Some(Duration::from_secs(60))).unwrap();
    assert_eq!(recent.since_ms, Some(9 * MIN));
    assert!(recent.rows.is_empty());
    assert!(matches!(
        query(&path, "no_such_view", None),
        Err(LedgerError::UnknownView(_))
    ));
    assert!(matches!(
        query(
            &path,
            "idle_lane_episode_with_ready_work_max",
            Some(Duration::from_secs(60))
        ),
        Err(LedgerError::NoSince(_))
    ));
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn an_unsupported_schema_version_is_refused_without_a_change() {
    let (_dir, path) = path();
    drop(open(&path));
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", NEXT_VERSION)
        .unwrap();
    let before = std::fs::read(&path).unwrap();
    let error = Ledger::open(&path, &FleetConfig::default()).err().unwrap();
    assert!(matches!(
        error,
        LedgerError::UnsupportedVersion {
            found: NEXT_VERSION,
            ..
        }
    ));
    assert!(matches!(
        query(&path, "defect_rows", None),
        Err(LedgerError::UnsupportedVersion {
            found: NEXT_VERSION,
            ..
        })
    ));
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
#[trace("FR-039-AC-15", "FR-038-AC-10")]
fn version_eleven_ledger_drops_the_removed_kind_views_and_keeps_investigate_lane_metrics() {
    let (_dir, path) = path();
    drop(open(&path));
    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "INSERT INTO action(kind, lane, emitted_at, rung) VALUES('investigate_lane','h:w:1',5,0);
             DROP VIEW ladder_rungs_emitted;
             CREATE VIEW ladder_rungs_emitted AS SELECT * FROM action
               WHERE kind IN ('act_on_undetermined','investigate_lane');
             CREATE VIEW act_on_undetermined_actions AS
               SELECT *,emitted_at AS at_ms FROM action WHERE kind='act_on_undetermined';
             CREATE VIEW act_on_undetermined_unexecuted_ticks AS
               SELECT id AS action_id FROM action WHERE kind='act_on_undetermined';
             PRAGMA user_version=11;",
        )
        .unwrap();
    drop(open(&path));
    assert_eq!(count(&path, "PRAGMA user_version"), VERSION);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM sqlite_master WHERE name LIKE 'act_on_undetermined%'"
        ),
        0
    );
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM sqlite_master WHERE type='view' AND name='ladder_rungs_emitted'
               AND sql LIKE '%act_on_undetermined%'"
        ),
        0
    );
    for view in [
        "investigate_lane_actions",
        "investigate_lane_unexecuted_ticks",
        "ladder_rungs_emitted",
    ] {
        assert_eq!(
            count(&path, &format!("SELECT COUNT(*) FROM {view}")),
            1,
            "{view}"
        );
    }
    assert!(
        !QUERYABLE
            .iter()
            .any(|name| name.starts_with("act_on_undetermined"))
    );
}

#[test]
#[trace("FR-049-AC-2")]
fn version_nine_ledger_migrates_additively_to_cadence_storage() {
    let (_dir, path) = path();
    let ledger = open(&path);
    drop(ledger);
    Connection::open(&path)
        .unwrap()
        .execute_batch("DROP TABLE cadence_job_run; PRAGMA user_version=9;")
        .unwrap();
    drop(open(&path));
    assert_eq!(count(&path, "PRAGMA user_version"), VERSION);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM sqlite_master WHERE name='cadence_job_run'"
        ),
        1
    );
}

#[test]
fn retention_prunes_only_rows_older_than_the_configured_age() {
    let (_dir, path) = path();
    let config = FleetConfig {
        ledger_retention: Duration::from_secs(3600),
        ..FleetConfig::default()
    };
    let mut ledger = Ledger::open(&path, &config).unwrap();
    ledger
        .record_status(&report(0, &[("a", ClassKind::Idle)]))
        .unwrap();
    ledger
        .record_status(&report(30, &[("a", ClassKind::Idle)]))
        .unwrap();
    assert_eq!(count(&path, "SELECT COUNT(*) FROM lane_tick"), 2);
    // At minute 70 the cutoff is minute 10: the run at 0 goes, the run at 30 stays.
    ledger
        .record_status(&report(70, &[("a", ClassKind::Idle)]))
        .unwrap();
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM lane_tick WHERE observed_ms < 600000"
        ),
        0
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM lane_tick"), 2);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM run"), 2);
}

fn seed_v1(path: &Path) {
    let connection = Connection::open(path).unwrap();
    connection.execute_batch(schema::V1).unwrap();
    connection
        .execute_batch(
            "INSERT INTO defect(source,kind,first_seen_at) VALUES('relay','unreadable_source',7);
             INSERT INTO action(kind,lane,emitted_at) VALUES('push_next_ticket','a',9);
             INSERT INTO tick(started_at) VALUES(11);
             PRAGMA user_version=1;",
        )
        .unwrap();
}

fn v1_rows(path: &Path) -> (i64, i64, i64) {
    (
        count(path, "SELECT first_seen_at FROM defect"),
        count(path, "SELECT emitted_at FROM action"),
        count(path, "SELECT started_at FROM tick"),
    )
}

fn seed_v2_capacity_rows(path: &Path) {
    let mut connection = Connection::open(path).unwrap();
    connection.execute_batch(schema::V1).unwrap();
    connection
        .execute_batch(
            "INSERT INTO run(kind,relay_ms) VALUES('status',17);
             INSERT INTO defect(source,kind,first_seen_at) VALUES('relay','unreadable_source',7);",
        )
        .unwrap();
    let tx = connection.transaction().unwrap();
    super::apply_v2(&tx, None).unwrap();
    tx.commit().unwrap();
    connection
        .execute_batch(
            "INSERT INTO capacity_run(host,trigger,started_at) VALUES('host-a','first',11);
             INSERT INTO capacity_step(run_id,step_no,host,lanes,window_end,valid)
               VALUES(1,1,'host-a',2,13,1);
             INSERT INTO capacity_level(host,level,recorded_at,run_id,reason)
               VALUES('host-a',2,15,1,'step_bound');",
        )
        .unwrap();
}

#[trace("FR-039-AC-9")]
#[test]
fn a_crash_mid_migration_leaves_the_version_one_ledger_intact_and_openable() {
    let (_dir, path) = path();
    seed_v1(&path);
    let v2_steps = schema::V2.len();
    for fail_at in [0, v2_steps / 2, v2_steps - 1] {
        let error = Ledger::open_with(&path, &FleetConfig::default(), Some((fail_at, usize::MAX)))
            .err()
            .unwrap();
        assert!(matches!(error, LedgerError::Sqlite(_)));
        assert_eq!(count(&path, "PRAGMA user_version"), 1);
        assert_eq!(
            count(
                &path,
                "SELECT COUNT(*) FROM sqlite_master WHERE name='lane_tick'"
            ),
            0
        );
        assert_eq!(
            count(&path, "SELECT COUNT(*) FROM pragma_table_info('defect')"),
            6
        );
        assert_eq!(v1_rows(&path), (7, 9, 11));
    }
    drop(open(&path));
    assert_eq!(count(&path, "PRAGMA user_version"), VERSION);
    assert_eq!(v1_rows(&path), (7, 9, 11));
    assert_eq!(
        count(&path, "SELECT COUNT(*) FROM defect WHERE closed_at IS NULL"),
        1
    );
}

#[trace("FR-039-AC-17")]
#[test]
fn a_v3_migration_failure_rolls_back_and_preserves_v2_capacity_rows() {
    let (_dir, path) = path();
    seed_v2_capacity_rows(&path);
    for fail_at in 0..schema::V3.len() {
        let error = Ledger::open_with(&path, &FleetConfig::default(), Some((usize::MAX, fail_at)))
            .err()
            .unwrap();
        assert!(matches!(error, LedgerError::Sqlite(_)));
        assert_eq!(count(&path, "PRAGMA user_version"), 2);
        assert_eq!(
            count(&path, "SELECT lanes FROM capacity_step WHERE run_id=1"),
            2
        );
        assert_eq!(
            count(
                &path,
                "SELECT level FROM capacity_level WHERE host='host-a'"
            ),
            2
        );
        assert_eq!(
            count(&path, "SELECT relay_ms FROM run WHERE sequence=1"),
            17
        );
    }
    drop(open(&path));
    assert_eq!(
        count(&path, "SELECT lanes FROM capacity_step WHERE run_id=1"),
        2
    );
    assert_eq!(
        count(
            &path,
            "SELECT level FROM capacity_level WHERE host='host-a'"
        ),
        2
    );
}

#[trace("FR-039-AC-17", "FR-039-AC-18")]
#[test]
fn v3_migration_preserves_seeded_runs_steps_and_levels() {
    let (_dir, path) = path();
    seed_v2_capacity_rows(&path);
    {
        let mut connection = Connection::open(&path).unwrap();
        let tx = connection.transaction().unwrap();
        super::apply_v3(&tx, None).unwrap();
        tx.commit().unwrap();
    }
    assert_eq!(count(&path, "PRAGMA user_version"), 3);
    assert_eq!(
        count(&path, "SELECT lanes FROM capacity_step WHERE run_id=1"),
        2
    );
    assert_eq!(
        count(
            &path,
            "SELECT level FROM capacity_level WHERE host='host-a'"
        ),
        2
    );
    drop(open(&path));
    assert_eq!(
        count(&path, "SELECT lanes FROM capacity_step WHERE run_id=1"),
        2
    );
    assert_eq!(
        count(
            &path,
            "SELECT level FROM capacity_level WHERE host='host-a'"
        ),
        2
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM capacity_window"), 0);
}

#[trace("FR-039-AC-9")]
#[test]
fn migration_is_one_transaction_and_a_later_version_is_refused() {
    let (_dir, path) = path();
    seed_v1(&path);
    let ledger = open(&path);
    assert_eq!(ledger.path(), path);
    drop(ledger);
    for table in [
        "lane_tick",
        "plan_coverage_tick",
        "plan_coverage_gap",
        "drift_finding",
        "order_focus_at_deadline",
        "action_send",
        "session_turn",
        "cycle_event",
        "cycle_missed",
        "lane_lead",
        "failed_probe_tick",
        "dialog_answer",
        "relay_order_snapshot",
        "relay_order",
        "host_build_pause_interval",
        "capacity_run",
        "capacity_step",
        "capacity_step_lane_output",
        "capacity_level",
        "capacity_event",
        "host_output_sample",
        "capacity_throttle_sample",
        "capacity_window",
    ] {
        assert_eq!(
            count(
                &path,
                &format!(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='{table}'"
                )
            ),
            1,
            "{table}"
        );
    }
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", VERSION + 1)
        .unwrap();
    assert!(matches!(
        Ledger::open(&path, &FleetConfig::default()),
        Err(LedgerError::UnsupportedVersion { found, .. }) if found == VERSION + 1
    ));
}

#[test]
fn idle_with_ready_work_views_equal_the_hand_computed_values() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    // Lane a: IDLE with ready work at minutes 0..=30 (7 ticks), one WORKING tick, then IDLE
    // with ready work once at 40. Lane b: IDLE without ready work.
    let ticks: Vec<(i64, ClassKind)> = (0..=6)
        .map(|n| (n * 5, ClassKind::Idle))
        .chain([(35, ClassKind::Working), (40, ClassKind::Idle)])
        .collect();
    for (at, class) in &ticks {
        ledger
            .record_status(&report(*at, &[("a", *class), ("b", ClassKind::Idle)]))
            .unwrap();
    }
    ledger
        .connection
        .execute(
            "UPDATE lane_tick SET ready_work_available = (lane = 'a' AND class = 'IDLE')",
            [],
        )
        .unwrap();
    drop(ledger);
    assert_eq!(rows(&path, "idle_lane_with_ready_work_ticks").len(), 8);
    assert_eq!(rows(&path, "lanes_with_ready_work").len(), 8);
    let episodes = rows(&path, "idle_lane_episodes_with_ready_work");
    assert_eq!(episodes.len(), 2);
    // First: 0 to 35 minutes, (35 - 15) / 10 = 2 cycles. Second: one tick, floor of 1.
    assert_eq!(episodes[0]["open_cycles"], 2);
    assert_eq!(episodes[0]["ticks"], 7);
    assert_eq!(episodes[1]["open_cycles"], 1);
    assert_eq!(
        rows(&path, "idle_lane_episode_with_ready_work_max")[0]["open_cycles"],
        2
    );
    let idle = rows(&path, "idle_minutes");
    let a = idle.iter().find(|r| r["lane"] == "a").unwrap();
    assert_eq!(a["minutes"], 35.0);
    assert_eq!(a["minutes_with_ready_work"], 35.0);
    let b = idle.iter().find(|r| r["lane"] == "b").unwrap();
    assert_eq!(b["minutes_with_ready_work"], 0.0);
}

#[trace("FR-039-AC-15")]
#[test]
fn role_metric_views_return_hand_computed_values() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for (at, a, b) in [
        (0, ClassKind::Idle, ClassKind::Blocked),
        (5, ClassKind::Idle, ClassKind::Blocked),
        (10, ClassKind::Working, ClassKind::Working),
        (15, ClassKind::Idle, ClassKind::Working),
    ] {
        ledger
            .record_status(&report(at, &[("a", a), ("b", b)]))
            .unwrap();
    }
    ledger
        .connection
        .execute_batch(
            "UPDATE lane_tick SET ready_work_available = 1, remaining_assigned = 1
               WHERE lane = 'a' AND class = 'IDLE';
             INSERT INTO tick(started_at,committed_at) VALUES(0,600000);
             INSERT INTO action(tick_id,kind,lane,emitted_at,executed_at,target_role,target_addr)
               VALUES(1,'answer_dialog','b',0,300000,'lane','b');
             INSERT INTO action(tick_id,kind,lane,emitted_at,target_role,target_addr)
               VALUES(1,'answer_dialog','a',0,'lane','a');
             INSERT INTO action(tick_id,kind,project,emitted_at,requested_count,target_role,target_addr)
               VALUES(1,'need_ready_tickets','project-one',0,2,'planner','planner:one');
             INSERT INTO action(tick_id,kind,project,emitted_at,requested_count,target_role,target_addr)
               VALUES(1,'need_ready_tickets','project-two',0,3,'planner','planner:two');
             INSERT INTO action_send(action_id,sent_at,sender_addr,recipient_addr,receipt_id)
               VALUES(3,1,'minder','planner:two','receipt-1');
             INSERT INTO defect(source,host,kind,first_seen_at)
               VALUES('probe:relay','mac','unreadable_source',0);
             INSERT INTO assignment_history(lane,ticket,assigned_at,order_id,sent_at,deadline_at,
               result,result_at,confirm_latency_s)
               VALUES('a','TEST-1',0,'order-a',0,600000,'confirmed',600000,300);
             INSERT INTO assignment_history(lane,ticket,assigned_at,order_id,sent_at,deadline_at,
               result,result_at,confirm_latency_s)
               VALUES('b','TEST-2',0,'order-b',0,600000,'timed_out',900000,NULL);
             INSERT INTO drift_finding(lane,rule,opened_at,closed_at)
               VALUES('a','not_assigned',660000,780000);
             INSERT INTO drift_finding(lane,rule,opened_at,closed_at)
               VALUES('a','not_in_plan',720000,780000);",
        )
        .unwrap();
    drop(ledger);

    let idle_capacity = rows(&path, "idle_capacity_minutes_with_ready_work");
    assert_eq!(idle_capacity[0]["slot_minutes"], 10.0);
    assert_eq!(idle_capacity[0]["available"], 1);
    let time_to_action = rows(&path, "time_to_action_p90");
    assert!(time_to_action[0]["p90_minutes"].is_null());
    assert_eq!(time_to_action[0]["unbounded_count"], 1);
    assert_eq!(rows(&path, "missed_idle_minutes")[0]["minutes"], 10.0);
    let detection = rows(&path, "detection_to_action_p90");
    assert!(detection[0]["p90_minutes"].is_null());
    assert_eq!(detection[0]["unbounded_count"], 1);
    let assignment = rows(&path, "assignment_confirm_latency_p90");
    assert!(assignment[0]["p90_minutes"].is_null());
    assert_eq!(assignment[0]["unbounded_count"], 1);
    assert_eq!(
        rows(&path, "drift_lane_minutes_share")[0]["share_percent"],
        20.0
    );
    assert_eq!(rows(&path, "blocked_lane_minutes")[0]["minutes"], 10.0);
    let pause = rows(&path, "idle_lane_minutes_during_build_pause");
    assert!(pause[0]["minutes"].is_null());
    assert_eq!(pause[0]["available"], 0);
    assert_eq!(pause[0]["unavailable_reason"], "no pause producer");
    assert_eq!(rows(&path, "need_ready_tickets_actions").len(), 2);
    let due = rows(&path, "need_ready_tickets_due");
    assert_eq!(due[0]["project"], "project-one");
    assert_eq!(due[0]["requested_count"], 2);
    assert_eq!(due[0]["emitted_at"], 0);
    assert!(due[0]["resolved_at"].is_null());
    assert_eq!(due[0]["at_ms"], 86_400_000);
    let project_lane: Option<String> = rusqlite::Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT lane FROM action WHERE kind='need_ready_tickets' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(project_lane, None);
    assert_eq!(
        rows(&path, "need_ready_tickets_without_planner_order").len(),
        2
    );
    assert_eq!(rows(&path, "probe_failure_without_routed_defect").len(), 1);
}

#[trace("FR-039-AC-15")]
#[test]
fn capacity_views_report_unavailable_when_ready_or_assignment_sources_are_missing() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for at in [0, 5, 10] {
        ledger
            .record_status(&report(
                at,
                &[
                    ("idle", ClassKind::Idle),
                    ("unreachable", ClassKind::Unreachable),
                ],
            ))
            .unwrap();
    }
    drop(ledger);
    let idle = rows(&path, "idle_capacity_minutes_with_ready_work");
    assert_eq!(idle.len(), 1);
    assert_eq!(idle[0]["available"], 0);
    assert!(idle[0]["slot_minutes"].is_null());
    assert_eq!(
        idle[0]["unavailable_reason"],
        "ready work source unavailable"
    );
    let missed = rows(&path, "missed_idle_minutes");
    assert_eq!(missed.len(), 1);
    assert_eq!(missed[0]["available"], 0);
    assert!(missed[0]["minutes"].is_null());
    assert_eq!(
        missed[0]["unavailable_reason"],
        "assignment source unavailable"
    );
    assert!(
        rows(&path, "idle_minutes")
            .iter()
            .all(|row| row["lane"] != "unreachable")
    );
}

#[trace("FR-039-AC-15")]
#[test]
fn assignment_writer_records_order_focus_but_all_orders_view_stays_unavailable() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    let report = AssignReport {
        sender_role: "orchestrator".into(),
        sender_addr: "test-server:test-workspace:test-lead".into(),
        lane: "test-server:test-workspace:test-coder".into(),
        tickets: vec!["SWM-1".into()],
        order_id: Some("order-1".into()),
        expect_ticket: "SWM-1".into(),
        started_at_ms: 1_000,
        sent_at_ms: Some(1_000),
        deadline_at_ms: Some(301_000),
        result: AssignResult::Confirmed,
        result_at_ms: Some(2_000),
        confirm_latency_s: Some(1),
        focus_at_deadline: Some("SWM-1".into()),
        list_version: Some(2),
        previous_tickets: Vec::new(),
        list_write_error: None,
        defects: Vec::new(),
    };
    ledger.upsert_assignment(None, &report).unwrap();
    let saved: (String, i64) = Connection::open(&path)
        .unwrap()
        .query_row(
            "SELECT order_id,sent_at FROM order_focus_at_deadline WHERE order_id='order-1'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(saved, ("order-1".to_owned(), 1_000));
    let due = rows(&path, "lane_orders_due");
    assert_eq!(due.len(), 1);
    assert_eq!(due[0]["available"], 0);
    assert_eq!(
        due[0]["unavailable_reason"],
        "relay all-orders source has not been read"
    );
}

#[trace("FR-039-AC-20")]
#[test]
fn probe_defect_route_records_ticket_and_relay_time_once() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    let mut report = report(1, &[]);
    report.defects.push(defect("probe:relay", 1));
    ledger.record_status(&report).unwrap();
    ledger.record_defect_route(1, "SWM-900", 60_000).unwrap();
    assert!(ledger.record_defect_route(999, "SWM-900", 60_000).is_err());
    let defect = rows(&path, "defect_rows");
    assert_eq!(defect[0]["routed_ticket"], "SWM-900");
    assert_eq!(defect[0]["routed_at"], 60_000);
    assert!(ledger.record_defect_route(1, "SWM-901", 60_001).is_err());
    ledger
        .connection
        .execute(
            "INSERT INTO defect(source,kind,first_seen_at,closed_at)
             VALUES('probe:relay','unreadable_source',10,20)",
            [],
        )
        .unwrap();
    assert!(ledger.record_defect_route(2, "SWM-902", 60_001).is_err());
    ledger
        .connection
        .execute(
            "INSERT INTO defect(source,kind,first_seen_at) VALUES('relay','unreadable_source',10)",
            [],
        )
        .unwrap();
    assert!(ledger.record_defect_route(3, "SWM-903", 60_001).is_err());
    assert_eq!(rows(&path, "failed_probe_ticks").len(), 1);
    assert!(rows(&path, "probe_failure_without_routed_defect").is_empty());
}

#[trace("FR-039-AC-9")]
#[test]
fn version_two_ledgers_migrate_to_role_metric_views_without_losing_rows() {
    let (_dir, path) = path();
    let mut connection = Connection::open(&path).unwrap();
    let tx = connection.transaction().unwrap();
    tx.execute_batch(schema::V1).unwrap();
    apply_v2(&tx, None).unwrap();
    tx.execute_batch(
        "INSERT INTO action(kind,emitted_at) VALUES('preserved',7);
         INSERT INTO order_focus_at_deadline(order_id,sender_role,sender_addr,lane,expect_ticket,
           deadline_at,focus_ticket,outcome) VALUES
           ('old-order','minder','minder:one','lane:one','SWM-7',1000,'SWM-7','confirmed');",
    )
    .unwrap();
    tx.commit().unwrap();

    drop(open(&path));
    assert_eq!(count(&path, "PRAGMA user_version"), VERSION);
    assert_eq!(count(&path, "SELECT emitted_at FROM action"), 7);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM order_focus_at_deadline WHERE order_id='old-order'"
        ),
        1
    );
    for view in schema::QUERYABLE {
        query(&path, view, None).unwrap();
    }
}

#[trace("FR-039-AC-15")]
#[test]
fn session_turn_rows_are_readable_with_relay_time_filtering() {
    let (_dir, path) = path();
    let ledger = open(&path);
    ledger
        .connection
        .execute(
            "INSERT INTO session_turn(session_addr,session_role,started_at,transcript_id)
             VALUES('test-server:test-workspace:test-minder','minder',1200,'session-1200')",
            [],
        )
        .unwrap();
    drop(ledger);

    let rows = query(&path, "session_turn_rows", Some(Duration::from_millis(1))).unwrap();
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(
        rows.rows[0]["session_addr"],
        "test-server:test-workspace:test-minder"
    );
    assert_eq!(rows.rows[0]["session_role"], "minder");
    assert_eq!(rows.rows[0]["started_at"], 1200);
    assert_eq!(rows.rows[0]["transcript_id"], "session-1200");
    assert_eq!(rows.rows[0]["at_ms"], 1200);
}

#[trace("FR-039-AC-14")]
#[test]
fn version_seven_migration_adds_nullable_transcript_id_without_rewriting_turns() {
    let (_dir, path) = path();
    let ledger = open(&path);
    ledger
        .connection
        .execute(
            "INSERT INTO session_turn(session_addr,session_role,started_at)
             VALUES('test-server:test-workspace:test-minder','minder',1200)",
            [],
        )
        .unwrap();
    drop(ledger);

    Connection::open(&path)
        .unwrap()
        .execute_batch(
            "DROP VIEW session_turn_stream_coverage;
             DROP VIEW session_turn_rows;
             DROP TABLE session_turn_stream_state;
             DROP TABLE session_turn_session_role;
             DROP TABLE cadence_job_run;
             ALTER TABLE session_turn DROP COLUMN transcript_id;
             CREATE VIEW session_turn_rows AS
               SELECT session_addr,session_role,started_at,started_at AS at_ms FROM session_turn;
             PRAGMA user_version=7;",
        )
        .unwrap();

    drop(open(&path));
    assert_eq!(count(&path, "PRAGMA user_version"), VERSION);
    let rows = query(&path, "session_turn_rows", Some(Duration::from_millis(1))).unwrap();
    assert_eq!(rows.rows.len(), 1);
    assert_eq!(
        rows.rows[0]["session_addr"],
        "test-server:test-workspace:test-minder"
    );
    assert_eq!(rows.rows[0]["started_at"], 1200);
    assert!(rows.rows[0]["transcript_id"].is_null());
}

#[test]
fn defect_rows_carry_first_seen_and_close_when_the_defect_clears() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    let mut first = report(0, &[]);
    first.defects.push(defect("relay", 0));
    assert_eq!(ledger.record_status(&first).unwrap(), vec![Some(0)]);
    let mut second = report(5, &[]);
    second.defects.push(defect("relay", 5));
    assert_eq!(ledger.record_status(&second).unwrap(), vec![Some(0)]);
    assert_eq!(
        ledger.record_status(&report(10, &[])).unwrap(),
        Vec::<Option<i64>>::new()
    );
    let mut fourth = report(15, &[]);
    fourth.defects.push(defect("relay", 15));
    assert_eq!(ledger.record_status(&fourth).unwrap(), vec![Some(15 * MIN)]);
    drop(ledger);
    let defects = rows(&path, "defect_rows");
    assert_eq!(defects.len(), 2);
    assert_eq!(defects[0]["first_seen_at"], 0);
    assert_eq!(defects[0]["closed_at"], 10 * MIN);
    assert!(defects[1]["closed_at"].is_null());
}

#[trace("FR-039-AC-5")]
#[test]
fn the_default_path_is_under_the_state_directory_and_outside_any_work_tree() {
    let state = tempfile::tempdir().unwrap();
    let from_xdg = default_path_from(Some(state.path().to_owned()), None).unwrap();
    assert_eq!(from_xdg, state.path().join("ix-board/fleet-ledger.sqlite3"));
    let home = tempfile::tempdir().unwrap();
    let from_home = default_path_from(None, Some(home.path().to_owned())).unwrap();
    assert_eq!(
        from_home,
        home.path()
            .join(".local/state/ix-board/fleet-ledger.sqlite3")
    );
    assert!(refuse_inside_git(&from_xdg).is_ok());
    assert!(refuse_inside_git(&from_home).is_ok());
    assert!(matches!(
        default_path_from(None, None),
        Err(LedgerError::NoStateDir)
    ));
    // The real default never lies in this checkout.
    if let Ok(real) = default_path() {
        assert!(!real.starts_with(env!("CARGO_MANIFEST_DIR")));
    }
    // A state directory inside a work tree is refused as a ledger location.
    let tree = tempfile::tempdir().unwrap();
    work_tree(tree.path());
    let inside = default_path_from(Some(tree.path().to_owned()), None).unwrap();
    assert!(matches!(
        refuse_inside_git(&inside),
        Err(LedgerError::InsideGit { .. })
    ));
}

fn unavailable(host_min: i64) -> FleetReport {
    let mut run = report(host_min, &[]);
    run.relay_unavailable = true;
    run.defects.push(defect("relay", host_min));
    run
}

#[test]
fn a_relay_unavailable_run_keeps_host_time_out_of_relay_columns_and_closes_nothing() {
    let (_dir, path) = path();
    let config = FleetConfig {
        ledger_retention: Duration::from_secs(3600),
        ..FleetConfig::default()
    };
    let mut ledger = Ledger::open(&path, &config).unwrap();
    let mut good = report(100, &[("a", ClassKind::Idle)]);
    good.defects.push(defect("prometheus", 100));
    assert_eq!(ledger.record_status(&good).unwrap(), vec![Some(100 * MIN)]);
    // Host time is far in the future of the relay clock; it must not age anything out.
    let seen = ledger.record_status(&unavailable(100_000)).unwrap();
    assert_eq!(seen, vec![None]);
    assert_eq!(
        ledger.record_status(&unavailable(100_005)).unwrap(),
        vec![None]
    );
    drop(ledger);
    let connection = Connection::open(&path).unwrap();
    let (relay, host, flag): (Option<i64>, Option<i64>, i64) = connection
        .query_row(
            "SELECT relay_ms, host_ms, relay_unavailable FROM run WHERE sequence = 2",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!((relay, host, flag), (None, Some(100_000 * MIN), 1));
    assert_eq!(count(&path, "SELECT COUNT(*) FROM lane_tick"), 1);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM host_tick"), 1);
    // The prometheus defect from the good run is still open.
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM defect WHERE source='prometheus' AND closed_at IS NULL"
        ),
        1
    );
    // The relay defect is one open row with no relay first-seen and the host time beside it.
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM defect WHERE source='relay' AND first_seen_at IS NULL
               AND first_seen_host_ms = 100000*60000 AND closed_at IS NULL"
        ),
        1
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM run"), 3);
    // `--since` is anchored on relay time only.
    let recent = query(&path, "defect_rows", Some(Duration::from_secs(60))).unwrap();
    assert_eq!(recent.since_ms, Some(100 * MIN - 60_000));
}

#[test]
fn retention_never_prunes_open_rows() {
    let (_dir, path) = path();
    let config = FleetConfig {
        ledger_retention: Duration::from_secs(3600),
        ..FleetConfig::default()
    };
    let mut ledger = Ledger::open(&path, &config).unwrap();
    ledger.record_status(&report(0, &[])).unwrap();
    ledger
        .connection
        .execute_batch(
            "INSERT INTO plan_coverage_gap(kind,subject,opened_tick,opened_at) VALUES('short_queue','t',1,0);
             INSERT INTO plan_coverage_gap(kind,subject,opened_tick,opened_at,closed_tick,closed_at) VALUES('short_queue','u',1,0,2,60000);
             INSERT INTO drift_finding(lane,rule,opened_at) VALUES('a','r',0);
             INSERT INTO action(kind,emitted_at) VALUES('push_next_ticket',0);
             INSERT INTO action(kind,emitted_at,resolved_at) VALUES('push_next_ticket',0,60000);
             INSERT INTO cycle_event(session_addr,started_at,interval_s) VALUES('s',0,600);
             INSERT INTO cycle_event(session_addr,started_at,ended_at,ended_reason,interval_s) VALUES('s',0,60000,'ended',600);
             INSERT INTO capacity_level(host,level,recorded_at) VALUES('h',4,0);
             INSERT INTO capacity_level(host,level,recorded_at,superseded_at) VALUES('h',3,0,60000);",
        )
        .unwrap();
    ledger.record_status(&report(1000, &[])).unwrap();
    drop(ledger);
    for (table, open_only, expected_total) in [
        ("plan_coverage_gap", "closed_at IS NULL", 1),
        ("action", "resolved_at IS NULL", 1),
        ("cycle_event", "ended_at IS NULL", 1),
        ("capacity_level", "superseded_at IS NULL", 1),
    ] {
        assert_eq!(
            count(&path, &format!("SELECT COUNT(*) FROM {table}")),
            expected_total,
            "{table}"
        );
        assert_eq!(
            count(
                &path,
                &format!("SELECT COUNT(*) FROM {table} WHERE {open_only}")
            ),
            1,
            "{table}"
        );
    }
    assert_eq!(count(&path, "SELECT COUNT(*) FROM drift_finding"), 1);
}

#[test]
fn lane_tick_source_and_dedup_use_one_row_per_run_time() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for at in [0, 5, 10] {
        ledger
            .record_status(&report(at, &[("a", ClassKind::Idle)]))
            .unwrap();
    }
    // A tick at minute 5 duplicates the status row at the same relay time and wins over it.
    ledger
        .connection
        .execute_batch(
            "INSERT INTO run(kind, relay_ms) VALUES('tick', 300000);
             INSERT INTO lane_tick(run_seq, source, lane, host, class, ready_work_available,
               observed_ms, evidence) VALUES(4,'tick','a','mac','IDLE',1,300000,'[]');",
        )
        .unwrap();
    drop(ledger);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM lane_tick"), 4);
    let ticks = rows(&path, "idle_lane_with_ready_work_ticks");
    assert_eq!(ticks.len(), 1);
    assert_eq!(ticks[0]["source"], "tick");
    let connection = Connection::open(&path).unwrap();
    let in_view: i64 = connection
        .query_row("SELECT COUNT(*) FROM lane_tick_rows", [], |r| r.get(0))
        .unwrap();
    assert_eq!(in_view, 3);
    // Three distinct run times give two spans of five minutes, not three.
    assert_eq!(rows(&path, "idle_minutes")[0]["minutes"], 10.0);
    assert!(
        connection
            .execute(
                "INSERT INTO lane_tick(run_seq, source, lane, host, class, observed_ms, evidence)
                 VALUES(1,'bogus','a','h','IDLE',1,'[]')",
                [],
            )
            .is_err()
    );
}

#[test]
fn views_score_history_with_the_config_in_force_for_each_run() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    for at in [0, 5, 10] {
        ledger
            .record_status(&report(at, &[("a", ClassKind::Idle)]))
            .unwrap();
    }
    drop(ledger);
    // Reopen with a longer tick interval; the earlier runs keep the 5 minute interval, so a
    // 20 minute span after them is still a gap under their rule.
    let slow = FleetConfig {
        tick_interval: Duration::from_secs(3600),
        ..FleetConfig::default()
    };
    let mut ledger = Ledger::open(&path, &slow).unwrap();
    ledger
        .record_status(&report(30, &[("a", ClassKind::Working)]))
        .unwrap();
    drop(ledger);
    // The span 10 to 30 starts at a run recorded with a 5 minute interval: 20 > 10, a gap.
    assert_eq!(rows(&path, "idle_minutes")[0]["minutes"], 10.0);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(DISTINCT tick_interval_s) FROM run WHERE tick_interval_s IS NOT NULL"
        ),
        2
    );
}

#[test]
fn open_cycles_matches_the_fr_039_examples() {
    let connection = Connection::open_in_memory().unwrap();
    let sql = format!(
        "SELECT {}",
        schema::open_cycles_sql("0", "?1 * 60000", "900000", "600000")
    );
    for (minutes, expected) in [(4, 1), (24, 1), (25, 1), (26, 2), (36, 3), (0, 1)] {
        let got: i64 = connection.query_row(&sql, [minutes], |r| r.get(0)).unwrap();
        assert_eq!(got, expected, "{minutes} minutes");
    }
}

#[test]
fn network_filesystems_are_recognized() {
    let mountinfo = "\
22 1 8:1 / / rw,relatime shared:1 - ext4 /dev/sda1 rw
40 22 0:35 / /mnt/c rw,noatime - 9p C:\\134 rw,dirsync
41 22 0:36 / /srv/share rw,relatime - nfs4 host:/x rw
42 41 0:37 / /srv/share/local rw - ext4 /dev/sdb rw
";
    let fstype = |dir: &str| lock::mountinfo_fstype(mountinfo, Path::new(dir)).unwrap();
    assert_eq!(fstype("/home/u/state"), "ext4");
    assert_eq!(fstype("/mnt/c/Users/u"), "9p");
    assert_eq!(fstype("/srv/share/db"), "nfs4");
    assert_eq!(fstype("/srv/share/local/db"), "ext4");
    for network in ["nfs", "nfs4", "cifs", "smb3", "9p", "drvfs", "fuse.sshfs"] {
        assert!(lock::is_network_fstype(network), "{network}");
    }
    for local in ["ext4", "apfs", "xfs", "tmpfs", "btrfs"] {
        assert!(!lock::is_network_fstype(local), "{local}");
    }
    assert!(lock::refuse_network(&std::env::temp_dir().join("l.sqlite3")).is_ok());
}

#[test]
fn a_lock_file_whose_holder_is_gone_is_broken() {
    let dir = tempfile::tempdir().unwrap();
    let lock_file = dir.path().join("ledger.lock");
    std::fs::write(&lock_file, "4242").unwrap();
    assert!(!lock::break_if_stale(&lock_file, &|_| true).unwrap());
    assert!(lock_file.exists());
    assert!(lock::break_if_stale(&lock_file, &|_| false).unwrap());
    assert!(!lock_file.exists());
    // An unreadable pid in a fresh file is a holder still starting up, not stale.
    std::fs::write(&lock_file, "").unwrap();
    assert!(!lock::break_if_stale(&lock_file, &|_| false).unwrap());
    assert!(lock_file.exists());
}

/// Measures retention on a 52 lane, 30 day, 5 minute ledger (449,280 lane rows). Run with
/// `cargo test --release prune_timing -- --ignored --nocapture`.
#[test]
#[ignore = "timing measurement, not a check"]
fn prune_timing_on_449k_rows() {
    let (_dir, path) = path();
    let mut ledger = open(&path);
    let runs = 8640;
    ledger
        .connection
        .execute_batch(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM n WHERE i < {r})
             INSERT INTO run(kind, relay_ms, tick_interval_s, cycle_interval_s, grace_s)
               SELECT 'status', i*300000, 300, 600, 900 FROM n;
             WITH RECURSIVE l(j) AS (SELECT 0 UNION ALL SELECT j+1 FROM l WHERE j < 51)
             INSERT INTO lane_tick(run_seq, source, lane, host, class, observed_ms, evidence)
               SELECT run.sequence, 'status', 'lane'||j, 'h', 'IDLE', run.relay_ms,
                      printf('[{{\"item\":\"x\",\"pad\":\"%0300d\"}}]', j)
               FROM run, l;",
            r = runs - 1
        ))
        .unwrap();
    let rows = count(&path, "SELECT COUNT(*) FROM lane_tick");
    let started = std::time::Instant::now();
    ledger
        .record_status(&report(
            i64::from(runs) * 5 + 1,
            &[("lane0", ClassKind::Idle)],
        ))
        .unwrap();
    println!(
        "lane_tick rows {rows}; run with prune {:?}",
        started.elapsed()
    );
}
