---
id: M05
title: "M05 Start and replenishment grant"
type: state_machine
object: state_machine
relationships:
  - type: consumes
    target: ix://agent-ix/ix-board-events/E031
  - type: consumes
    target: ix://agent-ix/ix-board-events/E032
  - type: consumes
    target: ix://agent-ix/ix-board-events/E033
  - type: consumes
    target: ix://agent-ix/ix-board-events/E034
  - type: consumes
    target: ix://agent-ix/ix-board-events/E035
  - type: consumes
    target: ix://agent-ix/ix-board-events/E036
  - type: consumes
    target: ix://agent-ix/ix-board-events/E037
  - type: consumes
    target: ix://agent-ix/ix-board-events/E085
  - type: consumes
    target: ix://agent-ix/ix-board-events/E328
  - type: raises
    target: ix://agent-ix/ix-board-events/E036
  - type: raises
    target: ix://agent-ix/ix-board-events/E037
operating_contract:
  owner: ix://agent-ix/ix-board/board-grant-controller
  subject: ix://agent-ix/ix-board/approval-identity
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "2e72f7cbee97e5135a7c0db2da60fccd33b204ea"
  initial_state: Proposed
  terminal_states: [Spent, Exhausted, Revoked, Expired]
  actors:
    - id: planner
      authority: ix://agent-ix/ix-board/M05-planner
    - id: coordinator_or_authorized_project_controller
      authority: ix://agent-ix/ix-board/M05-coordinator-or-authorized-project-controller
    - id: board
      authority: ix://agent-ix/ix-board/M05-board
    - id: board_grant_controller
      authority: ix://agent-ix/ix-board/M05-board-grant-controller
    - id: board_clock
      authority: ix://agent-ix/ix-board/M05-board-clock
    - id: grant_projection_reader
      authority: ix://agent-ix/ix-board/M05-grant-projection-reader
  transitions:
    - id: M05-T03
      operation: m05_t03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E033
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M05-T04
      operation: m05_t04
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E034
      actor: coordinator_or_authorized_project_controller
      permitted_effects: []
      emitted_events: []
    - id: M05-T06-01
      operation: m05_t06_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E035
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M05-T06-02
      operation: m05_t06_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E035
      actor: board
      permitted_effects: []
      emitted_events: []
    - id: M05-T09-01
      operation: m05_t09_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E036
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T09-02
      operation: m05_t09_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E036
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T09-03
      operation: m05_t09_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E036
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T09-04
      operation: m05_t09_04
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E036
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T10-01
      operation: m05_t10_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E328
      actor: board_grant_controller
      permitted_effects: []
      emitted_events: []
    - id: M05-T10-02
      operation: m05_t10_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E328
      actor: board_grant_controller
      permitted_effects: []
      emitted_events: []
    - id: M05-T10-03
      operation: m05_t10_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E328
      actor: board_grant_controller
      permitted_effects: []
      emitted_events: []
    - id: M05-T10-04
      operation: m05_t10_04
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E328
      actor: board_grant_controller
      permitted_effects: []
      emitted_events: []
    - id: M05-T11
      operation: m05_t11
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E085
      actor: board_clock
      permitted_effects: []
      emitted_events: []
    - id: M05-T12-01
      operation: m05_t12_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T12-02
      operation: m05_t12_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T13-01
      operation: m05_t13_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T13-02
      operation: m05_t13_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T13-03
      operation: m05_t13_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T13-04
      operation: m05_t13_04
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T15-01
      operation: m05_t15_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T15-02
      operation: m05_t15_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T15-03
      operation: m05_t15_03
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E037
      actor: grant_projection_reader
      permitted_effects: []
      emitted_events: []
    - id: M05-T18-01
      operation: m05_t18_01
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E031
      actor: planner
      permitted_effects: []
      emitted_events: []
    - id: M05-T18-02
      operation: m05_t18_02
      guard_mode: clause
      event: ix://agent-ix/ix-board-events/E031
      actor: planner
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: M05Guard03
      evidence:
        - fact: ix://agent-ix/ix-board-events/E033
          authority: ix://agent-ix/ix-board/M05-planner
          freshness_rule: ix://agent-ix/ix-board/M05-T03-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard04
      evidence:
        - fact: ix://agent-ix/ix-board-events/E034
          authority: ix://agent-ix/ix-board/M05-coordinator-or-authorized-project-controller
          freshness_rule: ix://agent-ix/ix-board/M05-T04-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard06Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E035
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T06-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard06Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E035
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T06-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard09Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E036
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T09-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard09Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E036
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T09-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard09Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E036
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T09-03-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard09Branch4
      evidence:
        - fact: ix://agent-ix/ix-board-events/E036
          authority: ix://agent-ix/ix-board/M05-board
          freshness_rule: ix://agent-ix/ix-board/M05-T09-04-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard10Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E328
          authority: ix://agent-ix/ix-board/M05-board-grant-controller
          freshness_rule: ix://agent-ix/ix-board/M05-T10-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard10Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E328
          authority: ix://agent-ix/ix-board/M05-board-grant-controller
          freshness_rule: ix://agent-ix/ix-board/M05-T10-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard10Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E328
          authority: ix://agent-ix/ix-board/M05-board-grant-controller
          freshness_rule: ix://agent-ix/ix-board/M05-T10-03-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard10Branch4
      evidence:
        - fact: ix://agent-ix/ix-board-events/E328
          authority: ix://agent-ix/ix-board/M05-board-grant-controller
          freshness_rule: ix://agent-ix/ix-board/M05-T10-04-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard11
      evidence:
        - fact: ix://agent-ix/ix-board-events/E085
          authority: ix://agent-ix/ix-board/M05-board-clock
          freshness_rule: ix://agent-ix/ix-board/M05-T11-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard12Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T12-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard12Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T12-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard13Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T13-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard13Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T13-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard13Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T13-03-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard13Branch4
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T13-04-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard15Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T15-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard15Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T15-02-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard15Branch3
      evidence:
        - fact: ix://agent-ix/ix-board-events/E037
          authority: ix://agent-ix/ix-board/M05-grant-projection-reader
          freshness_rule: ix://agent-ix/ix-board/M05-T15-03-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard18Branch1
      evidence:
        - fact: ix://agent-ix/ix-board-events/E031
          authority: ix://agent-ix/ix-board/M05-planner
          freshness_rule: ix://agent-ix/ix-board/M05-T18-01-evidence
      on_unknown: wait-for-evidence
    - clause: M05Guard18Branch2
      evidence:
        - fact: ix://agent-ix/ix-board-events/E031
          authority: ix://agent-ix/ix-board/M05-planner
          freshness_rule: ix://agent-ix/ix-board/M05-T18-02-evidence
      on_unknown: wait-for-evidence
  clocks:
    - id: claim_due
      authority: ix://agent-ix/ix-board/M05-deadline-owner
      starts_on: ix://agent-ix/ix-board-events/E035
      expires_as: ix://agent-ix/ix-board-events/E085
      duration_rule: ix://agent-ix/ix-board/M05-clock-claim-due
      cancel_on: [ix://agent-ix/ix-board-events/E036]
---
# [M05] Start and replenishment grant

Design ticket SWM-1558. Board owner `board-grant-controller` governs `approval-identity`.
The installed draft SWM-1545 reader validates this state machine against the FR-020 design at `2e72f7cbee97e5135a7c0db2da60fccd33b204ea`. The event audit uses the provisional FR-1546 catalogue in the private Board-events audit namespace. The approved catalogue publication and owner codec bindings replace that namespace before enforcement. Neither this candidate nor tracker prose is a live rule source.

## Responsibility and boundaries

The owner verifies exact subject, revision, event, actor and receipts before selecting and committing a transition. Adjacent responsibilities belong to M03, M04, M06, M09, M12, M14 and M49. Keep producer facts, Board decisions, protected intent, provider readback and durable process moves distinct. The owner records a verified provider effect even when case authority cannot be established. No action is authorized by deduplication, deadline passage, ticket prose, a conflicting observation or a guard lookup failure.

## Assignment grant preparation and settlement

The M05 grant controller records a durable preparation receipt from the exact T06 claim before M12 requests settlement. It verifies that this original claim still holds the member, the grant policy authorizes consumption for the original reservation, and the compared revisions and plan scope are current. Preparation reserves the member without changing its spend count or creating an epoch. E035 and E072 identify the original claim and reservation. Neither constitutes the preparation receipt.

| Preparation receipt coordinate | Exact Board readback |
| --- | --- |
| Authority and identity | Grant-controller decision and immutable receipt identity for the original operation lookup |
| Grant and member | Grant ID and expected revision, member ID, claim ID, recorded grant-policy decision, and current disposition of any pending ending reason |
| Assignment reservation | Original proposal or append, reservation ID and expected revision, fixed ordered member set, lane and program and plan revisions |

The Board settlement transaction compares the current owning M05 grant and exact receipt for each consumed member together with the owning M12 reservation, ticket and assignment revisions. Missing, stale or conflicting preparation prevents the entire transaction. A newly recorded T14 or T16 changes the compared grant revision. M05 must requalify the exact held original claim and the pending ending disposition at that revision before the original operation can commit. A pending ending cannot authorize a new claim. If the policy precludes settlement, T10 still requires exact final non-commit and a fence against late application.

At the single durable commit point, the owning M05 logic records each permanent spend and its resulting grant revision. The owning M12 logic issues the corresponding epochs and records the assignment disposition. The same transaction records the original outcome and stable E036 `grant.consumed` and E073 `assignment.committed` outbox identities. An append records E074 for the assignment projection, with E036 for newly consumed members. E036 and E073 project that one commit. Each event is published under its own stable identity after durable commit and can be delivered independently. Decision-ready readback of either event must resolve one complete authoritative record. No observable authority or permanent spend can come from a preparation, partial write or unmatched event. The transaction invokes each owner's independently checked authority. Neither owner can independently post the other owner's disposition.

D-024 defers an ending disposition against the outstanding claim until the joint commit or final non-commit. M12 retains assignment fencing authority. M05 T09 reads and projects the already-recorded grant result using the exact E036 identity, source claim, source and target grant revisions, and canonical joint receipt. A missing paired publication does not delay proof if the exact canonical commit is readable. A late, duplicate or reordered observation cannot author a second grant write or require acting on E073. An unreadable original result stays in reconciliation using the same lookup and reservation. The preparation and commit correlation are local Board records. External catalogue owner approval is required for E035/E036/E072/E073/E074 codec correlation and producer/consumer bindings before enforcement.

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Proposed: verified creation
    Proposed --> Approved: E033
    Approved --> Enabled: E034
    Enabled --> Claimed: E035
    PartlyConsumed --> Claimed: E035
    Claimed --> Spent: E036
    Claimed --> Revoked: E036
    Claimed --> Expired: E036
    Claimed --> PartlyConsumed: E036
    Claimed --> Revoked: E328
    Claimed --> Expired: E328
    Claimed --> Enabled: E328
    Claimed --> PartlyConsumed: E328
    Enabled --> Exhausted: E037
    PartlyConsumed --> Exhausted: E037
    Proposed --> Revoked: E037
    Approved --> Revoked: E037
    Enabled --> Revoked: E037
    PartlyConsumed --> Revoked: E037
    Approved --> Expired: E037
    Enabled --> Expired: E037
    PartlyConsumed --> Expired: E037
    Spent --> [*]
    Exhausted --> [*]
    Revoked --> [*]
    Expired --> [*]
```

## Properties

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| subject_revision | Integer | 1..1 | min: 0 |
| m05_t03_verified | Boolean | 0..1 |  |
| m05_t04_verified | Boolean | 0..1 |  |
| m05_t06_01_verified | Boolean | 0..1 |  |
| m05_t06_02_verified | Boolean | 0..1 |  |
| m05_t09_01_verified | Boolean | 0..1 |  |
| m05_t09_02_verified | Boolean | 0..1 |  |
| m05_t09_03_verified | Boolean | 0..1 |  |
| m05_t09_04_verified | Boolean | 0..1 |  |
| m05_t10_01_verified | Boolean | 0..1 |  |
| m05_t10_02_verified | Boolean | 0..1 |  |
| m05_t10_03_verified | Boolean | 0..1 |  |
| m05_t10_04_verified | Boolean | 0..1 |  |
| m05_t11_verified | Boolean | 0..1 |  |
| m05_t12_01_verified | Boolean | 0..1 |  |
| m05_t12_02_verified | Boolean | 0..1 |  |
| m05_t13_01_verified | Boolean | 0..1 |  |
| m05_t13_02_verified | Boolean | 0..1 |  |
| m05_t13_03_verified | Boolean | 0..1 |  |
| m05_t13_04_verified | Boolean | 0..1 |  |
| m05_t15_01_verified | Boolean | 0..1 |  |
| m05_t15_02_verified | Boolean | 0..1 |  |
| m05_t15_03_verified | Boolean | 0..1 |  |
| m05_t18_01_verified | Boolean | 0..1 |  |
| m05_t18_02_verified | Boolean | 0..1 |  |

An optional projected guard field is present only after the named owner has normalized the entire branch condition against one exact immutable evidence snapshot. Verified false and absence remain distinct. A field is never a caller-supplied permission. If required evidence is missing, stale or contradictory, the FR-020 selector evaluates the guard as unknown before checking its Boolean projection.

## Invariants

### M05Guard03

G05-planner, G05-scope-current, G05-lanes-eligible.

```filament
self.m05_t03_verified = true
```

### M05Guard04

G05-predecessor-done, G05-scope-current.

```filament
self.m05_t04_verified = true
```

### M05Guard06Branch1

G05-member-unspent, G05-one-claim and G05-lane-named, with current grant and plan revision and an exact M12 reservation binding.

```filament
self.m05_t06_01_verified = true
```

### M05Guard06Branch2

G05-member-unspent, G05-one-claim and G05-lane-named, with current grant and plan revision and an exact M12 reservation binding.

```filament
self.m05_t06_02_verified = true
```

### M05Guard09Branch1

Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. The confirmed spend consumes the last unspent member.

```filament
self.m05_t09_01_verified = true
```

### M05Guard09Branch2

Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and the effective pending ending reason is revocation.

```filament
self.m05_t09_02_verified = true
```

### M05Guard09Branch3

Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and the effective pending ending reason is expiry.

```filament
self.m05_t09_03_verified = true
```

### M05Guard09Branch4

Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and no pending ending reason applies.

```filament
self.m05_t09_04_verified = true
```

### M05Guard10Branch1

G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit The effective pending ending reason is revocation.

```filament
self.m05_t10_01_verified = true
```

### M05Guard10Branch2

G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit The effective pending ending reason is expiry.

```filament
self.m05_t10_02_verified = true
```

### M05Guard10Branch3

G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit No pending ending reason applies and no member is spent.

```filament
self.m05_t10_03_verified = true
```

### M05Guard10Branch4

G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit No pending ending reason applies and a member is already spent.

```filament
self.m05_t10_04_verified = true
```

### M05Guard11

E085 matches the exact still-current claim deadline and clock source.

```filament
self.m05_t11_verified = true
```

### M05Guard12Branch1

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source Enabled and target Exhausted.

```filament
self.m05_t12_01_verified = true
```

### M05Guard12Branch2

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source PartlyConsumed and target Exhausted.

```filament
self.m05_t12_02_verified = true
```

### M05Guard13Branch1

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source Proposed and target Revoked.

```filament
self.m05_t13_01_verified = true
```

### M05Guard13Branch2

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source Approved and target Revoked.

```filament
self.m05_t13_02_verified = true
```

### M05Guard13Branch3

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source Enabled and target Revoked.

```filament
self.m05_t13_03_verified = true
```

### M05Guard13Branch4

Exact durable E037 identity and the original M05-CommitGrantEnding receipt bind the same grant and revisions, with recorded source PartlyConsumed and target Revoked.

```filament
self.m05_t13_04_verified = true
```

### M05Guard15Branch1

Exact durable E037 with outcome expired and the grant controller's original terminal-disposition receipt. A clock observation alone cannot satisfy this projection.

```filament
self.m05_t15_01_verified = true
```

### M05Guard15Branch2

Exact durable E037 with outcome expired and the grant controller's original terminal-disposition receipt. A clock observation alone cannot satisfy this projection.

```filament
self.m05_t15_02_verified = true
```

### M05Guard15Branch3

Exact durable E037 with outcome expired and the grant controller's original terminal-disposition receipt. A clock observation alone cannot satisfy this projection.

```filament
self.m05_t15_03_verified = true
```

### M05Guard18Branch1

E031 exact governing successor; verify pinned scope and membership with G05-scope-current.

```filament
self.m05_t18_01_verified = true
```

### M05Guard18Branch2

E031 exact governing successor; verify pinned scope and membership with G05-scope-current.

```filament
self.m05_t18_02_verified = true
```

## Operations

### m05_t03

M05-T03 consumes E033 and conditionally records Approved under the declared Board authority.

Pre: M05Guard03

### m05_t04

M05-T04 consumes E034 and conditionally records Enabled under the declared Board authority.

Pre: M05Guard04

### m05_t06_01

M05-T06-01 consumes E035 and conditionally records Claimed under the declared Board authority.

Pre: M05Guard06Branch1

### m05_t06_02

M05-T06-02 consumes E035 and conditionally records Claimed under the declared Board authority.

Pre: M05Guard06Branch2

### m05_t09_01

M05-T09-01 projects Spent from E036 and exact joint commit readback. The grant spend and transition are already durable.

Pre: M05Guard09Branch1

### m05_t09_02

M05-T09-02 projects Revoked from E036 and exact joint commit readback. The grant spend and transition are already durable.

Pre: M05Guard09Branch2

### m05_t09_03

M05-T09-03 projects Expired from E036 and exact joint commit readback. The grant spend and transition are already durable.

Pre: M05Guard09Branch3

### m05_t09_04

M05-T09-04 projects PartlyConsumed from E036 and exact joint commit readback. The grant spend and transition are already durable.

Pre: M05Guard09Branch4

### m05_t10_01

M05-T10-01 consumes E328 and conditionally records Revoked under the declared Board authority.

Pre: M05Guard10Branch1

### m05_t10_02

M05-T10-02 consumes E328 and conditionally records Expired under the declared Board authority.

Pre: M05Guard10Branch2

### m05_t10_03

M05-T10-03 consumes E328 and conditionally records Enabled under the declared Board authority.

Pre: M05Guard10Branch3

### m05_t10_04

M05-T10-04 consumes E328 and conditionally records PartlyConsumed under the declared Board authority.

Pre: M05Guard10Branch4

### m05_t11

M05-T11 consumes E085 and conditionally records Claimed under the declared Board authority.

Pre: M05Guard11

### m05_t12_01

M05-T12-01 projects the original durable Exhausted result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard12Branch1

### m05_t12_02

M05-T12-02 projects the original durable Exhausted result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard12Branch2

### m05_t13_01

M05-T13-01 projects the original durable Revoked result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard13Branch1

### m05_t13_02

M05-T13-02 projects the original durable Revoked result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard13Branch2

### m05_t13_03

M05-T13-03 projects the original durable Revoked result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard13Branch3

### m05_t13_04

M05-T13-04 projects the original durable Revoked result from E037. It performs no grant write, claim operation, approval change or event publication.

Pre: M05Guard13Branch4

### m05_t15_01

M05-T15-01 projects the original durable Expired result from E037. It performs no clock evaluation, grant write, claim operation or event publication.

Pre: M05Guard15Branch1

### m05_t15_02

M05-T15-02 projects the original durable Expired result from E037. It performs no clock evaluation, grant write, claim operation or event publication.

Pre: M05Guard15Branch2

### m05_t15_03

M05-T15-03 projects the original durable Expired result from E037. It performs no clock evaluation, grant write, claim operation or event publication.

Pre: M05Guard15Branch3

### m05_t18_01

M05-T18-01 consumes E031 and conditionally records Enabled under the declared Board authority.

Pre: M05Guard18Branch1

### m05_t18_02

M05-T18-02 consumes E031 and conditionally records PartlyConsumed under the declared Board authority.

Pre: M05Guard18Branch2

## States

| State | Description |
| --- | --- |
| Proposed | A planner has defined a candidate fixed or project-start grant. |
| Approved | Planner approval is verified for exact scope, eligible lanes and members. |
| Enabled | At least one valid unspent member may be claimed. |
| Claimed | One exact outstanding assignment reservation pins a member and current generation. |
| PartlyConsumed | At least one member is permanently spent with remaining unspent members. |
| Spent | Every member is permanently consumed. |
| Exhausted | Some unspent members remain and no member can ever start. |
| Revoked | The owner's qualified revocation denies further grant use. |
| Expired | The exact declared grant deadline has been reached. |

## Transitions

| From | To | Trigger | Guard | Emits |
| --- | --- | --- | --- | --- |
| Proposed | Approved | m05_t03 | M05Guard03 |  |
| Approved | Enabled | m05_t04 | M05Guard04 |  |
| Enabled | Claimed | m05_t06_01 | M05Guard06Branch1 |  |
| PartlyConsumed | Claimed | m05_t06_02 | M05Guard06Branch2 |  |
| Claimed | Spent | m05_t09_01 | M05Guard09Branch1 |  |
| Claimed | Revoked | m05_t09_02 | M05Guard09Branch2 |  |
| Claimed | Expired | m05_t09_03 | M05Guard09Branch3 |  |
| Claimed | PartlyConsumed | m05_t09_04 | M05Guard09Branch4 |  |
| Claimed | Revoked | m05_t10_01 | M05Guard10Branch1 |  |
| Claimed | Expired | m05_t10_02 | M05Guard10Branch2 |  |
| Claimed | Enabled | m05_t10_03 | M05Guard10Branch3 |  |
| Claimed | PartlyConsumed | m05_t10_04 | M05Guard10Branch4 |  |
| Claimed | Claimed | m05_t11 | M05Guard11 |  |
| Enabled | Exhausted | m05_t12_01 | M05Guard12Branch1 |  |
| PartlyConsumed | Exhausted | m05_t12_02 | M05Guard12Branch2 |  |
| Proposed | Revoked | m05_t13_01 | M05Guard13Branch1 |  |
| Approved | Revoked | m05_t13_02 | M05Guard13Branch2 |  |
| Enabled | Revoked | m05_t13_03 | M05Guard13Branch3 |  |
| PartlyConsumed | Revoked | m05_t13_04 | M05Guard13Branch4 |  |
| Approved | Expired | m05_t15_01 | M05Guard15Branch1 |  |
| Enabled | Expired | m05_t15_02 | M05Guard15Branch2 |  |
| PartlyConsumed | Expired | m05_t15_03 | M05Guard15Branch3 |  |
| Enabled | Enabled | m05_t18_01 | M05Guard18Branch1 |  |
| PartlyConsumed | PartlyConsumed | m05_t18_02 | M05Guard18Branch2 |  |

## Operating row ledger

The Board grant controller owns M05-CommitGrantEnding. Exhaustion requires G05-no-eligible-member on the exact current grant and plan revisions. Revocation requires the exact authorized planner request, current grant revision and recorded reason. Approval loss for unclaimed members is part of the owning revocation commit. That boundary retains consumed members, the original disposition and its receipt. If a claim remains outstanding, use the separate qualified pending branch and settle the original claim through T09 or T10 before recording a terminal outcome. Journal E037 against the durable ending, with its exact source, target and outcome. T12, T13 and T15 only project that ending. M04 may independently qualify E329 for a Ready case, and the obligation authority may independently qualify E084 after verified lack of work.

| Row | From | Recorded event | Actor role | Guard and qualified evidence | To | Permitted effect or recorded observation | Event disposition |
| --- | --- | --- | --- | --- | --- | --- | --- |
| M05-T03 | Proposed | E033 `grant.approved` | Planner | `M05Guard03`. G05-planner, G05-scope-current, G05-lanes-eligible | Approved | none | E038 is evaluated by the planning controller on exact grant evidence. |
| M05-T04 | Approved | E034 `grant.enabled` | Coordinator or authorized project controller | `M05Guard04`. G05-predecessor-done, G05-scope-current | Enabled | none | None. |
| M05-T06-01 | Enabled | E035 `grant.claimed` | Board | `M05Guard06Branch1`. G05-member-unspent, G05-one-claim and G05-lane-named, with current grant and plan revision and an exact M12 reservation binding | Claimed | Atomically record the sole original grant/member claim. Route creation and readback of the M12 reservation. | E072 is the assignment controller's exactly scoped reservation evidence. |
| M05-T06-02 | PartlyConsumed | E035 `grant.claimed` | Board | `M05Guard06Branch2`. G05-member-unspent, G05-one-claim and G05-lane-named, with current grant and plan revision and an exact M12 reservation binding | Claimed | Atomically record the sole original grant/member claim. Route creation and readback of the M12 reservation. | E072 is the assignment controller's exactly scoped reservation evidence. |
| M05-T09-01 | Claimed | E036 `grant.consumed` | Grant projection reader | `M05Guard09Branch1`. Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. The confirmed spend consumes the last unspent member. | Spent | Project the already-recorded grant outcome and permanent spend from the joint commit. The accepted T14/T16 disposition is reflected in that outcome. | None. |
| M05-T09-02 | Claimed | E036 `grant.consumed` | Grant projection reader | `M05Guard09Branch2`. Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and the effective pending ending reason is revocation. | Revoked | Project the already-recorded grant outcome and permanent spend from the joint commit. The accepted T14/T16 disposition is reflected in that outcome. | None. |
| M05-T09-03 | Claimed | E036 `grant.consumed` | Grant projection reader | `M05Guard09Branch3`. Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and the effective pending ending reason is expiry. | Expired | Project the already-recorded grant outcome and permanent spend from the joint commit. The accepted T14/T16 disposition is reflected in that outcome. | None. |
| M05-T09-04 | Claimed | E036 `grant.consumed` | Grant projection reader | `M05Guard09Branch4`. Exact E036 and canonical joint commit readback bind the original claim, member, assignment, epoch and recorded source and target grant revisions. Unspent members remain and no pending ending reason applies. | PartlyConsumed | Project the already-recorded grant outcome and permanent spend from the joint commit. The accepted T14/T16 disposition is reflected in that outcome. | None. |
| M05-T10-01 | Claimed | E328 `grant.claim_released` | Board grant controller | `M05Guard10Branch1`. G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit The effective pending ending reason is revocation. | Revoked | Release only the original outstanding claim. Apply any pending ending reason after final non-commit readback. | None. |
| M05-T10-02 | Claimed | E328 `grant.claim_released` | Board grant controller | `M05Guard10Branch2`. G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit The effective pending ending reason is expiry. | Expired | Release only the original outstanding claim. Apply any pending ending reason after final non-commit readback. | None. |
| M05-T10-03 | Claimed | E328 `grant.claim_released` | Board grant controller | `M05Guard10Branch3`. G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit No pending ending reason applies and no member is spent. | Enabled | Release only the original outstanding claim. Apply any pending ending reason after final non-commit readback. | None. |
| M05-T10-04 | Claimed | E328 `grant.claim_released` | Board grant controller | `M05Guard10Branch4`. G05-claim-matches; refusal or cancellation is final and the original M12 assignment cannot subsequently commit No pending ending reason applies and a member is already spent. | PartlyConsumed | Release only the original outstanding claim. Apply any pending ending reason after final non-commit readback. | None. |
| M05-T11 | Claimed | E085 `intervention.due` | Board clock | `M05Guard11`. E085 matches the exact still-current claim deadline and clock source | Claimed | Open exact reconciliation obligation. Keep claim and generation until M12 settles it. | E084 belongs to the independent observation/deadline authority. |
| M05-T12-01 | Enabled | E037 `grant.ended` | Grant projection reader | `M05Guard12Branch1`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Exhausted | Project the recorded Exhausted state. | None. |
| M05-T12-02 | PartlyConsumed | E037 `grant.ended` | Grant projection reader | `M05Guard12Branch2`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Exhausted | Project the recorded Exhausted state. | None. |
| M05-T13-01 | Proposed | E037 `grant.ended` | Grant projection reader | `M05Guard13Branch1`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Revoked | Project the recorded Revoked state. | None. |
| M05-T13-02 | Approved | E037 `grant.ended` | Grant projection reader | `M05Guard13Branch2`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Revoked | Project the recorded Revoked state. | None. |
| M05-T13-03 | Enabled | E037 `grant.ended` | Grant projection reader | `M05Guard13Branch3`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Revoked | Project the recorded Revoked state. | None. |
| M05-T13-04 | PartlyConsumed | E037 `grant.ended` | Grant projection reader | `M05Guard13Branch4`. Exact original M05-CommitGrantEnding receipt, E037 identity and recorded source and target revisions. | Revoked | Project the recorded Revoked state. | None. |
| M05-T15-01 | Approved | E037 `grant.ended` | Grant projection reader | `M05Guard15Branch1`. Exact durable E037 outcome expired and original terminal-disposition receipt | Expired | Project the recorded Expired state. | None. |
| M05-T15-02 | Enabled | E037 `grant.ended` | Grant projection reader | `M05Guard15Branch2`. Exact durable E037 outcome expired and original terminal-disposition receipt | Expired | Project the recorded Expired state. | None. |
| M05-T15-03 | PartlyConsumed | E037 `grant.ended` | Grant projection reader | `M05Guard15Branch3`. Exact durable E037 outcome expired and original terminal-disposition receipt | Expired | Project the recorded Expired state. | None. |
| M05-T18-01 | Enabled | E031 `plan.revised` | Planner | `M05Guard18Branch1`. E031 exact governing successor; verify pinned scope and membership with G05-scope-current | Enabled | Record the new plan revision pin and route possible exhaustion to M05-CommitGrantEnding. | None. |
| M05-T18-02 | PartlyConsumed | E031 `plan.revised` | Planner | `M05Guard18Branch2`. E031 exact governing successor; verify pinned scope and membership with G05-scope-current | PartlyConsumed | Record the new plan revision pin and route possible exhaustion to M05-CommitGrantEnding. | None. |

Provider operations listed here are routed through the exact owning adapter. An operation that needs protected authority reserves it, dispatches once or reconciles the original, and verifies the provider readback before committing; the row description never bypasses that check. For a source row with several alternatives, the named event discriminator and verified current predicates identify one branch. Resolve bare event names to their issuer-qualified catalogue identities before comparison.

## Creation, refusal and recovery

| Draft row | Boundary | Basis |
| --- | --- | --- |
| M05-T01 | Creation or pre-creation refusal | E032 creates Proposed with a stable approval id, verified planner, permissible project and no overlap on this exact member space. |
| M05-T02 | Creation or pre-creation refusal | Verified overlap is a diagnostic refusal naming existing grants and members. Unknown overlap provides no create authority. |

| Diagnostic row | State | Input | Disposition |
| --- | --- | --- | --- |
| M05-T05 | Approved | E034 | Verified predecessor incomplete refuses enablement. Unknown predecessor state holds. |
| M05-T07 | Enabled, PartlyConsumed | E035 | A verified spent member refuses a new claim as already consumed. |
| M05-T08 | Claimed | E035 (second claim) | A second competing claim is refused while the original claim remains outstanding. |
| M05-T17 | PartlyConsumed, Spent | E078 `assignment.withdrawn` or E049 `change.returned` for a consumed member | Record withdrawal/return evidence without refunding spent authority. Spent remains terminal and no transition value is returned. |
| M05-T90 | Any recorded state | replayed issuer-qualified event | The same recorded result is returned. Replays carry the original event identity and never repeat a provider action. |
| M05-T91 | Any recorded state | event scoped to a stale revision or generation | Refuse this move with current evidence identity. Retain state, custody and original receipts. |
| M05-T92 | Any applicable candidate | guard input unavailable, stale, contradictory or wrong authority | Return unknown naming the missing or conflicting facts. Publish a diagnostic record only; a separate authorized move can later route an obligation. |

A verified impossible alternative is a diagnostic outcome. An unknown prerequisite stays unknown. Exact ineffective readback, lost receipts, crash, stale lease, cancelled requests and competing claims are reconciled against the original attempt via M31 and the subject owner. An event without a declared applicable row gives a no-effect refusal. No terminal state admits a new protected execution move; a terminal diagnostic can still retain separately attributed evidence.

## Guard evidence register

| Guard input | Verified condition | Evidence and authority | Unknown or refusal disposition in source |
| --- | --- | --- | --- |
| G05-planner | Actor is the verified planner of the program | M03, Relay identity | refuse |
| G05-project-permitted | The project is in the program scope | M03 | no move |
| G05-no-overlap | No other non-terminal grant names the same ticket or project | Grant store, conditional write | refuse |
| G05-scope-current | The grant's program and plan revision pins equal the current ones, or every named ticket is still a member | M03, M04 | no move |
| G05-lanes-eligible | Every named lane is on the roster and Enabled | M03, M09 | no move |
| G05-predecessor-done | The grant's declared predecessor (a Block or project) is complete | M04, M06 | no move |
| G05-member-unspent | The ticket or project has not been consumed under this grant | Grant record | false |
| G05-one-claim | No other claim on this grant is outstanding | Grant store, conditional write | refuse |
| G05-lane-named | The claiming lane is one the grant permits | Grant record | false |
| G05-claim-matches | The claim id equals the outstanding claim | Grant record | refuse |
| G05-no-eligible-member | Unspent members exist but none can ever start (cancelled, removed from the plan) | M04, M06 | no move |
| G05-expiry-reached | The declared expiry has passed | Board clock, expiry in the grant | false |

The source descriptions of false or refusal apply only when the named authority verifies the negative. A missing fact remains unknown and returns its expected source and owner. Current subject revision, actor binding, event producer and receipt identity apply to all conditions.

## Clock ownership

| Clock | Start | Expiry | Cancellation anchor | Operating rule and status |
| --- | --- | --- | --- | --- |
| Grant expiry | Exact approved grant with an optional explicit absolute deadline | Qualified expiry evidence pending catalogue binding | Exact grant terminal decision or superseded deadline | D-023 provisionally makes expiry optional and defaults to no expiry. A configured expiry is an explicit owning grant-policy parameter. Board verifies its exact deadline, grant and revision through the owning clock provider. A deadline cannot itself produce E037, spend a member, release a claim or reassign the member. |
| claim_due | E035 | E085 | E036 | Proposed five elapsed minutes from durable claim creation on Board authoritative clock; scope is exact grant, member, claim, lane and reservation. Any issued epoch is recorded only in the joint settlement. Canonical joint spend, E328 verified release or qualifying concluded disposition invalidates that clock. E036 observes the spend even if delivered late. E085 triggers reconciliation only. |

## Payload and producer bindings

| Draft event reference | Publisher | Subject | Envelope coordinates | Logical payload fields (draft schema) |
| --- | --- | --- | --- | --- |
| E031 `plan.revised` | Planner | `plan` | — | `previous_revision:PlanRevision`, `current_revision:PlanRevision`, `changed_members:PlanItemRef[]` |
| E032 `grant.proposed` | Planner | `approval` | P? | `grant_kind:GrantKind`, `tickets:Ticket[]`, `project:ProjectRef`, `lanes:LaneAddress[]`, `limits:PolicyRef` |
| E033 `grant.approved` | Planner | `approval` | P | `grant:Approval`, `scope_revision:ProgramRevision`, `approval_evidence:EvidenceRef[]` |
| E034 `grant.enabled` | Coordinator or authorized project controller | `approval` | P? | `grant:Approval`, `activation_revision:Revision` |
| E035 `grant.claimed` | Board | `approval` | P? | `grant:Approval`, `target:Choice(ticket:Ticket,project:ProjectRef)`, `claim:GrantClaimRef` |
| E036 `grant.consumed` | Board after durable spend | `approval` | P? | `grant:Approval`, `spent_member:SubjectRef`, `receipt:Choice(assignment:Assignment,project:ProviderReceipt)`. The assignment alternative requires identity correlation to the exact canonical joint commit. |
| E037 `grant.ended` | Board grant controller after durable disposition | `approval` | P? | `grant:Approval`, `outcome:enum(exhausted,revoked,expired)`. Qualify identity and original terminal-disposition receipt by owning journal readback. The planner authorizes revocation at its request boundary. |
| E085 `intervention.due` | Board deadline evaluator | `obligation` | P? | `condition:Obligation`, `due_at:Instant`, `proposed_action:ActionKind` |
| E328 `grant.claim_released` | Board grant controller | `approval` | P? | `grant:Approval`, `claim:GrantClaimRef`, `reason:Reason` |

These are logical fields and requiredness from the current catalogue draft. Decode by the owning versioned adapter, then verify identity, producer and scope. Unapproved field proposals, producer/consumer conflicts or failed cross-joins hold the affected row. Provider receipts and derived Board process events preserve separate issuer-qualified IDs.

## Case invariants and implementation boundary

a member is consumed at most once. At most one claim is outstanding per grant. A grant never regains authority from a withdrawn assignment. Spent means every member was consumed; Exhausted means unspent members exist but none can start.

| Existing entry point or mechanism | Design disposition |
| --- | --- |
| `src/automation.rs` `StartState`, grant validation and protected write | Keep approved grant data and conditional protected writes; specify Enabled and exact claim binding before spend, with verifiable current pins. |
| Relay approved-queue reservation (audit 03 row 29) and `src/plan/assign.rs` | Keep protected reservation and assignment adapters. Use one atomic Board write with M05's prepared grant authority and M12's exclusive assignment authority; require exact readback before treating either event as settled. |
| dev-team fixed approvals | Retain human display and source references; remove duplicate policy in prose from the runtime decision route after conformance. |

Changes are specification-only. Deletion candidates require later mapped implementation and conformance checks. Trustee scope, authority and lifecycle rules live with the owning repositories.

## Reachability and exit coverage

[Grant FSL model](grant.fsl) and [native run request](grant.run.json) check that grant consumption cannot occur twice for the same member, and that unknown evidence, wrong epochs, duplicate commits, withdrawal, deadline observations and final E037 facts cannot create or restore spend authority. The model checks 20,736 bounded context, event and evidence combinations, plus one-member and two-member replay traces. A bounded trace starts with a pre-existing qualified pending reason and verifies settlement of the exact retained claim. The ending projection check requires both the exact fact and receipt for Exhausted, Revoked and Expired. The joint-commit witness rejects absent and stale preparations, incomplete commits and partial member writes, and checks reordered and duplicate E036/E073 observations against the original durable receipt. Run `fsl run grant.run.json` from this directory. The checks assume serialized authoritative grant compare-and-set and exact proof of final non-commit. Provider delivery and admission require separate evidence.

| State | Path from verified creation | At least one source row with distinct target |
| --- | --- | --- |
| Proposed | Initial state after exact creation | M05-T03 |
| Approved | M05-T03 | M05-T04 |
| Enabled | M05-T03 → M05-T04 | M05-T06-01 |
| Claimed | M05-T03 → M05-T04 → M05-T06-01 | M05-T09-01 |
| PartlyConsumed | M05-T03 → M05-T04 → M05-T06-01 → M05-T09-04 | M05-T06-02 |
| Spent | M05-T03 → M05-T04 → M05-T06-01 → M05-T09-01 | Terminal |
| Exhausted | M05-T03 → M05-T04 → M05-T12-01 | Terminal |
| Revoked | M05-T13-01 | Terminal |
| Expired | M05-T03 → M05-T15-01 | Terminal |

Breadth-first enumeration of the normalized transition graph reaches 9 of 9 declared states. Every nonterminal state has a declared route to a distinct state under its recorded guard conditions. This proves structural graph coverage only. Provider availability, cross-machine progress, configured clocks and qualified receipt bindings are separate obligations.

## Draft row trace

T14 and T16 are named draft-only branches. A future revocation-control or expiry-evidence input must independently verify the exact grant, outstanding claim, owning authority and revision. An accepted pending reason may fence new authority while preserving the original claim. Only the qualified original M12 commit can spend, and only final non-commit with no late application can release. Final E037 is a durable grant-ending fact issued after the owning grant disposition, never a deadline observation, pending control input or substitute for claim settlement.

| Source row | Declared disposition | Reason |
| --- | --- | --- |
| M05-T01 | Creation boundary | E032 creates Proposed with a stable approval id, verified planner, permissible project and no overlap on this exact member space. |
| M05-T02 | Creation boundary | Verified overlap is a diagnostic refusal naming existing grants and members. Unknown overlap provides no create authority. |
| M05-T03 | M05-T03 | Retained as a typed, guarded operation. |
| M05-T04 | M05-T04 | Retained as a typed, guarded operation. |
| M05-T05 | Diagnostic only | Verified predecessor incomplete refuses enablement. Unknown predecessor state holds. |
| M05-T06 | M05-T06-01, M05-T06-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M05-T07 | Diagnostic only | A verified spent member refuses a new claim as already consumed. |
| M05-T08 | Diagnostic only | A second competing claim is refused while the original claim remains outstanding. |
| M05-T09 | M05-T09-01, M05-T09-02, M05-T09-03, M05-T09-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M05-T10 | M05-T10-01, M05-T10-02, M05-T10-03, M05-T10-04 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M05-T11 | M05-T11 | Retained as a typed, guarded operation. |
| M05-T12 | M05-T12-01, M05-T12-02 | Read-only projections of the exact durable exhaustion receipt. |
| M05-T13 | M05-T13-01, M05-T13-02, M05-T13-03, M05-T13-04 | Read-only projections of the exact durable revocation receipt. Approval loss belongs to the owning commit. |
| M05-T14 | Draft-only pending revocation | Quarantined. No typed event, guard, operation, effect or transition until a distinct evidence kind binds. |
| M05-T15 | M05-T15-01, M05-T15-02, M05-T15-03 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |
| M05-T16 | Draft-only pending expiry | Quarantined. No typed event, guard, operation, effect or transition until a distinct evidence kind binds. |
| M05-T17 | Diagnostic only | Record withdrawal/return evidence without refunding spent authority. Spent remains terminal and no transition value is returned. |
| M05-T18 | M05-T18-01, M05-T18-02 | Split into explicit source, catalogue kind and/or outcome choices; bindings remain scoped. |

## Proposed decisions and remaining joins

| Proposal | Issue | Disposition and rationale |
| --- | --- | --- |
| M05-01 | Expiry and claim age | D-023 provisionally adopts optional explicit expiry, default none, subject to owner override. The separate claim-reconciliation deadline has a proposed duration of five elapsed minutes. Neither expiry nor silence proves that a provider will not later commit a prior attempt. |
| M05-02 | Ordering of final disposition and pending ending reason | One Board transaction commits M05 spend and M12 epoch together under both owners' checked authority. If this spends all members, record Spent. Otherwise apply the verified pending revoked/expired reason to unspent members. T09 only projects E036 against that record. Exact pre-commit refusal/release applies the pending ending reason without spending. |
| M05-03 | Spending never reverses | Store the consumed member→assignment/epoch binding. Duplicate same receipt returns its durable result. Conflicting claims or late cancellations are retained as evidence and cannot restore the member. |
| M05-04 | Potential refilling and scopes | A replenishment granting more work is a new approval identity. An existing grant cannot expand the members or lanes in place by observing a scope or plan revision. |
| M05-05 | Competing pending ending reasons | Propose serializing ending events at the exact grant revision. Retain every qualified revocation and expiry receipt. While a claim remains unresolved, the first qualified terminal event in the grant journal pins the ending reason for disposition, with the same guard checks on retries. This ordering does not consume or release the outstanding claim. |

Draft E037 declares an ended grant and lists the planner or grant controller as possible producers. Propose binding E037 to the Board grant controller's durable result and retaining the planner's authority at the separately typed revocation request. T14 and T16 need distinct pending revocation or expiry evidence for an outstanding claim. Propose an exact qualified deadline observation for pending expiry and an authenticated revocation request or observation under the catalogue owner's rule. Retain the original E085 clock-binding proposal and require E328 proof of final non-commit under M12. T14 and T16 remain unqualified for execution until these event descriptions agree.

## Verification status

The structural check covers 9 states and 24 typed operating alternatives. The ticket records the independent design assessment. The owner still needs to decide the optional grant expiry. The catalogue needs the exact grant and assignment result correlation.
