---
id: M57-subject
title: "M57 subject reference"
type: value_object
object: value_object
---
# M57 subject reference

Immutable issuer-qualified subject and captured context for M57. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| job | String | 0..1 |  |
| schedule_revision | Integer | 0..1 | min: 0 |
| schedule_state | String | 0..1 |  |
| source_run | String | 0..1 |  |
| run_state | String | 0..1 |  |
| period | String | 0..1 |  |
| claim | String | 0..1 |  |
| claim_generation | Integer | 0..1 | min: 0 |
| due_at | Timestamp | 0..1 |  |
| run_deadline | Timestamp | 0..1 |  |
| completion_receipt_kind | String | 0..1 |  |
| completion_receipt | String | 0..1 |  |
| resolved_target | String | 1..1 | |
