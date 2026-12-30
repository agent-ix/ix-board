---
id: M53-subject
title: "M53 subject reference"
type: value_object
object: value_object
---
# M53 subject reference

Immutable issuer-qualified subject and captured context for M53. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_key | String | 1..1 | |
| subject_revision | Integer | 1..1 | min: 0 |
| expected_revision | Integer | 1..1 | min: 0 |
| current_state | String | 1..1 | |
| entered_state_at | Timestamp | 1..1 | |
| evidence_cut | Timestamp | 1..1 | |
| model_revision | String | 1..1 | |
| authority_reference | String | 1..1 | |
| source_run | String | 0..1 |  |
| attempt_sequence | Integer | 0..1 | min: 0 |
| page | Integer | 0..1 | min: 0 |
| quota_identity | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| reservation | String | 0..1 |  |
| estimated_cost | Integer | 0..1 | min: 0 |
| actual_cost | Integer | 0..1 | min: 0 |
| dispatch_at | Timestamp | 0..1 |  |
| completion_at | Timestamp | 0..1 |  |
| settlement_kind | String | 0..1 |  |
| resolved_target | String | 1..1 | |
