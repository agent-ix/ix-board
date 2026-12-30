---
id: FR-1574
title: Claim and verify each operational intervention
type: FR
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
---
# FR-1574: Claim and verify each operational intervention

## Description

The ix-board action controller shall own one M14 instance for a verified condition requiring an intervention. The stable obligation key contains program, lane, case or explicit unassigned/program subject, exact applicable epoch and generation, obligation and actionable transition. The action claim separately names the obligation, action, executor, claim epoch, attempt ordinal, policy revision and original lookup identity. A verified condition creates Observed. Resolved, Withdrawn and Superseded are terminal. Neither a queued reminder nor an escalation discharges the obligation.

## Behavior

| Draft row | Input and guard | State and authorized effect |
|---|---|---|
| M14-T01–T02 | New or repeated E084 attributable to the Board evaluator or another authorized source. Verify identity, current obligation and condition | Create Observed once. Refresh only matching evidence on a repeated observation. No claim or budget change |
| M14-T03 | Observed, original grace instance elapsed and condition current | Due. Board publishes E085 with the proposed action and deadline reference |
| M14-T04 | Due, a named executor requests a claim with current condition, epoch, authority, control, delivery-gap and exclusivity evidence | Atomically bind one live claim and original effect lookup identity for the next attempt ordinal. Publish E086 after admission |
| M14-T05–T07 | Due, competing claimant, known pause restriction, or false/unknown applicable authority | Refuse or hold with exact fact and owner. Preserve Due without a new claim or spend |
| M14-T08 | Claimed, attributed E087 after dispatch of the exact claim-bound intent | Sent after provider evidence verifies the accepted message/action for this original attempt. Spend that ordinal once |
| M14-T09 | Claimed, expiry or returned-before-dispatch report | Due only after verifying no original action could still apply, then release through E344. Expiry, returned status or absent E087 alone cannot settle the claim |
| M14-T10 | Claimed, exact E095 or E007 provider refusal with final evidence and a qualified attempted operation | Cooldown. Spend that same original ordinal once as a refused attempt and record E344 disposition |
| M14-T11 | Claimed, uncertain E008 or a partial effect | Reconcile original intent while its exclusivity remains held. Readback may prove T08, a qualified T10, or a finally unattempted release under T09. No alternative effect or re-dispatch before final settlement |
| M14-T12–T15 | Sent, exact E094 queued, E098 delivered, verified operation receipt, or terminal provider delivery fault | Queue observation stays Sent. Verified delivery/operation acceptance begins AwaitingUptake. Final delivery failure enters Cooldown without spending again. A timeout or assignment-dispatch failure unrelated to its original message establishes no final fault |
| M14-T16 | AwaitingUptake, exact E101 or E105 | Keep as receipt evidence. Message read and acknowledgment are not sufficient proof of recovery |
| M14-T17 | AwaitingUptake, E088 independent evidence of responsible actor's qualified action on same case, epoch, generation and action | Recovering. Start a recovery window on the recorded uptake proof |
| M14-T18–T19 | AwaitingUptake or Cooldown, exact E089 and still-current condition | Known budget remaining returns Due and permits a later ordinal. Known exhaustion enters Escalated with E090 and explicit destination. Unknown budget or source remains held |
| M14-T20–T21 | Recovering, verified clearance or recorded recovery-window expiry while the condition still holds | Resolve with E092 when independently cleared and exact terminal accounting is verified. If still present on complete evidence enter Cooldown with already-spent ordinal preserved. Expiry without fresh condition evidence holds Recovering |
| M14-T22–T24 | Any nonterminal, exact independent qualified disposition and terminal accounting defined below | Resolved if cleared, Withdrawn if disposition removes the responsibility, Superseded if exact identity is obsolete. Preserve the original claim and reconciliation record. Missing or conflicting accounting holds the original state without granting retry |
| M14-T25 | Escalated, exact matching E108, E109 or E111 | Record the progress of the operator decision without changing the obligation. The actual authorized M23 filer issues E108 |
| M14-T26–T28 | Escalated, exact E110 disposition or E091 authorized retry | Verified removal of the duty with exact terminal accounting withdraws. A scoped direction to retry opens a new budget revision for the same original obligation, and returns Due with E085 if its condition is current. Retain historical ordinals and fence prior claims. Unknown or unrelated responses hold |
| M14-T29 | Nonterminal condition evidence expires or conflicts, E002/E003 | Hold the existing obligation and block dependent action. Existing uncertainty and custody remain in the ledger |

Every terminal disposition requires authoritative proof that no claim or intent was admitted, that the exact original ordinal is durably charged or finally unused, or that M31 durably accepted reconciliation custody. The M31 receipt binds obligation, claim, epoch, ordinal, original operation lookup, budget revision and named custodian. Unknown or mismatched accounting holds the original state with M14's original reconciliation owner. Route a late original provider receipt to that owner while held, or to the exact M31 handoff owner after terminal disposition. M31 records E009 on qualified reconciliation and M14 accounts for the original ordinal once in its canonical ledger. An already-settled or duplicate receipt adds evidence only. Preserve the terminal state and original operation identity without opening a claim, permitting retry or authorizing a new effect. Escalation requests an actor's decision and is not itself the operator's decision filing.

When a claimant requests dispatch, the claimant shall re-read the exact live claim and current control/epoch and use the original intent, idempotency key and provider lookup recorded with that claim. Compare the exact declared assignment and action-policy revisions that qualified the claim wherever the action depends on them. Write the dispatch intent before calling the provider according to FR-020. The typed state projection covers durable observations and accepted moves. Protected dispatch remains subject to this distinct pre-effect admission and the allowlisted adapter contract.

## Guards

| Guard | Exact evidence | Unknown outcome |
|---|---|---|
| Identity, condition and epoch | M11/M32 or raising machine on a sealed observation, current M12 authority and M16/M26 generation. For role-dependent action on an assignment, compare the exact role and task kind definitions and revisions and the case of that kind and case revision. All match the target duty and action | No claim; name the withheld fact |
| Authorized and control | Owning action rule, exact principal and scoped M03/M09 controls. Unknown control cannot authorize an effect | Hold. Pause-exempt operation still needs positively verified exception authority |
| Delivery gap | Original claim/recipient send history and M14's own authorized clock | Hold without changing claim or budget |
| Exclusive | Durable Board revision and open claim set for original obligation and current ordinal | Hold. Atomic Board claim is the only winner |
| Uptake and clearance | Qualified independent case receipt or attributable artifact/readback for the original obligation, relevant scope and current authority. Role-dependent uptake must match the exact current declared assignment and case binding | Retain status. An unrelated tool event, command return or acknowledgment supplies neither |
| Budget | Exact persisted ordinal ledger, policy revision, counted attempts and next eligible time | Hold rather than asserting exhaustion |
| Terminal accounting | Exact durable M14 proof of no intent or settled original ordinal, or independent durable M31 acceptance with original claim, epoch, lookup, ordinal, budget revision and custodian | Hold original state and route receipts to the existing owner |

## Action and routing contract

| # and action | Performs or refers to | Minimum independent uptake |
|---|---|---|
| 1 AssignEligibleWork | Coordinator requests M12 proposal | E073 for exact eligible lane/role and order |
| 2 ResumeAssignedWork | Lead receives authorized same-ticket order | Case move, artifact or verified scoped progress |
| 3 AdvanceQueuedAssignment | Lead receives authorized unstarted assignment order | Original E333 through exact M12 readback for turn uptake. E075 or E040 supplies its own separately qualified adoption or case progress |
| 4 AnswerAuthorizedDialog | Standing-order executor uses M34 | E069 on the exact dialog and session |
| 5 RouteExternalBlock | Coordinator routes to lead or named blocker owner | Verified blocker disposition |
| 6 RouteStuckExecution | Coordinator reaches session owner | Scoped progress and no longer stuck |
| 7 RouteExecutionLoop | Coordinator reaches session owner | Verified loop exit and original duty readback |
| 8 RestoreDeadLane | Session owner uses M25 | E113 replacement and exact adoption |
| 9 InvestigateUnreadLane | Session owner reads current source and order | Attributable current lane/order reading |
| 10 InvestigateSource | Source operator obtains independent source readback | E239 or verified current reading |
| 11 RepairWake | Runtime owner uses M24 register/rebind | E122 for a new registration on the exact case and current generation. For rebind, original E377 and verified current live M24 coverage for the same wait, case and assignment epoch. |
| 12 ReconcileOwnership | Board assignment authority uses M32 | Exact single current epoch and reconciled custody |
| 13 ReconcileProviderEffect | Effect owner uses M31 lookup | E009 for original provider operation |
| 14 RequestReadyWork | Coordinator routes scoped inventory to planner | E038 or revised plan |
| 15 RequestCurrentLayerSplit | Coordinator routes the unfinished layer to planner | E031 changing that layer |
| 16 CorrectPlanOrder | Coordinator routes verified dependency defect to planner | E031 for the defect |
| 17 AdvanceStalledArtifact | Responsible lead/coder receives evidence-scoped request | E187, E185 or E191 for that artifact |
| 18 ObtainReview | Lead acts on exact candidate | E190 or E191 for that head |
| 19 ResolveFindings | Lead addresses named current findings | E193 or E195 per finding |
| 20 CompleteAuthorizedMerge | Lead uses still-current merge authorization | E199 or E201 for the authorized head |
| 21 CompleteClosure | Lead routes verified delivery for settlement | E205 for the same case |
| 22 CompleteCleanup | Named resource owner processes exact custody | E207 disposition |
| 23 AddEligibleCapacity | Capacity controller uses M13/M09 with policy evidence | E081 qualified available capacity |
| 24 CompleteDrain | Capacity controller routes current affected allocations | E063 verifying disposition |
| 25 IssueReminder | Board action controller reuses the underlying obligation | Same uptake as original; fresh counted ordinal only |
| 26 RequestOperatorDecision | Authorized lead uses M23 to file the operator request | E110 for the exact escalation |
| 27 ReconcilePrematureClosure | Board closure controller uses M48 | E202 or exact tracker reopen readback |
| 28 RestoreRoleAuthority | Runtime owner uses M27 and M21 re-adoption | E075 on current generation and role |

For a binding coordinator order, M14 keys the uptake window and any overdue coordinator obligation to the exact original issued Assignment and revision, declared recipient seat scope and owning clock policy. An unset duration creates no time-based obligation. After the declared window elapses, a current verified absence of a matching seat-authenticated M29 E333 permits the coordinator obligation. An unreadable start history leaves the condition unknown. A matching original E333 read back through M12 clears that uptake condition even if downstream E075 is still pending. Preserve the original binding and epoch throughout. Existing authorized blocker reports remain independently observable.

On exhausted budget, resolve the route using the declared obligation and the exact applicable escalation policy. D-046 records provisional policy entries for existing capabilities. Those entries route lead-owned obligations to the coordinator and planner-owned or coordinator-owned obligations to the owner, subject to owner override. A coder duty follows the same lead route when the policy authorizes that delegation. Additional declarations can provide their own routes. A missing or conflicting applicable policy leaves a named hold. Host policy changes use the applicable configured operator with the named host owner recorded. Independently owned provider or resource evidence retains its owner and existing receipt. Pause exemptions are only explicitly configured narrow investigation, ownership/provider reconciliation, RepairWake, RequestOperatorDecision and CompleteDrain actions. InvestigateUnreadLane may inspect fresh read evidence during pause. Sending a message or causing another effect needs its own exact pause-exemption clause.

## Event and timer boundaries

E084 names exact obligation, scoped subject, qualified rule, action and cited observation. E085 binds deadline, cause and proposed action. E086 identifies obligation, transition, claim and persisted ordinal/reservation. E087 binds original claim and exact delivery or operation reference. E088 identifies independent proof of qualified uptake. E089 binds cooldown deadline, original obligation and eligible ordinal. E090 binds budget and verified destination. E091 binds authorized retry and prior budget reference. E092 binds disposition, original obligation and independent evidence. Candidate E344 binds original claim, disposition and verified spent status. Retain receipt identity across replay, and preserve issuing actor independently of the consumer.

External E094/E095/E098/E101/E105 and E108–E111 require exact message/escalation and attribution. E342 is accepted solely as an already verified assignment-delivery failure if it explicitly carries the same immutable message and attempt or a qualifying linked Relay receipt. A terminal generic delivery fallback needs approved source mapping. Unknown condition expiry uses E002/E003 under owning evidence domain.

For E393, read the original Board commit for the exact M32 occurrence, independently authorized owner and original obligation. Project the route onto that durable obligation under X-012. For E394 administrative closure, read the same occurrence's authorized closure disposition and verify the exact live M14 obligation retained at the protected case revision. Both receipts record evidence only. They provide no claim, release of original custody, terminal accounting or cancellation of a live M14 deadline. Unreadable readback leaves the original custody and deadlines pending.

For RepairWake, verify M24's original registration or rebound receipt through the existing qualified evidence path. New registration E122 requires current live coverage for the named case and generation. Rebound E377 requires the same wait, case and assignment epoch, verified predecessor and successor generations, and current live coverage of the original duty. Preserve the original claim, delivery key, accepted receipt where present and applicable deadlines. Missing, expired, partial or foreign evidence leaves the original duty and custody unresolved. E126 is the separately verified native resume. The RepairWake readback adds no direct E377 subscription or authority for another attempt.

| Clock | Value and owner | Produced evidence |
|---|---|---|
| Due grace | M14 policy references T2 600-second assigned idle, 30-minute change inactivity/turn silence and 30-minute build queue guidance where the owning condition applies | Scoped E085 proposal only after re-establishing current condition |
| Recipient delivery gap | M14 policy. Existing 10-second value | Earliest eligible delivery guard, no message or spend |
| Coordinator reminder cooldown and budget | M14 policy. Existing 15 minutes and three recorded claims for applicable coordinator conditions | E089 and comparison against persisted attempt identities |
| Other condition reminder cooldown and budget | D-045 provisionally sets a 15-minute cooldown and three reminders, subject to owner override | Qualified cooldown receipt and comparison against persisted attempt identities |
| Claim expiry | D-044 provisionally sets expiry to the scoped executor deadline, currently 45 seconds, subject to owner override | Expiry observation scopes reconciliation. E344 requires final original disposition |
| Recovery window | D-044 declares per-condition `recovery_window` with no value or default. The owner supplies a finite value before implementation | A qualified due observation for T21 requires a configured value. Current condition is verified separately |

Expiry does not prove nonapplication, delivery, vacancy, abandonment, closure or permission to start another action. On unknown clock policy or evidence the associated action remains held.

## Migration and checks

T3 §9.3 keeps the fleet tick execution, action handling and ledger ownership, while removing its duplicate chooser. Keep coordinator storage, the runner-side wake adapter and the scoped execution paths of lead duty/recovery. Remove independent coordinator and Stop reminder/continuation counters once migration maps each obligation and already-counted attempt. Retain diagnostic stalled-change evidence and map M66 improvement measurements separately.

D-043's source inventory covers all 13 pinned fleet variants and the action catalogue covers 28 target actions. Refuse an unmapped kind or one without a uniquely qualified disposition. The migration table gives no effect authority.

| Existing fleet kind | M14 disposition |
|---|---|
| PushNextTicket | AdvanceQueuedAssignment only for current verified chain member; ResumeAssignedWork for a currently adopted started duty, distinguished at M11 |
| AnswerDialog | AnswerAuthorizedDialog with current standing order and M34 binding |
| EscalateBlock | RouteExternalBlock |
| EscalateStuck | RouteStuckExecution or RouteExecutionLoop from exact M10 class |
| AddLane | AddEligibleCapacity only with M13 verified available capacity and exact M09 policy |
| EscalateStalePr | AdvanceStalledArtifact, or the precise review/finding/closure duty from current phase |
| InvestigateLane | InvestigateUnreadLane with exact target; a source fault belongs to InvestigateSource |
| LadderRung | Historical attempt rank mapped onto same obligation and persisted ordinal; selects no action |
| EscalateDrain | CompleteDrain through capacity controller |
| FixSource | InvestigateSource under exact source owner |
| RouteDeadLane | RestoreDeadLane under the session owner |
| RouteIdleLane | AssignEligibleWork only after verified empty capacity and M12 eligibility; otherwise named planner request where that duty is independently selected |
| NeedReadyTickets | RequestReadyWork or RequestCurrentLayerSplit with exact inventory cause |

The m14-claims.run.json request checks one live claim and one debit per ordinal with two executors, two ordinals, both claimant orders and both applied/refused first outcomes. It covers duplicate receipts, uncertain expiry, final nonapplication and settled retry. FSL 0.4.1 returned true. A mutation freeing the original claim on unknown outcome returned false. The Quire semantic graph has 71 typed rows, reaches all 11 states and has an exit for all eight nonterminal states. The bounded model assumes serialized ledger acceptance and qualified authoritative provider readback. It does not establish that a live adapter obeys the claim fence.

## Proposed decisions

M14-P1 keeps the claim separate from the attempt. D-044's provisional executor deadline bounds new permission and cannot prove unused action. `recovery_window` remains unset. D-045 supplies the provisional reminder defaults above. M14-P2 applies D-046's provisional escalation routes and retains scoped authority for decision filing. M14-P3 defines identical terminal accounting across resolution, withdrawal and supersession, including durable M31 acceptance and late original receipt settlement. M14-P4 uses exact E393 and E394 readback as described above. E344 lookup evidence remains pending catalogue approval.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1574-AC-1 | Two consumers attempting the same obligation and ordinal cannot both acquire current claims or debit it twice. | Test |
| FR-1574-AC-2 | Uncertain, expired or stale evidence cannot admit a replacement effect. Authoritative readback settles only the original attempt. | Test |
| FR-1574-AC-3 | Receipt, uptake, clearance and escalation retain separate exact evidence and each terminal disposition requires independently verified exact ordinal accounting or durable M31 handoff. Late receipts settle the original ordinal once without reopening the obligation. | Test |
| FR-1574-AC-4 | Every legacy fleet action and each of the 28 target actions has an explicit disposition, scope and independent uptake source. | Inspection |

## Dependencies

FR-020 governs decoupled intent, effect and receipt. M03, M07–M13, M16, M17, M20, M21, M23–M31, M32, M34, M45–M49 and the specific provider owners supply the authorities. Publishing the production binding requires the approved SWM-1545 and SWM-1546 artifacts. Implementation requires the owning profile to supply the unset recovery-window value.
