---
id: M13-CapacityDiscoveryCampaign
title: "M13 Capacity discovery campaign"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-build/E080
  - type: consumes
    target: ix://agent-ix/ix-board/M13-StepRequested
  - type: consumes
    target: ix://agent-ix/ix-board/E082
  - type: consumes
    target: ix://agent-ix/ix-board/M13-CampaignEndRequested
  - type: consumes
    target: ix://agent-ix/ix-board/M13-CampaignDeadlineElapsed
  - type: raises
    target: ix://agent-ix/ix-board/E343
  - type: raises
    target: ix://agent-ix/ix-board/E083
  - type: raises
    target: ix://agent-ix/ix-board/E079
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1573
  subject: ix://agent-ix/ix-board/M13-CapacityDiscoveryCampaign
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Discovering
  terminal_states: [Ended]
  actors:
    - id: host_metrics
      authority: ix://agent-ix/ix-board/FR-1573
    - id: capacity
      authority: ix://agent-ix/ix-board/FR-1573
    - id: campaign_clock
      authority: ix://agent-ix/ix-board/FR-1573
  transitions:
    - id: M13-T19
      operation: m13_t19
      guard_mode: clause
      event: ix://agent-ix/ix-build/E080
      actor: host_metrics
      permitted_effects: []
      emitted_events: []
    - id: M13-T20
      operation: m13_t20
      guard_mode: clause
      event: ix://agent-ix/ix-board/M13-StepRequested
      actor: capacity
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E343]
    - id: M13-T22
      operation: m13_t22
      guard_mode: clause
      event: ix://agent-ix/ix-board/E082
      actor: capacity
      permitted_effects: []
      emitted_events: []
    - id: M13-T23R
      operation: m13_t23r
      guard_mode: clause
      event: ix://agent-ix/ix-board/M13-CampaignEndRequested
      actor: capacity
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E083]
    - id: M13-T23D
      operation: m13_t23d
      guard_mode: clause
      event: ix://agent-ix/ix-board/M13-CampaignDeadlineElapsed
      actor: campaign_clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E083]
  guards:
    - clause: SampleInOpenWindow
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: StepAuthorizedComplete
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: CampaignOverloadObserved
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: EndAuthorized
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: DeadlineExact
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
  clocks:
    - id: campaign_deadline
      authority: ix://agent-ix/ix-board/FR-1573
      starts_on: ix://agent-ix/ix-board/E079
      expires_as: ix://agent-ix/ix-board/M13-CampaignDeadlineElapsed
      duration_rule: ix://agent-ix/ix-board/FR-1573
      cancel_on: [ix://agent-ix/ix-board/E083]
---
# [M13-CapacityDiscoveryCampaign] M13 Capacity discovery campaign

[Owning specification](FR-1573-capacity-and-discovery.md) records guard evidence, operating effects, migrations, and diagnostic rows that select no state advance. The numbered event IDs are provisional reference bindings until the shared catalogue and exact production authorities are approved. Each local candidate input lists its own wire and authority dependencies without claiming a catalogue allocation.

Creation admits one campaign lease for the exact nonoverlapping host set and publishes E079. T17–T18 are creation boundary/refusal rules. Existing accepted measurements cannot be reconstructed from an incomplete step. The two M13 machines own different subjects and compare samples by immutable source IDs.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Discovering
    Discovering --> Ended
    Ended --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| sampleinopenwindow_established | Boolean | 1..1 | |
| stepauthorizedcomplete_established | Boolean | 1..1 | |
| campaignoverloadobserved_established | Boolean | 1..1 | |
| endauthorized_established | Boolean | 1..1 | |
| deadlineexact_established | Boolean | 1..1 | |

## Invariants

The properties are projections of positively qualified guards at one recorded revision. An unknown input remains unknown in the owning selector. The Boolean clause never converts it into a verified false or a permitted move.

### SampleInOpenWindow

Exact campaign, host, resource, approved target and window have been verified.

```filament
self.sampleinopenwindow_established = true
```

### StepAuthorizedComplete

Current authority, complete previous sample window, current campaign revision and compatible new bounded target.

```filament
self.stepauthorizedcomplete_established = true
```

### CampaignOverloadObserved

E082 applies to an exact in-window campaign sample and is retained as original source evidence.

```filament
self.campaignoverloadobserved_established = true
```

### EndAuthorized

Current authorized actor, campaign lease and verified sample dispositions.

```filament
self.endauthorized_established = true
```

### DeadlineExact

Authoritative campaign deadline belongs to this active campaign. Only complete verified steps can be included.

```filament
self.deadlineexact_established = true
```

## Operations

### m13_t19

M13-T19 records the qualified E080 boundary for Discovering to Discovering.  See the owning specification for input and effect details.

Pre: SampleInOpenWindow

### m13_t20

M13-T20 records the qualified M13-StepRequested boundary for Discovering to Discovering.  See the owning specification for input and effect details.

Pre: StepAuthorizedComplete

### m13_t22

M13-T22 records the qualified E082 boundary for Discovering to Discovering.  See the owning specification for input and effect details.

Pre: CampaignOverloadObserved

### m13_t23r

M13-T23R records the qualified campaign ending with its exact closing evidence. The capacity controller records `complete` only when full coverage is verified. E083 preserves every accepted observation in order.

Pre: EndAuthorized

### m13_t23d

M13-T23D reads the exact original campaign deadline as ending evidence. For incomplete coverage the capacity controller records `incomplete` and retains every accepted observation in E083.

Pre: DeadlineExact

## States

| State | Description |
|---|---|
| Discovering | Collecting governed samples for the active host-set campaign |
| Ended | Final campaign disposition, exact ending evidence and every accepted observation |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Discovering | Discovering | m13_t19 | SampleInOpenWindow | |
| Discovering | Discovering | m13_t20 | StepAuthorizedComplete | |
| Discovering | Discovering | m13_t22 | CampaignOverloadObserved | |
| Discovering | Ended | m13_t23r | EndAuthorized | |
| Discovering | Ended | m13_t23d | DeadlineExact | |
