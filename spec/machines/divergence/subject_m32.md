---
id: subject_m32
title: "M32 Divergence and reconciliation subject"
type: entity
object: entity
---
# [subject_m32] M32 Divergence and reconciliation subject

The exact issuer-qualified subject uses FR-020 identities. Revisions and generations are separate inputs to each authority check.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurrence_id | String | 1..1 | identity |
| observation_id | String | 1..1 |  |
| case_revision | String | 1..1 |  |
| assignment_epoch | String | 1..1 |  |
| active_custody | String | 1..1 |  |
| owner_deadline | String | 0..1 |  |

## Identity evidence

- **occurrence_id** Issuer-qualified divergence occurrence.
- **observation_id** Exact stable observation identity.
- **case_revision** Current protected case revision.
- **assignment_epoch** Original applicable assignment epoch.
- **active_custody** Typed source obligation and currently accountable owner.
- **owner_deadline** Exact separately recorded owner deadline.
