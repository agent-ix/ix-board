---
id: M56-subject
title: "M56 subject reference"
type: value_object
object: value_object
---
# M56 subject reference

Immutable issuer-qualified subject and captured context for M56. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| observation | String | 0..1 |  |
| program_revision | String | 0..1 |  |
| requesters | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| readings | JsonObject | 0..1 |  |
| verdict_reference | String | 0..1 |  |
| current_pointer_revision | Integer | 0..1 | min: 0 |
| publication_outcome | String | 0..1 |  |
| resolved_target | String | 1..1 | |
