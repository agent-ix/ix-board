---
id: M68-subject
title: "M68 subject reference"
type: value_object
object: value_object
---
# M68 subject reference

Immutable issuer-qualified subject and captured context for M68. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| duty | String | 0..1 |  |
| program | String | 0..1 |  |
| period | String | 0..1 |  |
| declaration_revision | Integer | 0..1 | min: 0 |
| role | String | 0..1 |  |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |
| missed_policy | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| artifact_reference | String | 0..1 |  |
| acceptance_reference | String | 0..1 |  |
| registered_wait | String | 0..1 |  |
| resolved_target | String | 1..1 | |
