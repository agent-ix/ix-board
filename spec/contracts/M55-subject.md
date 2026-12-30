---
id: M55-subject
title: "M55 subject reference"
type: value_object
object: value_object
---
# M55 subject reference

Immutable issuer-qualified subject and captured context for M55. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| source_stream | String | 0..1 |  |
| batch_identity | String | 0..1 |  |
| append_checkpoint | String | 0..1 |  |
| projection_checkpoint | String | 0..1 |  |
| committed_cursor | String | 0..1 |  |
| accepted_move_receipts | String | 0..1 |  |
| pinned_model_revision | String | 0..1 |  |
| known_at | Timestamp | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| resolved_target | String | 1..1 | |
