---
id: M03
title: "M03 Program and scope"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board/E021
  - type: consumes
    target: ix://agent-ix/ix-board/E022
  - type: consumes
    target: ix://agent-ix/ix-board/E023
  - type: consumes
    target: ix://agent-ix/ix-board/E024
  - type: consumes
    target: ix://agent-ix/ix-board/E025
  - type: consumes
    target: ix://agent-ix/ix-board/E323
  - type: consumes
    target: ix://agent-ix/ix-board/E324
  - type: consumes
    target: ix://agent-ix/ix-board/E326
operating_contract:
  owner: ix://agent-ix/ix-board/board-program-store
  subject: ix://agent-ix/ix-board/program-identity
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Draft
  terminal_states: [Completed, Retired]
  actors:
    - id: board_program_projection_reader
      authority: ix://agent-ix/ix-board/M03-board-program-projection-reader
    - id: planner
      authority: ix://agent-ix/ix-board/M03-planner
    - id: board
      authority: ix://agent-ix/ix-board/M03-board
    - id: authorized_owner
      authority: ix://agent-ix/ix-board/M03-authorized-owner
    - id: authorized_owner_or_planner
      authority: ix://agent-ix/ix-board/M03-authorized-owner-or-planner
    - id: board_program_store
      authority: ix://agent-ix/ix-board/M03-board-program-store
    - id: board_planning_controller
      authority: ix://agent-ix/ix-board/M03-board-planning-controller
    - id: program_owner
      authority: ix://agent-ix/ix-board/M03-program-owner
  transitions:
    - id: M03-T02
      operation: m03_t02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E323
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M03-T03
      operation: m03_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E022
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M03-T04
      operation: m03_t04
      guard_mode: clause
      event: ix://agent-ix/ix-board/E022
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M03-T05
      operation: m03_t05
      guard_mode: clause
      event: ix://agent-ix/ix-board/E023
      actor: planner
      permitted_effects: [ix://agent-ix/ix-board/M03-T05-effect]
      emitted_events: []
    - id: M03-T07
      operation: m03_t07
      guard_mode: clause
      event: ix://agent-ix/ix-board/E323
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M03-T08
      operation: m03_t08
      guard_mode: clause
      event: ix://agent-ix/ix-board/E022
      actor: board
      permitted_effects: [ix://agent-ix/ix-board/M03-T08-effect]
      emitted_events: []
    - id: M03-T09
      operation: m03_t09
      guard_mode: clause
      event: ix://agent-ix/ix-board/E022
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M03-T10
      operation: m03_t10
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: authorized_owner
      permitted_effects: []
      emitted_events: []
    - id: M03-T11
      operation: m03_t11
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: authorized_owner
      permitted_effects: []
      emitted_events: []
    - id: M03-T12
      operation: m03_t12
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: authorized_owner_or_planner
      permitted_effects: []
      emitted_events: []
    - id: M03-T13
      operation: m03_t13
      guard_mode: clause
      event: ix://agent-ix/ix-board/E024
      actor: authorized_owner
      permitted_effects: []
      emitted_events: []
    - id: M03-T14
      operation: m03_t14
      guard_mode: clause
      event: ix://agent-ix/ix-board/E324
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M03-T15
      operation: m03_t15
      guard_mode: clause
      event: ix://agent-ix/ix-board/E326
      actor: board_planning_controller
      permitted_effects: []
      emitted_events: []
    - id: M03-T16-01
      operation: m03_t16_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M03-T16-02
      operation: m03_t16_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M03-T17-01
      operation: m03_t17_01
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M03-T17-02
      operation: m03_t17_02
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M03-T17-03
      operation: m03_t17_03
      guard_mode: clause
      event: ix://agent-ix/ix-board/E025
      actor: board_program_projection_reader
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: M03Guard02
      evidence:
        - fact: ix://agent-ix/ix-board/E323
          authority: ix://agent-ix/ix-board/M03-planner
          freshness_rule: ix://agent-ix/ix-board/M03-T02-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard03
      evidence:
        - fact: ix://agent-ix/ix-board/E022
          authority: ix://agent-ix/ix-board/M03-board
          freshness_rule: ix://agent-ix/ix-board/M03-T03-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard04
      evidence:
        - fact: ix://agent-ix/ix-board/E022
          authority: ix://agent-ix/ix-board/M03-board
          freshness_rule: ix://agent-ix/ix-board/M03-T04-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard05
      evidence:
        - fact: ix://agent-ix/ix-board/E023
          authority: ix://agent-ix/ix-board/M03-planner
          freshness_rule: ix://agent-ix/ix-board/M03-T05-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard07
      evidence:
        - fact: ix://agent-ix/ix-board/E323
          authority: ix://agent-ix/ix-board/M03-planner
          freshness_rule: ix://agent-ix/ix-board/M03-T07-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard08
      evidence:
        - fact: ix://agent-ix/ix-board/E022
          authority: ix://agent-ix/ix-board/M03-board
          freshness_rule: ix://agent-ix/ix-board/M03-T08-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard09
      evidence:
        - fact: ix://agent-ix/ix-board/E022
          authority: ix://agent-ix/ix-board/M03-board
          freshness_rule: ix://agent-ix/ix-board/M03-T09-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard10
      evidence:
        - fact: ix://agent-ix/ix-board/E024
          authority: ix://agent-ix/ix-board/M03-authorized-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T10-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard11
      evidence:
        - fact: ix://agent-ix/ix-board/E024
          authority: ix://agent-ix/ix-board/M03-authorized-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T11-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard12
      evidence:
        - fact: ix://agent-ix/ix-board/E024
          authority: ix://agent-ix/ix-board/M03-authorized-owner-or-planner
          freshness_rule: ix://agent-ix/ix-board/M03-T12-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard13
      evidence:
        - fact: ix://agent-ix/ix-board/E024
          authority: ix://agent-ix/ix-board/M03-authorized-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T13-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard14
      evidence:
        - fact: ix://agent-ix/ix-board/E324
          authority: ix://agent-ix/ix-board/M03-board-program-store
          freshness_rule: ix://agent-ix/ix-board/M03-T14-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard15
      evidence:
        - fact: ix://agent-ix/ix-board/E326
          authority: ix://agent-ix/ix-board/M03-board-planning-controller
          freshness_rule: ix://agent-ix/ix-board/M03-T15-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard16Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/M03-program-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T16-01-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard16Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/M03-program-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T16-02-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard17Branch1
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/M03-program-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T17-01-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard17Branch2
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/M03-program-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T17-02-evidence
      on_unknown: wait-for-evidence
    - clause: M03Guard17Branch3
      evidence:
        - fact: ix://agent-ix/ix-board/E025
          authority: ix://agent-ix/ix-board/M03-program-owner
          freshness_rule: ix://agent-ix/ix-board/M03-T17-03-evidence
      on_unknown: wait-for-evidence
  clocks: []
---
# [M03] Program and scope

Design ticket SWM-1556. Board owner `board-program-store` governs `program-identity`.
The operating contract for this machine is pinned to FR-020 at `aba3ce767b18eb268c1bbbb18876d9297d0da7a9`. Numbered event references follow the FR-1546 canonical owner index. Event resolution requires the owning repository's typed event definition. Owner codec bindings remain required before enforcement. Neither this candidate nor tracker prose is a live rule source.

## Responsibility and boundaries

The owner verifies exact subject, revision, event, actor and receipts before selecting and committing a transition. Adjacent responsibilities belong to M01, M04, M05, M07, M09, M12, M15, M49 and M57. Keep producer facts, Board decisions, protected intent, provider readback and durable process moves distinct. The owner records a verified provider effect even when case authority cannot be established. No action is authorized by deduplication, deadline passage, ticket prose, a conflicting observation or a guard lookup failure.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Draft: verified creation
    Draft --> Validating: E323
    Validating --> Draft: E022
    Validating --> Active: E023
    Active --> Paused: E024
    Paused --> Active: E024
    Active --> Completing: E024
    Completing --> Active: E024
    Completing --> Completed: E324
    Draft --> Retired: E025
    Validating --> Retired: E025
    Active --> Retired: E025
    Paused --> Retired: E025
    Completing --> Retired: E025
    Completed --> [*]
    Retired --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| subject_revision | Integer | 1..1 | min: 0 |
| m03_t02_verified | Boolean | 0..1 |  |
| m03_t03_verified | Boolean | 0..1 |  |
| m03_t04_verified | Boolean | 0..1 |  |
| m03_t05_verified | Boolean | 0..1 |  |
| m03_publication_readback_verified | Boolean | 0..1 | |
| m03_t07_verified | Boolean | 0..1 |  |
| m03_t08_verified | Boolean | 0..1 |  |
| m03_t09_verified | Boolean | 0..1 |  |
| m03_t10_verified | Boolean | 0..1 |  |
| m03_t11_verified | Boolean | 0..1 |  |
| m03_t12_verified | Boolean | 0..1 |  |
| m03_t13_verified | Boolean | 0..1 |  |
| m03_t14_verified | Boolean | 0..1 |  |
| m03_t15_verified | Boolean | 0..1 |  |
| m03_t16_01_verified | Boolean | 0..1 |  |
| m03_t16_02_verified | Boolean | 0..1 |  |
| m03_t17_01_verified | Boolean | 0..1 |  |
| m03_t17_02_verified | Boolean | 0..1 |  |
| m03_t17_03_verified | Boolean | 0..1 |  |

An optional projected guard field is present only after the named owner has normalized the entire branch condition against one exact immutable evidence snapshot. Verified false and absence remain distinct. A field is never a caller-supplied permission. If required evidence is missing, stale or contradictory, the FR-020 selector evaluates the guard as unknown before checking its Boolean projection.

## Invariants

### M03Guard02

G03-planner.

```filament
self.m03_t02_verified = true
```

### M03Guard03

E022 passing verdict for exactly the current validating candidate; Board validation authority and result revision match, and G03-delivery-plan qualifies the exact program candidate.

```filament
self.m03_t03_verified = true
```

### M03Guard04

E022 failing verdict for exactly the current validating candidate; signed findings are present.

```filament
self.m03_t04_verified = true
```

### M03Guard05

G03-validated, G03-delivery-plan, G03-coordinator-named and G03-authority permit attempting protected publication for the exact roster and scope.

```filament
self.m03_t05_verified = true
```

### M03Guard07

G03-planner; candidate differs from the current program and identifies one exact successor revision.

```filament
self.m03_t07_verified = true
```

### M03Guard08

Passing E022 for the pinned successor, G03-delivery-plan and G03-roster-custody permit attempting its conditional publication.

```filament
self.m03_t08_verified = true
```

### M03PublicationReadbackVerified

The program store independently reads back the exact scope, roster and program revision for the original protected publication attempt. The case commits its publication result only after this postcondition. The former governing revision remains authoritative if the successor readback is unknown.

```filament
self.m03_publication_readback_verified = true
```

### M03Guard09

Failing E022 for the pinned successor; current governing revision remains unchanged.

```filament
self.m03_t09_verified = true
```

### M03Guard10

G03-control-authority and `control=pause` for this exact current revision.

```filament
self.m03_t10_verified = true
```

### M03Guard11

G03-control-authority and `control=resume` for this exact current revision.

```filament
self.m03_t11_verified = true
```

### M03Guard12

G03-control-authority and `control=complete` for this exact current revision.

```filament
self.m03_t12_verified = true
```

### M03Guard13

G03-control-authority and `control=resume` for this exact current revision.

```filament
self.m03_t13_verified = true
```

### M03Guard14

Verify the original recorded E324 identity and exact protected commit receipt. Its recorded source was Completing and its recorded target was Completed.

```filament
self.m03_t14_verified = true
```

### M03Guard15

E326 qualifies the exact governing plan for this program revision; independently evaluate G03-all-settled.

```filament
self.m03_t15_verified = true
```

### M03Guard16Branch1

Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Draft and its recorded target was Retired.

```filament
self.m03_t16_01_verified = true
```

### M03Guard16Branch2

Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Validating and its recorded target was Retired.

```filament
self.m03_t16_02_verified = true
```

### M03Guard17Branch1

Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Active and its recorded target was Retired.

```filament
self.m03_t17_01_verified = true
```

### M03Guard17Branch2

Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Paused and its recorded target was Retired.

```filament
self.m03_t17_02_verified = true
```

### M03Guard17Branch3

Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Completing and its recorded target was Retired.

```filament
self.m03_t17_03_verified = true
```

## Operations

### m03_t02

M03-T02 consumes E323 and conditionally records Validating under the declared Board authority.

Pre: M03Guard02

### m03_t03

M03-T03 consumes E022 and conditionally records Validating under the declared Board authority.

Pre: M03Guard03

### m03_t04

M03-T04 consumes E022 and conditionally records Draft under the declared Board authority.

Pre: M03Guard04

### m03_t05

M03-T05 consumes E023 and conditionally records Active under the declared Board authority.

Pre: M03Guard05

Post: M03PublicationReadbackVerified

### m03_t07

M03-T07 consumes E323 and conditionally records Active under the declared Board authority.

Pre: M03Guard07

### m03_t08

M03-T08 consumes E022 and conditionally records Active under the declared Board authority.

Pre: M03Guard08

Post: M03PublicationReadbackVerified

### m03_t09

M03-T09 consumes E022 and conditionally records Active under the declared Board authority.

Pre: M03Guard09

### m03_t10

M03-T10 consumes E024 and conditionally records Paused under the declared Board authority.

Pre: M03Guard10

### m03_t11

M03-T11 consumes E024 and conditionally records Active under the declared Board authority.

Pre: M03Guard11

### m03_t12

M03-T12 consumes E024 and conditionally records Completing under the declared Board authority.

Pre: M03Guard12

### m03_t13

M03-T13 consumes E024 and conditionally records Active under the declared Board authority.

Pre: M03Guard13

### m03_t14

M03-T14 projects the existing Completed result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard14

### m03_t15

M03-T15 consumes E326 and conditionally records Completing under the declared Board authority.

Pre: M03Guard15

### m03_t16_01

M03-T16-01 projects the existing Retired result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard16Branch1

### m03_t16_02

M03-T16-02 projects the existing Retired result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard16Branch2

### m03_t17_01

M03-T17-01 projects the existing Retired result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard17Branch1

### m03_t17_02

M03-T17-02 projects the existing Retired result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard17Branch2

### m03_t17_03

M03-T17-03 projects the existing Retired result. Do not write authoritative state or reissue an event or provider operation.

Pre: M03Guard17Branch3

## States

| State | Description |
| --- | --- |
| Draft | One program revision is staged. |
| Validating | The proposed revision is being validated. |
| Active | The current validated scope and roster govern admission and work. |
| Paused | New assignments are suspended while existing custody remains. |
| Completing | The program settles its current work before releasing its roster. |
| Completed | The program's terminal outcomes and custody releases are verified. |
| Retired | All open work has a recorded disposition and the program is retired. |

## Transitions

| From | To | Trigger | Guard | Emits |
| --- | --- | --- | --- | --- |
| Draft | Validating | m03_t02 | M03Guard02 |  |
| Validating | Validating | m03_t03 | M03Guard03 |  |
| Validating | Draft | m03_t04 | M03Guard04 |  |
| Validating | Active | m03_t05 | M03Guard05 |  |
| Active | Active | m03_t07 | M03Guard07 |  |
| Active | Active | m03_t08 | M03Guard08 |  |
| Active | Active | m03_t09 | M03Guard09 |  |
| Active | Paused | m03_t10 | M03Guard10 |  |
| Paused | Active | m03_t11 | M03Guard11 |  |
| Active | Completing | m03_t12 | M03Guard12 |  |
| Completing | Active | m03_t13 | M03Guard13 |  |
| Completing | Completed | m03_t14 | M03Guard14 |  |
| Completing | Completing | m03_t15 | M03Guard15 |  |
| Draft | Retired | m03_t16_01 | M03Guard16Branch1 |  |
| Validating | Retired | m03_t16_02 | M03Guard16Branch2 |  |
| Active | Retired | m03_t17_01 | M03Guard17Branch1 |  |
| Paused | Retired | m03_t17_02 | M03Guard17Branch2 |  |
| Completing | Retired | m03_t17_03 | M03Guard17Branch3 |  |

## Operating row ledger

**Owning terminal commit boundaries.** The program store owns M03-CommitCompletion: verify the exact current Completing revision, G03-all-settled and verified M09/M49 roster and custody release, or verified absence of retained lane custody. The program store also owns M03-CommitRetirement: verify the current program revision, named authorized owner request and retained reason. For an active, paused or completing program, evaluate T18 against that request and the exact open Change and custody evidence before the terminal commit. A verified missing required disposition refuses the request. Unavailable evidence returns unknown. Neither result releases custody or journals E025. Route authorized transfer, cancellation and lane release before the terminal commit. The owning compare-and-set records one terminal revision and its retained receipt, then journals the matching E324 or E025 fact under that same decision. E048, E076 and E064 remain with their own event owners. T14, T16 and T17 read those existing program commits and cannot dispatch a disposition, release custody, commit state or publish another event. Projection of a qualified E025 depends on its original receipt and recorded revisions.

| Row | From | Recorded event | Actor role | Guard and qualified evidence | To | Permitted effect or recorded observation | Event disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M03-T02 | Draft | E323 `program.validation_requested` | Planner | `M03Guard02`. G03-planner | Validating | run validation | None. |
| M03-T03 | Validating | E022 `program.validated` | Board | `M03Guard03`. E022 passing verdict for exactly the current validating candidate; Board validation authority and result revision match, and G03-delivery-plan qualifies the exact program candidate | Validating | record the passing result for this revision | None. |
| M03-T04 | Validating | E022 `program.validated` | Board | `M03Guard04`. E022 failing verdict for exactly the current validating candidate; signed findings are present | Draft | return the findings | None. |
| M03-T05 | Validating | E023 `program.activated` | Planner | `M03Guard05`. G03-validated, G03-delivery-plan, G03-coordinator-named and G03-authority. Exact roster and scope readback is a postcondition | Active | publish scope and roster to Relay storage | E050 is a separate authorized coordinator pass in M07. |
| M03-T07 | Active | E323 `program.validation_requested` | Planner | `M03Guard07`. G03-planner; candidate differs from the current program and identifies one exact successor revision | Active | validate the proposed revision; the current revision governs meanwhile | None. |
| M03-T08 | Active | E022 `program.validated` | Board | `M03Guard08`. Passing E022 for the pinned successor, G03-delivery-plan and G03-roster-custody; exact conditional publication readback is a postcondition | Active | Publish the new program revision atomically. Route lane retirement to M09 when needed. | A changed plan membership requests separate M04 revision authority. E031 is not minted here. |
| M03-T09 | Active | E022 `program.validated` | Board | `M03Guard09`. Failing E022 for the pinned successor; current governing revision remains unchanged | Active | return the findings | None. |
| M03-T10 | Active | E024 `program.control_changed` | Authorized owner | `M03Guard10`. G03-control-authority and `control=pause` for this exact current revision | Paused | no new assignment is committed; custody is retained | No implicit lane control event. |
| M03-T11 | Paused | E024 `program.control_changed` | Authorized owner | `M03Guard11`. G03-control-authority and `control=resume` for this exact current revision | Active | none | None. |
| M03-T12 | Active | E024 `program.control_changed` | Authorized owner or planner | `M03Guard12`. G03-control-authority and `control=complete` for this exact current revision | Completing | no new work intake into the program | None. |
| M03-T13 | Completing | E024 `program.control_changed` | Authorized owner | `M03Guard13`. G03-control-authority and `control=resume` for this exact current revision | Active | none | None. |
| M03-T14 | Completing | E324 `program.completed` | Board projection reader | `M03Guard14`. Exact committed E324 for the Completing and Completed revisions and retained terminal receipt | Completed | Project the recorded Completed result without a custody operation or write. | None. |
| M03-T15 | Completing | E326 `plan.satisfied` | Board planning controller | `M03Guard15`. E326 qualifies the exact governing plan for this program revision; independently evaluate G03-all-settled | Completing | evaluate G03-all-settled | E324 is recorded by the program store only after G03-all-settled and release evidence are current. |
| M03-T16-01 | Draft | E025 `program.retired` | Board projection reader | `M03Guard16Branch1`. Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Draft and its recorded target was Retired. | Retired | Read-only projection of the original commit. | None. |
| M03-T16-02 | Validating | E025 `program.retired` | Board projection reader | `M03Guard16Branch2`. Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Validating and its recorded target was Retired. | Retired | Read-only projection of the original commit. | None. |
| M03-T17-01 | Active | E025 `program.retired` | Board projection reader | `M03Guard17Branch1`. Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Active and its recorded target was Retired. | Retired | Read-only projection of the original commit. | None. |
| M03-T17-02 | Paused | E025 `program.retired` | Board projection reader | `M03Guard17Branch2`. Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Paused and its recorded target was Retired. | Retired | Read-only projection of the original commit. | None. |
| M03-T17-03 | Completing | E025 `program.retired` | Board projection reader | `M03Guard17Branch3`. Verify the original recorded E025 identity and exact protected commit receipt. Its recorded source was Completing and its recorded target was Retired. | Retired | Read-only projection of the original commit. | None. |

Provider operations listed here are routed through the exact owning adapter. An operation that needs protected authority reserves it, dispatches once or reconciles the original, and verifies the provider readback before committing; the row description never bypasses that check. For a source row with several alternatives, the named event discriminator and verified current predicates identify one branch. Resolve bare event names to their issuer-qualified catalogue identities before comparison.

## Creation, refusal and recovery

| Draft row | Boundary | Basis |
| --- | --- | --- |
| M03-T01 | Creation or pre-creation refusal | E021 allocates a new program identity and Draft revision 1 after verifying the named planner and exact owner mandate. |

| Diagnostic row | State | Input | Disposition |
| --- | --- | --- | --- |
| M03-T06 | Validating | E023 | Read the exact candidate validation record. A confirmed failed validation refuses activation; missing validation evidence remains unknown. |
| M03-T18 | Active, Paused, Completing | Authorized owner request at M03-CommitRetirement | A verified missing required open Change disposition refuses this request. Unavailable evidence returns unknown. Retain state and custody. |
| M03-T90 | Any recorded state | replayed issuer-qualified event | The same recorded result is returned. Replays carry the original event identity and never repeat a provider action. |
| M03-T91 | Any recorded state | event scoped to a stale revision or generation | Refuse this move with current evidence identity. Retain state, custody and original receipts. |
| M03-T92 | Any applicable candidate | guard input unavailable, stale, contradictory or wrong authority | Return unknown naming the missing or conflicting facts. Publish a diagnostic record only; a separate authorized move can later route an obligation. |

A verified impossible alternative is a diagnostic outcome. An unknown prerequisite stays unknown. Exact ineffective readback, lost receipts, crash, stale lease, cancelled requests and competing claims are reconciled against the original attempt via M31 and the subject owner. An event without a declared applicable row gives a no-effect refusal. No terminal state admits a new protected execution move; a terminal diagnostic can still retain separately attributed evidence.

## Guard evidence register

| Guard input | Verified condition | Evidence and authority | Unknown or refusal disposition in source |
| --- | --- | --- | --- |
| G03-planner-named, G03-coordinator-named | The role is bound to a resolvable address | Relay directory (M15) | no move |
| G03-planner | Actor is the program's planner | Program record | refuse |
| G03-mandate | An owner mandate is referenced | Program record | false |
| G03-validated | The latest E022 for this exact revision passed: scope valid, roster resolvable, assignment mode valid, plan consistent | Board validation result | no move |
| G03-delivery-plan | For a candidate with a plan, resolve the exact M04 delivery plan and its declared reason kinds, validate scope including cross-project milestone opens, and read back its matching passing E325. For pre-plan activation or a scope-only revision while still empty, authoritative store readback must prove this exact candidate has no governing or staged plan and no plan-governed work. Verify the same branch on protected activation and successor publication. Unknown, stale or conflicting plan presence is unresolved. | Exact M04 revision and E325 receipt when present, or verified empty program snapshot, bound to current or proposed program scope | no publication; record failing or unresolved validation |
| G03-authority | The activation carries the owner's or planner's authority reference | Event envelope `authority_reference` | refuse |
| G03-control-authority | Actor may pause, resume or complete this program | Program record, operator identity | refuse |
| G03-roster-custody | No lane removed by the revision holds an unreleased assignment | M12, M49 | no move |
| G03-all-settled | Every Change is Closed or Cancelled, every plan revision is Satisfied, Superseded or Cancelled, no coordinator pass is open | M06, M04, M07 | no move |
| G03-disposition | Every non-terminal Change has a recorded transfer or cancel disposition | M06 | no move |

The source descriptions of false or refusal apply only when the named authority verifies the negative. A missing fact remains unknown and returns its expected source and owner. Current subject revision, actor binding, event producer and receipt identity apply to all conditions.

## First plan and scope validation

M03 can validate and activate a verified empty program before there is any E325. This permits M04-T01 to create the first Draft under the Active program; neither initial activation nor the draft authorizes plan-backed assignment or start. Those actions require an independently validated and committed governing plan. With a plan present, M03 validates and publishes scope revisions only against the qualified plan candidate using G03-delivery-plan. E022 retains the exact validated branch and its source so activation rereads the same basis.

## Clock ownership

This machine owns no deadline. Lane pauses and their declared deadlines belong to M09.

## Payload and producer bindings

| Draft event reference | Publisher | Subject | Envelope coordinates | Logical payload fields (draft schema) |
| --- | --- | --- | --- | --- |
| E021 `program.created` | Planner | `program` | P | `program:Program`, `mandate:MandateRef`, `owner:Principal` |
| E022 `program.validated` | Board | `program` | P | `scope:ScopeRef`, `roster:RosterRef`, `mode:ExecutionMode`, `results:ValidationResult` |
| E023 `program.activated` | Planner | `program` | P | `program_revision:ProgramRevision`, `authority:AuthorityRef` |
| E024 `program.control_changed` | Authorized owner | `program` | P | `revision:ProgramRevision`, `action:enum(pause,resume,complete)` |
| E025 `program.retired` | Program owner | `program` | P | `final_revision:ProgramRevision`, `disposition:Disposition` |
| E323 `program.validation_requested` | Planner | `program` | P | `program:Program`, `proposed_revision:ProgramRevision` |
| E324 `program.completed` | Board program store | `program` | P | `program:Program`, `final_inventory:InventoryRef` |
| E326 `plan.satisfied` | Board planning controller | `plan` | — | `plan_revision:PlanRevision`, `member_outcomes:MemberOutcome[]` |

These are logical fields and requiredness from the current catalogue draft. Decode by the owning versioned adapter, then verify identity, producer and scope. Unapproved field proposals, producer/consumer conflicts or failed cross-joins hold the affected row. Provider receipts and derived Board process events preserve separate issuer-qualified IDs.

## Case invariants and implementation boundary

exactly one current revision. Paused and Completing commit no new assignment (M12 guard reads this state). A program cannot reach Completed or Retired while a Change in it is non-terminal without a disposition.

| Existing entry point or mechanism | Design disposition |
| --- | --- |
| `src/program_store.rs` and `src/program_registry.rs` | Keep existing protected storage and registry values. Compare and publish the exact governing revision via T05 or T08. |
| `src/scope_cli.rs` `write_program_scope`, `run_program`, `edit_roster` | Keep command surface as a producer of authorized candidates. Replace independent lifecycle publication with validation, custody and readback gates written here. |
| `src/program_review.rs` and `src/work_scope.rs` | Keep read-only observations and named selection. Their output does not independently activate, complete or retire a program. |

Changes are specification-only. Deletion candidates require later mapped implementation and conformance checks. Trustee scope, authority and lifecycle rules live with the owning repositories.

## Reachability and exit coverage

| State | Path from verified creation | At least one source row with distinct target |
| --- | --- | --- |
| Draft | Initial state after exact creation | M03-T02 |
| Validating | M03-T02 | M03-T04 |
| Active | M03-T02 → M03-T05 | M03-T10 |
| Paused | M03-T02 → M03-T05 → M03-T10 | M03-T11 |
| Completing | M03-T02 → M03-T05 → M03-T12 | M03-T13 |
| Completed | M03-T02 → M03-T05 → M03-T12 → M03-T14 | Terminal |
| Retired | M03-T16-01 | Terminal |

Breadth-first enumeration of the normalized transition graph reaches 7 of 7 declared states. Every nonterminal state has a declared route to a distinct state under its recorded guard conditions. This proves structural graph coverage only. Provider availability, cross-machine progress, configured clocks and qualified receipt bindings are separate obligations.

The [terminal receipt model](../plan-and-dependency-order/terminal-receipts.fsl) checks that the retirement request returns refusal for a proven missing disposition and unknown for unavailable disposition or custody evidence. A qualified recorded E025 and original receipt suffice for read-only projection.

## Draft row trace

| Source row | Declared disposition | Reason |
| --- | --- | --- |
| M03-T01 | Creation boundary | E021 allocates a new program identity and Draft revision 1 after verifying the named planner and exact owner mandate. |
| M03-T02 | M03-T02 | Retained as a typed, guarded operation. |
| M03-T03 | M03-T03 | Retained as a typed, guarded operation. |
| M03-T04 | M03-T04 | Retained as a typed, guarded operation. |
| M03-T05 | M03-T05 | Retained as a typed, guarded operation. |
| M03-T06 | Diagnostic only | Read the exact candidate validation record. A confirmed failed validation refuses activation; missing validation evidence remains unknown. |
| M03-T07 | M03-T07 | Retained as a typed, guarded operation. |
| M03-T08 | M03-T08 | Retained as a typed, guarded operation. |
| M03-T09 | M03-T09 | Retained as a typed, guarded operation. |
| M03-T10 | M03-T10 | Retained as a typed, guarded operation. |
| M03-T11 | M03-T11 | Retained as a typed, guarded operation. |
| M03-T12 | M03-T12 | Retained as a typed, guarded operation. |
| M03-T13 | M03-T13 | Retained as a typed, guarded operation. |
| M03-T14 | M03-T14 | Read-only projection of the original M03-CommitCompletion record. |
| M03-T15 | M03-T15 | Retained as a typed, guarded operation. |
| M03-T16 | M03-T16-01, M03-T16-02 | Read-only projection of the original M03-CommitRetirement record. |
| M03-T17 | M03-T17-01, M03-T17-02, M03-T17-03 | Read-only projection of the original M03-CommitRetirement record. |
| M03-T18 | Owning request refusal | Evaluate the named request at M03-CommitRetirement before E025. A verified missing required disposition refuses the request. Unavailable evidence remains unknown. T16 and T17 read the final receipt. |

## Proposed decisions and remaining joins

| Proposal | Issue | Disposition and rationale |
| --- | --- | --- |
| M03-01 | Terminal program identity | D-019 keeps a completed or retired program identity terminal. Before completion, a qualified resume changes Completing to Active. After completion, continuing work uses a new program identity and named predecessor. |
| M03-02 | Program pause and custody | D-020 prevents new assignment commits during program pause. In-flight work and custody stay with their owners. A lane pauses or retires only through independently authorized M09/M49 action. |
| M03-03 | Roster changes | Validate a proposed successor against the current published revision. Retire removed lanes only after assignment custody is settled or explicitly transferred. Retain earlier revision and causes when publication lacks exact readback. |

The final E022/E024 discriminators, including candidate revision and control tag, need the published event catalogue. Terminal custody readback depends on M09 and M49 contracts.

## Verification status

The structural check covers 7 states and 18 typed operating alternatives. The ticket records the independent design assessment. The catalogue and companion machine owners need to accept the named scope, custody and publication bindings.
