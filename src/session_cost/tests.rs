// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::json;

use super::*;

fn now() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap()
}

fn keys() -> TrackerKeys {
    TrackerKeys::new(["SWM".to_owned(), "QSL".to_owned()])
}

struct Rig {
    _dir: tempfile::TempDir,
    claude: PathBuf,
    codex: PathBuf,
    state: PathBuf,
}

impl Rig {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let claude = dir.path().join("claude");
        let codex = dir.path().join("codex");
        let state = dir.path().join("state").join("session-cost.json");
        std::fs::create_dir_all(claude.join("proj")).unwrap();
        std::fs::create_dir_all(codex.join("2026").join("12").join("14")).unwrap();
        Self {
            _dir: dir,
            claude,
            codex,
            state,
        }
    }

    fn config(&self, max_series: usize) -> SessionCostConfig {
        SessionCostConfig {
            state_path: self.state.clone(),
            claude_projects: Some(self.claude.clone()),
            codex_sessions: Some(self.codex.clone()),
            max_series,
            down_hold_secs: 900,
            retention_seconds: 30 * 86_400,
        }
    }

    fn open(&self) -> Collector {
        Collector::open(self.config(4_000), keys(), now()).unwrap()
    }
}

fn append(path: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
}

fn user(text: &str) -> serde_json::Value {
    json!({"type": "user", "message": {"role": "user", "content": text}})
}

fn assistant(request: &str, model: &str, usage: [u64; 4]) -> serde_json::Value {
    json!({
        "type": "assistant",
        "requestId": request,
        "message": {
            "id": format!("msg_{request}"),
            "model": model,
            "usage": {
                "input_tokens": usage[0],
                "cache_creation_input_tokens": usage[1],
                "cache_read_input_tokens": usage[2],
                "output_tokens": usage[3],
            }
        }
    })
}

fn meta(path: &Path, description: &str, depth: u32) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        path.with_extension("meta.json"),
        json!({"description": description, "spawnDepth": depth, "model": "inherit"}).to_string(),
    )
    .unwrap();
}

type Labels = (String, String, Role, String, Harness);
type Counted = (Usage, u64, u64, u64);

/// Series as `(key, ticket, role, model, harness) -> (usage, calls, dispatches, first)`.
fn series(collector: &Collector) -> BTreeMap<Labels, Counted> {
    collector
        .series
        .iter()
        .map(|(k, t)| {
            (
                (
                    k.key.clone(),
                    k.ticket.clone(),
                    k.role,
                    k.model.clone(),
                    k.harness,
                ),
                (
                    t.counts.usage,
                    t.counts.calls,
                    t.counts.dispatches,
                    t.counts.first_call_input,
                ),
            )
        })
        .collect()
}

fn usage(input: u64, cache_write: u64, cache_read: u64, output: u64) -> Usage {
    Usage {
        input,
        cache_write,
        cache_read,
        output,
    }
}

fn key(tracker: &str, ticket: &str, role: Role, model: &str, harness: Harness) -> Labels {
    (tracker.into(), ticket.into(), role, model.into(), harness)
}

fn write_claude_session(rig: &Rig) {
    let main = rig.claude.join("proj").join("S1.jsonl");
    append(
        &main,
        &[
            user("/code-lead for the SWM-0 lane"),
            assistant("A", "claude-opus-5-5", [10, 100, 0, 5]),
            assistant("A", "claude-opus-5-5", [10, 100, 0, 5]),
            assistant("B", "claude-opus-5-5", [2, 0, 100, 7]),
        ],
    );
    let agents = rig.claude.join("proj").join("S1").join("subagents");
    let coder = agents.join("agent-x.jsonl");
    meta(&coder, "Coder for SWM-12", 1);
    append(
        &coder,
        &[
            user("Your role is /coder. Ticket: Linear SWM-12."),
            assistant("C", "claude-sonnet-5-5", [3, 1000, 0, 20]),
            assistant("C", "claude-sonnet-5-5", [3, 1000, 0, 20]),
            assistant("D", "claude-sonnet-5-5", [1, 50, 1000, 30]),
        ],
    );
    let fork = agents.join("agent-f.jsonl");
    meta(&fork, "Audit fork", 2);
    append(
        &fork,
        &[
            user("Your role is /coder. Ticket: Linear SWM-12."),
            assistant("C", "claude-sonnet-5-5", [3, 1000, 0, 20]),
            user("<fork-boilerplate> Your directive: run /reviewer on SWM-34."),
            assistant("E", "claude-sonnet-5-5", [4, 10, 1050, 40]),
            assistant("F", "<synthetic>", [0, 0, 0, 0]),
        ],
    );
}

#[trace("FR-065-AC-1", "FR-065-AC-3")]
#[test]
fn claude_requests_are_counted_once_and_inherited_requests_stay_with_their_first_owner() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    write_claude_session(&rig);
    collector.pass(now()).unwrap();
    let got = series(&collector);
    let expected = BTreeMap::from([
        (
            key("SWM", "", Role::Lead, "claude-opus-5-5", Harness::Claude),
            (usage(12, 100, 100, 12), 2, 1, 110),
        ),
        (
            key(
                "SWM",
                "SWM-12",
                Role::Coder,
                "claude-sonnet-5-5",
                Harness::Claude,
            ),
            (usage(4, 1050, 1000, 50), 2, 1, 1003),
        ),
        (
            key(
                "SWM",
                "SWM-34",
                Role::Reviewer,
                "claude-sonnet-5-5",
                Harness::Claude,
            ),
            (usage(4, 10, 1050, 40), 1, 1, 1064),
        ),
    ]);
    assert_eq!(got, expected);
}

#[trace("FR-065-AC-3")]
#[test]
fn ticket_comes_from_description_first_and_only_from_configured_keys() {
    let keys = keys();
    let reversed = TrackerKeys::new(["QSL".to_owned(), "SWM".to_owned(), String::new()]);
    for text in ["for SWM-3 and QSL-4", "QSL-4 then SWM-3", "none"] {
        assert_eq!(
            keys.first_ticket(text),
            reversed.first_ticket(text),
            "configuration order does not change the label: {text}"
        );
    }
    assert_eq!(
        keys.first_ticket("for SWM-3"),
        Some(("SWM-3".to_owned(), "SWM".to_owned()))
    );
    let attribution = subagent_attribution(
        &keys,
        "Review QSL-77",
        "Your role is /reviewer for SWM-5 and ABC-9",
        Some("SWM"),
    );
    assert_eq!(attribution.ticket.as_deref(), Some("QSL-77"));
    assert_eq!(attribution.key, "QSL");
    let attribution =
        subagent_attribution(&keys, "No id here", "see ABC-9 then SWM-5", Some("QSL"));
    assert_eq!(attribution.ticket.as_deref(), Some("SWM-5"));
    assert_eq!(attribution.key, "SWM");
    let attribution = subagent_attribution(&keys, "plain", "XSWM-5 and SWM-12345678", Some("QSL"));
    assert_eq!(attribution.ticket, None);
    assert_eq!(attribution.key, "QSL");
    let main = main_attribution(&keys, "/code-lead SWM-899 lane");
    assert_eq!(main.ticket, None);
    assert_eq!(main.key, "SWM");
    assert_eq!(main_attribution(&keys, "hello").key, UNATTRIBUTED_KEY);
}

#[trace("FR-065-AC-4")]
#[test]
fn role_comes_from_the_role_line_and_the_opening_refines_it() {
    let filler = "Context for the work follows. ".repeat(12);
    assert!(filler.len() > ROLE_OPENING_CHARS);
    for (text, role) in [
        (
            "Your role is /coder. Fix round 2 on PR 7".to_owned(),
            Role::FixRound,
        ),
        (
            "Your role is /reviewer: disposition pass".to_owned(),
            Role::Disposition,
        ),
        ("Your role is `/reviewer`".to_owned(), Role::Reviewer),
        (
            "Your role is `/coder` (dev-team plugin)".to_owned(),
            Role::Coder,
        ),
        ("/code-lead SWM".to_owned(), Role::Lead),
        ("Follow the `dev-team:coder` skill".to_owned(), Role::Coder),
        (
            "Load Skill `dev-team:reviewer` first".to_owned(),
            Role::Reviewer,
        ),
        (
            "Run /qsl-minder for the check-in".to_owned(),
            Role::Coordinator,
        ),
        ("You are /coordinator for SWM".to_owned(), Role::Coordinator),
        ("Load `dev-team:coordinator`".to_owned(), Role::Coordinator),
        ("/program-manager QSL".to_owned(), Role::Coordinator),
        // The role line is the first place a role skill is named.
        (
            "Your role is /reviewer. Do not act as /coder.".to_owned(),
            Role::Reviewer,
        ),
        // The same words later in the body do not refine the role.
        (
            format!("Your role is /reviewer.\n{filler}The gap is fixed in the fix round."),
            Role::Reviewer,
        ),
        (
            format!("Your role is /coder.\n{filler}Read the review dispositions first."),
            Role::Coder,
        ),
        // A role word that is only the subject of the work, or a path, names no role.
        (
            "Rewrite the minder-only fleet tick docs".to_owned(),
            Role::Unknown,
        ),
        (
            "Edit src/coder.rs and src/reviewer_tests.rs".to_owned(),
            Role::Unknown,
        ),
        ("Audit the checker".to_owned(), Role::Unknown),
        // A lane session names no role skill: its address or its first order names the role.
        (
            "You are terra:QSL:fsl-owner-2, a fresh Codex session".to_owned(),
            Role::Lead,
        ),
        (
            "You are titan:SWM:plan, the planner".to_owned(),
            Role::Coordinator,
        ),
        (
            "COORDINATOR: do not stop on QSL-4947".to_owned(),
            Role::Lead,
        ),
        ("COORDINATOR, next task".to_owned(), Role::Lead),
        ("COORDINATOR next task".to_owned(), Role::Lead),
        (
            "You are terra:QSL:minder-2, the minder".to_owned(),
            Role::Coordinator,
        ),
        (
            "You are luna:SWM:coord, the lane".to_owned(),
            Role::Coordinator,
        ),
        ("COORDINATORS keep the list".to_owned(), Role::Unknown),
        ("You are terra:QSL, a session".to_owned(), Role::Unknown),
        ("You are a careful reviewer".to_owned(), Role::Unknown),
        // A role skill still wins over the lane.
        (
            "You are terra:QSL:code-1. Your role is /coder.".to_owned(),
            Role::Coder,
        ),
    ] {
        assert_eq!(role_from_text(&text), role, "{text}");
    }
}

#[trace("FR-065-AC-4")]
#[test]
fn a_codex_lane_session_is_not_hidden_by_the_injected_instructions() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    let day = rig.codex.join("2026").join("12").join("14");
    append(
        &day.join("rollout-a-lane.jsonl"),
        &[
            codex_meta("T1", json!("cli")),
            codex_model("gpt-6.1-sol"),
            codex_user("# AGENTS.md instructions for /home/x\n<INSTRUCTIONS>\nFollow /coder rules"),
            codex_user("<environment_context>\n<cwd>/x</cwd>\n</environment_context>"),
            codex_user("COORDINATOR: finish QSL-4947 now"),
            token_count(Some([100, 0, 0, 10])),
        ],
    );
    collector.pass(now()).unwrap();
    assert_eq!(
        series(&collector).keys().collect::<Vec<_>>(),
        [&key("QSL", "", Role::Lead, "gpt-6.1-sol", Harness::Codex)]
    );
}

#[trace("FR-065-AC-4")]
#[test]
fn a_codex_approval_guardian_has_the_guardian_role_and_another_subagent_has_none() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    let day = rig.codex.join("2026").join("12").join("14");
    append(
        &day.join("rollout-a-guardian.jsonl"),
        &[
            codex_meta("T1", json!({"subagent": {"other": "guardian"}})),
            codex_model("m"),
            token_count(Some([30, 0, 0, 3])),
        ],
    );
    append(
        &day.join("rollout-b-other.jsonl"),
        &[
            codex_meta("T2", json!({"subagent": {"other": "memory"}})),
            codex_model("m"),
            token_count(Some([20, 0, 0, 2])),
        ],
    );
    collector.pass(now()).unwrap();
    let roles: BTreeSet<Role> = collector.series.keys().map(|k| k.role).collect();
    assert_eq!(roles, BTreeSet::from([Role::Guardian, Role::Unknown]));
}

#[trace("FR-065-AC-16")]
#[test]
fn a_live_series_reads_from_the_state_and_matches_its_record_once_expired() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    let start = now();
    let mut config = rig.config(4_000);
    config.retention_seconds = MIN_RETENTION_SECS;
    assert!(read_token_state(&config.state_path).unwrap().is_empty());
    let mut collector = Collector::open(config.clone(), keys(), start).unwrap();
    collector.pass(start).unwrap();
    append(
        &main,
        &[user("/code-lead SWM-0"), assistant("A", "m", [1, 2, 3, 4])],
    );
    collector.pass(start).unwrap();
    let live = read_token_state(&config.state_path).unwrap();
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].counts.usage, usage(1, 2, 3, 4));
    assert!(read_token_records(&config.state_path).unwrap().is_empty());

    collector
        .pass(start + MIN_RETENTION_SECS as i64 + 3_600)
        .unwrap();
    assert!(read_token_state(&config.state_path).unwrap().is_empty());
    assert_eq!(read_token_records(&config.state_path).unwrap(), live);
}

#[trace("FR-065-AC-16")]
#[test]
fn a_series_leaving_the_retention_is_kept_in_the_durable_record() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    let start = now();
    let mut config = rig.config(4_000);
    config.retention_seconds = MIN_RETENTION_SECS;
    let mut collector = Collector::open(config.clone(), keys(), start).unwrap();
    collector.pass(start).unwrap();
    append(
        &main,
        &[user("/code-lead SWM-0"), assistant("A", "m", [1, 2, 3, 4])],
    );
    collector.pass(start).unwrap();
    assert!(read_token_records(&config.state_path).unwrap().is_empty());

    let later = start + MIN_RETENTION_SECS as i64 + 3_600;
    collector.pass(later).unwrap();
    assert!(collector.series.is_empty());
    let records = read_token_records(&config.state_path).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].series,
        SeriesKey {
            key: "SWM".to_owned(),
            ticket: String::new(),
            role: Role::Lead,
            model: "m".to_owned(),
            harness: Harness::Claude,
        }
    );
    assert_eq!(records[0].counts.usage, usage(1, 2, 3, 4));
    assert_eq!(records[0].last_grew, start);

    // A line written twice, after a crash between the append and the state save, reads once.
    let path = collector.records_path();
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}{text}")).unwrap();
    assert_eq!(read_token_records(&config.state_path).unwrap().len(), 1);

    // The same series life written again after it grew reads once, as the later record.
    let mut grown = records[0].clone();
    grown.counts.usage.input += 5;
    grown.last_grew += 60;
    let grown_line = serde_json::to_string(&grown).unwrap();
    std::fs::write(&path, format!("{text}{grown_line}\n{text}")).unwrap();
    assert_eq!(read_token_records(&config.state_path).unwrap(), [grown]);

    // A line torn by a crash is skipped, and the next append starts on its own line.
    std::fs::write(&path, format!("{text}{{\"series\":{{\"key\":\"SW")).unwrap();
    assert_eq!(read_token_records(&config.state_path).unwrap(), records);
    let mut next = records[0].clone();
    next.born += 1;
    collector
        .append_records(std::slice::from_ref(&next))
        .unwrap();
    assert_eq!(
        read_token_records(&config.state_path).unwrap(),
        [records[0].clone(), next]
    );
}

#[trace("FR-065-AC-16")]
#[test]
fn legacy_unversioned_records_are_migrated_for_ticket_reports() {
    let rig = Rig::new();
    let config = rig.config(4_000);
    let record = TokenRecord {
        format: "token-record/2".to_owned(),
        host: "host-a".to_owned(),
        tickets: vec!["SWM-1".to_owned()],
        series: SeriesKey {
            key: "swm".to_owned(),
            ticket: "SWM-1".to_owned(),
            role: Role::Coder,
            model: "model-x".to_owned(),
            harness: Harness::Codex,
        },
        counts: Counts {
            usage: usage(5, 2, 1, 3),
            calls: 2,
            dispatches: 1,
            first_call_input: 5,
        },
        born: 10,
        last_grew: 20,
    };
    let mut value = serde_json::to_value(record).unwrap();
    let object = value.as_object_mut().unwrap();
    object.remove("format");
    object.remove("host");
    object.remove("tickets");
    let records_path = config.state_path.with_extension("records.jsonl");
    std::fs::create_dir_all(records_path.parent().unwrap()).unwrap();
    std::fs::write(&records_path, value.to_string()).unwrap();

    let migrated = read_token_records(&config.state_path).unwrap();
    assert_eq!(migrated.len(), 1);
    assert_eq!(migrated[0].format, "token-record/2");
    assert_eq!(migrated[0].host, "unknown");
    assert_eq!(migrated[0].tickets, ["SWM-1"]);
}

#[trace("FR-065-AC-16")]
#[test]
fn a_series_stays_when_its_record_cannot_be_written() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    let start = now();
    let mut config = rig.config(4_000);
    config.retention_seconds = MIN_RETENTION_SECS;
    let mut collector = Collector::open(config, keys(), start).unwrap();
    collector.pass(start).unwrap();
    append(
        &main,
        &[user("/code-lead SWM-0"), assistant("A", "m", [1, 0, 0, 1])],
    );
    collector.pass(start).unwrap();
    // A directory where the record file belongs cannot be appended to.
    std::fs::create_dir_all(collector.records_path()).unwrap();
    let later = start + MIN_RETENTION_SECS as i64 + 3_600;
    assert!(collector.pass(later).is_err());
    assert_eq!(collector.series.len(), 1);
}

fn token_count(totals: Option<[u64; 4]>) -> serde_json::Value {
    let info = totals.map(|[input, cached, write, output]| {
        json!({"total_token_usage": {
            "input_tokens": input,
            "cached_input_tokens": cached,
            "cache_write_input_tokens": write,
            "output_tokens": output,
            "reasoning_output_tokens": 0,
            "total_tokens": input + output,
        }})
    });
    json!({"type": "event_msg", "payload": {"type": "token_count", "info": info}})
}

fn codex_meta(id: &str, source: serde_json::Value) -> serde_json::Value {
    json!({"type": "session_meta", "payload": {"id": id, "source": source}})
}

fn codex_user(text: &str) -> serde_json::Value {
    json!({"type": "response_item", "payload": {
        "type": "message", "role": "user",
        "content": [{"type": "input_text", "text": text}]
    }})
}

fn codex_model(model: &str) -> serde_json::Value {
    json!({"type": "turn_context", "payload": {"model": model}})
}

fn codex_agent_message(to: &str, text: &str) -> serde_json::Value {
    json!({"type": "response_item", "payload": {
        "type": "agent_message", "author": "/root", "recipient": to,
        "content": [{"type": "input_text", "text": text}, {"type": "encrypted_content"}]
    }})
}

fn spawned(id: &str, parent: &str, path: &str) -> serde_json::Value {
    codex_meta(
        id,
        json!({"subagent": {"thread_spawn": {"parent_thread_id": parent, "depth": 1, "agent_path": path}}}),
    )
}

#[trace("FR-065-AC-2", "FR-065-AC-3")]
#[test]
fn codex_usage_is_the_sum_of_positive_cumulative_deltas() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    let day = rig.codex.join("2026").join("12").join("14");
    append(
        &day.join("rollout-a-main.jsonl"),
        &[
            codex_meta("T1", json!("cli")),
            codex_model("gpt-old"),
            codex_user("/code-lead for QSL-1 lane"),
            codex_model("gpt-6.1-sol"),
            token_count(Some([100, 40, 0, 10])),
            token_count(Some([100, 40, 0, 10])),
            token_count(None),
            token_count(Some([250, 140, 0, 30])),
        ],
    );
    append(
        &day.join("rollout-b-child.jsonl"),
        &[
            spawned("T2", "T1", "/root/coder"),
            codex_model("gpt-6.1-sol"),
            codex_agent_message("/root/coder", "Your role is /coder. Ticket SWM-12."),
            token_count(Some([500, 400, 0, 5])),
        ],
    );
    append(
        &day.join("rollout-c-guardian.jsonl"),
        &[
            codex_meta("T3", json!({"subagent": {"other": "guardian"}})),
            codex_model("codex-auto-review"),
            codex_user("Judge: git push for SWM-12"),
            token_count(Some([30, 0, 0, 3])),
        ],
    );
    collector.pass(now()).unwrap();
    let expected = BTreeMap::from([
        (
            key("QSL", "", Role::Lead, "gpt-6.1-sol", Harness::Codex),
            (usage(110, 0, 140, 30), 2, 1, 100),
        ),
        (
            key("SWM", "SWM-12", Role::Coder, "gpt-6.1-sol", Harness::Codex),
            (usage(100, 0, 400, 5), 1, 1, 500),
        ),
        (
            key(
                UNATTRIBUTED_KEY,
                "",
                Role::Guardian,
                "codex-auto-review",
                Harness::Codex,
            ),
            (usage(30, 0, 0, 3), 1, 1, 30),
        ),
    ]);
    assert_eq!(series(&collector), expected);
}

#[trace("FR-065-AC-2", "FR-065-AC-3")]
#[test]
fn a_codex_fork_is_named_by_its_own_first_session_meta_and_its_inherited_items_are_not_counted() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    let day = rig.codex.join("2026").join("12").join("14");
    append(
        &day.join("rollout-a-main.jsonl"),
        &[
            codex_meta("T1", json!("cli")),
            codex_model("gpt-6.1-sol"),
            codex_user("/code-lead for QSL-1 lane"),
            token_count(Some([100, 0, 0, 10])),
        ],
    );
    // A fork carries its parent's session_meta, prompt, totals and the messages other agents
    // sent to the parent after its own meta.
    let inherited = [
        codex_meta("T1", json!("cli")),
        codex_model("gpt-6.1-sol"),
        codex_user("/code-lead for QSL-1 lane; the reviewer is on SWM-77"),
        codex_agent_message("/root", "/coder report: SWM-88 is done"),
        token_count(Some([100, 0, 0, 10])),
    ];
    let mut with_ticket = vec![spawned("T2", "T1", "/root/review")];
    with_ticket.extend(inherited.iter().cloned());
    with_ticket.extend([
        codex_agent_message(
            "/root/review",
            "Message Type: NEW_TASK\nTask name: /root/review SWM-12 /reviewer",
        ),
        token_count(Some([400, 200, 0, 30])),
    ]);
    append(&day.join("rollout-b-fork.jsonl"), &with_ticket);
    let mut without_ticket = vec![spawned("T4", "T1", "/root/explore")];
    without_ticket.extend(inherited.iter().cloned());
    without_ticket.extend([
        codex_agent_message(
            "/root/explore",
            "Message Type: NEW_TASK\nTask name: /root/explore",
        ),
        token_count(Some([50, 0, 0, 5])),
    ]);
    append(&day.join("rollout-c-fork.jsonl"), &without_ticket);
    append(
        &day.join("rollout-a-main.jsonl"),
        &[token_count(Some([160, 0, 0, 20]))],
    );
    collector.pass(now()).unwrap();
    let expected = BTreeMap::from([
        (
            key("QSL", "", Role::Lead, "gpt-6.1-sol", Harness::Codex),
            (usage(160, 0, 0, 20), 2, 1, 100),
        ),
        (
            key(
                "SWM",
                "SWM-12",
                Role::Reviewer,
                "gpt-6.1-sol",
                Harness::Codex,
            ),
            (usage(100, 0, 200, 20), 1, 1, 300),
        ),
        (
            key("QSL", "", Role::Unknown, "gpt-6.1-sol", Harness::Codex),
            (usage(50, 0, 0, 5), 1, 1, 50),
        ),
    ]);
    assert_eq!(
        series(&collector),
        expected,
        "inherited totals are a base, the fork keeps its own thread, and the parent keeps QSL"
    );
}

fn rendered(collector: &Collector) -> Vec<(String, BTreeMap<String, String>, f64)> {
    collector
        .render()
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let (head, value) = line.rsplit_once(' ').unwrap();
            let (name, labels) = head.split_once('{').unwrap_or((head, "}"));
            let labels = labels
                .trim_end_matches('}')
                .split(',')
                .filter(|pair| !pair.is_empty())
                .map(|pair| {
                    let (k, v) = pair.split_once('=').unwrap();
                    (k.to_owned(), v.trim_matches('"').to_owned())
                })
                .collect();
            (name.to_owned(), labels, value.parse().unwrap())
        })
        .collect()
}

fn source_up(collector: &Collector, harness: &str) -> Option<f64> {
    rendered(collector)
        .into_iter()
        .find(|(name, labels, _)| {
            name == SOURCE_UP_METRIC && labels.get("harness").map(String::as_str) == Some(harness)
        })
        .map(|(_, _, value)| value)
}

#[trace("FR-065-AC-5")]
#[test]
fn exported_series_carry_only_bounded_labels() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    write_claude_session(&rig);
    collector.pass(now()).unwrap();
    let allowed: BTreeSet<&str> =
        ["key", "ticket", "role", "model", "harness", "kind", "born"].into();
    let rows = rendered(&collector);
    assert!(rows.iter().any(|(name, _, _)| name == TOKENS_METRIC));
    for (name, labels, _) in &rows {
        for label in labels.keys() {
            assert!(allowed.contains(label.as_str()), "{name} has label {label}");
        }
        if name == TOKENS_METRIC {
            assert_eq!(labels.len(), 7);
        }
    }
    assert_eq!(source_up(&collector, "claude"), Some(1.0));
    assert_eq!(source_up(&collector, "codex"), Some(1.0));
    assert!(
        rows.iter()
            .any(|(name, _, value)| name == RETENTION_METRIC && *value == 30.0 * 86_400.0),
        "the series retention is exported for readers"
    );
}

#[trace("FR-065-AC-5")]
#[test]
fn unreadable_missing_and_overfull_sources_are_reported_by_the_up_gauge() {
    let rig = Rig::new();
    let not_a_directory = rig.state.with_file_name("plain-file");
    std::fs::create_dir_all(not_a_directory.parent().unwrap()).unwrap();
    std::fs::write(&not_a_directory, "x").unwrap();
    let mut config = rig.config(4_000);
    config.claude_projects = Some(not_a_directory);
    config.codex_sessions = Some(rig.codex.join("absent"));
    let mut collector = Collector::open(config, keys(), now()).unwrap();
    assert_eq!(source_up(&collector, "claude"), None);
    collector.pass(now()).unwrap();
    assert_eq!(source_up(&collector, "claude"), Some(0.0));
    assert_eq!(source_up(&collector, "codex"), Some(1.0));
    assert!(collector.series.is_empty());

    let rig = Rig::new();
    let mut collector = Collector::open(rig.config(1), keys(), now()).unwrap();
    collector.pass(now()).unwrap();
    write_claude_session(&rig);
    let overflow = now();
    collector.pass(overflow).unwrap();
    assert_eq!(collector.series.len(), 1);
    assert_eq!(source_up(&collector, "claude"), Some(0.0));
    collector.pass(overflow + 60).unwrap();
    assert_eq!(
        source_up(&collector, "claude"),
        Some(0.0),
        "a pass that dropped calls stays visible for the hold"
    );
    collector.pass(overflow + 901).unwrap();
    assert_eq!(source_up(&collector, "claude"), Some(1.0));
}

#[trace("FR-065-AC-6")]
#[test]
fn restart_counts_lines_written_while_stopped_once_and_first_run_counts_none() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    append(
        &main,
        &[user("/code-lead SWM-0"), assistant("A", "m", [1, 0, 0, 1])],
    );
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    assert!(
        collector.series.is_empty(),
        "first run counts no existing line"
    );

    append(&main, &[assistant("B", "m", [10, 0, 0, 1])]);
    collector.pass(now()).unwrap();
    let lead = key("SWM", "", Role::Lead, "m", Harness::Claude);
    assert_eq!(series(&collector)[&lead].0, usage(10, 0, 0, 1));
    drop(collector);

    append(&main, &[assistant("C", "m", [100, 0, 0, 1])]);
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(110, 0, 0, 2));

    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&main)
        .unwrap();
    let partial = assistant("D", "m", [1000, 0, 0, 1]).to_string();
    let (head, tail) = partial.split_at(20);
    write!(file, "{head}").unwrap();
    collector.pass(now()).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(110, 0, 0, 2));
    writeln!(file, "{tail}").unwrap();
    collector.pass(now()).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(1110, 0, 0, 3));
}

#[trace("FR-065-AC-1")]
#[test]
fn a_resumed_session_that_copies_requests_does_not_count_them_again() {
    let rig = Rig::new();
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    let project = rig.claude.join("proj");
    append(
        &project.join("S1.jsonl"),
        &[
            user("/code-lead SWM-0"),
            assistant("A", "m", [1, 0, 0, 1]),
            assistant("B", "m", [10, 0, 0, 1]),
        ],
    );
    collector.pass(now()).unwrap();
    // Resuming writes a new session file that repeats the earlier requests.
    append(
        &project.join("S2.jsonl"),
        &[
            user("/code-lead SWM-0"),
            assistant("A", "m", [1, 0, 0, 1]),
            assistant("B", "m", [10, 0, 0, 1]),
            user("continue"),
            assistant("C", "m", [100, 0, 0, 1]),
        ],
    );
    collector.pass(now()).unwrap();
    let lead = key("SWM", "", Role::Lead, "m", Harness::Claude);
    assert_eq!(series(&collector)[&lead], (usage(111, 0, 0, 3), 3, 2, 101));
    drop(collector);

    // The request identity survives a restart.
    append(
        &project.join("S3.jsonl"),
        &[
            user("/code-lead SWM-0"),
            assistant("A", "m", [1, 0, 0, 1]),
            assistant("C", "m", [100, 0, 0, 1]),
            assistant("D", "m", [1000, 0, 0, 1]),
        ],
    );
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(1111, 0, 0, 4));
}

#[trace("FR-065-AC-1", "FR-065-AC-6")]
#[test]
fn the_first_run_learns_existing_request_ids_and_an_expired_call_is_never_counted() {
    let rig = Rig::new();
    let project = rig.claude.join("proj");
    append(
        &project.join("S1.jsonl"),
        &[
            user("/code-lead SWM-0"),
            assistant("A", "m", [1, 0, 0, 1]),
            assistant("B", "m", [10, 0, 0, 1]),
        ],
    );
    let mut collector = rig.open();
    collector.pass(now()).unwrap();
    assert!(collector.series.is_empty(), "the first run counts nothing");

    // A session resumed from one that existed before the first run repeats its requests.
    append(
        &project.join("S2.jsonl"),
        &[
            user("/code-lead SWM-0"),
            assistant("A", "m", [1, 0, 0, 1]),
            assistant("B", "m", [10, 0, 0, 1]),
            user("continue"),
            assistant("C", "m", [100, 0, 0, 1]),
        ],
    );
    collector.pass(now()).unwrap();
    let lead = key("SWM", "", Role::Lead, "m", Harness::Claude);
    assert_eq!(series(&collector)[&lead].0, usage(100, 0, 0, 1));

    // A copied call older than the id retention may have lost its id, so it is never counted;
    // a recent call and one with no readable timestamp are.
    let expired = chrono::DateTime::from_timestamp(now() - 31 * 86_400, 0)
        .unwrap()
        .to_rfc3339();
    let recent = chrono::DateTime::from_timestamp(now() - 60, 0)
        .unwrap()
        .to_rfc3339();
    append(
        &project.join("S3.jsonl"),
        &[
            user("/code-lead SWM-0"),
            at(assistant("OLD", "m", [1000, 0, 0, 1]), &expired),
            at(assistant("NEW", "m", [10_000, 0, 0, 1]), &recent),
            assistant("UNDATED", "m", [100_000, 0, 0, 1]),
        ],
    );
    collector.pass(now()).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(110_100, 0, 0, 3));
}

#[trace("FR-065-AC-5")]
#[test]
fn a_series_retention_below_the_minimum_is_refused() {
    let rig = Rig::new();
    let mut config = rig.config(4_000);
    config.retention_seconds = MIN_RETENTION_SECS - 1;
    let error = Collector::open(config, keys(), now()).err().unwrap();
    assert!(
        matches!(error, SessionCostError::Retention { .. }),
        "{error}"
    );
}

#[trace("FR-065-AC-5", "FR-065-AC-6")]
#[test]
fn an_idle_file_reads_on_from_its_mark_and_a_shrunk_file_is_a_held_reset() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    let start = now();
    let mut config = rig.config(4_000);
    config.retention_seconds = MIN_RETENTION_SECS;
    let retention = MIN_RETENTION_SECS as i64;
    let mut collector = Collector::open(config.clone(), keys(), start).unwrap();
    collector.pass(start).unwrap();
    append(
        &main,
        &[user("/code-lead SWM-0"), assistant("A", "m", [1, 0, 0, 1])],
    );
    collector.pass(start).unwrap();
    let lead = key("SWM", "", Role::Lead, "m", Harness::Claude);
    assert_eq!(series(&collector)[&lead].0, usage(1, 0, 0, 1));

    // Past the retention the file's series and request ids leave; its read position stays.
    let later = start + retention + 3_600;
    collector.pass(later).unwrap();
    assert!(collector.series.is_empty());
    append(
        &main,
        &[
            json!({"type": "last-prompt", "lastPrompt": "x"}),
            assistant("B", "m", [10, 0, 0, 1]),
        ],
    );
    collector.pass(later).unwrap();
    assert_eq!(
        series(&collector)[&lead].0,
        usage(10, 0, 0, 1),
        "only the call written after the mark is counted"
    );
    assert_eq!(source_up(&collector, "claude"), Some(1.0));

    // A file shorter than its mark was rewritten: nothing in it is counted, and the source
    // stays down for the hold so a scrape sees it.
    std::fs::write(
        &main,
        format!(
            "{}\n{}\n",
            user("/code-lead SWM-0"),
            assistant("Z", "m", [7, 0, 0, 7])
        ),
    )
    .unwrap();
    collector.pass(later).unwrap();
    assert_eq!(series(&collector)[&lead].0, usage(10, 0, 0, 1));
    assert_eq!(source_up(&collector, "claude"), Some(0.0));
    collector.pass(later + 60).unwrap();
    assert_eq!(source_up(&collector, "claude"), Some(0.0), "held");
    drop(collector);
    let mut collector = Collector::open(config, keys(), later).unwrap();
    collector.pass(later + 120).unwrap();
    assert_eq!(
        source_up(&collector, "claude"),
        Some(0.0),
        "the hold survives a restart"
    );
    collector.pass(later + 901).unwrap();
    assert_eq!(source_up(&collector, "claude"), Some(1.0));
}

fn at(mut line: serde_json::Value, timestamp: &str) -> serde_json::Value {
    line["timestamp"] = json!(timestamp);
    line
}

fn epoch(text: &str) -> f64 {
    crate::drift::timestamp_epoch(text).unwrap()
}

fn listing(dir: &Path) -> Vec<(PathBuf, u64)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let len = std::fs::metadata(&path).unwrap().len();
                out.push((path, len));
            }
        }
    }
    out.sort();
    out
}

#[trace("FR-065-AC-11")]
#[test]
fn local_read_counts_only_calls_inside_the_window_and_writes_nothing() {
    let rig = Rig::new();
    let main = rig.claude.join("proj").join("S1.jsonl");
    append(
        &main,
        &[
            user("/code-lead for the SWM-0 lane"),
            at(
                assistant("A", "claude-opus-5-5", [1, 0, 0, 1]),
                "2026-12-01T10:00:00.000Z",
            ),
            at(
                assistant("B", "claude-opus-5-5", [10, 0, 0, 1]),
                "2026-12-02T10:00:00.000Z",
            ),
        ],
    );
    let coder = rig
        .claude
        .join("proj")
        .join("S1")
        .join("subagents")
        .join("agent-x.jsonl");
    meta(&coder, "Coder for SWM-12", 1);
    append(
        &coder,
        &[
            user("Your role is /coder."),
            at(
                assistant("C", "claude-sonnet-5-5", [5, 100, 0, 2]),
                "2026-12-01T23:00:00Z",
            ),
            at(
                assistant("C", "claude-sonnet-5-5", [5, 100, 0, 2]),
                "2026-12-01T23:00:00Z",
            ),
            at(
                assistant("D", "claude-sonnet-5-5", [7, 0, 100, 3]),
                "2026-12-02T01:00:00Z",
            ),
        ],
    );
    let day = rig.codex.join("2026").join("12").join("14");
    append(
        &day.join("rollout-a.jsonl"),
        &[
            codex_meta("T1", json!("cli")),
            codex_model("gpt-6.1-sol"),
            codex_user("/code-lead for QSL-1"),
            at(token_count(Some([100, 40, 0, 10])), "2026-12-01T12:00:00Z"),
            at(token_count(Some([300, 40, 0, 20])), "2026-12-03T12:00:00Z"),
        ],
    );
    let before = listing(rig._dir.path());
    let roots = LocalRoots {
        claude_projects: Some(rig.claude.clone()),
        codex_sessions: Some(rig.codex.clone()),
    };
    let local = read_local(
        &roots,
        &keys(),
        epoch("2026-12-01T12:00:00Z"),
        epoch("2026-12-02T12:00:00Z"),
    );
    assert_eq!(
        listing(rig._dir.path()),
        before,
        "the local read writes nothing"
    );
    assert!(!rig.state.exists());
    assert!(local.sources.values().all(|(_, result)| result.is_ok()));
    let got: BTreeMap<_, _> = local
        .series
        .iter()
        .map(|(k, c)| {
            (
                (k.key.clone(), k.ticket.clone(), k.role, k.harness),
                (c.usage, c.calls, c.dispatches),
            )
        })
        .collect();
    assert_eq!(
        got,
        BTreeMap::from([
            (
                ("SWM".to_owned(), String::new(), Role::Lead, Harness::Claude),
                (usage(10, 0, 0, 1), 1, 0)
            ),
            (
                (
                    "SWM".to_owned(),
                    "SWM-12".to_owned(),
                    Role::Coder,
                    Harness::Claude
                ),
                (usage(12, 100, 100, 5), 2, 1)
            ),
            (
                ("QSL".to_owned(), String::new(), Role::Lead, Harness::Codex),
                (usage(60, 0, 40, 10), 1, 1)
            ),
        ])
    );
}

#[trace("FR-065-AC-11")]
#[test]
fn local_read_marks_a_source_incomplete_for_an_undated_call_or_an_unreadable_directory() {
    let rig = Rig::new();
    append(
        &rig.claude.join("proj").join("S1.jsonl"),
        &[user("hello"), assistant("A", "m", [1, 0, 0, 1])],
    );
    let plain = rig.state.with_file_name("plain-file");
    std::fs::create_dir_all(plain.parent().unwrap()).unwrap();
    std::fs::write(&plain, "x").unwrap();
    let usage = read_local(
        &LocalRoots {
            claude_projects: Some(rig.claude.clone()),
            codex_sessions: Some(plain),
        },
        &keys(),
        0.0,
        f64::MAX,
    );
    assert_eq!(
        usage.sources[&Harness::Claude].1,
        Err("a model call has no readable timestamp".to_owned())
    );
    assert!(usage.sources[&Harness::Codex].1.is_err());
}
