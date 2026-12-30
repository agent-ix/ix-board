---
id: M52
title: "Source quota admission"
type: state_machine
object: state_machine
relationships:
  - target: ix://agent-ix/ix-board/E233
    type: raises
  - target: ix://agent-ix/ix-board/E236
    type: raises
---
# M52. Source quota admission

New SPEC for SWM-1562. Normative repository design. Governing common operating contract: [FR-020](ix://agent-ix/dev-team/FR-020), reviewed draft dev-team 2e72f7c; approved publication pin remains pending. Until the approved revision is verified, rows authorizing live effects are blocked. KB material is high-level background.

**Owner:** Board source admission (`quota.rs`, `quota_decision.rs`). **Subject:** one quota identity, one dimension (requests, complexity, endpoint-specific) and one reset generation. **Spec home:** `ix-board/spec/machines/quota-admission/`. **Initial:** NoEvidence. **Terminal:** none; continuous.

The state is evaluated per dimension. A request is admitted only when every applicable dimension admits it. BackgroundHeld and ServerReserveHeld are the two held forms of fresh server evidence.

```mermaid
stateDiagram-v2
    [*] --> NoEvidence
    NoEvidence --> FallbackActive: first request
    NoEvidence --> FreshServerEvidence: E231
    FallbackActive --> FreshServerEvidence: E231
    FreshServerEvidence --> BackgroundHeld: E232 or E231 at operator floor
    FreshServerEvidence --> ServerReserveHeld: E232 or E231 at common reserve
    BackgroundHeld --> FreshServerEvidence: E231 or E234 above floor
    BackgroundHeld --> ServerReserveHeld: E232 or E231
    ServerReserveHeld --> BackgroundHeld: E231 or E234
    FreshServerEvidence --> ExpiredEvidence: E002
    BackgroundHeld --> ExpiredEvidence: E002
    ServerReserveHeld --> ExpiredEvidence: E002
    ExpiredEvidence --> FallbackActive: next request
    ExpiredEvidence --> FreshServerEvidence: E231
    FreshServerEvidence --> ServerBackoff: E235
    FallbackActive --> ServerBackoff: E235
    ServerBackoff --> NoEvidence: E236
    FreshServerEvidence --> NoEvidence: E236
    FallbackActive --> EvidenceInvalid: E231 malformed
    FreshServerEvidence --> EvidenceInvalid: E231 contradictory
    EvidenceInvalid --> FreshServerEvidence: E231 valid
    EvidenceInvalid --> NoEvidence: E236
```

## Transition decisions

| Row | From | Event | Actor | Guard | To | Permitted effects | Emitted |
|---|---|---|---|---|---|---|---|
| M52-T01 | NoEvidence | E222 `source.requested` reaching admission | Quota gate | no usable server evidence for the dimension | FallbackActive | Use the local allocation with a protected operator share | none |
| M52-T02 | NoEvidence, FallbackActive, ExpiredEvidence, EvidenceInvalid | E231 `quota.evidence_observed` | Provider adapter | G52.1 | FreshServerEvidence | Store capacity, effective remaining, reset time | none |
| M52-T03 | FallbackActive, FreshServerEvidence, BackgroundHeld, ServerReserveHeld | E231 | Provider adapter | G52.1 false and the defect affects safe admission | EvidenceInvalid | Safety refusal with the precise cause | E233 on the next request |
| M52-T04 | FreshServerEvidence | E232 `quota.reserved` or E231 | Quota gate | G52.3 false, G52.2 true (usable minus operator reserve is exhausted) | BackgroundHeld | Background requests held; operator requests admitted | E233 for background callers |
| M52-T05 | FreshServerEvidence, BackgroundHeld | E232 or E231 | Quota gate | G52.2 false (usable is exhausted) | ServerReserveHeld | All callers held | E233 |
| M52-T06 | BackgroundHeld | E231 or E234 `quota.settled` | Quota gate | G52.3 true again | FreshServerEvidence | none | none |
| M52-T07 | ServerReserveHeld | E231 or E234 | Quota gate | G52.2 true, G52.3 false | BackgroundHeld | none | none |
| M52-T08 | ServerReserveHeld | E231 or E234 | Quota gate | G52.3 true | FreshServerEvidence | none | none |
| M52-T09 | FreshServerEvidence, BackgroundHeld, ServerReserveHeld | E002 `evidence.expired` | Quota clock | evidence older than its approved freshness horizon (never past reset; missing approval holds admission) | ExpiredEvidence | none | E002 |
| M52-T10 | ExpiredEvidence | E222 reaching admission | Quota gate | no new evidence | FallbackActive | Conservative local fallback | none |
| M52-T11 | any except ServerBackoff | E235 `quota.backoff_started` | Provider adapter | explicit rate limit, HTTP 429 or GraphQL rate-limit error | ServerBackoff | Persist reset and next-eligible time; jitter for background recovery | E233 to applicable callers |
| M52-T12 | ServerBackoff | E231 | Provider adapter | any | ServerBackoff | Store the evidence; backoff outlives the freshness horizon | none |
| M52-T13 | ServerBackoff | E236 `quota.window_changed` | Quota clock | recorded backoff expiry or reset passed | NoEvidence | Start a new reset generation; outstanding reservations of the old window settle against it (M53) | E236 |
| M52-T14 | any except ServerBackoff | E236 | Quota clock | provider reset passed | NoEvidence | New reset generation | E236 |
| M52-T15 | FallbackActive | E232 | Quota gate | fallback allowance exhausted | FallbackActive | Hold with `FallbackWindow`; one bounded operator refresh probe may re-establish server evidence if no backoff is known (T1 8.4) | E233 |
| M52-T16 | EvidenceInvalid | E236 | Quota clock | reset passed | NoEvidence | none | E236 |
| M52-T17 | any | E231 with an older response time than the stored evidence | Provider adapter | out-of-order response | unchanged | Ignore for state; keep for the request record | none |

| M52-T18 | any | E232 admission requested | Quota gate | approved reserve/horizon/fallback policy missing, unknown or stale | unchanged | Hold caller; no reservation or provider request; name policy owner | E233 |
| M52-T19 | any | E231 after interruption | Quota recovery | stored pool and reset generation match authoritative evidence | unchanged | Recompute from persisted reservations, ignoring already settled identities; no refund from silence | none |

## Guards

| Guard | True when | Evidence and authority | Unknown |
|---|---|---|---|
| G52.1 | Server evidence for this dimension is well formed, belongs to this quota identity and reset generation, and does not contradict stored evidence | Provider response headers or body, provider adapter | EvidenceInvalid (T03) only if it affects safe admission; otherwise fallback |
| G52.2 | `cost <= effective_remaining - server_reserve`, with outstanding reservations subtracted once | Stored evidence plus M53 reservations | Hold |
| G52.3 | `cost <= effective_remaining - server_reserve - operator_reserve` | same | Hold background |

Reserves at the measured 5,000-request capacity are T1's proposals: common headroom 250, operator share 500. They are policy values awaiting the owner's approval.

## Clocks

| Clock | Owner | Expiry produces |
|---|---|---|
| Evidence freshness horizon | M52 | E002 |
| Provider reset time | M52, from provider evidence | E236 |
| Backoff expiry | M52, from provider evidence | E236 |

## Behavioral invariants

1. Fresh server evidence governs. The local historical counter is visible for diagnosis and does not veto a dimension that has usable server evidence.
2. Dimensions are decided separately: fresh request evidence with absent complexity evidence uses server requests and fallback complexity.
3. Background work stops at the operator floor; operator work stops at the common reserve.
4. A caller label cannot raise its class.
5. A known provider backoff holds applicable callers until its recorded expiry.
6. Credential identity is the real quota scope; unrelated organizations are never pooled.

## Existing code

| Code | Disposition |
|---|---|
| `QuotaGate`, `QuotaConfig`, `QuotaDecision`, `QuotaDimension`, reservations, settlement, backoff handling, writer fencing, `linear_request_events` | Kept |
| `QuotaGate::evaluate` local-window check before server evidence (`LocalWindowHeld` with server capacity available) | Changed: local allocation becomes the fallback only |
| FR-032 admission table (audit 02 row 32: the closest thing to a design in the repo) | Kept as the source of the variant names; the rows above replace "derived state with precedence" |
| `team_metrics` guard (40 requests, 1,000 cost units per hour) | Kept as a stricter guard on the shared transport |
| Factory panel's own Linear gate and retry | Removed; uses this machine (T3 9.7) |

## Checks

- Reachable: NoEvidence initial; FallbackActive T01; FreshServerEvidence T02; BackgroundHeld T04; ServerReserveHeld T05; ExpiredEvidence T09; ServerBackoff T11; EvidenceInvalid T03.
- Every state has an exit (continuous machine, no terminal).
- Events E231 to E236: all used. E233 is an output. Added: E002, E222 as the request trigger.



## Authority dispositions

D083 is unresolved OWNER policy. The 250 common reserve, 500 operator reserve and 60 s evidence horizon are proposals, not runtime defaults. G52.2/G52.3 require an approved policy revision and dimension-specific nonnegative values; no fresh-server or fallback admission is possible without it. Provider reset/backoff timestamps are provider-owned facts and remain enforceable. The fallback allocation must also be declared and approved; no local counter silently invents one.

## Input and output closure

Catalogue events named in rows: E002, E222, E231, E232, E233, E234, E235, E236. Incoming events are the Event cells; outgoing events are the Emitted cells, never implicit effects. Internal completions named in the rows are local controller inputs, not new public event kinds. Unknown schema/model/kind is refused. [EVIDENCE-EVENTS](../contracts/EVIDENCE-EVENTS.md) defines local payload variants. Neighbor kinds retain T3's producer/payload authority and cannot fabricate receipts.

Actors are the Actor cells. “Any” permits a refusal, exact duplicate receipt or inert late evidence only. It grants no new effect authority.

## Revision, cancellation and recovery contract

Every selected row evaluates against one immutable evidence cut, verifies its actor and required receipts, and commits against expected subject revision, event identity and claim generation atomically. Exactly matching duplicates return the recorded outcome with no new effect; differing content at one identity is conflict evidence. A stale/concurrent claimant is refused and reloads committed facts before bounded retry. Unknown mandatory evidence blocks the affected row, names the missing fact and its authority, and never becomes true because time passed.

Cancellation follows the named row and releases only proven unspent reservations. Dispatched work remains uncertain until reconciled. Restart reconstructs from committed journal, claims and receipts and uses the interruption rows; it cannot recreate an irreversible effect from a lost acknowledgement. No compensation deletes history.

Clock values are the sourced values above and in [EVIDENCE-OPERATIONS](../contracts/EVIDENCE-OPERATIONS.md). An unresolved parameter is not armed and blocks the row requiring it. Expiry produces only its named event and proves no unrelated external fact. Pending OWNER recommendations are not approved defaults.

## Neighboring contracts and process

```mermaid
flowchart LR
    Producer[Named producer] --> Cut[Immutable evidence cut]
    Cut --> Row[Guard and actor selection]
    Row --> Commit[Revision checked commit]
    Commit --> Receipt[Recorded receipt and next owner]
```

M50 transports source work; M51 owns cache generations; M52/M53 own admission/accounting; M54 owns interval coverage; M55 owns journal identity/replay; M56 owns immutable publication; M57 owns schedule claims; M68 owns duty acceptance. M31 alone owns protected provider effects, M32 divergence. M63/M64/M66 provide evidence and never infer process approval.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_key | String | 1..1 | |
| subject_revision | Integer | 1..1 | min: 0 |
| expected_revision | Integer | 1..1 | min: 0 |
| current_state | String | 1..1 | |
| entered_state_at | Timestamp | 1..1 | |
| evidence_cut | Timestamp | 1..1 | |
| model_revision | String | 1..1 | |
| authority_reference | String | 1..1 | |
| quota_identity | String | 0..1 |  |
| dimension | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| capacity | Integer | 0..1 | min: 0 |
| effective_remaining | Integer | 0..1 | min: 0 |
| outstanding_reservations | Integer | 0..1 | min: 0 |
| common_reserve | Integer | 0..1 | min: 0 |
| operator_reserve | Integer | 0..1 | min: 0 |
| approved_policy_revision | String | 0..1 |  |
| server_evidence_at | Timestamp | 0..1 |  |
| evidence_fresh_until | Timestamp | 0..1 |  |
| backoff_until | Timestamp | 0..1 |  |

## Context requirements

These optional storage fields become mandatory exactly on the rows that read them; absent is unknown and blocks that row. Optionality represents pre-creation or not-yet-observed phases, never zero, a fabricated timestamp or a guessed key. Collections carried as JsonObject retain exact keyed member identities and their owning nested contract; String collections above are references to immutable collection records, not comma-separated identities. Guard evidence must cite the exact source record, issuer and revision at evidence_cut.

## Invariants

### RevisionMatches

Persistence checks this clause atomically; operational guards in each row remain mandatory in addition to this clause.

```ocl
self.expected_revision = self.subject_revision
```

## Operations

### M52_T01

Event: E222 `source.requested` reaching admission. Actor: Quota gate. Guard: no usable server evidence for the dimension; exact evidence and authority are in Guards and Authority dispositions. Effects: Use the local allocation with a protected operator share. Emitted: none.

Pre: RevisionMatches

### M52_T02

Event: E231 `quota.evidence_observed`. Actor: Provider adapter. Guard: G52.1; exact evidence and authority are in Guards and Authority dispositions. Effects: Store capacity, effective remaining, reset time. Emitted: none.

Pre: RevisionMatches

### M52_T03

Event: E231. Actor: Provider adapter. Guard: G52.1 false and the defect affects safe admission; exact evidence and authority are in Guards and Authority dispositions. Effects: Safety refusal with the precise cause. Emitted: E233 on the next request.

Pre: RevisionMatches

### M52_T04

Event: E232 `quota.reserved` or E231. Actor: Quota gate. Guard: G52.3 false, G52.2 true (usable minus operator reserve is exhausted); exact evidence and authority are in Guards and Authority dispositions. Effects: Background requests held; operator requests admitted. Emitted: E233 for background callers.

Pre: RevisionMatches

### M52_T05

Event: E232 or E231. Actor: Quota gate. Guard: G52.2 false (usable is exhausted); exact evidence and authority are in Guards and Authority dispositions. Effects: All callers held. Emitted: E233.

Pre: RevisionMatches

### M52_T06

Event: E231 or E234 `quota.settled`. Actor: Quota gate. Guard: G52.3 true again; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M52_T07

Event: E231 or E234. Actor: Quota gate. Guard: G52.2 true, G52.3 false; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M52_T08

Event: E231 or E234. Actor: Quota gate. Guard: G52.3 true; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: none.

Pre: RevisionMatches

### M52_T09

Event: E002 `evidence.expired`. Actor: Quota clock. Guard: evidence older than its approved freshness horizon (never past reset; missing approval holds admission); exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E002.

Pre: RevisionMatches

### M52_T10

Event: E222 reaching admission. Actor: Quota gate. Guard: no new evidence; exact evidence and authority are in Guards and Authority dispositions. Effects: Conservative local fallback. Emitted: none.

Pre: RevisionMatches

### M52_T11

Event: E235 `quota.backoff_started`. Actor: Provider adapter. Guard: explicit rate limit, HTTP 429 or GraphQL rate-limit error; exact evidence and authority are in Guards and Authority dispositions. Effects: Persist reset and next-eligible time; jitter for background recovery. Emitted: E233 to applicable callers.

Pre: RevisionMatches

### M52_T12

Event: E231. Actor: Provider adapter. Guard: any; exact evidence and authority are in Guards and Authority dispositions. Effects: Store the evidence; backoff outlives the freshness horizon. Emitted: none.

Pre: RevisionMatches

### M52_T13

Event: E236 `quota.window_changed`. Actor: Quota clock. Guard: recorded backoff expiry or reset passed; exact evidence and authority are in Guards and Authority dispositions. Effects: Start a new reset generation; outstanding reservations of the old window settle against it (M53). Emitted: E236.

Pre: RevisionMatches

### M52_T14

Event: E236. Actor: Quota clock. Guard: provider reset passed; exact evidence and authority are in Guards and Authority dispositions. Effects: New reset generation. Emitted: E236.

Pre: RevisionMatches

### M52_T15

Event: E232. Actor: Quota gate. Guard: fallback allowance exhausted; exact evidence and authority are in Guards and Authority dispositions. Effects: Hold with `FallbackWindow`; one bounded operator refresh probe may re-establish server evidence if no backoff is known (T1 8.4). Emitted: E233.

Pre: RevisionMatches

### M52_T16

Event: E236. Actor: Quota clock. Guard: reset passed; exact evidence and authority are in Guards and Authority dispositions. Effects: none. Emitted: E236.

Pre: RevisionMatches

### M52_T17

Event: E231 with an older response time than the stored evidence. Actor: Provider adapter. Guard: out-of-order response; exact evidence and authority are in Guards and Authority dispositions. Effects: Ignore for state; keep for the request record. Emitted: none.

Pre: RevisionMatches

### M52_T18

Event: E232 admission requested. Actor: Quota gate. Guard: approved reserve/horizon/fallback policy missing, unknown or stale; exact evidence and authority are in Guards and Authority dispositions. Effects: Hold caller; no reservation or provider request; name policy owner. Emitted: E233.

Pre: RevisionMatches

### M52_T19

Event: E231 after interruption. Actor: Quota recovery. Guard: stored pool and reset generation match authoritative evidence; exact evidence and authority are in Guards and Authority dispositions. Effects: Recompute from persisted reservations, ignoring already settled identities; no refund from silence. Emitted: none.

Pre: RevisionMatches

## States

| State | Description |
|---|---|
| NoEvidence | Initial. Meaning and obligations defined by Transition decisions. |
| FallbackActive | Meaning and obligations defined by Transition decisions. |
| FreshServerEvidence | Meaning and obligations defined by Transition decisions. |
| BackgroundHeld | Meaning and obligations defined by Transition decisions. |
| ServerReserveHeld | Meaning and obligations defined by Transition decisions. |
| ExpiredEvidence | Meaning and obligations defined by Transition decisions. |
| ServerBackoff | Meaning and obligations defined by Transition decisions. |
| EvidenceInvalid | Meaning and obligations defined by Transition decisions. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| NoEvidence | FallbackActive | M52_T01 | RevisionMatches | |
| NoEvidence | FreshServerEvidence | M52_T02 | RevisionMatches | |
| FallbackActive | FreshServerEvidence | M52_T02 | RevisionMatches | |
| ExpiredEvidence | FreshServerEvidence | M52_T02 | RevisionMatches | |
| EvidenceInvalid | FreshServerEvidence | M52_T02 | RevisionMatches | |
| FallbackActive | EvidenceInvalid | M52_T03 | RevisionMatches | |
| FreshServerEvidence | EvidenceInvalid | M52_T03 | RevisionMatches | |
| BackgroundHeld | EvidenceInvalid | M52_T03 | RevisionMatches | |
| ServerReserveHeld | EvidenceInvalid | M52_T03 | RevisionMatches | |
| FreshServerEvidence | BackgroundHeld | M52_T04 | RevisionMatches | |
| FreshServerEvidence | ServerReserveHeld | M52_T05 | RevisionMatches | |
| BackgroundHeld | ServerReserveHeld | M52_T05 | RevisionMatches | |
| BackgroundHeld | FreshServerEvidence | M52_T06 | RevisionMatches | |
| ServerReserveHeld | BackgroundHeld | M52_T07 | RevisionMatches | |
| ServerReserveHeld | FreshServerEvidence | M52_T08 | RevisionMatches | |
| FreshServerEvidence | ExpiredEvidence | M52_T09 | RevisionMatches | |
| BackgroundHeld | ExpiredEvidence | M52_T09 | RevisionMatches | |
| ServerReserveHeld | ExpiredEvidence | M52_T09 | RevisionMatches | |
| ExpiredEvidence | FallbackActive | M52_T10 | RevisionMatches | |
| NoEvidence | ServerBackoff | M52_T11 | RevisionMatches | |
| FallbackActive | ServerBackoff | M52_T11 | RevisionMatches | |
| FreshServerEvidence | ServerBackoff | M52_T11 | RevisionMatches | |
| BackgroundHeld | ServerBackoff | M52_T11 | RevisionMatches | |
| ServerReserveHeld | ServerBackoff | M52_T11 | RevisionMatches | |
| ExpiredEvidence | ServerBackoff | M52_T11 | RevisionMatches | |
| EvidenceInvalid | ServerBackoff | M52_T11 | RevisionMatches | |
| ServerBackoff | ServerBackoff | M52_T12 | RevisionMatches | |
| ServerBackoff | NoEvidence | M52_T13 | RevisionMatches | |
| NoEvidence | NoEvidence | M52_T14 | RevisionMatches | |
| FallbackActive | NoEvidence | M52_T14 | RevisionMatches | |
| FreshServerEvidence | NoEvidence | M52_T14 | RevisionMatches | |
| BackgroundHeld | NoEvidence | M52_T14 | RevisionMatches | |
| ServerReserveHeld | NoEvidence | M52_T14 | RevisionMatches | |
| ExpiredEvidence | NoEvidence | M52_T14 | RevisionMatches | |
| EvidenceInvalid | NoEvidence | M52_T14 | RevisionMatches | |
| FallbackActive | FallbackActive | M52_T15 | RevisionMatches | |
| EvidenceInvalid | NoEvidence | M52_T16 | RevisionMatches | |
| NoEvidence | NoEvidence | M52_T17 | RevisionMatches | |
| FallbackActive | FallbackActive | M52_T17 | RevisionMatches | |
| FreshServerEvidence | FreshServerEvidence | M52_T17 | RevisionMatches | |
| BackgroundHeld | BackgroundHeld | M52_T17 | RevisionMatches | |
| ServerReserveHeld | ServerReserveHeld | M52_T17 | RevisionMatches | |
| ExpiredEvidence | ExpiredEvidence | M52_T17 | RevisionMatches | |
| ServerBackoff | ServerBackoff | M52_T17 | RevisionMatches | |
| EvidenceInvalid | EvidenceInvalid | M52_T17 | RevisionMatches | |
| NoEvidence | NoEvidence | M52_T18 | RevisionMatches | |
| FallbackActive | FallbackActive | M52_T18 | RevisionMatches | |
| FreshServerEvidence | FreshServerEvidence | M52_T18 | RevisionMatches | |
| BackgroundHeld | BackgroundHeld | M52_T18 | RevisionMatches | |
| ServerReserveHeld | ServerReserveHeld | M52_T18 | RevisionMatches | |
| ExpiredEvidence | ExpiredEvidence | M52_T18 | RevisionMatches | |
| ServerBackoff | ServerBackoff | M52_T18 | RevisionMatches | |
| EvidenceInvalid | EvidenceInvalid | M52_T18 | RevisionMatches | |
| NoEvidence | NoEvidence | M52_T19 | RevisionMatches | |
| FallbackActive | FallbackActive | M52_T19 | RevisionMatches | |
| FreshServerEvidence | FreshServerEvidence | M52_T19 | RevisionMatches | |
| BackgroundHeld | BackgroundHeld | M52_T19 | RevisionMatches | |
| ServerReserveHeld | ServerReserveHeld | M52_T19 | RevisionMatches | |
| ExpiredEvidence | ExpiredEvidence | M52_T19 | RevisionMatches | |
| ServerBackoff | ServerBackoff | M52_T19 | RevisionMatches | |
| EvidenceInvalid | EvidenceInvalid | M52_T19 | RevisionMatches | |

## Representation and assessment limits

Installed state_machine is the interim artifact type; no unpublished machine schema is invented. Each operation preserves a source row and its exact guard/actor/event/effects. Typed rows expand its alternative states. Convert these stable IDs when the reviewed machine extension is published. Structural validation is not semantic guard completeness. Installed StateMachine permits at most one emitted declaration per typed edge; its Emits projection is intentionally empty, with complete outgoing emissions preserved on each operation and detailed decision row until conversion. M57's schedule and run remain distinct records even though its source diagram projects their phases.

[EVIDENCE-CHECKS](../contracts/EVIDENCE-CHECKS.md) records actual structural/FSL results and limitations. Independent review is root-owned and pending; this document authorizes no implementation or live run.

## Open points

Unresolved OWNER policy, approved common-contract publication, provider semantic qualification and machine-type conversion named above remain explicit blockers of the affected rows. Obtain evidence from the named authority; retain safe refusal meanwhile. T1's grouped operation inventory must be expanded to exact enabled variants during implementation, with no undeclared external operations admitted.

## Did I fully develop this?

Authored 19 decision rows, 8 states and 61 typed edges. Existing-contract design is complete enough for review; unresolved authority/source points above, machine-type conversion and independent assessment remain shortfalls. No approval or implementation is claimed.
