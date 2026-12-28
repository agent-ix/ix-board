---
name: coordinator-guard
description: Check a configured coordinator's worker obligations with ix-board and honor persistent cooldown, no-work and escalation state.
---

# Coordinator guard

Run `/coordinator-guard <program>` on a coordinator with an explicit `[coordinator]` configuration.
[Setup and Stop hook configuration](https://github.com/agent-ix/ix-board/blob/main/docs/coordinator-guard.md) define the shared state path, program scope and single periodic wakeup.

The program's `lanes` list (`program lane add|remove`) is the roster. The check evaluates exactly those lanes, and a lane's tickets come only from the ticket references of its ix-relay lane scope.
Uncertain evidence remains `UNKNOWN`. Never infer free lanes from missing data or use a private gather loop.
If the check reports `unsupported coordinator store version`, delete the state database at `[coordinator] state_path`; the next check creates a new one.

1. Run `ix-board coordinator check --program <program> --json`. Preserve the result, `evidence_complete`, inventory, findings and command status. Exit 0 is a settled result; exit 1 is actionable or unknown. Missing sources never mean zero work.
2. Act on an eligible finding within the configured scope. Honor `suppressed`, `reminders`, `next_prompt_ms` and `escalated`; do not recreate a reminder, message or private timer outside the shared budget. The Stop hook owns atomic reminder claims.
3. For assigned idle work, verify the lane's named ticket and its current evidence before taking the next bounded coordination action. A send, delivery or acknowledgement is not recovery. Verify fresh work on the assigned ticket or a valid disposition in the next check.
4. For empty staffing, use the ordered scoped ready inventory and existing assignment workflow. `UNKNOWN` requires investigation and never authorizes an idle push. `NO_READY_WORK` allows stopping and a single evidence-backed planning request if needed; later checks recompute it without widening scope or repeating that request.
   Treat `inventory.ready` as one shared finite pool: assign each ticket at most once, refresh after a committed assignment, and let excess lanes remain idle when that pool is exhausted.
5. An escalated finding is one persistent open action keyed by `id`. Route it once to its configured owner, keep it visible, and continue independent work. The operator may explicitly retry it with `ix-board coordinator retry --program <program> --condition <id> --json`.
   Source faults are evidence problems: one condition per scoped lane lists every source and reason. A source fault is prompted once, then stays open in check. Route it once to its owner and never push work on it.
   A lane under an operator pause is listed in `parked`. It has no findings or faults and does not count against `WAITING` or `evidence_complete`. Leave it parked until the pause ends; do not remove it from the scope.
   A lane whose `out_of_scope` is set is working on a ticket outside its lane scope. Check whether the lane took up its assignment, or set its scope with `ix-board scope set --lane <lane>`.
6. Scheduled invocations run this check only. On initial setup, inspect the supported scheduler and the actual prompt behavior for this program. Reuse its existing minder or coordinator wakeup regardless of skill name, preserving the configured cadence, including a standing 30-minute schedule. Create only a missing wakeup at that cadence; do not add a five-minute job beside an existing 30-minute wakeup. Preserve separate check-in and audit schedules and existing relay hooks. Use existing shared monitoring for a missing checker heartbeat or dead session.

For fresh end-of-turn evidence, use the shared Stop adapter `ix-board coordinator hook --program <program> --refresh --timeout 30s` with a Claude hook timeout above that deadline. It honors observation mode, native session/pane identity and the existing reminder budget. A main Stop continuation uses the completion check even after the reminder is spent. Cached-only hook mode requires a check at most two minutes old.
An absent or old session hint permits one bounded genuine-directory identity lookup before refresh; only a fresh matching post-refresh binding can claim a reminder.
An existing scheduled coordinator wake whose native Stop runs this program's configured `--refresh` already checks it even when the prompt omits the check; preserve that prompt and schedule without creating or editing another job.

Guard outcomes and scope or ownership conflicts override unconditional staffing or queue-fill targets; `WAITING`, `UNKNOWN` and `NO_READY_WORK` do not justify an idle push or repeated task creation. An old parent turn-close needs trustworthy current worker/build coverage and the latest owned activity/completion before it can establish idle age; recent completion or unknown history prevents inheriting that old age.

The shared check observes fleet evidence without consuming fleet tick actions or completing assignments. It writes only its own observation/cache/reminder state, alongside reuse of the fleet evidence cache. Keep minder and orchestrator action delivery in their established workflow.

When the program has a stored plan, choose the work for an idle lane with `ix-board plan next --program <program> --lane <lane>`. Record decisions there: `plan assign` for a new owner, `plan hold --reason` for a wait, and `plan eject --reason` for a member that keeps its batch or landing group from going on. See the `ix-board-planning` skill, "Work from the stored plan".
