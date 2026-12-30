---
id: Assignment
title: "Assignment"
type: aggregate_root
object: aggregate_root
---
# [Assignment] Assignment

The Board assignment controller owns this revisioned record. The original proposal, reservation and commit share an exact operation lookup. Each record revision preserves the role, task kind and case coordinates captured by the protected compare. The assigned case can be an instance of any eligible declared task kind. An authorized Coordinator issuance is binding when the protected Board commit becomes durable.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assignment_id | String | 1..1 | identity, minLength: 1 |
| assignment_revision | JsonObject | 1..1 | |
| issuance_basis | AssignmentIssuanceBasis | 0..1 | |
| program | JsonObject | 1..1 | |
| program_revision | JsonObject | 1..1 | |
| lane | JsonObject | 1..1 | |
| case_bindings | AssignmentCaseBinding | 1..* ordered | |
| ticket_order | JsonObject | 0..* ordered | |

## Invariants

### AssignmentHasBoundCase

```filament
present(self.case_bindings) and size(value(self.case_bindings)) >= 1
```

## Binding and readback

`assignment_id` is the issued ID under the Board assignment authority. `assignment_revision` identifies an immutable Board record version. A case binding has its own exact case, role and task-kind coordinates and its issued epoch and active adoption receipt when applicable. Per-member epochs are never derived from the assignment ID or ticket order. A lane's nonterminal assignment is exclusive for the exact declared role identity. Every committed issued revision retains its exact original [issuance basis](assignment-issuance-basis.md); proposals and reservations have no issued binding. Read this basis from the exact authoritative operation, without inferring it from message transport, storage revision drift or the current default.

A standalone non-ticket assignment contains one bound case. An ordered ticket assignment preserves its existing per-case bindings and ticket order. `ticket_order` is the optional existing projection associating each real tracker ticket with its exact bound case and, after commit, its issued epoch. Resolve the binding by exact case identity and revision. Never use string similarity, current default declarations or the first position in an order to supply missing authority.

M29 can start the native turn bound to the exact issued Assignment and emit its original E333 `assignment.taken_up` under verified current M27 seat authority before E075. That observed uptake records no recipient choice. Before recording E075, the Board independently qualifies the original E333 and exact E067 cause through M26 protected ingress for the same assignment, immutable issued revision, case member, original protected native invocation identity and native attempt, and the exact native turn. It separately verifies current M27 seat and generation. Both routes require the same kind of protected native ingress readback. Only the bound Relay route also requires its exact original Relay message, delivery attempt and applicable E101 consumption. The original E075 carries an `Assignment` reference and the adopted `case`. M29 resolves that reference to the Board's immutable adoption record, selects the exact case binding and checks the original adoption receipt, current assignment epoch and live recipient generation independently. It reads the case owner's current revision on the same turn cut and verifies continuity from the adopted case binding through recorded later case moves. Advancing a case revision preserves its declared role and task-kind pins and does not replace its adoption receipt. Missing or conflicting readback supplies no active authority.

For the existing ticket order, the adoption record retains the exact covered case and epoch pairs under its approved order revision. A subsequent member resolves its own case binding and proves membership in that committed scope before continuing. A later append or different role, kind or owner cannot inherit coverage from the old projection.

## Relationships

| Name | Verb | Target | Multiplicity |
|---|---|---|---|
| case_bindings | contains | AssignmentCaseBinding | 1..* ordered |
| issuance_basis | contains | AssignmentIssuanceBasis | 0..1 |

The Board owns stable publication records for catalogue projections that match their declared shapes. The authoritative Assignment record is available by exact readback for every declared kind. Pure case bindings without a tracker ticket have no E071, E073 or E074 ticket-order projection. No ticket identity or epoch is manufactured to fill a catalogue list.
