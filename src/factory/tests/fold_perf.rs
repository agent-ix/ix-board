// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::cell::Cell;

use super::*;

#[derive(Default)]
struct CountingGuards(Cell<usize>);

impl RuleRunner for CountingGuards {
    fn run(&self, pack: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        self.0.set(self.0.get() + jobs.len());
        Guards.run(pack, jobs)
    }
}

#[trace("FR-088-AC-4", "FR-088-AC-5", "FR-088-AC-7", "FR-088-AC-8")]
#[test]
fn late_event_checks_share_verdicts_only_within_one_replay() {
    let world = world();
    let mut events = story();
    events.extend([
        merged("repo:m1", 50, 1),
        merged("repo:m2", 60, 2),
        opened("repo:o2", 20, 2, "T-3", "h2"),
    ]);
    let guards = CountingGuards::default();
    let input = Replay {
        rules: &world.rules,
        plan: &world.plan,
        program: "p",
        plan_revision: 10,
        runner: &guards,
    };
    let report = replay(&input, &events, Cut::default());
    assert_eq!(state(&report, FoldKind::Change, "T-1"), "Merged");
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].item.id, "T-3");
    assert_eq!(report.late_events.len(), 1);
    assert_eq!(report.late_events[0].event.as_str(), "repo:o2");
    assert_eq!(report.late_events[0].delay_seconds, 40);
    // Omitting the late open repeats the reviewed merge with the same facts.
    assert_eq!(guards.0.get(), 2);
    assert_eq!(replay(&input, &events, Cut::default()), report);
    assert_eq!(guards.0.get(), 4);
}
