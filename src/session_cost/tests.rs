// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use ix_trace_rs::trace;
use serde_json::json;

use super::*;

const WEEK: u64 = 7 * 86_400;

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
    TrackerKeys::new([
        ("SWM".to_owned(), "SWM".to_owned()),
        ("QSL".to_owned(), "QSL".to_owned()),
    ])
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
        }
    }

    fn open(&self) -> Collector {
        Collector::open(self.config(4_000), keys(), WEEK, now()).unwrap()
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

/// Series as `(program, ticket, role, model, harness) -> (usage, calls, dispatches, first)`.
fn series(
    collector: &Collector,
) -> BTreeMap<(String, String, Role, String, Harness), (Usage, u64, u64, u64)> {
    collector
        .series
        .iter()
        .map(|(k, t)| {
            (
                (
                    k.program.clone(),
                    k.ticket.clone(),
                    k.role,
                    k.model.clone(),
                    k.harness,
                ),
                (t.usage, t.calls, t.dispatches, t.first_call_input),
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

fn key(
    program: &str,
    ticket: &str,
    role: Role,
    model: &str,
    harness: Harness,
) -> (String, String, Role, String, Harness) {
    (program.into(), ticket.into(), role, model.into(), harness)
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
    let attribution = subagent_attribution(
        &keys,
        "Review QSL-77",
        "Your role is /reviewer for SWM-5 and ABC-9",
        Some("SWM"),
    );
    assert_eq!(attribution.ticket.as_deref(), Some("QSL-77"));
    assert_eq!(attribution.program, "QSL");
    let attribution =
        subagent_attribution(&keys, "No id here", "see ABC-9 then SWM-5", Some("QSL"));
    assert_eq!(attribution.ticket.as_deref(), Some("SWM-5"));
    assert_eq!(attribution.program, "SWM");
    let attribution = subagent_attribution(&keys, "plain", "XSWM-5 and SWM-12345678", Some("QSL"));
    assert_eq!(attribution.ticket, None);
    assert_eq!(attribution.program, "QSL");
    let main = main_attribution(&keys, "/code-lead SWM-899 lane");
    assert_eq!(main.ticket, None);
    assert_eq!(main.program, "SWM");
    assert_eq!(
        main_attribution(&keys, "hello").program,
        UNATTRIBUTED_PROGRAM
    );
}

#[trace("FR-065-AC-4")]
#[test]
fn role_follows_the_first_matching_rule() {
    for (text, role) in [
        ("Your role is /coder. Fix round 2 on PR 7", Role::FixRound),
        (
            "Your role is /reviewer: disposition pass",
            Role::Disposition,
        ),
        ("Your role is `/reviewer`", Role::Reviewer),
        ("Your role is `/coder` (dev-team plugin)", Role::Coder),
        ("/code-lead SWM", Role::Lead),
        ("You are the QSL minder", Role::Coordinator),
        ("/program-manager QSL", Role::Coordinator),
        ("Audit the checker", Role::Unknown),
    ] {
        assert_eq!(role_from_text(text), role, "{text}");
    }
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
            codex_meta(
                "T2",
                json!({"subagent": {"thread_spawn": {"parent_thread_id": "T1", "depth": 1, "agent_path": "/root/coder"}}}),
            ),
            codex_model("gpt-6.1-sol"),
            codex_user("Your role is /coder. Ticket SWM-12."),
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
                UNATTRIBUTED_PROGRAM,
                "",
                Role::Unknown,
                "codex-auto-review",
                Harness::Codex,
            ),
            (usage(30, 0, 0, 3), 1, 1, 30),
        ),
    ]);
    assert_eq!(series(&collector), expected);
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
    let allowed: BTreeSet<&str> = ["program", "ticket", "role", "model", "harness", "kind"].into();
    let rows = rendered(&collector);
    assert!(rows.iter().any(|(name, _, _)| name == TOKENS_METRIC));
    for (name, labels, _) in &rows {
        for label in labels.keys() {
            assert!(allowed.contains(label.as_str()), "{name} has label {label}");
        }
        if name == TOKENS_METRIC {
            assert_eq!(labels.len(), 6);
        }
    }
    assert_eq!(source_up(&collector, "claude"), Some(1.0));
    assert_eq!(source_up(&collector, "codex"), Some(1.0));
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
    let mut collector = Collector::open(config, keys(), WEEK, now()).unwrap();
    assert_eq!(source_up(&collector, "claude"), None);
    collector.pass(now()).unwrap();
    assert_eq!(source_up(&collector, "claude"), Some(0.0));
    assert_eq!(source_up(&collector, "codex"), Some(1.0));
    assert!(collector.series.is_empty());

    let rig = Rig::new();
    let mut collector = Collector::open(rig.config(1), keys(), WEEK, now()).unwrap();
    collector.pass(now()).unwrap();
    write_claude_session(&rig);
    collector.pass(now()).unwrap();
    assert_eq!(collector.series.len(), 1);
    assert_eq!(source_up(&collector, "claude"), Some(0.0));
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
