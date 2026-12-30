---
id: M66-subject
title: "M66 subject reference"
type: value_object
object: value_object
---
# M66 subject reference

Immutable issuer-qualified subject and captured context for M66. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| intervention | String | 0..1 |  |
| hypothesis | String | 0..1 |  |
| measure | String | 0..1 |  |
| scope | String | 0..1 |  |
| baseline_periods | String | 0..1 |  |
| measurement_policy_revision | String | 0..1 |  |
| window_end | Timestamp | 0..1 |  |
| minimum_samples | Integer | 0..1 | min: 0 |
| after_coverage | JsonObject | 0..1 |  |
| judgement_owner | String | 0..1 |  |
| resolved_target | String | 1..1 | |
