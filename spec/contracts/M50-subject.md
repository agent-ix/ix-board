---
id: M50-subject
title: "M50 subject reference"
type: value_object
object: value_object
---
# M50 subject reference

Immutable issuer-qualified subject and captured context for M50. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| operation_sequence | Integer | 0..1 | min: 0 |
| command_contract_revision | String | 0..1 |  |
| caller_class | String | 0..1 |  |
| absolute_deadline | Timestamp | 0..1 |  |
| remaining_source_permits | Integer | 0..1 | min: 0 |
| requirement | String | 0..1 |  |
| cache_key | String | 0..1 |  |
| reservation | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| resolved_target | String | 1..1 | |
