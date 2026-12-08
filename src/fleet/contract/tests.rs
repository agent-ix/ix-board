// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::rollout::Window;
use super::*;

macro_rules! fixture {
    ($path:literal) => {
        include_str!(concat!("../../../tests/fixtures/", $path))
    };
}

#[test]
#[trace("FR-053-AC-5")]
fn herdr_lists_parse_and_mutations_are_named() {
    for text in [
        fixture!("contracts/herdr_list/0.9.1/agent-list.json"),
        fixture!("contracts/herdr_list/0.9.1/agent-list-host-b.json"),
        fixture!("contracts/herdr_list/0.9.1/agent-list-host-c-claude.json"),
    ] {
        assert!(!herdr::agents(text).unwrap().is_empty());
    }
    assert!(
        !herdr::tabs(fixture!("contracts/herdr_list/0.9.1/tab-list.json"))
            .unwrap()
            .is_empty()
    );
    assert!(
        !herdr::workspaces(fixture!("contracts/herdr_list/0.9.1/workspace-list.json"))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        herdr::machines(fixture!("contracts/herdr_list/0.9.1/machine-list.json"))
            .unwrap()
            .len(),
        3
    );
    let status = herdr::agents(fixture!(
        "contracts/mutated/herdr_list-unknown-agent-status.json"
    ))
    .unwrap_err();
    assert_eq!(status.rule, Rule::HerdrAgentStatusUnknown);
    assert!(status.sample.contains("sleeping"));
    let missing = herdr::agents(fixture!(
        "contracts/mutated/herdr_list-missing-pane-id.json"
    ))
    .unwrap_err();
    assert_eq!(missing.rule, Rule::HerdrListDecode);
    assert!(missing.sample.contains("pane_id"));
}

#[test]
#[trace("FR-053-AC-5", "FR-034-AC-17")]
fn complete_pane_inventory_accepts_shells_but_agent_inventory_requires_a_harness() {
    let text = fixture!("contracts/herdr_list/0.9.1/pane-list-shell.json");
    let panes = herdr::panes(text).unwrap();
    assert_eq!(panes.len(), 1);
    assert_eq!(panes[0].pane_id, "w1T:p7");
    assert!(panes[0].agent.is_empty());
    let agent_list = text.replace("\"panes\"", "\"agents\"");
    assert_eq!(
        herdr::agents(&agent_list).unwrap_err().rule,
        Rule::HerdrListDecode
    );
    let null = text.replace("\"agent_status\"", "\"agent\":null,\"agent_status\"");
    assert!(herdr::panes(&null).unwrap()[0].agent.is_empty());
    assert_eq!(
        herdr::agents(&null.replace("\"panes\"", "\"agents\""))
            .unwrap_err()
            .rule,
        Rule::HerdrListDecode
    );
    let missing = text.replace("\"pane_id\":\"w1T:p7\",", "");
    assert_eq!(
        herdr::panes(&missing).unwrap_err().rule,
        Rule::HerdrListDecode
    );
    let invalid = text.replace("\"agent_status\"", "\"agent\":42,\"agent_status\"");
    assert_eq!(
        herdr::panes(&invalid).unwrap_err().rule,
        Rule::HerdrListDecode
    );
}

#[test]
#[trace("FR-053-AC-4", "FR-034-AC-39")]
fn build_owners_parse_match_lanes_and_bad_shapes_are_violations() {
    let owner = ixbuild::BuildOwner::parse("user@host-a:qsl-gate").unwrap();
    assert_eq!(
        (
            owner.user.as_str(),
            owner.host.as_str(),
            owner.label.as_str()
        ),
        ("user", "host-a", "qsl-gate")
    );
    assert!(owner.matches_lane("host-a:QSL:qsl-gate"));
    assert!(
        ixbuild::BuildOwner::parse("user@Host-A:qsl-gate")
            .unwrap()
            .matches_lane("host-a:QSL:qsl-gate")
    );
    let nested = ixbuild::BuildOwner::parse("user@node:APP:node-codex-0").unwrap();
    assert!(nested.matches_lane("node:APP:node-codex-0"));
    assert!(!nested.matches_lane("other:APP:node-codex-0"));
    let lane_owner = ixbuild::BuildOwner::parse("terra:QSL:ir-1568").unwrap();
    assert_eq!(
        lane_owner.lane_address.as_deref(),
        Some("terra:QSL:ir-1568")
    );
    assert!(lane_owner.matches_lane("TERRA:qsl:IR-1568"));
    assert!(!lane_owner.matches_lane("terra:other:ir-1568"));
    assert!(!lane_owner.matches_lane("terra:QSL:other"));
    let repo = ixbuild::BuildOwner::parse("user@host-a:filament-spec-language").unwrap();
    assert!(!repo.matches_lane("host-a:QSL:qsl-gate"));
    for bad in [
        "qsl-gate",
        "a:b",
        "a:b:c:d",
        "user@host-a",
        "@host-a:lane",
        "user@:lane",
        "user@host-a:",
        "user@host-a:a::b",
        "user@host a:lane",
    ] {
        let violation = ixbuild::BuildOwner::parse(bad).unwrap_err();
        assert_eq!(violation.rule, Rule::IxbuildOwnerShape, "{bad}");
        assert_eq!(violation.sample, bad);
    }
    let summary = ixbuild::check(fixture!("contracts/ix_build/0.2.0/status-host-a.json")).unwrap();
    assert!(summary.owner_violations.is_empty());
    assert_eq!(summary.requests, summary.owners.values().sum::<usize>());
    assert!(summary.owners.contains_key("user@host-a:qsl-gate"));
    let lane_address_fixture = ixbuild::check(fixture!(
        "contracts/ix_build/0.2.0/status-lane-address-owner.json"
    ))
    .unwrap();
    assert!(lane_address_fixture.owner_violations.is_empty());
    assert_eq!(
        lane_address_fixture.owners.get("terra:QSL:ir-1568"),
        Some(&1)
    );
    let bad = ixbuild::check(fixture!("contracts/mutated/ix_build-bad-owner.json")).unwrap();
    assert_eq!(bad.owner_violations.len(), 1);
    assert_eq!(bad.owner_violations[0].sample, "qsl-gate");
    let decode = ixbuild::check("{\"requests\":[]}\nshell-noise").unwrap_err();
    assert_eq!(decode.rule, Rule::IxbuildStatusDecode);
    assert!(!decode.sample.contains("shell-noise"));
}

#[test]
#[trace("FR-053-AC-6")]
fn rollouts_report_open_turns_calls_and_versions() {
    let head = rollout::check(
        fixture!("contracts/codex_rollout/0.171.0/waiting-terminal.head.jsonl"),
        Window::Head,
    )
    .unwrap();
    assert_eq!(head.cli_version.as_deref(), Some("0.171.0"));
    let opened = head.open_turn.unwrap();
    assert!(opened.started_at.is_some());
    let tail = rollout::check(
        fixture!("contracts/codex_rollout/0.171.0/waiting-terminal.tail.jsonl"),
        Window::Tail,
    )
    .unwrap();
    assert_eq!(tail.open_turn.unwrap().turn_id, opened.turn_id);
    assert!(tail.last_record_at.is_some());
    assert_eq!(tail.open_calls.len(), 1);
    for (head, tail) in [
        (
            fixture!("contracts/codex_rollout/0.172.0/waiting-build-wait.head.jsonl"),
            fixture!("contracts/codex_rollout/0.172.0/waiting-build-wait.tail.jsonl"),
        ),
        (
            fixture!("contracts/codex_rollout/0.172.0/waiting-singular-terminal.head.jsonl"),
            fixture!("contracts/codex_rollout/0.172.0/waiting-singular-terminal.tail.jsonl"),
        ),
    ] {
        let head = rollout::check(head, Window::Head).unwrap();
        assert_eq!(head.cli_version.as_deref(), Some("0.172.0"));
        assert!(
            rollout::check(tail, Window::Tail)
                .unwrap()
                .open_turn
                .is_some()
        );
    }
    let counted = rollout::check(
        "{\"type\":\"event_msg\",\"payload\":{\"type\":\"agent_message\"}}\n{\"type\":\"future_record\"}",
        Window::Tail,
    )
    .unwrap();
    assert_eq!(counted.other_event_types["agent_message"], 1);
    assert_eq!(counted.other_record_types["future_record"], 1);
    let closed = rollout::check(
        "{\"type\":\"session_meta\",\"payload\":{\"id\":\"s\"}}\n\
         {\"type\":\"event_msg\",\"payload\":{\"type\":\"task_started\",\"turn_id\":\"t\"}}\n\
         {\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\",\"turn_id\":\"t\"}}",
        Window::Head,
    )
    .unwrap();
    assert_eq!(closed.open_turn, None);
}

#[test]
#[trace("FR-053-AC-6", "FR-053-AC-7")]
fn rollout_and_transcript_mutations_are_named() {
    let missing = rollout::check(
        fixture!("contracts/mutated/codex_rollout-missing-session-meta.head.jsonl"),
        Window::Head,
    )
    .unwrap_err();
    assert_eq!(missing.rule, Rule::RolloutSessionMetaMissing);
    let close = rollout::check(
        fixture!("contracts/mutated/codex_rollout-close-without-open.head.jsonl"),
        Window::Head,
    )
    .unwrap_err();
    assert_eq!(close.rule, Rule::RolloutTurnCloseWithoutOpen);
    let tail_close =
        "{\"type\":\"event_msg\",\"payload\":{\"type\":\"task_complete\",\"turn_id\":\"early\"}}";
    assert!(rollout::check(tail_close, Window::Tail).is_ok());
    let garbled = rollout::check("not json", Window::Tail).unwrap_err();
    assert_eq!(garbled.rule, Rule::RolloutRecordDecode);
    let untyped = transcript::check("{\"sessionId\":\"s\"}", Window::Tail).unwrap_err();
    assert_eq!(untyped.rule, Rule::TranscriptRecordDecode);
    let anonymous = transcript::check(
        "{\"type\":\"assistant\",\"timestamp\":\"2026-11-30T15:00:00Z\",\"message\":{\"content\":[]}}",
        Window::Tail,
    )
    .unwrap_err();
    assert_eq!(anonymous.rule, Rule::TranscriptIdentityMissing);
    let orphan = transcript::check(
        "{\"type\":\"session_meta\",\"sessionId\":\"fake-session\"}\n{\"type\":\"system\",\"subtype\":\"turn_duration\",\"timestamp\":\"2026-11-30T15:00:00Z\"}",
        Window::Head,
    )
    .unwrap_err();
    assert_eq!(orphan.rule, Rule::TranscriptTurnCloseWithoutOpen);
    let consecutive_tail_closes = transcript::check(
        "{\"type\":\"system\",\"subtype\":\"turn_duration\",\"timestamp\":\"2026-11-30T15:00:00Z\"}\n{\"type\":\"system\",\"subtype\":\"turn_duration\",\"timestamp\":\"2026-11-30T15:00:01Z\"}",
        Window::Tail,
    )
    .unwrap_err();
    assert_eq!(
        consecutive_tail_closes.rule,
        Rule::TranscriptTurnCloseWithoutOpen
    );
}

#[test]
#[trace("FR-053-AC-6")]
fn claude_transcripts_report_turns_and_versions() {
    let head = transcript::check(
        fixture!("contracts/claude_transcript/2.1.332/lead-session.head.jsonl"),
        Window::Head,
    )
    .unwrap();
    assert_eq!(head.version.as_deref(), Some("2.1.332"));
    assert!(head.session_id.is_some());
    let tail = transcript::check(
        fixture!("contracts/claude_transcript/2.1.332/lead-session.tail.jsonl"),
        Window::Tail,
    )
    .unwrap();
    assert_eq!(tail.version.as_deref(), Some("2.1.332"));
    assert!(tail.last_record_at.is_some());
    let turn = "{\"type\":\"user\",\"sessionId\":\"s\",\"timestamp\":\"2026-11-30T15:00:00Z\",\"message\":{\"content\":\"go\"}}\n\
        {\"type\":\"assistant\",\"sessionId\":\"s\",\"timestamp\":\"2026-11-30T15:00:05Z\",\"message\":{\"content\":[{\"type\":\"tool_use\",\"id\":\"c1\",\"name\":\"Bash\"}]}}";
    let open = transcript::check(turn, Window::Head).unwrap();
    assert!(open.open_turn.is_some());
    assert_eq!(open.open_calls["c1"].name, "Bash");
    let done = format!(
        "{turn}\n{{\"type\":\"system\",\"subtype\":\"turn_duration\",\"timestamp\":\"2026-11-30T15:01:00Z\"}}"
    );
    let done = transcript::check(&done, Window::Head).unwrap();
    assert_eq!(done.open_turn, None);
    assert!(done.open_calls.is_empty());
}

#[test]
#[trace("FR-053-AC-6", "FR-034-AC-33")]
fn meta_and_relay_records_open_turns_without_restarting_an_open_turn() {
    let fixture = fixture!("contracts/claude_transcript/2.1.332/meta-and-relay-turns.head.jsonl");
    let records = fixture.lines().collect::<Vec<_>>();
    let in_turn = records[..2].join("\n");
    let in_turn = transcript::check(&in_turn, Window::Head).unwrap();
    assert_eq!(
        in_turn.open_turn,
        Some(Some(unix_seconds("2026-11-30T15:00:08Z").unwrap()))
    );
    let with_assistant = records[..7].join("\n");
    let with_assistant = transcript::check(&with_assistant, Window::Head).unwrap();
    assert_eq!(
        with_assistant.open_turn,
        Some(Some(unix_seconds("2026-11-30T15:01:15Z").unwrap()))
    );

    let at_relay_message_text = records[..10].join("\n");
    let at_relay_message = transcript::check(&at_relay_message_text, Window::Head).unwrap();
    assert_eq!(at_relay_message.open_turn, None);
    let at_relay_message_tail = transcript::check(&at_relay_message_text, Window::Tail).unwrap();
    assert_eq!(at_relay_message_tail.open_turn, None);

    let completed = transcript::check(fixture, Window::Head).unwrap();
    assert_eq!(completed.version.as_deref(), Some("2.1.332"));
    assert_eq!(completed.open_turn, None);
}

#[test]
#[trace("FR-053-AC-6")]
fn claude_pending_and_local_command_records_do_not_leave_an_open_turn() {
    let pending_close =
        fixture!("contracts/claude_transcript/2.1.332/pending-meta-close.head.jsonl");
    let facts = transcript::check(pending_close, Window::Head).unwrap();
    assert_eq!(facts.open_turn, None);
    assert_eq!(
        facts.last_turn_closed_at,
        unix_seconds("2026-11-30T15:10:10Z")
    );

    let orphan_rename =
        fixture!("contracts/claude_transcript/2.1.332/orphan-rename-meta.head.jsonl");
    assert_eq!(
        transcript::check(orphan_rename, Window::Head)
            .unwrap()
            .open_turn,
        None
    );

    let orphan_local_command =
        fixture!("contracts/claude_transcript/2.1.332/orphan-local-command.head.jsonl");
    assert_eq!(
        transcript::check(orphan_local_command, Window::Head)
            .unwrap()
            .open_turn,
        None
    );

    let scheduler_design =
        fixture!("contracts/claude_transcript/2.1.332/meta-and-relay-turns.head.jsonl");
    assert!(transcript::check(scheduler_design, Window::Head).is_ok());
}

#[test]
#[trace("FR-053-AC-6", "FR-034-AC-33")]
fn claude_pending_meta_opens_at_its_timestamp_when_assistant_confirms_it() {
    let fixture = fixture!("contracts/claude_transcript/2.1.332/meta-assistant-turn.head.jsonl");
    let records = fixture.lines().collect::<Vec<_>>();
    let between_meta_and_assistant = transcript::check(records[0], Window::Head).unwrap();
    assert_eq!(between_meta_and_assistant.open_turn, None);

    let after_assistant = transcript::check(&records[..2].join("\n"), Window::Head).unwrap();
    assert_eq!(
        after_assistant.open_turn,
        Some(Some(unix_seconds("2026-11-30T15:11:08Z").unwrap()))
    );

    let closed = transcript::check(fixture, Window::Head).unwrap();
    assert_eq!(closed.open_turn, None);
}

#[test]
#[trace("FR-053-AC-6")]
fn claude_typed_prompt_opens_before_an_assistant_record() {
    let prompt = fixture!("contracts/claude_transcript/2.1.332/typed-prompt-open.head.jsonl");
    let facts = transcript::check(prompt, Window::Head).unwrap();
    assert_eq!(
        facts.open_turn,
        Some(Some(unix_seconds("2026-11-30T15:12:08Z").unwrap()))
    );
}

#[test]
#[trace("FR-053-AC-6")]
fn assistant_infers_a_turn_in_head_and_tail_but_tool_result_only_does_not() {
    let assistant = "{\"type\":\"assistant\",\"sessionId\":\"fake-session\",\"timestamp\":\"2026-11-30T15:03:02Z\",\"message\":{\"content\":[{\"type\":\"text\"}]}}";
    let timestamp = Some(unix_seconds("2026-11-30T15:03:02Z").unwrap());
    for window in [Window::Head, Window::Tail] {
        let facts = transcript::check(assistant, window).unwrap();
        assert_eq!(facts.open_turn, Some(timestamp));
    }
    let tool_result = "{\"type\":\"user\",\"sessionId\":\"fake-session\",\"timestamp\":\"2026-11-30T15:03:02Z\",\"message\":{\"content\":[{\"type\":\"tool_result\"}]}}";
    let facts = transcript::check(tool_result, Window::Head).unwrap();
    assert_eq!(facts.open_turn, None);
}

#[test]
#[trace("FR-053-AC-10")]
fn undecodable_relay_records_are_one_violation_each() {
    let good = "{\"addr\":\"host-a:team:lane\",\"server_ms\":1,\"kind\":\"prompt\"}".to_owned();
    let summary = relay::check(
        &[good.clone(), "{\"addr\":1}".into(), good, "garbage".into()],
        2,
        &[("reg-x".into(), "missing field".into())],
    );
    assert_eq!(summary.events, 4);
    assert_eq!(summary.violations.len(), 3);
    assert!(
        summary
            .violations
            .iter()
            .all(|v| v.rule == Rule::RelayRecordDecode)
    );
}

#[test]
#[trace("FR-053-AC-1", "FR-053-AC-10")]
fn relay_observed_tickets_use_the_checked_adapter() {
    let json = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (addr, observed) = relay::observed_event(json, 0).unwrap().unwrap();
    assert_eq!(addr, "host-a:team:lane");
    assert_eq!(observed.server_ms, 7);
    assert_eq!(observed.cwd, "/tmp/work");
    assert_eq!(observed.branch, "SWM-638");

    let violation = relay::observed_event("{\"addr\":1}", 3).unwrap_err();
    assert_eq!(violation.rule, Rule::RelayRecordDecode);
}

#[test]
#[trace("FR-054-AC-14")]
fn relay_observed_tickets_carry_the_writing_session() {
    let with = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"session\":\"codex-a\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (_, observed) = relay::observed_event(with, 0).unwrap().unwrap();
    assert_eq!(observed.session, "codex-a");

    let without = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (_, observed) = relay::observed_event(without, 0).unwrap().unwrap();
    assert!(observed.session.is_empty());
}

#[test]
#[trace("FR-053-AC-7", "FR-053-AC-8")]
fn samples_are_bounded_and_redacted_and_versions_are_listed() {
    let violation = Violation::new(
        Rule::RolloutRecordDecode,
        &format!(
            "cd /Users/someone/dev && ls /home/other/x {}",
            "y".repeat(400)
        ),
    );
    assert!(violation.sample.starts_with("cd ~/dev && ls ~/x "));
    assert!(violation.sample.chars().count() <= SAMPLE_CHARS + 1);
    assert!(violation.to_string().contains("rule=rollout_record_decode"));
    assert_eq!(version_number("herdr 0.9.1").as_deref(), Some("0.9.1"));
    assert_eq!(
        version_number("codex-cli 0.171.0").as_deref(),
        Some("0.171.0")
    );
    assert_eq!(
        version_number("2.1.332 (Claude Code)").as_deref(),
        Some("2.1.332")
    );
    assert_eq!(
        version_number("ix-build 0.2.0 (commit 9c87d34, dirty=false)").as_deref(),
        Some("0.2.0")
    );
    assert!(version_listed(Source::HerdrList, "0.9.1"));
    assert!(!version_listed(Source::HerdrList, "0.9.2"));
}
