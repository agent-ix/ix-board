---
id: M04
title: "M04 Plan and dependency order"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board-events/E001
  - type: consumes
    target: ix://agent-ix/ix-board-events/E026
  - type: consumes
    target: ix://agent-ix/ix-board-events/E027
  - type: consumes
    target: ix://agent-ix/ix-board-events/E028
  - type: consumes
    target: ix://agent-ix/ix-board-events/E029
  - type: consumes
    target: ix://agent-ix/ix-board-events/E030
  - type: consumes
    target: ix://agent-ix/ix-board-events/E031
  - type: consumes
    target: ix://agent-ix/ix-board-events/E048
  - type: consumes
    target: ix://agent-ix/ix-board-events/E085
  - type: consumes
    target: ix://agent-ix/ix-board-events/E205
  - type: consumes
    target: ix://agent-ix/ix-board-events/E325
  - type: consumes
    target: ix://agent-ix/ix-board-events/E326
  - type: consumes
    target: ix://agent-ix/ix-board-events/E327
  - type: raises
    target: ix://agent-ix/ix-board-events/E038
  - type: raises
    target: ix://agent-ix/ix-board-events/E326
  - type: raises
    target: ix://agent-ix/ix-board-events/E329
operating_contract:
  owner: ix://agent-ix/ix-board/board-planning-controller
  subject: ix://agent-ix/ix-board/plan-revision
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "2e72f7cbee97e5135a7c0db2da60fccd33b204ea"
  initial_state: Draft
  terminal_states: [Satisfied, Superseded, Cancelled]
  actors:
    - id: board_plan_projection_reader
      authority: ix://agent-ix/ix-board/M04-board-plan-projection-reader
    - id: planner
      authority: ix://agent-ix/ix-board/M04-planner
    - id: board_planning_controller
      authority: ix://agent-ix/ix-board/M04-board-planning-controller
    - id: planner_or_authorized_controller
      authority: ix://agent-ix/ix-board/M04-planner-or-authorized-controller
    - id: planner_authorized_controller_or_the_named_release_event
      authority: ix://agent-ix/ix-board/M04-planner-authorized-controller-or-the-named-release-event
    - id: board_clock
      authority: ix://agent-ix/ix-board/M04-board-clock
    - id: linear_adapter
      authority: ix://agent-ix/ix-board/M04-linear-adapter
    - id: authorized_case_owner
      authority: ix://agent-ix/ix-board/M04-authorized-case-owner
  transitions:
    - id: M04-T02
      operation: m04_t02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E026
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T03
      operation: m04_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E027
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T04-01
      operation: m04_t04_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E026
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T04-02
      operation: m04_t04_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E027
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T04-03
      operation: m04_t04_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E028
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T05
      operation: m04_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E325
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M04-T06
      operation: m04_t06
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E325
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M04-T07-01
      operation: m04_t07_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E026
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T07-02
      operation: m04_t07_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E027
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T07-03
      operation: m04_t07_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E028
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T08
      operation: m04_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E029
      actor: board_plan_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M04-T09
      operation: m04_t09
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E030
      actor: planner_or_authorized_controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E329]
    - id: M04-T10
      operation: m04_t10
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E030
      actor: planner_or_authorized_controller
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E329]
    - id: M04-T11-01
      operation: m04_t11_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E030
      actor: planner_authorized_controller_or_the_named_release_event
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038]
    - id: M04-T11-02
      operation: m04_t11_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E030
      actor: planner_authorized_controller_or_the_named_release_event
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038]
    - id: M04-T12
      operation: m04_t12
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E085
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M04-T13-01
      operation: m04_t13_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E031
      actor: board_plan_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M04-T13-02
      operation: m04_t13_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E031
      actor: board_plan_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M04-T14-01
      operation: m04_t14_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E026
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T14-02
      operation: m04_t14_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E027
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T14-03
      operation: m04_t14_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E028
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T15-01
      operation: m04_t15_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E205
      actor: linear_adapter
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038]
    - id: M04-T15-02
      operation: m04_t15_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E048
      actor: authorized_case_owner
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038]
    - id: M04-T16
      operation: m04_t16
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E326
      actor: board_plan_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M04-T17-01
      operation: m04_t17_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E327
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T17-02
      operation: m04_t17_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E327
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T17-03
      operation: m04_t17_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E327
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T18-01
      operation: m04_t18_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E327
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T18-02
      operation: m04_t18_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E327
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M04-T20-01
      operation: m04_t20_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E001
      actor: linear_adapter
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038, ix://agent-ix/ix-board-events/E329]
    - id: M04-T20-02
      operation: m04_t20_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E001
      actor: linear_adapter
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board-events/E038, ix://agent-ix/ix-board-events/E329]
  guards:
    - clause: M04Guard02
      evidence:
        - fact: ix://agent-ix/ix-board-events/E026
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard03
      evidence:
        - fact: ix://agent-ix/ix-board-events/E027
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T03-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard04Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E026
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T04-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard04Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E027
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T04-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard04Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E028
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T04-03-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard05
      evidence:
        - fact: ix://agent-ix/ix-board-events/E325
          authority: ix://agent-ix/ix-board/M04-board-planning-controller
          freshness_rule: ix://agent-ix/ix-board/M04-T05-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard06
      evidence:
        - fact: ix://agent-ix/ix-board-events/E325
          authority: ix://agent-ix/ix-board/M04-board-planning-controller
          freshness_rule: ix://agent-ix/ix-board/M04-T06-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard07Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E026
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T07-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard07Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E027
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T07-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard07Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E028
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T07-03-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard08
      evidence:
        - fact: ix://agent-ix/ix-board-events/E029
          authority: ix://agent-ix/ix-board/M04-board-planning-controller
          freshness_rule: ix://agent-ix/ix-board/M04-T08-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard09
      evidence:
        - fact: ix://agent-ix/ix-board-events/E030
          authority: ix://agent-ix/ix-board/M04-planner-or-authorized-controller
          freshness_rule: ix://agent-ix/ix-board/M04-T09-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard10
      evidence:
        - fact: ix://agent-ix/ix-board-events/E030
          authority: ix://agent-ix/ix-board/M04-planner-or-authorized-controller
          freshness_rule: ix://agent-ix/ix-board/M04-T10-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard11Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E030
          authority: ix://agent-ix/ix-board/M04-planner-authorized-controller-or-the-named-release-event
          freshness_rule: ix://agent-ix/ix-board/M04-T11-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard11Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E030
          authority: ix://agent-ix/ix-board/M04-planner-authorized-controller-or-the-named-release-event
          freshness_rule: ix://agent-ix/ix-board/M04-T11-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard12
      evidence:
        - fact: ix://agent-ix/ix-board-events/E085
          authority: ix://agent-ix/ix-board/M04-board-clock
          freshness_rule: ix://agent-ix/ix-board/M04-T12-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard13Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E031
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T13-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard13Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E031
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T13-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard14Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E026
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T14-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard14Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E027
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T14-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard14Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E028
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T14-03-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard15Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E205
          authority: ix://agent-ix/ix-board/M04-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M04-T15-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard15Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E048
          authority: ix://agent-ix/ix-board/M04-authorized-case-owner
          freshness_rule: ix://agent-ix/ix-board/M04-T15-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard16
      evidence:
        - fact: ix://agent-ix/ix-board-events/E326
          authority: ix://agent-ix/ix-board/M04-board-plan-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M04-T16-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard17Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E327
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T17-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard17Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E327
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T17-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard17Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E327
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T17-03-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard18Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E327
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T18-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard18Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E327
          authority: ix://agent-ix/ix-board/M04-planner
          freshness_rule: ix://agent-ix/ix-board/M04-T18-02-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard20Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E001
          authority: ix://agent-ix/ix-board/M04-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M04-T20-01-evidence
      on_unknown: wait-for-evidence
    - clause: M04Guard20Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E001
          authority: ix://agent-ix/ix-board/M04-linear-adapter
          freshness_rule: ix://agent-ix/ix-board/M04-T20-02-evidence
      on_unknown: wait-for-evidence
  clocks:
    - id: hold_due
      authority: ix://agent-ix/ix-board/M04-deadline-owner
      starts_on: ix://agent-ix/ix-board-events/E030
      expires_as: ix://agent-ix/ix-board-events/E085
      duration_rule: ix://agent-ix/ix-board/M04-clock-hold-due
      cancel_on: [ix://agent-ix/ix-board-events/E030]
---
# [M04] Plan and dependency order

Design ticket SWM-1557. Board owner `board-planning-controller` governs `plan-revision`.
The installed draft SWM-1545 reader validates this state machine against the FR-020 design at `2e72f7cbee97e5135a7c0db2da60fccd33b204ea`. The event audit uses the provisional FR-1546 catalogue in the private Board-events audit namespace. The approved catalogue publication and owner codec bindings replace that namespace before enforcement. Neither this candidate nor tracker prose is a live rule source.

## Responsibility and boundaries

The owner verifies exact subject, revision, event, actor and receipts before selecting and committing a transition. Adjacent responsibilities belong to M02, M03, M05, M06, M08, M14, M43, M44 and M50. Keep producer facts, Board decisions, protected intent, provider readback and durable process moves distinct. The owner records a verified provider effect even when case authority cannot be established. No action is authorized by deduplication, deadline passage, ticket prose, a conflicting observation or a guard lookup failure.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Draft: verified creation
    Draft --> Ordered: E027
    Ordered --> Validated: E325
    Ordered --> Draft: E325
    Validated --> Ordered: E026
    Validated --> Ordered: E027
    Validated --> Ordered: E028
    Validated --> Committed: E029
    Committed --> Held: E030
    Held --> Committed: E030
    Committed --> Superseded: E031
    Held --> Superseded: E031
    Committed --> Satisfied: E326
    Draft --> Cancelled: E327
    Ordered --> Cancelled: E327
    Validated --> Cancelled: E327
    Committed --> Cancelled: E327
    Held --> Cancelled: E327
    Satisfied --> [*]
    Superseded --> [*]
    Cancelled --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| subject_revision | Integer | 1..1 | min: 0 |
| m04_t02_verified | Boolean | 0..1 |  |
| m04_t03_verified | Boolean | 0..1 |  |
| m04_t04_01_verified | Boolean | 0..1 |  |
| m04_t04_02_verified | Boolean | 0..1 |  |
| m04_t04_03_verified | Boolean | 0..1 |  |
| m04_t05_verified | Boolean | 0..1 |  |
| m04_t06_verified | Boolean | 0..1 |  |
| m04_t07_01_verified | Boolean | 0..1 |  |
| m04_t07_02_verified | Boolean | 0..1 |  |
| m04_t07_03_verified | Boolean | 0..1 |  |
| m04_t08_verified | Boolean | 0..1 |  |
| m04_t09_verified | Boolean | 0..1 |  |
| m04_t10_verified | Boolean | 0..1 |  |
| m04_t11_01_verified | Boolean | 0..1 |  |
| m04_t11_02_verified | Boolean | 0..1 |  |
| m04_t12_verified | Boolean | 0..1 |  |
| m04_t13_01_verified | Boolean | 0..1 |  |
| m04_t13_02_verified | Boolean | 0..1 |  |
| m04_t14_01_verified | Boolean | 0..1 |  |
| m04_t14_02_verified | Boolean | 0..1 |  |
| m04_t14_03_verified | Boolean | 0..1 |  |
| m04_t15_01_verified | Boolean | 0..1 |  |
| m04_t15_02_verified | Boolean | 0..1 |  |
| m04_t16_verified | Boolean | 0..1 |  |
| m04_t17_01_verified | Boolean | 0..1 |  |
| m04_t17_02_verified | Boolean | 0..1 |  |
| m04_t17_03_verified | Boolean | 0..1 |  |
| m04_t18_01_verified | Boolean | 0..1 |  |
| m04_t18_02_verified | Boolean | 0..1 |  |
| m04_t20_01_verified | Boolean | 0..1 |  |
| m04_t20_02_verified | Boolean | 0..1 |  |

An optional projected guard field is present only after the named owner has normalized the entire branch condition against one exact immutable evidence snapshot. Verified false and absence remain distinct. A field is never a caller-supplied permission. If required evidence is missing, stale or contradictory, the FR-020 selector evaluates the guard as unknown before checking its Boolean projection.

## Invariants

### M04Guard02

G04-planner and G04-ticket; exact verified ticket, plan revision and program match.

```filament
self.m04_t02_verified = true
```

### M04Guard03

G04-planner, at least one member.

```filament
self.m04_t03_verified = true
```

### M04Guard04Branch1

G04-planner.

```filament
self.m04_t04_01_verified = true
```

### M04Guard04Branch2

G04-planner.

```filament
self.m04_t04_02_verified = true
```

### M04Guard04Branch3

G04-planner.

```filament
self.m04_t04_03_verified = true
```

### M04Guard05

E325 pass plus G04-membership-stable, G04-blockers-valid, G04-layers, G04-no-cycle, G04-layer-owner and G04-verification.

```filament
self.m04_t05_verified = true
```

### M04Guard06

E325 fail with a recorded verified false validation condition for this exact order.

```filament
self.m04_t06_verified = true
```

### M04Guard07Branch1

G04-planner.

```filament
self.m04_t07_01_verified = true
```

### M04Guard07Branch2

G04-planner.

```filament
self.m04_t07_02_verified = true
```

### M04Guard07Branch3

G04-planner.

```filament
self.m04_t07_03_verified = true
```

### M04Guard08

Verify the original recorded E029 identity and exact protected commit receipt. Its recorded source was Validated and its recorded target was Committed.

```filament
self.m04_t08_verified = true
```

### M04Guard09

E030 set, G04-hold-authority, and exact cause, release event and affected membership named.

```filament
self.m04_t09_verified = true
```

### M04Guard10

E030 set an additional nonduplicate hold, same authority/scope checks as T09.

```filament
self.m04_t10_verified = true
```

### M04Guard11Branch1

E030 release, G04-hold-authority, and exact hold and configured release evidence match Another verified hold remains.

```filament
self.m04_t11_01_verified = true
```

### M04Guard11Branch2

E030 release, G04-hold-authority, and exact hold and configured release evidence match No other hold remains.

```filament
self.m04_t11_02_verified = true
```

### M04Guard12

E085 matches the current exact hold and deadline; the hold remains active.

```filament
self.m04_t12_verified = true
```

### M04Guard13Branch1

Verify E031 correlates to the exact durable successor commit and predecessor disposition; a proposed revision cannot qualify. Its recorded source was Committed and its recorded target was Superseded.

```filament
self.m04_t13_01_verified = true
```

### M04Guard13Branch2

Verify E031 correlates to the exact durable successor commit and predecessor disposition; a proposed revision cannot qualify. Its recorded source was Held and its recorded target was Superseded.

```filament
self.m04_t13_02_verified = true
```

### M04Guard14Branch1

Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal.

```filament
self.m04_t14_01_verified = true
```

### M04Guard14Branch2

Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal.

```filament
self.m04_t14_02_verified = true
```

### M04Guard14Branch3

Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal.

```filament
self.m04_t14_03_verified = true
```

### M04Guard15Branch1

Event pins a verified terminal M06 member outcome (a tracker closure alone cannot qualify).

```filament
self.m04_t15_01_verified = true
```

### M04Guard15Branch2

Event pins a verified terminal M06 member outcome (a tracker closure alone cannot qualify).

```filament
self.m04_t15_02_verified = true
```

### M04Guard16

Verify the original durable E326 identity and its owning M04-CommitSatisfaction receipt for the same program and governing plan revision. The receipt binds the exact member outcomes, Committed source and Satisfied result. A current evaluation of G04-all-terminal cannot substitute for that receipt.

```filament
self.m04_t16_verified = true
```

### M04Guard17Branch1

G04-planner, reason.

```filament
self.m04_t17_01_verified = true
```

### M04Guard17Branch2

G04-planner, reason.

```filament
self.m04_t17_02_verified = true
```

### M04Guard17Branch3

G04-planner, reason.

```filament
self.m04_t17_03_verified = true
```

### M04Guard18Branch1

G04-planner and G04-member-disposition for all nonterminal members.

```filament
self.m04_t18_01_verified = true
```

### M04Guard18Branch2

G04-planner and G04-member-disposition for all nonterminal members.

```filament
self.m04_t18_02_verified = true
```

### M04Guard20Branch1

E001 carries an exact attributable tracker blocker set/change for a current plan member.

```filament
self.m04_t20_01_verified = true
```

### M04Guard20Branch2

E001 carries an exact attributable tracker blocker set/change for a current plan member.

```filament
self.m04_t20_02_verified = true
```

## Operations

### m04_t02

M04-T02 consumes E026 and conditionally records Draft under the declared Board authority.

Pre: M04Guard02

### m04_t03

M04-T03 consumes E027 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard03

### m04_t04_01

M04-T04-01 consumes E026 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard04Branch1

### m04_t04_02

M04-T04-02 consumes E027 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard04Branch2

### m04_t04_03

M04-T04-03 consumes E028 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard04Branch3

### m04_t05

M04-T05 consumes E325 and conditionally records Validated under the declared Board authority.

Pre: M04Guard05

### m04_t06

M04-T06 consumes E325 and conditionally records Draft under the declared Board authority.

Pre: M04Guard06

### m04_t07_01

M04-T07-01 consumes E026 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard07Branch1

### m04_t07_02

M04-T07-02 consumes E027 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard07Branch2

### m04_t07_03

M04-T07-03 consumes E028 and conditionally records Ordered under the declared Board authority.

Pre: M04Guard07Branch3

### m04_t08

M04-T08 projects the existing Committed result. Do not write authoritative state or reissue an event or provider operation.

Pre: M04Guard08

### m04_t09

M04-T09 consumes E030 and conditionally records Held under the declared Board authority.

Pre: M04Guard09

### m04_t10

M04-T10 consumes E030 and conditionally records Held under the declared Board authority.

Pre: M04Guard10

### m04_t11_01

M04-T11-01 consumes E030 and conditionally records Held under the declared Board authority.

Pre: M04Guard11Branch1

### m04_t11_02

M04-T11-02 consumes E030 and conditionally records Committed under the declared Board authority.

Pre: M04Guard11Branch2

### m04_t12

M04-T12 consumes E085 and conditionally records Held under the declared Board authority.

Pre: M04Guard12

### m04_t13_01

M04-T13-01 projects the existing Superseded result. Do not write authoritative state or reissue an event or provider operation.

Pre: M04Guard13Branch1

### m04_t13_02

M04-T13-02 projects the existing Superseded result. Do not write authoritative state or reissue an event or provider operation.

Pre: M04Guard13Branch2

### m04_t14_01

M04-T14-01 consumes E026 and conditionally records Committed under the declared Board authority.

Pre: M04Guard14Branch1

### m04_t14_02

M04-T14-02 consumes E027 and conditionally records Committed under the declared Board authority.

Pre: M04Guard14Branch2

### m04_t14_03

M04-T14-03 consumes E028 and conditionally records Committed under the declared Board authority.

Pre: M04Guard14Branch3

### m04_t15_01

M04-T15-01 consumes qualified E205 member evidence and retains Committed. It can route a satisfaction check to M04-CommitSatisfaction.

Pre: M04Guard15Branch1

### m04_t15_02

M04-T15-02 consumes qualified E048 member evidence and retains Committed. It can route a satisfaction check to M04-CommitSatisfaction.

Pre: M04Guard15Branch2

### m04_t16

M04-T16 projects the original durable Satisfied result from E326. It performs no protected write, reevaluation or new publication.

Pre: M04Guard16

### m04_t17_01

M04-T17-01 consumes E327 and conditionally records Cancelled under the declared Board authority.

Pre: M04Guard17Branch1

### m04_t17_02

M04-T17-02 consumes E327 and conditionally records Cancelled under the declared Board authority.

Pre: M04Guard17Branch2

### m04_t17_03

M04-T17-03 consumes E327 and conditionally records Cancelled under the declared Board authority.

Pre: M04Guard17Branch3

### m04_t18_01

M04-T18-01 consumes E327 and conditionally records Cancelled under the declared Board authority.

Pre: M04Guard18Branch1

### m04_t18_02

M04-T18-02 consumes E327 and conditionally records Cancelled under the declared Board authority.

Pre: M04Guard18Branch2

### m04_t20_01

M04-T20-01 consumes E001 and conditionally records Committed under the declared Board authority.

Pre: M04Guard20Branch1

### m04_t20_02

M04-T20-02 consumes E001 and conditionally records Held under the declared Board authority.

Pre: M04Guard20Branch2

## States

| State | Description |
| --- | --- |
| Draft | A non-governing plan revision contains proposed members. |
| Ordered | A non-governing revision has a stable candidate order and constraints. |
| Validated | The exact non-governing candidate has a verified passing validation. |
| Committed | This exact revision governs named membership and eligibility. |
| Held | This governing revision retains work with one or more named eligibility holds. |
| Satisfied | Every member's change terminal outcome has been verified. |
| Superseded | A verified successor revision now governs; prior evidence is retained. |
| Cancelled | The revision and every required member disposition are accounted for. |

## Transitions

| From | To | Trigger | Guard | Emits |
| --- | --- | --- | --- | --- |
| Draft | Draft | m04_t02 | M04Guard02 |  |
| Draft | Ordered | m04_t03 | M04Guard03 |  |
| Ordered | Ordered | m04_t04_01 | M04Guard04Branch1 |  |
| Ordered | Ordered | m04_t04_02 | M04Guard04Branch2 |  |
| Ordered | Ordered | m04_t04_03 | M04Guard04Branch3 |  |
| Ordered | Validated | m04_t05 | M04Guard05 |  |
| Ordered | Draft | m04_t06 | M04Guard06 |  |
| Validated | Ordered | m04_t07_01 | M04Guard07Branch1 |  |
| Validated | Ordered | m04_t07_02 | M04Guard07Branch2 |  |
| Validated | Ordered | m04_t07_03 | M04Guard07Branch3 |  |
| Validated | Committed | m04_t08 | M04Guard08 |  |
| Committed | Held | m04_t09 | M04Guard09 |  |
| Held | Held | m04_t10 | M04Guard10 |  |
| Held | Held | m04_t11_01 | M04Guard11Branch1 |  |
| Held | Committed | m04_t11_02 | M04Guard11Branch2 |  |
| Held | Held | m04_t12 | M04Guard12 |  |
| Committed | Superseded | m04_t13_01 | M04Guard13Branch1 |  |
| Held | Superseded | m04_t13_02 | M04Guard13Branch2 |  |
| Committed | Committed | m04_t14_01 | M04Guard14Branch1 |  |
| Committed | Committed | m04_t14_02 | M04Guard14Branch2 |  |
| Committed | Committed | m04_t14_03 | M04Guard14Branch3 |  |
| Committed | Committed | m04_t15_01 | M04Guard15Branch1 |  |
| Committed | Committed | m04_t15_02 | M04Guard15Branch2 |  |
| Committed | Satisfied | m04_t16 | M04Guard16 |  |
| Draft | Cancelled | m04_t17_01 | M04Guard17Branch1 |  |
| Ordered | Cancelled | m04_t17_02 | M04Guard17Branch2 |  |
| Validated | Cancelled | m04_t17_03 | M04Guard17Branch3 |  |
| Committed | Cancelled | m04_t18_01 | M04Guard18Branch1 |  |
| Held | Cancelled | m04_t18_02 | M04Guard18Branch2 |  |
| Committed | Committed | m04_t20_01 | M04Guard20Branch1 |  |
| Held | Held | m04_t20_02 | M04Guard20Branch2 |  |

## Operating row ledger

**Owning compare-and-swap.** M04-CommitGoverningPlan accepts the authorized Board planning-controller commit request against the pinned validated candidate. Check G04-validated-current and G04-predecessor against the exact compare-and-set inputs. Install the validated successor as governing and mark the exact predecessor Superseded in the same protected transaction or qualified recoverable operation with one disposition. Retain holds, member outcomes and prior grant consumption. E029 is the journaled commit fact. An E031 informs T13 only when it correlates to that durable successor and predecessor receipt and cannot substitute for it. A planner E031 proposal can stage Draft but cannot publish a governing revision. E038 remains a separate readiness authorization under its owner. T08 and T13 only read those already-committed results.

M04-CommitSatisfaction is owned by the Board planning controller. At the exact current governing Committed revision, it verifies G04-all-terminal against the pinned member set and the authoritative M06 outcome for each member. The protected commit records Satisfied, the original receipt bound to that evidence and request, and the matching E326 journal entry as one disposition. A stale plan, changed membership or a missing or unverified outcome yields no Satisfied commit and no E326. Racing or repeated requests resolve against the original decision. T15 can request this boundary after recording member evidence. T16 only reads the receipt and its event, even if mutable member inputs would give a different answer later.

| Row | From | Recorded event | Actor role | Guard and qualified evidence | To | Permitted effect or recorded observation | Event disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M04-T02 | Draft | E026 `plan.item_added` | Planner | `M04Guard02`. G04-planner and G04-ticket; exact verified ticket, plan revision and program match | Draft | add the member | Request exact M06 case bootstrap only when protected readback shows no case. Proposed X-002 allows E330 with a plan or intake origin and keeps its sole issuing authority with the Board case controller. |
| M04-T03 | Draft | E027 `plan.order_set` | Planner | `M04Guard03`. G04-planner, at least one member | Ordered | none | None. |
| M04-T04-01 | Ordered | E026 `plan.item_added` | Planner | `M04Guard04Branch1`. G04-planner | Ordered | record | None. |
| M04-T04-02 | Ordered | E027 `plan.order_set` | Planner | `M04Guard04Branch2`. G04-planner | Ordered | record | None. |
| M04-T04-03 | Ordered | E028 `plan.constraints_set` | Planner | `M04Guard04Branch3`. G04-planner | Ordered | record | None. |
| M04-T05 | Ordered | E325 `plan.validated` | Board planning controller | `M04Guard05`. E325 pass plus G04-membership-stable, G04-blockers-valid, G04-layers, G04-no-cycle, G04-layer-owner and G04-verification | Validated | none | None. |
| M04-T06 | Ordered | E325 `plan.validated` | Board planning controller | `M04Guard06`. E325 fail with a recorded verified false validation condition for this exact order | Draft | return the named findings | None. |
| M04-T07-01 | Validated | E026 `plan.item_added` | Planner | `M04Guard07Branch1`. G04-planner | Ordered | the validation result is discarded | None. |
| M04-T07-02 | Validated | E027 `plan.order_set` | Planner | `M04Guard07Branch2`. G04-planner | Ordered | the validation result is discarded | None. |
| M04-T07-03 | Validated | E028 `plan.constraints_set` | Planner | `M04Guard07Branch3`. G04-planner | Ordered | the validation result is discarded | None. |
| M04-T08 | Validated | E029 `plan.committed` | Board projection reader | `M04Guard08`. Verify the original recorded E029 identity and exact protected commit receipt. Its recorded source was Validated and its recorded target was Committed. | Committed | Read-only projection of the original commit. | None. |
| M04-T09 | Committed | E030 `plan.hold_changed` | Planner or authorized controller | `M04Guard09`. E030 set, G04-hold-authority, and exact cause, release event and affected membership named | Held | affected members lose readiness | E329 per affected Ready case only from the planning authority after a named prerequisite has become false. |
| M04-T10 | Held | E030 `plan.hold_changed` | Planner or authorized controller | `M04Guard10`. E030 set an additional nonduplicate hold, same authority/scope checks as T09 | Held | add the hold | E329 where a new hold independently proves unready. |
| M04-T11-01 | Held | E030 `plan.hold_changed` | Planner, authorized controller, or the named release event | `M04Guard11Branch1`. E030 release, G04-hold-authority, and exact hold and configured release evidence match Another verified hold remains. | Held | readiness re-evaluated | E038 only for independently qualified readiness. |
| M04-T11-02 | Held | E030 `plan.hold_changed` | Planner, authorized controller, or the named release event | `M04Guard11Branch2`. E030 release, G04-hold-authority, and exact hold and configured release evidence match No other hold remains. | Committed | readiness re-evaluated | E038 only for independently qualified readiness. |
| M04-T12 | Held | E085 `intervention.due` | Board clock | `M04Guard12`. E085 matches the current exact hold and deadline; the hold remains active | Held | Record the due obligation and route it to M14. Preserve the original E085 identity and leave the hold in force. | None. |
| M04-T13-01 | Committed | E031 `plan.revised` | Board projection reader | `M04Guard13Branch1`. Verify E031 correlates to the exact durable successor commit and predecessor disposition; a proposed revision cannot qualify. Its recorded source was Committed and its recorded target was Superseded. | Superseded | Read-only projection of the original commit. | None. |
| M04-T13-02 | Held | E031 `plan.revised` | Board projection reader | `M04Guard13Branch2`. Verify E031 correlates to the exact durable successor commit and predecessor disposition; a proposed revision cannot qualify. Its recorded source was Held and its recorded target was Superseded. | Superseded | Read-only projection of the original commit. | None. |
| M04-T14-01 | Committed | E026 `plan.item_added` | Planner | `M04Guard14Branch1`. Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal | Committed | Stage a Draft successor without rewriting the governing revision. | None. |
| M04-T14-02 | Committed | E027 `plan.order_set` | Planner | `M04Guard14Branch2`. Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal | Committed | Stage a Draft successor without rewriting the governing revision. | None. |
| M04-T14-03 | Committed | E028 `plan.constraints_set` | Planner | `M04Guard14Branch3`. Planner and exact current revision are verified and the requested item, ordering or constraint change is a distinct proposal | Committed | Stage a Draft successor without rewriting the governing revision. | None. |
| M04-T15-01 | Committed | E205 `tracker.ticket_closed` | Linear adapter | `M04Guard15Branch1`. Event pins a verified terminal M06 member outcome (a tracker closure alone cannot qualify) | Committed | Re-evaluate dependent eligibility and route satisfaction qualification to M04-CommitSatisfaction. | E038 only for qualified eligibility. |
| M04-T15-02 | Committed | E048 `change.cancelled` | Authorized case owner | `M04Guard15Branch2`. Event pins a verified terminal M06 member outcome (a tracker closure alone cannot qualify) | Committed | Re-evaluate dependent eligibility and route satisfaction qualification to M04-CommitSatisfaction. | E038 only for qualified eligibility. |
| M04-T16 | Committed | E326 `plan.satisfied` | Board plan projection reader | `M04Guard16`. Exact E326 identity and original M04-CommitSatisfaction receipt bind this plan revision, member outcomes and Committed to Satisfied result. | Satisfied | Project the recorded result. | None. |
| M04-T17-01 | Draft | E327 `plan.cancelled` | Planner | `M04Guard17Branch1`. G04-planner, reason | Cancelled | none | None. |
| M04-T17-02 | Ordered | E327 `plan.cancelled` | Planner | `M04Guard17Branch2`. G04-planner, reason | Cancelled | none | None. |
| M04-T17-03 | Validated | E327 `plan.cancelled` | Planner | `M04Guard17Branch3`. G04-planner, reason | Cancelled | none | None. |
| M04-T18-01 | Committed | E327 `plan.cancelled` | Planner | `M04Guard18Branch1`. G04-planner and G04-member-disposition for all nonterminal members | Cancelled | each non-terminal member gets its recorded disposition | E048 belongs to the exact case cancellation route. E329 may follow a qualified change to readiness. |
| M04-T18-02 | Held | E327 `plan.cancelled` | Planner | `M04Guard18Branch2`. G04-planner and G04-member-disposition for all nonterminal members | Cancelled | each non-terminal member gets its recorded disposition | E048 belongs to the exact case cancellation route. E329 may follow a qualified change to readiness. |
| M04-T20-01 | Committed | E001 `evidence.observed` | Linear adapter | `M04Guard20Branch1`. E001 carries an exact attributable tracker blocker set/change for a current plan member | Committed | Record blocker evidence without changing the governing order. Reconcile plan inconsistency as a named obligation. | E329 or E038 only after independent prerequisite evaluation. E084 is a separately attributed observation of the discrepancy. |
| M04-T20-02 | Held | E001 `evidence.observed` | Linear adapter | `M04Guard20Branch2`. E001 carries an exact attributable tracker blocker set/change for a current plan member | Held | Record blocker evidence without changing the governing order. Reconcile plan inconsistency as a named obligation. | E329 or E038 only after independent prerequisite evaluation. E084 is a separately attributed observation of the discrepancy. |

Provider operations listed here are routed through the exact owning adapter. An operation that needs protected authority reserves it, dispatches once or reconciles the original, and verifies the provider readback before committing; the row description never bypasses that check. For a source row with several alternatives, the named event discriminator and verified current predicates identify one branch. Resolve bare event names to their issuer-qualified catalogue identities before comparison.

## Creation, refusal and recovery

| Draft row | Boundary | Basis |
| --- | --- | --- |
| M04-T01 | Creation or pre-creation refusal | The exact first E026 item or authorized E031 successor request creates an independent Draft revision. An E031 on the predecessor is an exact successor commit receipt only for T13. Idempotency guards prevent the same event/revision creating another draft. |

| Diagnostic row | State | Input | Disposition |
| --- | --- | --- | --- |
| M04-T19 | Committed, Held | E327 | A verified missing member disposition refuses cancellation. Missing disposition evidence leaves authority unknown. |
| M04-T90 | Any recorded state | replayed issuer-qualified event | The same recorded result is returned. Replays carry the original event identity and never repeat a provider action. |
| M04-T91 | Any recorded state | event scoped to a stale revision or generation | Refuse this move with current evidence identity. Retain state, custody and original receipts. |
| M04-T92 | Any applicable candidate | guard input unavailable, stale, contradictory or wrong authority | Return unknown naming the missing or conflicting facts. Publish a diagnostic record only; a separate authorized move can later route an obligation. |

A verified impossible alternative is a diagnostic outcome. An unknown prerequisite stays unknown. Exact ineffective readback, lost receipts, crash, stale lease, cancelled requests and competing claims are reconciled against the original attempt via M31 and the subject owner. An event without a declared applicable row gives a no-effect refusal. No terminal state admits a new protected execution move; a terminal diagnostic can still retain separately attributed evidence.

## Guard evidence register

| Guard input | Verified condition | Evidence and authority | Unknown or refusal disposition in source |
| --- | --- | --- | --- |
| G04-planner | Actor is the program's planner | M03 | refuse |
| G04-program-active | Program is Active or Completing | M03 | no move |
| G04-ticket | The ticket exists and belongs to the program scope | Tracker reading (M50) | no move |
| G04-membership-stable | No member was added or removed since validation began | Plan revision | false |
| G04-blockers-valid | Every blocker reference resolves to a ticket | Tracker reading | no move |
| G04-layers | Every member has a layer and no member precedes its blocker's layer | Plan | false |
| G04-no-cycle | The dependency graph has no cycle that the planner has not explicitly authorized | Plan graph | false |
| G04-layer-owner | Every layer names an owner | Plan | false |
| G04-verification | Every member declares its verification | Plan | false |
| G04-validated-current | The passing E325 is for exactly this content | Plan revision hash | false |
| G04-predecessor | The predecessor revision, if any, is Committed or Held and not being changed concurrently | Plan store, conditional write | refuse `stale_revision` |
| G04-hold-authority | Actor may set or release this hold | Program record; the hold's own declared releaser | refuse |
| G04-all-terminal | At M04-CommitSatisfaction, every pinned member's authoritative M06 Change is Closed or Cancelled | Exact governing M04 revision and M06 terminal outcomes | no move |
| G04-member-disposition | Every non-terminal member has a recorded disposition | Plan | no move |

The source descriptions of false or refusal apply only when the named authority verifies the negative. A missing fact remains unknown and returns its expected source and owner. Current subject revision, actor binding, event producer and receipt identity apply to all conditions.

## Clock ownership

| Clock | Start | Expiry | Cancellation anchor | Operating rule and status |
| --- | --- | --- | --- | --- |
| hold_due | E030 | E085 | E030 | The authorized hold setter supplies a positive `hold_due_at` at the same write that records cause, matching release event and revision. The Board deadline evaluator owns elapsed proof in the hold's declared time domain. Release, replacement, supersession or cancellation invalidate only the corresponding timer. There is no ambient/default duration. |

## Payload and producer bindings

| Draft event reference | Publisher | Subject | Envelope coordinates | Logical payload fields (draft schema) |
| --- | --- | --- | --- | --- |
| E001 `evidence.observed` | Owning source adapter | `fact_key` | — | `fact_key:FactKey`, `value:FactValue`, `revision:Revision`, `coverage:Coverage` |
| E026 `plan.item_added` | Planner | `plan` | — | `ticket:Ticket`, `scope:ScopeRef`, `specification:SpecRef`, `order:Ordinal` |
| E027 `plan.order_set` | Planner | `plan` | — | `ordered_members:PlanItemRef[]`, `layers:PlanLayer[]`, `dependencies:DependencyRef[]` |
| E028 `plan.constraints_set` | Planner | `plan` | — | `waits:WaitConstraint[]`, `radius:ScopeRadius`, `verification:VerificationContract`, `allocation_mode:AllocationMode` |
| E029 `plan.committed` | Board planning controller | `plan` | — | `validated_revision:PlanRevision`, `plan:Plan`, `graph:DependencyGraphRef` |
| E030 `plan.hold_changed` | Planner or authorized controller | `plan` | — | `hold:HoldRef`, `cause:Reason`, `affected_subjects:SubjectRef[]`, `release_condition:TriggerRef` |
| E031 `plan.revised` | Planner | `plan` | — | `previous_revision:PlanRevision`, `current_revision:PlanRevision`, `changed_members:PlanItemRef[]` |
| E038 `change.ready` | Board planning controller | `case` | P? C A? | `case:Case`, `eligibility:DecisionRef`, `approval_evidence:EvidenceRef[]` |
| E048 `change.cancelled` | Authorized case owner | `case` | P? C A? | `case:Case`, `reason:Reason`, `remaining_custody:CustodyRef[]` |
| E085 `intervention.due` | Board deadline evaluator | `obligation` | P? | `condition:Obligation`, `due_at:Instant`, `proposed_action:ActionKind` |
| E205 `tracker.ticket_closed` | Linear adapter | `ticket` | C? I? | `ticket:Ticket`, `revision:TrackerRevision`, `status:TrackerState`, `receipt:ProviderReceipt` |
| E325 `plan.validated` | Board planning controller | `plan` | — | `plan_revision:PlanRevision`, `result:enum(pass,fail)`, `findings:Finding[]` |
| E326 `plan.satisfied` | Board planning controller | `plan` | — | `plan_revision:PlanRevision`, `member_outcomes:MemberOutcome[]`. Qualify identity and original commit receipt by owning journal readback. |
| E327 `plan.cancelled` | Planner | `plan` | — | `plan_revision:PlanRevision`, `reason:Reason`, `dispositions:MemberOutcome[]` |
| E329 `change.unready` | Board planning controller | `case` | P? C A? | `case:Case`, `failed_start_condition:RuleRef` |

These are logical fields and requiredness from the current catalogue draft. Decode by the owning versioned adapter, then verify identity, producer and scope. Unapproved field proposals, producer/consumer conflicts or failed cross-joins hold the affected row. Provider receipts and derived Board process events preserve separate issuer-qualified IDs.

## Case invariants and implementation boundary

exactly one Committed or Held revision governs a program. Only a governing revision supplies eligibility to M06. A hold always names its cause and the event that releases it. Revising never loses a member's outcome or a consumed grant.

| Existing entry point or mechanism | Design disposition |
| --- | --- |
| `src/plan/document.rs` and `src/plan/events.rs` | Keep membership, repository and event journal shapes as versioned candidate observations. Explicitly bind transition effects to the current revision. |
| `src/plan/edit.rs` `declared`, `step` and `src/plan/controller.rs` | Keep guarded command adapter and protected write; move governing decisions into this machine. Remove only proven handwritten bypasses after conformance. |
| `src/plan/queue.rs` `next_with_evidence`, `next_with_factory_events` and `src/plan/analysis.rs` | Keep read-only dependency/selection functions; eligibility follows a committed revision and independent receipt for each prerequisite. |

Changes are specification-only. Deletion candidates require later mapped implementation and conformance checks. Trustee scope, authority and lifecycle rules live with the owning repositories.

## Reachability and exit coverage

| State | Path from verified creation | At least one source row with distinct target |
| --- | --- | --- |
| Draft | Initial state after exact creation | M04-T03 |
| Ordered | M04-T03 | M04-T05 |
| Validated | M04-T03 → M04-T05 | M04-T07-01 |
| Committed | M04-T03 → M04-T05 → M04-T08 | M04-T09 |
| Held | M04-T03 → M04-T05 → M04-T08 → M04-T09 | M04-T11-02 |
| Satisfied | M04-T03 → M04-T05 → M04-T08 → M04-T16 | Terminal |
| Superseded | M04-T03 → M04-T05 → M04-T08 → M04-T13-01 | Terminal |
| Cancelled | M04-T17-01 | Terminal |

Breadth-first enumeration of the normalized transition graph reaches 8 of 8 declared states. Every nonterminal state has a declared route to a distinct state under its recorded guard conditions. This proves structural graph coverage only. Provider availability, cross-machine progress, configured clocks and qualified receipt bindings are separate obligations.

The [terminal receipt model](terminal-receipts.fsl) checks that a stale governing revision or missing member evidence cannot yield an E326 disposition, and projection requires both the exact fact and the original receipt. Run `fsl run terminal-receipts.run.json` from this directory.

## Draft row trace

| Source row | Declared disposition | Reason |
| --- | --- | --- |
| M04-T01 | Creation boundary | The first E026 item creates a Draft only for an Active program. An authorized E031 can create a separate Draft successor for current work, including while the program is Completing, without adding new intake or issuing a new grant. An E031 on the predecessor is an exact successor commit receipt only for T13. Idempotency guards prevent the same event/revision creating another draft. |
| M04-T02 | M04-T02 | Retained as a typed, guarded operation. |
| M04-T03 | M04-T03 | Retained as a typed, guarded operation. |
| M04-T04 | M04-T04-01, M04-T04-02, M04-T04-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T05 | M04-T05 | Retained as a typed, guarded operation. |
| M04-T06 | M04-T06 | Retained as a typed, guarded operation. |
| M04-T07 | M04-T07-01, M04-T07-02, M04-T07-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T08 | M04-T08 | Read-only projection of the original governing-plan commit. |
| M04-T09 | M04-T09 | Retained as a typed, guarded operation. |
| M04-T10 | M04-T10 | Retained as a typed, guarded operation. |
| M04-T11 | M04-T11-01, M04-T11-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T12 | M04-T12 | Retained as a typed, guarded operation. |
| M04-T13 | M04-T13-01, M04-T13-02 | Read-only projections of the original predecessor disposition. |
| M04-T14 | M04-T14-01, M04-T14-02, M04-T14-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T15 | M04-T15-01, M04-T15-02 | Qualified member evidence can request M04-CommitSatisfaction. Only the owning commit journals E326. |
| M04-T16 | M04-T16 | Read-only projection of the original M04-CommitSatisfaction receipt. |
| M04-T17 | M04-T17-01, M04-T17-02, M04-T17-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T18 | M04-T18-01, M04-T18-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M04-T19 | Diagnostic only | A verified missing member disposition refuses cancellation. Missing disposition evidence leaves authority unknown. |
| M04-T20 | M04-T20-01, M04-T20-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |

## Proposed decisions and remaining joins

| Proposal | Issue | Disposition and rationale |
| --- | --- | --- |
| M04-01 | External tracker blocker | Propose retaining tracker blocker changes as evidence for readiness only. A contradictory tracker edge opens a planning obligation; only the planner can authorize a successor revision to alter governing order. |
| M04-02 | Plan block identity | Propose plan blocks as groupings under a layer owner, with no additional lifecycle. Require a governing revision and recorded local member outcomes for eligibility. |
| M04-03 | Successor publication and due hold | Old revision remains governing until exact atomic successor commit or a qualified recovery confirms it. Holds, outcomes and grant consumption carry to the successor; due events never release this hold. |

SWM-1546 must reconcile E031 successor proposal vs commit use, E085 scoped deadline identity and E001 blocker fact variant. Invalid guard observations remain separate from changes to plan state.

## Verification status

The structural check covers 8 states and 31 typed operating alternatives. The ticket records the independent design assessment. The catalogue and companion machine owners need to accept the named readiness, revision and deadline bindings.
