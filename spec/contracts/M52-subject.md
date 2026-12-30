---
id: M52-subject
title: "M52 subject reference"
type: value_object
object: value_object
---
# M52 subject reference

Immutable issuer-qualified subject and captured context for M52. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding. authority_binding resolves the exact [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) value for the selected actor slot. The phase and five scalar authority projections are evidence-derived, not caller fields: exact slot, explicit new-action/recorded-fact phase, exclusive assignment/autonomous context, current binding, applicable real M12 assignment/case binding, or positively proved autonomous no-assignment authority. Unknown/stale/revoked/wrong-role-definition/kind/case/scope cannot qualify a new action; recorded-fact retention/idempotent receipt/reconciliation uses original pins and current native handler permission without renewing the old workflow grant. Role/task-kind identities remain open data. Applicable epoch/adoption and independent native issuer/owner proofs are preserved at the original cut; no assignment or ticket is fabricated for a native service.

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
| authority_binding | JsonObject | 1..1 | |
| selected_authority_slot | String | 1..1 | |
| authority_context | String | 1..1 | |
| authority_phase | String | 1..1 | |
| authority_binding_current | Boolean | 1..1 | |
| assignment_binding_current | Boolean | 1..1 | |
| autonomous_authority_current | Boolean | 1..1 | |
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
