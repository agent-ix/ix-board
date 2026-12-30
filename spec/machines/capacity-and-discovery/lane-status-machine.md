---
id: M13-LaneResourceStatus
title: "M13 Lane resource status"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-build/E080
  - type: consumes
    target: ix://agent-ix/ix-runtime/E130
  - type: consumes
    target: ix://agent-ix/dev-team/E141
  - type: consumes
    target: ix://agent-ix/ix-board/E208
  - type: consumes
    target: ix://agent-ix/dev-team/E207
  - type: consumes
    target: ix://agent-ix/ix-board/E082
  - type: consumes
    target: ix://agent-ix/dev-team/E002
  - type: consumes
    target: ix://agent-ix/ix-board/E063
  - type: consumes
    target: ix://agent-ix/ix-board/E061
  - type: consumes
    target: ix://agent-ix/ix-board/E064
  - type: consumes
    target: ix://agent-ix/ix-board/E060
  - type: consumes
    target: ix://agent-ix/dev-team/E206
  - type: consumes
    target: ix://agent-ix/ix-board/E062
  - type: raises
    target: ix://agent-ix/ix-board/E081
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1573
  subject: ix://agent-ix/ix-board/M13-LaneResourceStatus
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Unmeasured
  terminal_states: []
  actors:
    - id: host_metrics
      authority: ix://agent-ix/ix-board/FR-1573
    - id: local_inventory
      authority: ix://agent-ix/ix-runtime/M26
    - id: role_launcher
      authority: ix://agent-ix/ix-board/FR-1573
    - id: release_owner
      authority: ix://agent-ix/ix-board/FR-1573
    - id: resource_owner
      authority: ix://agent-ix/ix-board/FR-1573
    - id: capacity
      authority: ix://agent-ix/ix-board/FR-1573
    - id: source_clock
      authority: ix://agent-ix/ix-board/FR-1573
    - id: lane_control
      authority: ix://agent-ix/ix-board/FR-1573
    - id: cleanup_requester
      authority: ix://agent-ix/ix-board/FR-1573
  transitions:
    - id: M13-T01S
      operation: m13_t01s
      guard_mode: clause
      event: ix://agent-ix/ix-build/E080
      actor: host_metrics
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T02S
      operation: m13_t02s
      guard_mode: clause
      event: ix://agent-ix/ix-build/E080
      actor: host_metrics
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T01I
      operation: m13_t01i
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E130
      actor: local_inventory
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T02I
      operation: m13_t02i
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E130
      actor: local_inventory
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T04S
      operation: m13_t04s
      guard_mode: clause
      event: ix://agent-ix/dev-team/E141
      actor: role_launcher
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T04I
      operation: m13_t04i
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E130
      actor: local_inventory
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T05R
      operation: m13_t05r
      guard_mode: clause
      event: ix://agent-ix/ix-board/E208
      actor: release_owner
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T05I
      operation: m13_t05i
      guard_mode: clause
      event: ix://agent-ix/ix-runtime/E130
      actor: local_inventory
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T05C
      operation: m13_t05c
      guard_mode: clause
      event: ix://agent-ix/dev-team/E207
      actor: resource_owner
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T06A
      operation: m13_t06a
      guard_mode: clause
      event: ix://agent-ix/ix-board/E082
      actor: capacity
      permitted_effects: []
      emitted_events: []
    - id: M13-T14A
      operation: m13_t14a
      guard_mode: clause
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T06F
      operation: m13_t06f
      guard_mode: clause
      event: ix://agent-ix/ix-board/E082
      actor: capacity
      permitted_effects: []
      emitted_events: []
    - id: M13-T14F
      operation: m13_t14f
      guard_mode: clause
      event: ix://agent-ix/dev-team/E002
      actor: source_clock
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T07
      operation: m13_t07
      guard_mode: clause
      event: ix://agent-ix/ix-build/E080
      actor: host_metrics
      permitted_effects: []
      emitted_events: []
    - id: M13-T08
      operation: m13_t08
      guard_mode: clause
      event: ix://agent-ix/ix-build/E080
      actor: host_metrics
      permitted_effects: []
      emitted_events: []
    - id: M13-T10
      operation: m13_t10
      guard_mode: clause
      event: ix://agent-ix/ix-board/E063
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T11
      operation: m13_t11
      guard_mode: clause
      event: ix://agent-ix/ix-board/E061
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T13
      operation: m13_t13
      guard_mode: clause
      event: ix://agent-ix/ix-board/E061
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T16
      operation: m13_t16
      guard_mode: clause
      event: ix://agent-ix/ix-board/E064
      actor: lane_control
      permitted_effects: []
      emitted_events: []
    - id: M13-T12MP
      operation: m13_t12mp
      guard_mode: clause
      event: ix://agent-ix/ix-board/E060
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12MR
      operation: m13_t12mr
      guard_mode: clause
      event: ix://agent-ix/ix-board/E064
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T15M
      operation: m13_t15m
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
    - id: M13-T09A
      operation: m13_t09a
      guard_mode: clause
      event: ix://agent-ix/ix-board/E062
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12AP
      operation: m13_t12ap
      guard_mode: clause
      event: ix://agent-ix/ix-board/E060
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12AR
      operation: m13_t12ar
      guard_mode: clause
      event: ix://agent-ix/ix-board/E064
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T15A
      operation: m13_t15a
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
    - id: M13-T09F
      operation: m13_t09f
      guard_mode: clause
      event: ix://agent-ix/ix-board/E062
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12FP
      operation: m13_t12fp
      guard_mode: clause
      event: ix://agent-ix/ix-board/E060
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12FR
      operation: m13_t12fr
      guard_mode: clause
      event: ix://agent-ix/ix-board/E064
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T15F
      operation: m13_t15f
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
    - id: M13-T09O
      operation: m13_t09o
      guard_mode: clause
      event: ix://agent-ix/ix-board/E062
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12OP
      operation: m13_t12op
      guard_mode: clause
      event: ix://agent-ix/ix-board/E060
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T12OR
      operation: m13_t12or
      guard_mode: clause
      event: ix://agent-ix/ix-board/E064
      actor: lane_control
      permitted_effects: []
      emitted_events: [ix://agent-ix/ix-board/E081]
    - id: M13-T15O
      operation: m13_t15o
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
    - id: M13-T15D
      operation: m13_t15d
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
    - id: M13-T15U
      operation: m13_t15u
      guard_mode: clause
      event: ix://agent-ix/dev-team/E206
      actor: cleanup_requester
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: FreshCompleteRoom
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: FreshCompleteFull
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: InventoryFreshCompleteRoom
      evidence:
        - fact: ix://agent-ix/ix-runtime/E130
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-build/E080
          authority: ix://agent-ix/ix-build/M38-agent
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: InventoryFreshCompleteFull
      evidence:
        - fact: ix://agent-ix/ix-runtime/E130
          authority: ix://agent-ix/ix-runtime/M26
        - fact: ix://agent-ix/ix-build/E080
          authority: ix://agent-ix/ix-build/M38-agent
        - fact: ix://agent-ix/ix-board/FR-1572
          authority: ix://agent-ix/ix-board/FR-1572
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: OverloadVerified
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: SourceExpiryCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: OverloadCleared
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: OverloadStillCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: ControlDrainSettled
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: ControlEnabledCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: RetiredIdentity
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: ControlRestrictsCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: PendingCleanupExact
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
    - clause: ControlDrainCurrent
      evidence:
        - fact: ix://agent-ix/ix-board/FR-1573
          authority: ix://agent-ix/ix-board/FR-1573
      on_unknown: wait-for-evidence
  clocks: []
---
# [M13-LaneResourceStatus] M13 Lane resource status

[Owning specification](FR-1573-capacity-and-discovery.md) records guard evidence, operating effects, migrations, and diagnostic rows that select no state advance. The numbered event IDs are provisional reference bindings until the shared catalogue and exact production authorities are approved. Each local candidate input lists its own wire and authority dependencies without claiming a catalogue allocation.

The continuous lane/resource status has no terminal status. A retired lane's Unavailable is final by its M09 identity and cannot be resumed. Separate capacity results and accurate cleanup evidence do not grant an admission.

On a qualified M13-T12 pause branch, the current M09 Paused control record supplies evidence for E081 `unavailable`. The projection names the exact lane, resource, source and applicable rule. An independently current measurement can supply `available_capacity`, including measured zero, while the pause suppresses offers and preserves custody.

## Diagram

```mermaid
stateDiagram-v2
    [*] --> Unmeasured
    Unmeasured --> Available
    Unmeasured --> Full
    Available --> Full
    Full --> Available
    Available --> Overloaded
    Available --> Unmeasured
    Full --> Overloaded
    Full --> Unmeasured
    Overloaded --> Unmeasured
    Draining --> Unavailable
    Draining --> Unmeasured
    Unavailable --> Unmeasured
    Unmeasured --> Unavailable
    Available --> Draining
    Available --> Unavailable
    Full --> Draining
    Full --> Unavailable
    Overloaded --> Draining
    Overloaded --> Unavailable
```

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| freshcompleteroom_established | Boolean | 1..1 | |
| freshcompletefull_established | Boolean | 1..1 | |
| inventoryreadcurrent_established | Boolean | 1..1 | |
| overloadverified_established | Boolean | 1..1 | |
| sourceexpirycurrent_established | Boolean | 1..1 | |
| overloadcleared_established | Boolean | 1..1 | |
| overloadstillcurrent_established | Boolean | 1..1 | |
| controldrainsettled_established | Boolean | 1..1 | |
| controlenabledcurrent_established | Boolean | 1..1 | |
| retiredidentity_established | Boolean | 1..1 | |
| controlrestrictscurrent_established | Boolean | 1..1 | |
| pendingcleanupexact_established | Boolean | 1..1 | |
| controldraincurrent_established | Boolean | 1..1 | |

## Invariants

The properties are projections of positively qualified guards at one recorded revision. An unknown input remains unknown in the owning selector. The Boolean clause never converts it into a verified false or a permitted move.

For an E130-triggered comparison, verify the exact triggering inventory from the Runtime local session observer through M26. Bind the current parent session and generation, lane, quiescence watermark and complete coverage of relevant tools, child reservations and builds. Board joins that inventory to the separate current E080 host measurement, tying host, resource kind, sample revision and freshness to the same assessment. The current M12 assignment and reservation evidence and the M13 rule and custody comparison complete the join. Count each retained allocation and pending reservation once. Replay, stale scope, missing coverage or an unresolved join supplies no headroom finding. A lane with no verified classification remains Unmeasured. A held reservation or allocation still needs its owning release proof. The Runtime observer supplies inventory evidence and the ix-build host producer supplies measurement evidence. The Board capacity controller alone records the resulting E081.

### FreshCompleteRoom

Qualified current complete sources expose positive headroom for the exact declared work and resource kind under FR-1573. A role-dependent quote requires the current declaration and policy. An assignment-backed observation also requires the exact M12 role and task kind definitions and revisions and the matching case and case revision.

```filament
self.freshcompleteroom_established = true
```

### FreshCompleteFull

Qualified current complete sources prove exhausted headroom for the exact declared work and resource kind without overload. An unresolved kind or applicable policy supplies no proof of exhaustion for that quote.

```filament
self.freshcompletefull_established = true
```

### InventoryFreshCompleteRoom

The exact triggering E130 is current and complete for the assessed scope. The separate host measurement and current Board reservation and policy join prove positive headroom under FreshCompleteRoom.

```filament
self.inventoryreadcurrent_established = true and self.freshcompleteroom_established = true
```

### InventoryFreshCompleteFull

The exact triggering E130 is current and complete for the assessed scope. The separate host measurement and current Board reservation and policy join prove exhausted headroom without overload under FreshCompleteFull.

```filament
self.inventoryreadcurrent_established = true and self.freshcompletefull_established = true
```

### OverloadVerified

Fresh complete current evidence confirms a declared limit breach on the exact affected allocations.

```filament
self.overloadverified_established = true
```

### SourceExpiryCurrent

The owner-issued expiry names the exact measurement used by this snapshot and leaves no current qualifying measurement.

```filament
self.sourceexpirycurrent_established = true
```

### OverloadCleared

Qualified measurements and owner-approved margin show verified recovery of this exact overload. Clearance establishes Unmeasured until a separate fresh complete reclassification. It establishes neither Full nor Available.

```filament
self.overloadcleared_established = true
```

### OverloadStillCurrent

Qualified new evidence confirms the named overload still applies.

```filament
self.overloadstillcurrent_established = true
```

### ControlDrainSettled

Current E063 and exact custody dispositions establish completed drain.

```filament
self.controldrainsettled_established = true
```

### ControlEnabledCurrent

Current authority is Enabled at the exact lane identity; the lane was not retired.

```filament
self.controlenabledcurrent_established = true
```

### RetiredIdentity

This qualified E064 confirms the exact distinct retired lane identity.

```filament
self.retiredidentity_established = true
```

### ControlRestrictsCurrent

Verified M09 control disallows this lane identity; a state change preserves its outstanding custodians.

```filament
self.controlrestrictscurrent_established = true
```

### PendingCleanupExact

The request names a current held resource. Release is not yet proven.

```filament
self.pendingcleanupexact_established = true
```

### ControlDrainCurrent

The E062 current authoritative transition concerns this exact lane and marks it Draining.

```filament
self.controldraincurrent_established = true
```

## Operations

### m13_t01s

M13-T01S records the qualified E080 boundary for Unmeasured to Available.  See the owning specification for input and effect details.

Pre: FreshCompleteRoom

### m13_t02s

M13-T02S records the qualified E080 boundary for Unmeasured to Full.  See the owning specification for input and effect details.

Pre: FreshCompleteFull

### m13_t01i

M13-T01I records the qualified E130 boundary for Unmeasured to Available.  See the owning specification for input and effect details.

Pre: InventoryFreshCompleteRoom

### m13_t02i

M13-T02I records the qualified E130 boundary for Unmeasured to Full.  See the owning specification for input and effect details.

Pre: InventoryFreshCompleteFull

### m13_t04s

M13-T04S records the qualified E141 boundary for Available to Full.  See the owning specification for input and effect details.

Pre: FreshCompleteFull

### m13_t04i

M13-T04I records the qualified E130 boundary for Available to Full.  See the owning specification for input and effect details.

Pre: InventoryFreshCompleteFull

### m13_t05r

M13-T05R records the qualified E208 boundary for Full to Available.  See the owning specification for input and effect details.

Pre: FreshCompleteRoom

### m13_t05i

M13-T05I records the qualified E130 boundary for Full to Available.  See the owning specification for input and effect details.

Pre: InventoryFreshCompleteRoom

### m13_t05c

M13-T05C records the qualified E207 boundary for Full to Available.  See the owning specification for input and effect details.

Pre: FreshCompleteRoom

### m13_t06a

M13-T06A records the qualified E082 boundary for Available to Overloaded.  See the owning specification for input and effect details.

Pre: OverloadVerified

### m13_t14a

M13-T14A records the qualified E002 boundary for Available to Unmeasured.  See the owning specification for input and effect details.

Pre: SourceExpiryCurrent

### m13_t06f

M13-T06F records the qualified E082 boundary for Full to Overloaded.  See the owning specification for input and effect details.

Pre: OverloadVerified

### m13_t14f

M13-T14F records the qualified E002 boundary for Full to Unmeasured.  See the owning specification for input and effect details.

Pre: SourceExpiryCurrent

### m13_t07

M13-T07 records qualified E080 clearance for Overloaded to Unmeasured. This transition emits no authoritative classification or capacity offer.

Pre: OverloadCleared

### m13_t08

M13-T08 records the qualified E080 boundary for Overloaded to Overloaded.  See the owning specification for input and effect details.

Pre: OverloadStillCurrent

### m13_t10

M13-T10 records the qualified E063 boundary for Draining to Unavailable.  See the owning specification for input and effect details.

Pre: ControlDrainSettled

### m13_t11

M13-T11 records the qualified E061 boundary for Draining to Unmeasured.  See the owning specification for input and effect details.

Pre: ControlEnabledCurrent

### m13_t13

M13-T13 records the qualified E061 boundary for Unavailable to Unmeasured.  See the owning specification for input and effect details.

Pre: ControlEnabledCurrent

### m13_t16

M13-T16 records the qualified E064 boundary for Unavailable to Unavailable.  See the owning specification for input and effect details.

Pre: RetiredIdentity

### m13_t12mp

M13-T12MP records the qualified E060 boundary for Unmeasured to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t12mr

M13-T12MR records the qualified E064 boundary for Unmeasured to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t15m

M13-T15M records the qualified E206 boundary for Unmeasured to Unmeasured.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

### m13_t09a

M13-T09A records the qualified E062 boundary for Available to Draining.  See the owning specification for input and effect details.

Pre: ControlDrainCurrent

### m13_t12ap

M13-T12AP records the qualified E060 boundary for Available to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t12ar

M13-T12AR records the qualified E064 boundary for Available to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t15a

M13-T15A records the qualified E206 boundary for Available to Available.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

### m13_t09f

M13-T09F records the qualified E062 boundary for Full to Draining.  See the owning specification for input and effect details.

Pre: ControlDrainCurrent

### m13_t12fp

M13-T12FP records the qualified E060 boundary for Full to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t12fr

M13-T12FR records the qualified E064 boundary for Full to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t15f

M13-T15F records the qualified E206 boundary for Full to Full.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

### m13_t09o

M13-T09O records the qualified E062 boundary for Overloaded to Draining.  See the owning specification for input and effect details.

Pre: ControlDrainCurrent

### m13_t12op

M13-T12OP records the qualified E060 boundary for Overloaded to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t12or

M13-T12OR records the qualified E064 boundary for Overloaded to Unavailable.  See the owning specification for input and effect details.

Pre: ControlRestrictsCurrent

### m13_t15o

M13-T15O records the qualified E206 boundary for Overloaded to Overloaded.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

### m13_t15d

M13-T15D records the qualified E206 boundary for Draining to Draining.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

### m13_t15u

M13-T15U records the qualified E206 boundary for Unavailable to Unavailable.  See the owning specification for input and effect details.

Pre: PendingCleanupExact

## States

| State | Description |
|---|---|
| Unmeasured | No decision-ready measurement |
| Available | Current complete evidence permits a positive capacity finding |
| Full | Current complete evidence proves insufficient headroom |
| Overloaded | An exact qualified limit breach |
| Draining | M09 drain restricts new allocations |
| Unavailable | Verified control has disabled offers |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Unmeasured | Available | m13_t01s | FreshCompleteRoom | |
| Unmeasured | Full | m13_t02s | FreshCompleteFull | |
| Unmeasured | Available | m13_t01i | InventoryFreshCompleteRoom | |
| Unmeasured | Full | m13_t02i | InventoryFreshCompleteFull | |
| Available | Full | m13_t04s | FreshCompleteFull | |
| Available | Full | m13_t04i | InventoryFreshCompleteFull | |
| Full | Available | m13_t05r | FreshCompleteRoom | |
| Full | Available | m13_t05i | InventoryFreshCompleteRoom | |
| Full | Available | m13_t05c | FreshCompleteRoom | |
| Available | Overloaded | m13_t06a | OverloadVerified | |
| Available | Unmeasured | m13_t14a | SourceExpiryCurrent | |
| Full | Overloaded | m13_t06f | OverloadVerified | |
| Full | Unmeasured | m13_t14f | SourceExpiryCurrent | |
| Overloaded | Unmeasured | m13_t07 | OverloadCleared | |
| Overloaded | Overloaded | m13_t08 | OverloadStillCurrent | |
| Draining | Unavailable | m13_t10 | ControlDrainSettled | |
| Draining | Unmeasured | m13_t11 | ControlEnabledCurrent | |
| Unavailable | Unmeasured | m13_t13 | ControlEnabledCurrent | |
| Unavailable | Unavailable | m13_t16 | RetiredIdentity | |
| Unmeasured | Unavailable | m13_t12mp | ControlRestrictsCurrent | |
| Unmeasured | Unavailable | m13_t12mr | ControlRestrictsCurrent | |
| Unmeasured | Unmeasured | m13_t15m | PendingCleanupExact | |
| Available | Draining | m13_t09a | ControlDrainCurrent | |
| Available | Unavailable | m13_t12ap | ControlRestrictsCurrent | |
| Available | Unavailable | m13_t12ar | ControlRestrictsCurrent | |
| Available | Available | m13_t15a | PendingCleanupExact | |
| Full | Draining | m13_t09f | ControlDrainCurrent | |
| Full | Unavailable | m13_t12fp | ControlRestrictsCurrent | |
| Full | Unavailable | m13_t12fr | ControlRestrictsCurrent | |
| Full | Full | m13_t15f | PendingCleanupExact | |
| Overloaded | Draining | m13_t09o | ControlDrainCurrent | |
| Overloaded | Unavailable | m13_t12op | ControlRestrictsCurrent | |
| Overloaded | Unavailable | m13_t12or | ControlRestrictsCurrent | |
| Overloaded | Overloaded | m13_t15o | PendingCleanupExact | |
| Draining | Draining | m13_t15d | PendingCleanupExact | |
| Unavailable | Unavailable | m13_t15u | PendingCleanupExact | |
