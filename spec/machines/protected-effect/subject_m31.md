---
id: subject_m31
title: "M31 Protected effect subject"
type: entity
object: entity
---
# [subject_m31] M31 Protected effect subject

The exact issuer-qualified subject uses FR-020 identities. Revisions and generations are separate inputs to each authority check.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intent_id | String | 1..1 | identity |
| case_revision | String | 1..1 |  |
| assignment_epoch | String | 1..1 |  |
| native_generation | String | 1..1 |  |
| attempt_id | String | 1..1 |  |
| conflict_key | String | 1..1 |  |
| provider_reference | String | 1..1 |  |

## Identity evidence

- **intent_id** Issuer-qualified Board intent.
- **case_revision** Original protected case revision.
- **assignment_epoch** Exact applicable ownership epoch.
- **native_generation** Authorized session generation.
- **attempt_id** Stable admitted provider attempt.
- **conflict_key** Immutable contention identity.
- **provider_reference** Specific provider instance, target and argument digest.
