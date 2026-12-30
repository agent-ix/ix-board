---
id: FR-1570
title: Evaluate lane activity from one scoped evidence cut
type: FR
relationships:
  - type: depends_on
    target: ix://agent-ix/ix-board/FR-034
  - type: depends_on
    target: ix://agent-ix/ix-board/FR-069
  - type: depends_on
    target: ix://agent-ix/dev-team/FR-020
---
# M10 · Lane activity

## Description

ix-board fleet activity owns one pure decision over a current lane address, observation revision and evidence cut. It exposes a class, reason, source evidence, contradictions, scope, control revision and idle proof where established. It has no persisted lifecycle, creation event, initial state, terminal state or side effect. A fresh cut recomputes the class. M09 owns control, M11 owns due action and M12 owns assignment. A class by itself supplies no new permission, delivery progress, verified emptiness, Stop release or disposition.

This draft for SWM-1570 preserves FR-034's source attribution and the checked `src/fleet/state.rs::lane_state` at ix-board `1d2a687c`, together with the report pause and open-PR overlays. T2 and T3 provide the proposed observation boundary. Repository policy owns all thresholds and bindings.

This is the source comparison requested by D-035 and cross-check X-008. D-036 retains sourced configured values and declares loop thresholds without adding defaults. A missing required policy value leaves the operational comparison unknown. Program pause overlays display and assignment eligibility as D-020 specifies while preserving evidence that existing authorized work may continue.

## Evaluation diagram

```mermaid
flowchart TD
    Cut[Immutable cut] --> Interior[Evaluate ordered interior rules]
    Interior --> Corroborate{Idle or Stuck contradicts qualified evidence?}
    Corroborate -- yes --> Unknown[UNKNOWN with both sides]
    Corroborate -- no --> Refine[Refine display-only idle using FR-069]
    Refine --> VerifyIdle[Attach idle proof only if authorized evidence establishes continuity]
    Unknown --> Output[Typed observation]
    VerifyIdle --> Output
```

## Inputs

All action-grade facts name their source, observed time, freshness window, covered interval and exact lane or native generation. When attribution or scope fails, the fact remains unknown.

To attribute activity or absence to an assignment, join the sealed evidence to the current M12 record for the exact role and task kind definitions and revisions and the case of that kind and case revision. Apply only the owning policy for that binding. Missing or mismatched evidence leaves assignment attribution unknown and supplies no verified assignment inactivity or availability. Independently observed process activity may still be reported for its own native scope.

| Input | Required evidence and ownership |
|---|---|
| Lane control and program pause | Current M09 control revision and exact M03 program revision. Retired, parked and verified paused are read facts; a failed read remains a control gap. Draining is distinct from pause. |
| Registration and session | Exact verified Relay M16 binding and Runtime M26 generation; E065/E066 carry source receipt. Unread or stale registry cannot prove exact session ended. |
| Host, clock and freshness | Current qualified probe and bounded summary by the host/Relay producer. Use Relay server time for hooks and the qualified host probe time for native record age. A future native timestamp within tolerance has age zero. Reversed or unavailable cross-domain comparison is unknown. |
| Native turn and dialog | Current turn ID, open/closed state, close coordinate, latest structured hooks, verified blocking kind and later evidence of clearing. Content of a transcript is outside the periodic classifier. |
| Owned live resources | Exact current generation's tools, ix-build requests and child custody. Positive known facts survive unrelated missing coverage. Negative proof requires complete ownership, known empty tools, builds and children and a verified boundary. |
| Corroboration and matching unattributed work | E130 authoritative coverage/quiescence, matching unattributed build attribution gap, and newer positive prompt/tool hooks. Unmapped owner labels and absent reports remain unknown. |
| Lane-open-PR projection | Tick-owned scoped record following FR-069, comparable to the current lane generation/provenance, read only as an activity display refinement. |

## Behavior

The rules below are evaluated in order after producing an immutable cut. An apparently idle or stuck interior result remains provisional until the contradiction step. Verified pause overlays the evidence class without discarding the underlying facts.

| Rule | First matching condition | Result and evidence |
|---|---|---|
| M10-D01 | Positively verified operator pause, drain park, retirement or program pause is in force | PAUSED with control revision and retained custody. Preserve the otherwise applicable class for diagnosis. |
| M10-D02A | The attributable session-record timestamp exceeds permitted future skew | UNKNOWN(clock_skew), with the exact record and clock source. Qualified pause still takes precedence. |
| M10-D03 | A current host probe failed, the session record is outside the stuck window or unknown, and no qualifying fresh hook, owned live build or live child, verified session end or confirmed pane absence overrides that probe result | UNREACHABLE with host gap. A retained tool-call fact alone reaches the later D06 branch only when D03 does not match. A missing probe or stale watcher lease alone cannot establish D03. |
| M10-D02B | Latest exact generation seat evidence verifies session end or bound pane is gone | DEAD with the exact generation and receipt. T2's confirmed exact registration loss qualifies only with authoritative evidence of ended session custody. Grace lapse and missing lease do not qualify. |
| M10-D05 | Newest current structured hook names a blocking dialog or question and no session record later than that hook clears it | BLOCKED, naming the hook kind. |
| M10-D06 | An exact current owned tool call, running or queued build, or live running/waiting child is verified | WAITING with resource and source. Tool, build, child determines the reason order. No silence-clock limit overrides verified live work. |
| M10-D10 | Current turn is verified closed and tools, builds and children are each verified empty | Candidate IDLE. Claim an idle proof only with authoritative continuity and no contradiction. |
| M10-D07 | Current turn is open, configured loop threshold holds in the working window, and no prompt or pre/post-tool progress interrupted the count | LOOP with the exact recent structured stop or question hook evidence. |
| M10-D09A | Current turn is open and its record is in the working window or younger than the stuck threshold | WORKING with current record age, including when open_tool_calls is unknown. |
| M10-D08 | Current turn is open, attributable record exists, neither applicable working window holds and live tools, builds and children are each verified empty | Candidate STUCK with age. At the ordinary policy boundary 1,799 seconds falls under D09A and 1,800 qualifies here. |
| M10-D09B | Turn state is unknown and recent attributable prompt/pre/post-tool hook activity, or a pre-tool within verified configured maximum runtime, gives positive activity | WORKING with hook evidence. |
| M10-D11 | Session is bound and readable, turn open/closed is unsupported or unknown, owned builds and children are known empty, and no fresh hook or owned work establishes another class | Display-only Idle without idle proof. A qualified lane-open-PR record selects displayed WAITING(open_pr); a known empty record selects displayed IDLE. A missing or stale record keeps displayed IDLE with incomplete evidence. |
| M10-D04 | None of the above establish a class | UNKNOWN with the exact missing, conflicting, expired or unscoped fact. |

After selecting candidate IDLE or STUCK, evaluate corroboration. A matching unattributed build or a prompt/pre-tool/post-tool hook newer than the known turn close and within the configured contradiction window produces UNKNOWN(contradiction), carrying both sides. A plain pane status, stop hook or session_end hook is never that corroboration. Neither display-only status turns into operational idle proof on account of a fresh open-PR projection. In particular a missing tool inventory or unproved turn close stays unavailable for any negative M11/M14 conclusion.

E060–E064, E065–E070, E112–E116, E128–E130, E163–E165 and E001/E002/E003 can refresh their own typed evidence and trigger reevaluation through their owning source. E163 binds request, requester, source, command and any managed case_binding. E164 binds request, exact placement and admission lease. E165 binds request, outcome, ran, verified placement/attempt/exit and receipts when applicable; terminal is distinct from never launched or no longer owned. E065/E066 bind lane, native generation, session or exit evidence. E067/E068 bind current session/turn and opened_at or outcome; E069 session, dialog_kind and open/cleared. E070 binds turn, quiescence_watermark, coverage and threshold. E112–E116 registration facts come from Relay/native authorities and carry exact old/new generation or lease scope. E128/E129 bind tool call and current session/turn or result; E130 binds parent, tools, children, builds, quiescence and coverage. E001/E002/E003 bind affected keys, observed values, deadline or competing source identities. The E003 direct M10 edge remains candidate: accept typed contradiction evidence in the sealed cut rather than assuming approval of a direct ingest path. E064 and E115 affect owner control/registration projections; their lack from the T3 M10 direct list does not create authority to subscribe to their global streams.

## Clocks

| Rule | Owner, domain and expiry |
|---|---|
| Working window, max tool lifetime and no-events window | Relay configured values read against Relay occurrence time. Existing FR-034 fallback values 600 s, 7,200 s and 1,800 s are diagnostic-only if configuration is unavailable; surface thresholds_defaulted and prohibit comparison-based operational actions until qualified. |
| Turn silence and recent record | M10 repository configuration, stuck_after default 1,800 s, in validated host time. The pinned evaluator permits a qualifying working window to mask the stuck boundary if configured longer. Capture the exact thresholds and state why; this does not change assigned-idle due time. |
| Contradiction and skew | M10 contradiction_window default 120 s against Relay time for hooks, and max_clock_skew default 30 s against qualified native record/host time. Compare only proved domains and preserve conflicting facts. |
| Repeated stop loop | D-036 uses the configured `loop_stops` value within a qualified working window. FR-034 and the pinned Board configuration source supply the existing value 3. Missing required configuration leaves operational loop classification unknown. Current helper counts consecutive Stop or Question categories and clears at Prompt, PreTool or PostTool. Identity equivalence requires its own evidence. |
| Legacy dead_after | FR-034 documents 900 s. Aged registry or missing pane evidence alone cannot prove exact native generation ended; retain threshold for diagnostic stale-registration finding and send any source discrepancy to its owner. |
| Assigned idle | M10 measures continuous known closed turn and verified empty exact ownership; M14 owns 600-s due time. At 599 seconds no due threshold; at 600 seconds threshold evidence may qualify. Samples over 600 s apart need an authoritative watermark spanning the gap. Reopen, new generation or assignment epoch, pause expiry, newer activity, missing coverage or reversed time invalidates continuity. The earliest boundary is the maximum of the current generation/epoch, latest owned work and end of pause. No fresh idle proof on display fallback. |

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1570-AC-1 | For one exact scoped cut, all evidence combinations have one class and competing sources retain provenance and cause. | Bounded formal partition and boundary witnesses |
| FR-1570-AC-2 | Neither partial coverage, display-only IDLE nor a conflicting cut produces idle proof. Verified positive owned work can still produce WAITING. | Bounded FSL cases and targeted source and precedence inspection |
| FR-1570-AC-3 | A fresh verified pause suppresses operational idle, unrelated time cannot satisfy assigned idle, and stale generation or contradictory newer facts invalidate continuity. | Bounded threshold and source qualification scenarios |
| FR-1570-AC-4 | M08/M11 consume the single derived decision with its evidence and gaps. No separate activity state or implicit action authority exists. | Integration contract inspection |

## Rule qualification

| Rules | Positive fixture and counterexample |
|---|---|
| D01, D02A | Qualified pause wins over positive native facts; excessive future skew holds from a verified unpaused lane. Expired pause or normalized tolerable skew alone establishes neither outcome. |
| D03/D02B | A stale native record, failed current host probe and independent live tool, without fresh hook, build/child or ended/gone proof, yields UNREACHABLE before D06. A fresh record, fresh hook, owned live build or live child excludes D03. Exact ended or gone proof excludes D03 and permits DEAD. A stale lease does not create ended proof. |
| D05/D06 | Latest qualified blocking hook leads while current. A later attributable session record clears it. Verified owned build/child remains waiting when an unrelated source is incomplete. |
| D07/D09A/D09B | Repeated stops inside the working window can establish loop with verified open turn. A recent record qualifies working; attributable prompt/tool activity can qualify working even with unknown turn. Unqualified records alone never produce idle. |
| D08/D10 | Open silence with complete empty work gives a stuck candidate. Exact closed turn and complete empty work give an idle candidate. Unknown source or newer contradictory hook kicks either to unknown instead of verified idle. |
| D11/D04 | Unknown but readable turn and empty child/build facts may be displayed as idle or waiting(open_pr). Unread and unbound sessions remain unknown. Both cases lack operational idle proof. |
| Continuous idle | Qualify 599 vs 600 seconds, an unspanned gap, changed owner generation, reversed time and an unmatched proof. Only known continuous qualifying idle reaches the threshold. |

FSL checks 216 combinations of normalized turn, activity, PR, contradiction, continuity and control facts. It also checks six time-boundary cases and positive precedence witnesses. The same exact model refuses a private negative control that bypasses contradiction. This evidence concerns the bounded classifier, not the host clock, registry, underlying source or actual deployment.

## Dependencies

[FR-034](../../functional/FR-034-fleet-lane-status.md), [FR-069](../../functional/FR-069-blocks.md), T2 §§5–6 and T3 §§7.6 and 9.3. M09 controls suppression, M11 evaluates duties, M14 owns assigned-idle due time, and M16, M26, M28 and M36 own the sources of qualified evidence. Approved event IDs and wire fields belong to FR-1546.

## Existing implementation and differences

Keep the one `fleet/state.rs::lane_state` classifier and `fleet/classify.rs` vocabulary. Retain the report pause overlay and FR-069 open-PR display refinement as qualified stages of that decision. Keep diagnostic `agents::Verdict` rendering and explicitly invoked remote diagnostics. Remove independent classification on the coordinator path and grouping of known DEAD/BLOCKED/LOOP/STUCK as unavailability; `coordinator/live.rs::lane_observations` and `store.rs::observe_inner` consume the shared result instead. The repository specification replaces T2's historical KB policy suggestion.

The draft previously placed death before host and clock checks, a broad UNKNOWN before owned work, and D11 as unqualified IDLE. Pinned code checks record skew before host failure. Its failed-host gate directly tests record freshness within the stuck window, fresh hooks, live builds, live children, session end and pane absence (`src/fleet/state.rs:338–345`). It checks open tool calls later, so an independently retained live tool is not a host-failure override. The known-end and failed-host conditions are disjoint after the qualifier. A recent native record can yield WORKING even without tool facts. The unknown-turn hook fallback and post-class contradiction pass are explicit here. FR-034's legacy age-only dead fallback and its prose “identical stops” qualification are not silently claimed by the inspected code. Exact currently authorized policy and stale-registration/loop evidence require owner disposition before any change.

## Did I fully develop this?

The draft is stateless, covers all ten classes, traces code and specification priorities and names the remaining source and policy qualifications. The local bounded model checks decision and idle-proof behavior without proving provider attribution or deployed enforcement. Independent Quoin review and catalogue approval remain outstanding.
