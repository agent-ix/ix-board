---
id: M63-subject
title: "M63 subject reference"
type: value_object
object: value_object
---
# M63 subject reference

Immutable issuer-qualified subject and captured context for M63. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding.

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
| forecast | String | 0..1 |  |
| forecast_kind | String | 0..1 |  |
| plan_revision | String | 0..1 |  |
| population | String | 0..1 |  |
| baseline_reference | String | 0..1 |  |
| horizon | Timestamp | 0..1 |  |
| ranges | JsonObject | 0..1 |  |
| ended_items | JsonObject | 0..1 |  |
| cancelled_items | JsonObject | 0..1 |  |
| items | Integer | 0..1 | min: 0 |
| items_ended | Integer | 0..1 | min: 0 |
| receipt_class | String | 1..1 | |
| resolved_target | String | 1..1 | |
