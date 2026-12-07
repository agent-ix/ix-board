// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::pane::{CodexStatusKind, LineKind, PaneOutput};
use super::rollout::Window;
use super::*;
use crate::agents::HarnessKind;

macro_rules! fixture {
    ($path:literal) => {
        include_str!(concat!("../../../tests/fixtures/", $path))
    };
}

const CODEX_PANES: [(&str, &str); 6] = [
    (
        "codex-0.171.0/waiting-plural-terminals-tip",
        fixture!("contracts/herdr_pane/codex-0.171.0/waiting-plural-terminals-tip.txt"),
    ),
    (
        "codex-0.171.0/working-with-terminal-tip",
        fixture!("contracts/herdr_pane/codex-0.171.0/working-with-terminal-tip.txt"),
    ),
    (
        "codex-0.171.0/idle-after-recap",
        fixture!("contracts/herdr_pane/codex-0.171.0/idle-after-recap.txt"),
    ),
    (
        "codex-0.171.0/idle-text-starts-with-json",
        fixture!("contracts/herdr_pane/codex-0.171.0/idle-text-starts-with-json.txt"),
    ),
    (
        "codex-0.172.0/waiting-singular-terminal-tip",
        fixture!("contracts/herdr_pane/codex-0.172.0/waiting-singular-terminal-tip.txt"),
    ),
    (
        "codex-0.172.0/waiting-build-wait-tip",
        fixture!("contracts/herdr_pane/codex-0.172.0/waiting-build-wait-tip.txt"),
    ),
];

const CLAUDE_PANES: [(&str, &str); 4] = [
    (
        "claude-2.1.332/waiting-background-agent",
        fixture!("contracts/herdr_pane/claude-2.1.332/waiting-background-agent.txt"),
    ),
    (
        "claude-2.1.332/done-boxed-message",
        fixture!("contracts/herdr_pane/claude-2.1.332/done-boxed-message.txt"),
    ),
    (
        "claude-2.1.332/done-shell-still-running",
        fixture!("contracts/herdr_pane/claude-2.1.332/done-shell-still-running.txt"),
    ),
    (
        "claude-2.1.332/done-clear-notice",
        fixture!("contracts/herdr_pane/claude-2.1.332/done-clear-notice.txt"),
    ),
];

/// Earlier real captures kept by the fleet-activity tests; their producer versions were not
/// recorded.
const EARLIER_CODEX: [&str; 7] = [
    fixture!("fleet-activity/codex-captured-1.txt"),
    fixture!("fleet-activity/codex-captured-2.txt"),
    fixture!("fleet-activity/codex-captured-3.txt"),
    fixture!("fleet-activity/codex-captured-4.txt"),
    fixture!("fleet-activity/working.txt"),
    fixture!("fleet-activity/prompt.txt"),
    fixture!("blocked-current/codex-working-queued.txt"),
];
const EARLIER_CLAUDE: [&str; 4] = [
    fixture!("fleet-activity/background-captured-1.txt"),
    fixture!("fleet-activity/background-captured-2.txt"),
    fixture!("fleet-activity/background-captured-3.txt"),
    fixture!("fleet-activity/background-captured-4.txt"),
];

fn pane(text: &str, harness: HarnessKind) -> pane::PaneFacts {
    match pane::output(text) {
        PaneOutput::Text(text) => {
            pane::facts(text, harness).unwrap_or_else(|violation| panic!("{violation}\n{text}"))
        }
        PaneOutput::Error(error) => panic!("unexpected herdr error {error:?}"),
    }
}

#[test]
#[trace("FR-053-AC-2", "FR-034-AC-24")]
fn every_captured_pane_classifies_its_whole_status_region() {
    for (name, text) in CODEX_PANES {
        let facts = pane(text, HarnessKind::Codex);
        assert!(
            facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::Prompt),
            "{name}: {:?}",
            facts.region
        );
        assert!(
            facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::ComposerHint),
            "{name}"
        );
    }
    for (name, text) in CLAUDE_PANES {
        let facts = pane(text, HarnessKind::Claude);
        assert!(facts.claude_spinner.is_some(), "{name}: {:?}", facts.region);
        assert_eq!(
            facts
                .region
                .iter()
                .filter(|line| line.kind == LineKind::Rule)
                .count(),
            2,
            "{name}"
        );
    }
    for text in EARLIER_CODEX {
        pane(text, HarnessKind::Codex);
    }
    for text in EARLIER_CLAUDE {
        pane(text, HarnessKind::Claude);
    }
}

#[test]
#[trace("FR-053-AC-3", "FR-034-AC-24")]
fn codex_status_is_read_through_tip_lines_with_singular_and_plural_terminals() {
    let expect = |name: &str, kind, secs, terminals| {
        let (_, text) = CODEX_PANES.iter().find(|(n, _)| *n == name).unwrap();
        let status = pane(text, HarnessKind::Codex).codex_status.unwrap();
        assert_eq!(
            (
                status.kind,
                status.elapsed_secs,
                status.background_terminals
            ),
            (kind, secs, terminals),
            "{name}"
        );
    };
    expect(
        "codex-0.171.0/waiting-plural-terminals-tip",
        CodexStatusKind::WaitingTerminal,
        14 * 3600 + 28 * 60 + 14,
        Some(2),
    );
    expect(
        "codex-0.171.0/working-with-terminal-tip",
        CodexStatusKind::Working,
        2 * 3600 + 19 * 60 + 34,
        Some(1),
    );
    expect(
        "codex-0.172.0/waiting-singular-terminal-tip",
        CodexStatusKind::WaitingTerminal,
        4 * 3600 + 4 * 60 + 32,
        Some(1),
    );
    expect(
        "codex-0.172.0/waiting-build-wait-tip",
        CodexStatusKind::WaitingTerminal,
        6 * 3600 + 33 * 60 + 29,
        Some(1),
    );
    let gate = pane(CODEX_PANES[0].1, HarnessKind::Codex);
    let kinds = gate.region.iter().map(|line| line.kind).collect::<Vec<_>>();
    assert!(kinds.contains(&LineKind::Tip) && kinds.contains(&LineKind::TerminalDetail));
    for (name, text) in &CODEX_PANES[2..4] {
        assert_eq!(pane(text, HarnessKind::Codex).codex_status, None, "{name}");
    }
    let queued = pane(EARLIER_CODEX[6], HarnessKind::Codex);
    assert_eq!(
        queued.codex_status.map(|s| s.elapsed_secs),
        Some(9 * 3600 + 7 * 60)
    );
}

#[test]
#[trace("FR-053-AC-3")]
fn claude_spinner_footer_and_background_rows_are_reported() {
    let waiting = pane(CLAUDE_PANES[0].1, HarnessKind::Claude);
    assert!(waiting.claude_spinner.as_ref().unwrap().active);
    assert_eq!(waiting.background_rows, 1);
    let shells = pane(CLAUDE_PANES[2].1, HarnessKind::Claude);
    let spinner = shells.claude_spinner.unwrap();
    assert!(!spinner.active);
    assert_eq!(spinner.still_running, Some(1));
    assert_eq!(shells.background_tasks, Some(3));
    assert!(
        shells
            .region
            .iter()
            .any(|line| line.kind == LineKind::Notice)
    );
    let many = pane(EARLIER_CLAUDE[3], HarnessKind::Claude);
    assert_eq!(many.background_tasks, Some(30));
    assert_eq!(many.claude_spinner.unwrap().still_running, Some(29));
    assert_eq!(many.background_rows, 3);
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
fn new_activity_hints_keep_the_model_line_out_of_the_prompt_draft() {
    for text in [
        fixture!("contracts/herdr_pane/codex-0.171.0/new-activity-footer.txt"),
        fixture!("contracts/herdr_pane/codex-0.174.0/new-activity-footer.txt"),
        fixture!("contracts/herdr_pane/codex-0.171.0/scrolled-footer.txt"),
    ] {
        let facts = pane(text, HarnessKind::Codex);
        assert_eq!(facts.codex_status, None);
        assert_eq!(facts.dialog, None);
        assert!(
            facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::ModelLine)
        );
        assert!(
            facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::ComposerHint)
        );
        assert!(
            !facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::PromptInput)
        );
    }
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
fn model_footer_remains_chrome_when_a_typed_draft_hides_the_shortcut_hint() {
    let text = fixture!("contracts/herdr_pane/codex-0.171.0/model-without-hint.txt");
    let facts = pane(text, HarnessKind::Codex);
    assert_eq!(facts.codex_status, None);
    assert!(
        facts
            .region
            .iter()
            .any(|line| line.kind == LineKind::ModelLine)
    );
    assert!(
        !facts
            .region
            .iter()
            .any(|line| line.kind == LineKind::ComposerHint)
    );
    let bad = text.replace(
        "  GPT-6-Sol medium · ~/dev · Complete finished FSL projects",
        "  unknown new footer",
    );
    assert_eq!(
        pane::facts(&bad, HarnessKind::Codex).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-053-AC-7")]
fn clipped_terminal_display_hints_preserve_only_fully_read_status_facts() {
    let text = fixture!("contracts/herdr_pane/codex-0.174.0/clipped-terminal-hint.txt");
    let status = pane(text, HarnessKind::Codex).codex_status.unwrap();
    assert_eq!(status.kind, CodexStatusKind::WaitingTerminal);
    assert_eq!(status.elapsed_secs, 3653);
    assert_eq!(status.background_terminals, Some(2));
    for (from, to) in [
        ("/stop to …", "/stop to eject…"),
        ("1h 00m 53s", "1h 00m …"),
        ("2 background terminals", "many background terminals"),
    ] {
        assert_eq!(
            pane::facts(&text.replace(from, to), HarnessKind::Codex)
                .unwrap_err()
                .rule,
            Rule::PaneGrammarViolation,
            "{to}"
        );
    }
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
fn model_footer_precedes_warning_notices_and_current_activity_hint() {
    for text in [
        fixture!("contracts/herdr_pane/codex-0.171.0/model-with-warning.txt"),
        fixture!("contracts/herdr_pane/codex-0.174.0/new-activity-warning.txt"),
    ] {
        let facts = pane(text, HarnessKind::Codex);
        assert_eq!(facts.codex_status, None);
        assert_eq!(facts.dialog, None);
        assert!(
            facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::ModelLine)
        );
        assert!(
            !facts
                .region
                .iter()
                .any(|line| line.kind == LineKind::PromptInput)
        );
        let bad = text.replace("  GPT-", "  unknown footer\n  GPT-");
        assert_eq!(
            pane::facts(&bad, HarnessKind::Codex).unwrap_err().rule,
            Rule::PaneGrammarViolation
        );
    }
    let text = fixture!("contracts/herdr_pane/codex-0.174.0/new-activity-warning.txt");
    let bad = text.replace("New activity · esc latest", "New activity · esc submit");
    assert_eq!(
        pane::facts(&bad, HarnessKind::Codex).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-034-AC-24")]
fn rate_limit_dialog_preserves_question_and_select_hint() {
    let text = fixture!("contracts/herdr_pane/codex-0.174.0/rate-limit-dialog.txt");
    let facts = pane(text, HarnessKind::Codex);
    assert_eq!(
        facts.dialog.as_deref(),
        Some("Switch to gpt-6-luna for lower credit usage?")
    );
    assert_eq!(facts.codex_status, None);
    assert_eq!(
        facts
            .region
            .iter()
            .filter(|line| line.kind == LineKind::DialogOption)
            .count(),
        3
    );
    assert!(
        facts
            .region
            .iter()
            .any(|line| line.kind == LineKind::DialogHint)
    );
    let bad = text.replace("enter select · esc back", "enter select · esc eject");
    assert_eq!(
        pane::facts(&bad, HarnessKind::Codex).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-053-AC-7")]
fn resized_claude_sidebar_is_not_spinner_content() {
    let text = fixture!("contracts/herdr_pane/claude-2.1.337/done-with-sidebar.txt");
    let facts = pane(text, HarnessKind::Claude);
    let spinner = facts.claude_spinner.unwrap();
    assert_eq!(spinner.text, "Churned for 7s · done 7:00 PM");
    assert!(!spinner.active);
    assert_eq!(spinner.still_running, None);
    assert_eq!(facts.background_rows, 0);
    let bad = text.replace("for 7s", "for many seconds");
    assert_eq!(
        pane::facts(&bad, HarnessKind::Claude).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3")]
fn claude_active_spinners_preserve_hyphenated_and_configured_labels() {
    for label in ["Razzle-dazzling", "Checking step 2", "Custom-label!"] {
        let text = CLAUDE_PANES[1]
            .1
            .replace("✻ Brewed for 7s · done 7:24 AM", &format!("✻ {label}…"));
        let spinner = pane(&text, HarnessKind::Claude).claude_spinner.unwrap();
        assert!(spinner.active, "{label}");
        assert_eq!(spinner.text, format!("{label}…"));
    }
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-053-AC-7")]
fn collapsed_rows_are_chrome_without_inventing_background_workers() {
    // Reconstruct the historical SWM-674 marker below a captured Claude footer.
    let text = format!("{}\n  ↓ 2 more", CLAUDE_PANES[1].1.trim_end());
    let facts = pane(&text, HarnessKind::Claude);
    assert_eq!(facts.background_rows, 0);
    assert!(
        facts
            .region
            .iter()
            .any(|line| line.text == "  ↓ 2 more" && line.kind == LineKind::Notice)
    );
    for marker in ["↓ many more", "↓ 0 more", "↓ +2 more", "↓ 2 more injected"] {
        let bad = text.replace("↓ 2 more", marker);
        assert_eq!(
            pane::facts(&bad, HarnessKind::Claude).unwrap_err().rule,
            Rule::PaneGrammarViolation
        );
    }
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-3", "FR-053-AC-7", "FR-034-AC-24")]
fn remote_control_setup_is_a_dialog_without_an_agent_prompt_or_work_facts() {
    let text = fixture!("contracts/herdr_pane/claude-2.1.187/remote-control-setup.txt");
    let facts = pane(text, HarnessKind::Claude);
    assert_eq!(facts.dialog.as_deref(), Some("Choose [1/2] (default: 1):"));
    assert_eq!(facts.claude_spinner, None);
    assert_eq!(facts.background_tasks, None);
    assert_eq!(facts.background_rows, 0);
    assert!(
        !facts
            .region
            .iter()
            .any(|line| line.kind == LineKind::Prompt)
    );
    let bad = text.replace(
        "  [2] worktree — each session gets an isolated git worktree",
        "  [2] arbitrary command",
    );
    assert_eq!(
        pane::facts(&bad, HarnessKind::Claude).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
    assert_eq!(
        pane::facts("Choose [1/2] (default: 1):", HarnessKind::Claude)
            .unwrap_err()
            .rule,
        Rule::PaneAnchorMissing
    );
}

#[test]
#[trace("FR-053-AC-3")]
fn only_the_whole_herdr_error_object_is_an_error_and_json_looking_text_is_text() {
    let refused = fixture!("contracts/herdr_pane/herdr-0.9.1/agent-not-idle.json");
    match pane::output(refused) {
        PaneOutput::Error(error) => assert_eq!(error.code, "agent_not_idle"),
        PaneOutput::Text(_) => panic!("error object read as text"),
    }
    let player = CODEX_PANES[3].1;
    assert!(player.trim_start().starts_with('{'));
    assert_eq!(pane::output(player), PaneOutput::Text(player));
    let trailing = format!("{}\nmore", refused.trim());
    assert_eq!(pane::output(&trailing), PaneOutput::Text(trailing.as_str()));
    let dialog = "Would you like to run the following command?\n› 1. Yes, proceed\n  2. No";
    assert_eq!(
        pane(dialog, HarnessKind::Codex).dialog.as_deref(),
        Some("Would you like to run the following command?")
    );
}

#[test]
#[trace("FR-053-AC-2", "FR-053-AC-7")]
fn mutated_panes_give_named_violations() {
    let injected = pane::facts(
        fixture!("contracts/mutated/herdr_pane-injected-region-line.txt"),
        HarnessKind::Codex,
    )
    .unwrap_err();
    assert_eq!(injected.rule, Rule::PaneGrammarViolation);
    assert_eq!(injected.source, Source::HerdrPane);
    assert_eq!(injected.sample, "  ⚙ Indexing workspace");
    let malformed = pane::facts(
        fixture!("contracts/mutated/herdr_pane-malformed-status.txt"),
        HarnessKind::Codex,
    )
    .unwrap_err();
    assert_eq!(malformed.rule, Rule::PaneGrammarViolation);
    assert!(malformed.sample.contains("14 parsecs"));
    let anchorless = pane::facts(
        fixture!("contracts/mutated/herdr_pane-no-anchor.txt"),
        HarnessKind::Codex,
    )
    .unwrap_err();
    assert_eq!(anchorless.rule, Rule::PaneAnchorMissing);
    let below_footer = format!("{}\n  something new", CLAUDE_PANES[1].1.trim_end());
    assert_eq!(
        pane::facts(&below_footer, HarnessKind::Claude)
            .unwrap_err()
            .rule,
        Rule::PaneGrammarViolation
    );
    let spinner = CLAUDE_PANES[1]
        .1
        .replace("✻ Brewed for 7s · done 7:24 AM", "✻ Brewed for a while");
    assert_eq!(
        pane::facts(&spinner, HarnessKind::Claude).unwrap_err().rule,
        Rule::PaneGrammarViolation
    );
    let fact: Fact<pane::PaneFacts> = Fact::from_result(Err(injected), 1);
    assert!(fact.value().is_none());
    assert!(matches!(
        fact,
        Fact::Unknown {
            reason: UnknownReason::ContractViolation { .. }
        }
    ));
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
fn relay_focus_records_use_the_checked_adapter() {
    let json = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (addr, focus) = relay::focus_event(json, 0).unwrap().unwrap();
    assert_eq!(addr, "host-a:team:lane");
    assert_eq!(focus.server_ms, 7);
    assert_eq!(focus.cwd, "/tmp/work");
    assert_eq!(focus.branch, "SWM-638");

    let violation = relay::focus_event("{\"addr\":1}", 3).unwrap_err();
    assert_eq!(violation.rule, Rule::RelayRecordDecode);
}

#[test]
#[trace("FR-054-AC-14")]
fn relay_focus_records_carry_the_writing_session() {
    let with = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"session\":\"codex-a\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (_, focus) = relay::focus_event(with, 0).unwrap().unwrap();
    assert_eq!(focus.session, "codex-a");

    let without = "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}";
    let (_, focus) = relay::focus_event(without, 0).unwrap().unwrap();
    assert!(focus.session.is_empty());
}

#[test]
#[trace("FR-053-AC-7", "FR-053-AC-8")]
fn samples_are_bounded_and_redacted_and_versions_are_listed() {
    let violation = Violation::new(
        Rule::PaneGrammarViolation,
        &format!(
            "cd /Users/someone/dev && ls /home/other/x {}",
            "y".repeat(400)
        ),
    );
    assert!(violation.sample.starts_with("cd ~/dev && ls ~/x "));
    assert!(violation.sample.chars().count() <= SAMPLE_CHARS + 1);
    assert!(
        violation
            .to_string()
            .contains("rule=pane_grammar_violation")
    );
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
