---
id: M64-subject
title: "M64 subject reference"
type: value_object
object: value_object
---
# M64 subject reference

Immutable issuer-qualified subject and captured context for M64. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| series | String | 0..1 |  |
| period | String | 0..1 |  |
| source_run | String | 0..1 |  |
| producer | String | 0..1 |  |
| sample_set_revision | Integer | 0..1 | min: 0 |
| coverage | JsonObject | 0..1 |  |
| publication_attempt | String | 0..1 |  |
| target | String | 0..1 |  |
| publication_receipt | String | 0..1 |  |
| freshness_policy_revision | String | 0..1 |  |
| resolved_target | String | 1..1 | |
