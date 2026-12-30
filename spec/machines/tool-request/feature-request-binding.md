---
id: M69-FeatureRequestBinding
title: "Exact feature verification request binding"
type: value_object
object: value_object
---
# [M69-FeatureRequestBinding] Exact feature verification request binding

After M01 creates the request and its exact M04 planning linkage, this value records one original WorkRequest and its protected revision, program or project, exact case, stable first intake record and current tracker-backed plan item. Rework changes the live scope revision and linked source records without giving the request a different intake identity. The delivered revision and check assessment become additional qualified evidence at their owning decision.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| request_ref | String | 1..1 | |
| request_revision | String | 1..1 | |
| original_intake_ref | String | 1..1 | |
| project_ref | String | 1..1 | |
| case_ref | String | 1..1 | |
| linked_plan_item_ref | String | 1..1 | |
| linked_ticket_ref | String | 1..1 | |

## Invariants

### ExactRequestAndIntake

The WorkRequest and original intake references resolve together at an authoritative request revision.

```filament
self.request_ref != "" and self.request_revision != "" and self.original_intake_ref != ""
```
