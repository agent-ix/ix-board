---
id: M54-subject
title: "M54 subject reference"
type: value_object
object: value_object
---
# M54 subject reference

Immutable issuer-qualified subject and captured context for M54. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| canonical_scope | String | 0..1 |  |
| committed_watermark | String | 0..1 |  |
| pending_continuation | String | 0..1 |  |
| provider_semantic_qualification | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| gap_interval | JsonObject | 0..1 |  |
| overlap_seconds | Integer | 0..1 | min: 0 |
| resolved_target | String | 1..1 | |
