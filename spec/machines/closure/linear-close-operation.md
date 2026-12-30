---
id: M48-LinearClose
title: "M48 protected Linear close operation"
type: value_object
object: value_object
---
# [M48-LinearClose] M48 protected Linear close operation

The operation binds one exact M31 reserved effect to the current verified Linear ticket, owning case revision, authorized application route and original provider attempt. An executor resolves the assigned role's declared close capability and independently verifies the scoped authority, current epoch or session generation when applicable, original ticket-specific delivery decision and authenticated provider adapter. Only an approved M48 T14 can route the original request. The adapter's E005 remains the dispatch fact and E205 remains Linear's original result. Reconciliation uses the same attempt reference and compares the independently observable ticket revision.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intent_ref | String | 1..1 | |
| reservation_ref | String | 1..1 | |
| bound_case_ref | String | 1..1 | |
| bound_case_revision | String | 1..1 | |
| ticket_ref | String | 1..1 | |
| expected_tracker_revision | String | 1..1 | |
| qualified_close_authority_ref | String | 1..1 | |
| qualified_delivery_decision_ref | String | 1..1 | |
| original_attempt_lookup_ref | String | 1..1 | |

## Invariants

### OriginalAttemptBound

The operation carries the original lookup and reservation needed to recover its one protected request. Repeated requests must resolve to the same issued attempt and committed disposition.

```filament
self.intent_ref != "" and self.reservation_ref != "" and self.original_attempt_lookup_ref != ""
```
