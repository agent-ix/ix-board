---
id: M51-subject
title: "M51 subject reference"
type: value_object
object: value_object
---
# M51 subject reference

Immutable issuer-qualified subject and captured context for M51. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| cache_key | String | 0..1 |  |
| namespace | String | 0..1 |  |
| projection_version | String | 0..1 |  |
| generation | Integer | 0..1 | min: 0 |
| payload_reference | String | 0..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| claim_owner | String | 0..1 |  |
| claim_expiry | Timestamp | 0..1 |  |
| mutation_in_flight | Boolean | 0..1 |  |
| resolved_target | String | 1..1 | |
