---
id: M01
title: "M01 Work intake"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E010
  - type: consumes
    target: ix://agent-ix/ix-board/E011
  - type: consumes
    target: ix://agent-ix/ix-board/E012
  - type: consumes
    target: ix://agent-ix/ix-board/E013
  - type: consumes
    target: ix://agent-ix/ix-board/E014
  - type: consumes
    target: ix://agent-ix/ix-board/E026
  - type: consumes
    target: ix://agent-ix/ix-board/E320
  - type: consumes
    target: ix://agent-ix/ix-board/E321
  - type: raises
    target: ix://agent-ix/ix-board/E500
operating_contract:
  owner: ix://agent-ix/ix-board/board-planning
  subject: ix://agent-ix/ix-board/intake-identity
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Proposed
  terminal_states: [Folded, Duplicate, Declined, Planned]
  actors:
    - id: planner
      authority: ix://agent-ix/ix-board/M01-planner
    - id: requester
      authority: ix://agent-ix/ix-board/M01-requester
    - id: board_clock
      authority: ix://agent-ix/ix-board/M01-board-clock
    - id: planner_or_owner
      authority: ix://agent-ix/ix-board/M01-planner-or-owner
    - id: provider_adapter
      authority: ix://agent-ix/ix-board/M01-provider-adapter
  transitions:
    - id: M01-T03
      operation: m01_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E011
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T03-effect]
      emitted_events: []
    - id: M01-T04
      operation: m01_t04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E320
      actor: requester
      permitted_effects: []
      emitted_events: []
    - id: M01-T05
      operation: m01_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E321
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M01-T06
      operation: m01_t06
      guard_mode: clause
      event: ix://agent-ix/ix-board/E014
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T06-effect]
      emitted_events: []
    - id: M01-T07
      operation: m01_t07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E014
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T07-effect]
      emitted_events: []
    - id: M01-T08
      operation: m01_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E014
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T08-effect]
      emitted_events: []
    - id: M01-T09
      operation: m01_t09
      guard_mode: clause
      event: ix://agent-ix/ix-board/E013
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T09-effect]
      emitted_events: []
    - id: M01-T10
      operation: m01_t10
      guard_mode: clause
      event: ix://agent-ix/ix-board/E012
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T10-effect]
      emitted_events: []
    - id: M01-T12
      operation: m01_t12
      guard_mode: clause
      event: ix://agent-ix/ix-board/E026
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M01-T13
      operation: m01_t13
      guard_mode: clause
      event: ix://agent-ix/ix-board/E013
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M01-T13-effect]
      emitted_events: []
    - id: M01-T14
      operation: m01_t14
      guard_mode: clause
      event: ix://agent-ix/ix-board/E014
      actor: planner_or_owner
      permitted_effects: [ix://agent-ix/ix-board/M01-T14-effect]
      emitted_events: []
    - id: M01-T15-01
      operation: m01_t15_01
      guard_mode: clause
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      permitted_effects: []
      emitted_events: []
    - id: M01-T15-02
      operation: m01_t15_02
      guard_mode: clause
      event: ix://agent-ix/dev-team/E008
      actor: provider_adapter
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: M01Guard03
      evidence:
        - fact: ix://agent-ix/ix-board/E011
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T03-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard04
      evidence:
        - fact: ix://agent-ix/ix-board/E320
          authority: ix://agent-ix/ix-board/M01-requester
          freshness_rule: ix://agent-ix/ix-board/M01-T04-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard05
      evidence:
        - fact: ix://agent-ix/ix-board/E321
          authority: ix://agent-ix/ix-board/M01-board-clock
          freshness_rule: ix://agent-ix/ix-board/M01-T05-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard06
      evidence:
        - fact: ix://agent-ix/ix-board/E014
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T06-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard07
      evidence:
        - fact: ix://agent-ix/ix-board/E014
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T07-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard08
      evidence:
        - fact: ix://agent-ix/ix-board/E014
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T08-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard09
      evidence:
        - fact: ix://agent-ix/ix-board/E013
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T09-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard10
      evidence:
        - fact: ix://agent-ix/ix-board/E012
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T10-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard12
      evidence:
        - fact: ix://agent-ix/ix-board/E026
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T12-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard13
      evidence:
        - fact: ix://agent-ix/ix-board/E013
          authority: ix://agent-ix/ix-board/M01-planner
          freshness_rule: ix://agent-ix/ix-board/M01-T13-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard14
      evidence:
        - fact: ix://agent-ix/ix-board/E014
          authority: ix://agent-ix/ix-board/M01-planner-or-owner
          freshness_rule: ix://agent-ix/ix-board/M01-T14-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard15Branch1
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/M01-provider-adapter
          freshness_rule: ix://agent-ix/ix-board/M01-T15-01-evidence
      on_unknown: wait-for-evidence
    - clause: M01Guard15Branch2
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/ix-board/M01-provider-adapter
          freshness_rule: ix://agent-ix/ix-board/M01-T15-02-evidence
      on_unknown: wait-for-evidence
  clocks:
    - id: clarification
      authority: ix://agent-ix/ix-board/M01-deadline-owner
      starts_on: ix://agent-ix/ix-board/E011
      expires_as: ix://agent-ix/ix-board/E321
      duration_rule: ix://agent-ix/ix-board/M01-clock-clarification
      cancel_on: [ix://agent-ix/ix-board/E320]
---
# [M01] Work intake

Design ticket SWM-1554. Board owner `board-planning` governs `intake-identity`.
The operating contract for this machine is pinned to FR-020 at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. Numbered event references follow the FR-1546 canonical owner index. Event resolution requires the owning repository's typed event definition. Owner codec bindings remain required before enforcement. Neither this candidate nor tracker prose is a live rule source.

## Responsibility and boundaries

The owner verifies exact subject, revision, event, actor and receipts before selecting and committing a transition. Adjacent responsibilities belong to M02, M03, M04, M06, M14, M16, M17, M31, M50 and M69. Keep producer facts, Board decisions, protected intent, provider readback and durable process moves distinct. The owner records a verified provider effect even when case authority cannot be established. No action is authorized by deduplication, deadline passage, ticket prose, a conflicting observation or a guard lookup failure.

M01 also owns the [original advisory classification record and E500 outbox](M01-IntakeClassification.md) issued by its intake controller for an authenticated Planner/tooling lead. It retains exact original E010/request/revision, classifier authority and ordered bounded-search source/coverage evidence, and publishes/replays one original occurrence. This record is outside the lifecycle transition selector: real/fold/duplicate/cancel advice creates no intake, tracker/plan/M69 record, disposition or transition permission. No direct E500 consumes edge or transition is added. Missing/incomplete searches cannot imply real; unknown identity, scope, coverage, original readback or codec stays unqualified. D-112 leaves M69 starting at Planned. The matching shared-catalogue publication remains unresolved until the peer owner's exact receipt exists.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Proposed: verified creation
    Proposed --> Clarifying: E011
    Clarifying --> Proposed: E320
    Clarifying --> Declined: E014
    Proposed --> Duplicate: E014
    Proposed --> Declined: E014
    Proposed --> Folded: E013
    Proposed --> Accepted: E012
    Accepted --> Planned: E026
    Accepted --> Folded: E013
    Accepted --> Declined: E014
    Folded --> [*]
    Duplicate --> [*]
    Declined --> [*]
    Planned --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| subject_revision | Integer | 1..1 | min: 0 |
| m01_t03_verified | Boolean | 0..1 |  |
| m01_t04_verified | Boolean | 0..1 |  |
| m01_t05_verified | Boolean | 0..1 |  |
| m01_t06_verified | Boolean | 0..1 |  |
| m01_t07_verified | Boolean | 0..1 |  |
| m01_t08_verified | Boolean | 0..1 |  |
| m01_t09_verified | Boolean | 0..1 |  |
| m01_t10_verified | Boolean | 0..1 |  |
| m01_t10_ticket_readback_verified | Boolean | 0..1 | |
| m01_t12_verified | Boolean | 0..1 |  |
| m01_t13_verified | Boolean | 0..1 |  |
| m01_t14_verified | Boolean | 0..1 |  |
| m01_t15_01_verified | Boolean | 0..1 |  |
| m01_t15_02_verified | Boolean | 0..1 |  |

An optional projected guard field is present only after the named owner has normalized the entire branch condition against one exact immutable evidence snapshot. Verified false and absence remain distinct. A field is never a caller-supplied permission. If required evidence is missing, stale or contradictory, the FR-020 selector evaluates the guard as unknown before checking its Boolean projection.

## Invariants

### M01Guard03

G01-planner; this intake and one exact authorized question and requestor route.

```filament
self.m01_t03_verified = true
```

### M01Guard04

G01-requester and the original clarification id and intake revision match.

```filament
self.m01_t04_verified = true
```

### M01Guard05

This current outstanding clarification and its named clock expiry are verified.

```filament
self.m01_t05_verified = true
```

### M01Guard06

G01-planner and G01-reason; E014 has disposition declined and `duplicate_of` is absent.

```filament
self.m01_t06_verified = true
```

### M01Guard07

G01-planner and G01-existing-checked; E014 has disposition duplicate and names the verified original request or independently resolved existing work with its resolver evidence.

```filament
self.m01_t07_verified = true
```

### M01Guard08

G01-planner and G01-reason; E014 has disposition declined and `duplicate_of` is absent.

```filament
self.m01_t08_verified = true
```

### M01Guard09

G01-planner, G01-destination-open.

```filament
self.m01_t09_verified = true
```

### M01Guard10

G01-planner, G01-scope, G01-existing-checked, G01-acceptance and G01-project qualify selecting the exact tracker creation or binding attempt before it is dispatched.

```filament
self.m01_t10_verified = true
```

### M01TicketReadbackVerified

The tracker independently reads back the exact retained ticket binding for the original creation or binding intent, request and applicable revision. This is a post-dispatch commit barrier. Missing or ambiguous readback leaves the case Proposed with the same unresolved intent.

```filament
self.m01_t10_ticket_readback_verified = true
```

### M01Guard12

G01-ticket-readback and G01-delivery; current published plan membership resolves the exact intake ticket, its explicit delivers and needs sets, and the typed dependency edges recorded against that revision.

The M01 owner retains the original Planned disposition against the exact WorkRequest, accepted linkage revision and original E026. The comparison includes the original E012 and tracker binding, exact case, current governing M04 commit and PlanItem, and explicit delivery and dependency declarations. An explicitly empty declaration qualifies when the original M04 publication records it. M69 reads this disposition and the governing membership independently. Rework may qualify a new accepted linkage revision on the same WorkRequest from its original protected planner decision and verified ticket binding, retaining the first intake and prior Planned dispositions. Only a qualified T12 for that new linkage supplies its current Planned receipt.

```filament
self.m01_t12_verified = true
```

### M01Guard13

G01-planner and G01-destination-open; no committed plan membership; exact tracker fold/disposition readback.

```filament
self.m01_t13_verified = true
```

### M01Guard14

G01-reason and verified owner or delegated planner authority; no committed plan membership. E014 has disposition declined and `duplicate_of` is absent.

```filament
self.m01_t14_verified = true
```

### M01Guard15Branch1

Exact admitted event, authenticated source and current binding.

```filament
self.m01_t15_01_verified = true
```

### M01Guard15Branch2

Exact admitted event, authenticated source and current binding.

```filament
self.m01_t15_02_verified = true
```

## Operations

### m01_t03

M01-T03 consumes E011 and conditionally records Clarifying under the declared Board authority.

Pre: M01Guard03

### m01_t04

M01-T04 consumes E320 and conditionally records Proposed under the declared Board authority.

Pre: M01Guard04

### m01_t05

M01-T05 consumes E321 and conditionally records Clarifying under the declared Board authority.

Pre: M01Guard05

### m01_t06

M01-T06 consumes E014 and conditionally records Declined under the declared Board authority.

Pre: M01Guard06

### m01_t07

M01-T07 consumes E014 and conditionally records Duplicate under the declared Board authority.

Pre: M01Guard07

### m01_t08

M01-T08 consumes E014 and conditionally records Declined under the declared Board authority.

Pre: M01Guard08

### m01_t09

M01-T09 consumes E013 and conditionally records Folded under the declared Board authority.

Pre: M01Guard09

### m01_t10

M01-T10 consumes E012 and conditionally records Accepted under the declared Board authority.

Pre: M01Guard10

Post: M01TicketReadbackVerified

### m01_t12

M01-T12 consumes E026 and conditionally records Planned under the declared Board authority.

Pre: M01Guard12

### m01_t13

M01-T13 consumes E013 and conditionally records Folded under the declared Board authority.

Pre: M01Guard13

### m01_t14

M01-T14 consumes E014 and conditionally records Declined under the declared Board authority.

Pre: M01Guard14

### m01_t15_01

M01-T15-01 consumes E008 and conditionally records Proposed under the declared Board authority.

Pre: M01Guard15Branch1

### m01_t15_02

M01-T15-02 consumes E008 and conditionally records Accepted under the declared Board authority.

Pre: M01Guard15Branch2

## States

| State | Description |
| --- | --- |
| Proposed | Board has recorded an authenticated proposal. |
| Clarifying | A named question awaits the requester or planner disposition. |
| Accepted | The selected ticket has been created or bound and independently read back. |
| Folded | The intake has been incorporated into a named existing open item. |
| Duplicate | The intake has been linked to the named item that already represents it. |
| Declined | The owner or planner has recorded a final refusal with reasons. |
| Planned | The same verified ticket belongs to an owning plan revision. |

## Transitions

| From | To | Trigger | Guard | Emits |
| --- | --- | --- | --- | --- |
| Proposed | Clarifying | m01_t03 | M01Guard03 |  |
| Clarifying | Proposed | m01_t04 | M01Guard04 |  |
| Clarifying | Clarifying | m01_t05 | M01Guard05 |  |
| Clarifying | Declined | m01_t06 | M01Guard06 |  |
| Proposed | Duplicate | m01_t07 | M01Guard07 |  |
| Proposed | Declined | m01_t08 | M01Guard08 |  |
| Proposed | Folded | m01_t09 | M01Guard09 |  |
| Proposed | Accepted | m01_t10 | M01Guard10 |  |
| Accepted | Planned | m01_t12 | M01Guard12 |  |
| Accepted | Folded | m01_t13 | M01Guard13 |  |
| Accepted | Declined | m01_t14 | M01Guard14 |  |
| Proposed | Proposed | m01_t15_01 | M01Guard15Branch1 |  |
| Accepted | Accepted | m01_t15_02 | M01Guard15Branch2 |  |

## Operating row ledger

| Row | From | Recorded event | Actor role | Guard and qualified evidence | To | Permitted effect or recorded observation | Event disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M01-T03 | Proposed | E011 `work.clarification_requested` | Planner | `M01Guard03`. G01-planner; this intake and one exact authorized question and requestor route | Clarifying | Send the exact clarification through the Relay M17 route; track original effect readback and arm the clock only after a verified dispatch. | E093 from Relay when it verifies dispatch, never from M01. |
| M01-T04 | Clarifying | E320 `work.clarified` | Requester | `M01Guard04`. G01-requester and the original clarification id and intake revision match | Proposed | Record the answer and cancel the named clarification clock. | None. |
| M01-T05 | Clarifying | E321 `work.clarification_expired` | Board clock | `M01Guard05`. This current outstanding clarification and its named clock expiry are verified | Clarifying | Record expiry and ask M14 to track a planner disposition obligation. Preserve the intake. | E084 only from its owning deadline/observation source, scoped to the exact obligation. |
| M01-T06 | Clarifying | E014 `work.disposed` | Planner | `M01Guard06`. G01-planner and G01-reason. Declined requires an absent `duplicate_of`. | Declined | notify requester | E093 from Relay after verified notification dispatch. |
| M01-T07 | Proposed | E014 `work.disposed` | Planner | `M01Guard07`. G01-planner and G01-existing-checked. Duplicate requires the exact verified original request or independently resolved existing work and its resolver evidence. | Duplicate | link to the existing item; notify requester | E093 from Relay after verified notification dispatch. |
| M01-T08 | Proposed | E014 `work.disposed` | Planner | `M01Guard08`. G01-planner and G01-reason. Declined requires an absent `duplicate_of`. | Declined | notify requester | E093 from Relay after verified notification dispatch. |
| M01-T09 | Proposed | E013 `work.folded` | Planner | `M01Guard09`. G01-planner, G01-destination-open | Folded | add the request to the destination ticket | None. |
| M01-T10 | Proposed | E012 `work.accepted` | Planner | `M01Guard10`. G01-planner, G01-scope, G01-existing-checked, G01-acceptance and G01-project. Ticket readback is a postcondition | Accepted | Reserve a single exact protected tracker creation or binding intent through M31; perform with the original key only after permission, then retain the verified ticket receipt. | E012 carries a ticket only when acceptance includes verified ticket readback. Request exact M06 case bootstrap after protected Linear readback. The Board case controller commits and issues E330, with E012 as the intake origin. |
| M01-T12 | Accepted | E026 `plan.item_added` | Planner | `M01Guard12`. G01-ticket-readback; current published plan membership resolves the exact intake ticket, and G01-delivery is verified | Planned | none | None. |
| M01-T13 | Accepted | E013 `work.folded` | Planner | `M01Guard13`. G01-planner and G01-destination-open; no committed plan membership; exact tracker fold/disposition readback | Folded | Complete the exact intake-created ticket disposition through M31 before committing Folded. | None. |
| M01-T14 | Accepted | E014 `work.disposed` | Planner or owner | `M01Guard14`. G01-reason and verified owner or delegated planner authority. No committed plan membership. Declined requires an absent `duplicate_of`. | Declined | Complete the allowed tracker cancellation via M31, and reconcile any existing M06 case; retain the cancellation readback. | E048 is the authorized M06 cancellation, where a case already exists. |
| M01-T15-01 | Proposed | E008 `effect.uncertain` | Provider adapter | `M01Guard15Branch1`. Exact admitted event, authenticated source and current binding. | Proposed | Reconcile the original protected operation through M31. No new create is permitted. See T10 before committing Accepted. | Report divergence to E211 only through its owner. |
| M01-T15-02 | Accepted | E008 `effect.uncertain` | Provider adapter | `M01Guard15Branch2`. Exact admitted event, authenticated source and current binding. | Accepted | Reconcile the original protected operation through M31. No new create is permitted. See T10 before committing Accepted. | Report divergence to E211 only through its owner. |

Provider operations listed here are routed through the exact owning adapter. An operation that needs protected authority reserves it, dispatches once or reconciles the original, and verifies the provider readback before committing; the row description never bypasses that check. For a source row with several alternatives, the named event discriminator and verified current predicates identify one branch. Resolve bare event names to their issuer-qualified catalogue identities before comparison.

## Creation, refusal and recovery

| Draft row | Boundary | Basis |
| --- | --- | --- |
| M01-T01 | Creation or pre-creation refusal | E010 creates Proposed only after an authenticated requester and stable intake identity are verified. An identical request reuses the original intake record. |
| M01-T02 | Creation or pre-creation refusal | Verified failure to identify the requester produces a typed refusal before bootstrap. Missing identity evidence remains unknown. |

| Diagnostic row | State | Input | Disposition |
| --- | --- | --- | --- |
| M01-T11 | Proposed | E012 | A verified false acceptance guard records its refusal. It selects no protected effect. |
| M01-T90 | Any recorded state | replayed issuer-qualified event | The same recorded result is returned. Replays carry the original event identity and never repeat a provider action. |
| M01-T91 | Any recorded state | event scoped to a stale revision or generation | Refuse this move with current evidence identity. Retain state, custody and original receipts. |
| M01-T92 | Any applicable candidate | guard input unavailable, stale, contradictory or wrong authority | Return unknown naming the missing or conflicting facts. Publish a diagnostic record only; a separate authorized move can later route an obligation. |

A verified impossible alternative is a diagnostic outcome. An unknown prerequisite stays unknown. Exact ineffective readback, lost receipts, crash, stale lease, cancelled requests and competing claims are reconciled against the original attempt via M31 and the subject owner. An event without a declared applicable row gives a no-effect refusal. No terminal state admits a new protected execution move; a terminal diagnostic can still retain separately attributed evidence.

## Guard evidence register

| Guard input | Verified condition | Evidence and authority | Unknown or refusal disposition in source |
| --- | --- | --- | --- |
| G01-requester | The event's producer identity is a known person or a registered lead | Relay registration (M16) or operator identity | refuse |
| G01-planner | The actor holds the planner role for the target program | Program record (M03) | refuse |
| G01-scope | The request falls inside a named program's scope | Program scope revision (M03) | no move, T92 |
| G01-existing-checked | A search for existing tickets ran and its result is attached | Board tracker reading (M50) with coverage | no move, T92 |
| G01-acceptance | At least one acceptance condition is written | Intake record | false |
| G01-project | The Linear project and owning team are named and exist | Tracker reading | no move, T92 |
| G01-destination-open | The fold destination ticket exists and is not Closed or Cancelled | M06 state of the destination | no move, T92 |
| G01-reason | A reason is recorded | Intake record | false |
| G01-delivery | The exact ticket in the published plan has explicit `delivers` and `needs` sets, each valid under FR-097. An empty set is recorded explicitly. Ticket prose and intake text are not prerequisite evidence. | M04 owner readback bound to E026, program, exact ticket and plan revision | unknown on missing or conflicting evidence, no move |
| G01-ticket-readback | The ticket id on the plan item equals the ticket bound at T10 and was read back | Tracker reading | no move, T92 |

The source descriptions of false or refusal apply only when the named authority verifies the negative. A missing fact remains unknown and returns its expected source and owner. Current subject revision, actor binding, event producer and receipt identity apply to all conditions.

## Clock ownership

| Clock | Start | Expiry | Cancellation anchor | Operating rule and status |
| --- | --- | --- | --- | --- |
| clarification | E011 | E321 | E320 | Declare `clarification_due_time` with no value or default under D-016. Once the owner sets it before implementation, Board's authorized elapsed clock measures it from verified dispatch per request and revision. A missing value leaves expiry unknown. Current question and deadline ID must match. A reply, terminal disposition or reissue cancels only the old clock. Expiry creates a planner obligation rather than a decision. |

## Payload and producer bindings

| Draft event reference | Publisher | Subject | Envelope coordinates | Logical payload fields (draft schema) |
| --- | --- | --- | --- | --- |
| E008 `effect.uncertain` | Provider adapter | `effect_intent` | C? A? I | `intent:EffectIntent`, `boundary:FailureBoundary`, `last_known_result:Outcome?` |
| E010 `work.proposed` | Owner, requester or reporting lead | `work_request` | — | `request:WorkRequest`, `origin:SourceIdentity`, `scope:ScopeRef` |
| E011 `work.clarification_requested` | Planner | `work_request` | — | `request:WorkRequest`, `missing_information:ClarificationQuestion[]` |
| E012 `work.accepted` | Planner | `work_request` | — | `request:WorkRequest`, `ticket:Ticket?`, `acceptance:DecisionRef`. A ticket reference requires verified readback. |
| E013 `work.folded` | Planner | `work_request` | — | `request:WorkRequest`, `destination_ticket:Ticket` |
| E014 `work.disposed` | Planner | `work_request` | — | `request:WorkRequest`, `outcome:enum(duplicate,declined)`, `reason:Reason`, `duplicate_of:Choice(request:WorkRequest,resolved:VerifiedDuplicateTarget)?`. The exact verified target is required only for duplicate. |
| E026 `plan.item_added` | Planner | `plan` | — | `ticket:Ticket`, `scope:ScopeRef`, `specification:SpecRef`, `order:Ordinal` |
| E320 `work.clarified` | Requester | `work_request` | — | `request:WorkRequest`, `answer:ClarificationAnswer` |
| E321 `work.clarification_expired` | Board clock | `work_request` | — | `request:WorkRequest`, `due_at:Instant`, `deadline:DeadlineRef` |

These are logical fields and requiredness from the current catalogue draft. Decode by the owning versioned adapter, then verify identity, producer and scope. Unapproved field proposals, producer/consumer conflicts or failed cross-joins hold the affected row. Provider receipts and derived Board process events preserve separate issuer-qualified IDs.

## Case invariants and implementation boundary

one intake identity has at most one ticket. A terminal intake never changes. Folded and Duplicate always name another item. Accepted without a readback ticket cannot reach Planned.

| Existing entry point or mechanism | Design disposition |
| --- | --- |
| `src/problem_report.rs` and `spec/functional/FR-068-problem-report.md` | Keep verified file/link and report ledger mechanisms as attributed observations feeding M69 and T01/T07/T10. Route filing through M31 when selected as a protected intake move. |
| dev-team `ticket-triage`, `feature-request`, `feature-feedback` | Keep human input collection as original advisory evidence. REAL, FOLD, DUPLICATE and CANCEL may inform the separately guarded T10, T09, T07 and T08 decisions; no label authorizes those transitions or their provider effects. |
| Tracker dedup readback | Existing filing may combine finding and creation in one invocation. The future boundary preserves exact provider facts and removes permission inferred solely from invocation success. |

Changes are specification-only. Deletion candidates require later mapped implementation and conformance checks. Trustee scope, authority and lifecycle rules live with the owning repositories.

The focused [original owner-join evidence](../../formal/Evidence-owner-join-checks.md) exercises advisory issuance, exact replay/conflict, missing/foreign search/request evidence and rejection of real-as-acceptance. It does not qualify an installed producer.

## Reachability and exit coverage

| State | Path from verified creation | At least one source row with distinct target |
| --- | --- | --- |
| Proposed | Initial state after exact creation | M01-T03 |
| Clarifying | M01-T03 | M01-T04 |
| Accepted | M01-T10 | M01-T12 |
| Folded | M01-T09 | Terminal |
| Duplicate | M01-T07 | Terminal |
| Declined | M01-T08 | Terminal |
| Planned | M01-T10 → M01-T12 | Terminal |

Breadth-first enumeration of the normalized transition graph reaches 7 of 7 declared states. Every nonterminal state has a declared route to a distinct state under its recorded guard conditions. This proves structural graph coverage only. Provider availability, cross-machine progress, configured clocks and qualified receipt bindings are separate obligations.

## Draft row trace

| Source row | Declared disposition | Reason |
| --- | --- | --- |
| M01-T01 | Creation boundary | E010 creates Proposed only after an authenticated requester and stable intake identity are verified. An identical request reuses the original intake record. |
| M01-T02 | Creation boundary | Verified failure to identify the requester produces a typed refusal before bootstrap. Missing identity evidence remains unknown. |
| M01-T03 | M01-T03 | Retained as a typed, guarded operation. |
| M01-T04 | M01-T04 | Retained as a typed, guarded operation. |
| M01-T05 | M01-T05 | Retained as a typed, guarded operation. |
| M01-T06 | M01-T06 | Retained as a typed, guarded operation. |
| M01-T07 | M01-T07 | Retained as a typed, guarded operation. |
| M01-T08 | M01-T08 | Retained as a typed, guarded operation. |
| M01-T09 | M01-T09 | Retained as a typed, guarded operation. |
| M01-T10 | M01-T10 | Retained as a typed, guarded operation. |
| M01-T11 | Diagnostic only | A verified false acceptance guard records its refusal. It selects no protected effect. |
| M01-T12 | M01-T12 | Retained as a typed, guarded operation. |
| M01-T13 | M01-T13 | Retained as a typed, guarded operation. |
| M01-T14 | M01-T14 | Retained as a typed, guarded operation. |
| M01-T15 | M01-T15-01, M01-T15-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |

## Proposed decisions and remaining joins

| Proposal | Issue | Disposition and rationale |
| --- | --- | --- |
| M01-01 | Shared intake identity | D-015 uses one Board-issued intake identity space for owner, delegated requester and M69 tool reports. Preserve authenticated origin and submission identity in E010; correlate same source request on replay. A creator never gains authority from free-form tracker text. |
| M01-02 | Clarification deadline | D-016 leaves `clarification_due_time` unset until the owner supplies it before implementation. A missing value cannot authorize an expiry. No runtime rule reads an earlier knowledge-base narrative. |
| M01-03 | Ticket and case ownership | Commit Accepted only after exact tracker ticket readback and attach one ticket to the intake. The Board case controller may create the single ticket case with an intake origin after that verified readback. Otherwise M04 membership can qualify a plan-origin case only when the same protected case-store comparison proves no intake-origin case was committed. Either path binds the exact Linear ticket, preserves the winning original origin, and issues E330 after commit. Plan placement is still required for Ready. M01 routes E093, E330 and E048 to their fact owners. |
| M01-04 | Pre-commit uncertainty | T15 observes an original unresolved intent even before T10 can commit; reconcile it in Proposed. If replay after a committed acceptance has the same intent, reconcile in Accepted without issuing another create. |

Confirm whether E010 `origin` can carry the M69 producer correlation without a separate registered kind and confirm ownership of the E321 draft codec with SWM-1546. Keep the affected E010 and E321 provider rows held pending those bindings.

## Verification status

The structural check covers 7 states and 13 typed operating alternatives. The ticket records the independent design assessment. The owner still needs to decide the clarification deadline.
