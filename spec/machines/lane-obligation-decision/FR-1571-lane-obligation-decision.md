---
id: FR-1571
title: Decide the next obligation of a lane role
type: FR
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
---
# FR-1571: Decide the next obligation of a lane role

## Description

The ix-board obligation evaluator shall produce one typed M11 decision for one declared role at an exact assignment revision. A lane with no assignment requires a successful current empty read from the M12 authority. A request-only capability requires a current subscription even when its assignment is empty. M11 is a pure decision table with no initial, persisted, or terminal state. Complete concerns the named assignment and leaves later lane decisions available for reevaluation.

## Behavior

| Fact | Authoritative input | Failure disposition |
|---|---|---|
| Control | M03 program control and M09 lane control, each with its current revision and applicability | A verified pause restricts action. An unknown applicable control leaves dependent duty guards unknown |
| Activity | M10's exact subject, class, evidence and freshness | Unknown and Unreachable establish no verified inactivity, vacancy or abandonment |
| Assignment | Current M12 assignments or verified empty proof. For each assignment compare `role_definition`, `role_definition_revision`, `task_kind_definition`, `task_kind_definition_revision`, `case` and `case_revision` against authoritative declarations, case kind, current ownership epoch and adoption generation | An absent, stale or mismatched binding leaves the dependent case unknown. Missing or conflicted observations cannot stand for an empty list |
| Assignment uptake | Read the original issued Assignment and exact revision from M12, the independently attributable M29 E333 acknowledgement when present, and the original configured M14 uptake window. A due lack of uptake requires verified absence over that window for the exact issued revision and applicable seat scope | Unreadable, stale, or incomplete history leaves uptake unknown. The authoritative issued assignment and epoch remain in force |
| Obligations | Applicable case rows selected using FR-020, exact children and execution receipts, and M24's waits | Preserve every unknown, ambiguity and unsupported case result with the appropriate source |
| Capacity | M13's current fact for this work type, declared slot limit and pending reservations | No capacity-based allocation or availability on an unmeasured fact |

Construct the eligible candidate set before applying the lane projection. A candidate is the sole move selected by the owning machine after evaluating every potentially applicable guard for the exact actor, event and immutable revision. Its due time and applicability must be established on that snapshot. For a repair that concerns a missing or lost fact, the separate owning recovery operation must explicitly authorize the repair. A missing wait read alone establishes neither a missing wait nor permission to replace one. A valid claim is acquired later through M14 and the effect owner's authority is rechecked at dispatch.

Resolve applicable duties, delivery and request-only capabilities, and their policy from versioned declarations. Their names describe capabilities used by these rules. A new role or task kind can use existing rules through its approved definitions. When current policy excludes a capability, the corresponding rule is inapplicable. Unavailable capability evidence or policy leaves the dependent classification unknown. For an unassigned lane, use the current lane declaration and its policy alongside M12's verified empty proof.

| Rule | First matching condition | Decision and attached evidence |
|---|---|---|
| M11-D01 | Verified control pause applies, without an independently verified, expressly pause-exempt candidate | Paused with both control references, retained custody and named suppression |
| M11-D02 | One or more authorized, due candidates remain after control and independence checks | Continue with the first candidate in assignment order and other independent candidates. A verified pause restricts this list to the explicit exemptions |
| M11-D03 | A fact needed by the remaining classification is unknown, conflicting, stale or unsupported | Unknown with affected fact, issuer, duty and needed evidence. Treat an applicable ambiguous or no-applicable-transition case as divergence for M32, not as an action |
| M11-D04 | Declared delivery capability under current policy, verified empty assignment, M10 Idle with applicable idle proof | Unassigned with empty evidence. Allocation is a separate eligibility explanation requiring current Enabled control, M13 capacity, mode and layer checks |
| M11-D05 | Owned execution is verified, or owned work has a matching registered wait | InFlight with each active resource or registered wait. Physical execution can be known while its Stop resume is not, so report resume evidence independently |
| M11-D06 | At least one remaining duty exists, and every remaining duty has a verified external blocker or named current wait | Blocked with owner, evidence, exact reopening condition and wait when applicable |
| M11-D07 | Declared request-only capability under current policy has authoritatively available capacity and a current subscription | Available with a role-specific capacity and subscription reference |
| M11-D08 | A nonempty held-case set contains only terminal results, and every child, intent, resource, prerequisite and live resume is discharged | Complete with case outcomes and qualified receipts. M49 alone may release capacity |
| M11-D09 | No preceding proof establishes a classification | Unknown with the named uncovered decision facts. Never implicitly treat an incomplete role as complete |

An unknown applicable guard suppresses the corresponding case move even when another row in that case is true. An independently proved move for a different case may still be offered if it shares no unresolved guard, custody, resource or contingent policy. Unknown program or lane control cannot become a global bypass through independence. A case that needs a verified missing-wake repair is offered that repair while its original continuation remains held. Full belongs to M13. No-start explanations belong to eligibility.

| Activity evidence | Candidate when its separate authority is verified |
|---|---|
| Dead, stuck, or execution loop on held work | RestoreDeadLane, RouteStuckExecution, or RouteExecutionLoop for its declared owner |
| Dialog holds the role | AnswerAuthorizedDialog only within the exact standing authority. RouteExternalBlock may report an identified external blocker |
| Busy role and independent stale artifact | AdvanceStalledArtifact names that artifact and responsible role while the activity remains Working |
| Explicitly absent, expired, or old-generation required wait | RepairWake through M24 using current case, session and original wait/request references |
| Issued assignment with no verified uptake in its declared window | Coordinator obligation to resolve uptake for the original Assignment and revision, preserving the binding and original epoch. An independently reported blocker keeps its separate scope and owner |

Return one result per role. D-037 applies the verified session rule. Operator interrupt wins, and any safe action among independently evaluated roles requires Continue otherwise. Preserve all per-role results, and when none can advance retain the union of qualified wakeups and each unresolved exception. For the combined read-only display the proposed order of the remaining labels is Unknown, InFlight, Blocked, Unassigned, Available, Complete. The display cannot authorize or cancel a move. Use the individual role result for any protected operation. For several equally due candidates in one case, the owning FR-020 selector resolves ambiguity. Assignment ordering never breaks a within-case tie.

| Consumer | Admitted use |
|---|---|
| M08 coordinator observation | Lists decisions and source gaps without recording a claim or action |
| M14 fleet tick and recovery | Selects no additional duty. Claims a listed candidate through the action controller |
| Lead check | Renders the exact lane role and case decisions without changing custody |
| M30 Stop | Applies its own wait, blocker, terminal and scope policy to the exact role. A label, unrelated case or displayed capacity conveys no Stop authority |
| M49 release | Checks actual custody and discharge before changing capacity |

## Event and clock boundaries

The candidate reevaluation catalogue covers E038–E049, E060–E070, E072–E078, E108–E111, E121–E130, E164–E165, E190–E208 and proposed E340–E342. Each consumed input binds its issuing identity, source revision and subject. Where applicable, bind program and case revisions, assignment epoch, native generation and the exact causal transition. A proposal, settlement, delivery and consumed receipt remain distinct. The evaluator consumes only events on the approved owning subscription. It produces a typed decision record and no provider event by itself. Verifiable actionable observations may cause M14 to record E084 under M14's own rules. E126 resume and E127 end apply only to the exact wait each names. Missing wait evidence stays unknown until the owning authority establishes a qualified absent or terminal result. Unlisted source outputs remain non-actionable until their owners approve a mapping.

M11 owns no clock. It reads M10/M14's assigned-idle 600-second condition and M06/M14's 30-minute change-inactivity condition. D-038 declares review, merge and closure due-time inputs without values here. Read supplied deadlines only from the exact owning M45, M47 or M48 policy revision. Missing policy is unknown. An elapsed condition time is an input to the relevant due guard and never replaces case or effect evidence.

M11 reads the exact M12 uptake condition and M14 elapsed observation as a coordinator duty candidate. E333 remains original Runtime turn-start evidence under M29 and does not create a direct M11 subscription. Re-evaluation cannot extend the original window, change the assignment, or conclude that the assigned role has declined it.

## Migration and checks

Keep the M10 activity reducer, M12 ownership record, M13 status, FR-020 selector and existing action-provider adapters. Replace the status selection in src/lead.rs and src/fleet/signals.rs with one typed projection. Keep action execution in src/lead/duty.rs and src/lead/recovery.rs under M14 and remove competing next-duty selection there. Remove the rule that any Started ticket added to a delivery queue is actionable. T3 §9.3 assigns these changes to the future implementation ticket.

The local FSL request m11-obligations.run.json checks 384 combinations of two applicable or inapplicable guard values, control, due time, pause exemption and declaration qualification. It checks all 64 combinations of matching or mismatched role, task and case coordinates, plus absent policy, unverified authority, a case of another kind and admission of a newly declared role and kind. Its explicit witnesses exercise all eight result labels, an otherwise-safe candidate with unrelated unknown evidence and blocked shared control. M11 has no state graph to exhaust. The finite model assumes sealed abstract inputs. Provider authenticity and effect execution require independent checks.

## Proposed decisions

M11-P1 preserves the verified interrupt and Continue precedence and leaves the rest of the combined display order a read-model proposal under D-037. No protected caller uses the combined result as authority. M11-P2 makes the explicit fall-through Unknown and requires nonempty proven blocked duties and held terminal cases, preventing vacuous truth. M11-P3 reads owning machine clock policy by exact revision, so a missing review/merge/closure deadline remains a source gap. E038–E208 reevaluation binds the preceding candidate catalogue to owner approval. The catalogue codec and final approved model revision remain dependencies.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1571-AC-1 | For one pinned input snapshot M11 chooses one per-role decision. Any unknown applicable case guard prevents that case's move, including in the presence of a true guard. | Test |
| FR-1571-AC-2 | An independent due move on a second case remains distinguishable from the first case's gap. Shared unknown authority holds both dependent moves. | Test |
| FR-1571-AC-3 | Empty, blocked, available and complete classifications each carry their independent affirmative proofs, and source loss never produces one of those classifications. | Test |
| FR-1571-AC-4 | Fleet, Stop and recovery consumers preserve the exact role decision and apply their separately owned rules. | Inspection |

## Dependencies

FR-020 and FR-019 define partial evidence, move selection and effect authority. M06–M10, M12–M14, M21, M24, M29, M32 and M49 own the evidence and downstream behavior referenced above. The SWM-1546 catalogue and SWM-1545 machine binding revision must be approved before publishing a production subscription.
