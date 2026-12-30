---
id: M52-subject
title: "M52 subject reference"
type: value_object
object: value_object
---
# M52 subject reference

Immutable issuer-qualified subject and captured context for M52. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| quota_identity | String | 0..1 |  |
| dimension | String | 0..1 |  |
| reset_generation | String | 0..1 |  |
| capacity | Integer | 0..1 | min: 0 |
| effective_remaining | Integer | 0..1 | min: 0 |
| outstanding_reservations | Integer | 0..1 | min: 0 |
| common_reserve | Integer | 0..1 | min: 0 |
| operator_reserve | Integer | 0..1 | min: 0 |
| approved_policy_revision | String | 0..1 |  |
| server_evidence_at | Timestamp | 0..1 |  |
| evidence_fresh_until | Timestamp | 0..1 |  |
| backoff_until | Timestamp | 0..1 |  |
| resolved_target | String | 1..1 | |
