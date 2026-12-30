---
id: M68-subject
title: "M68 subject reference"
type: value_object
object: value_object
---
# M68 subject reference

Immutable issuer-qualified subject and captured context for M68. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding. authority_binding resolves the exact [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) value for the selected actor slot. The phase and five scalar authority projections are evidence-derived, not caller fields: exact slot, explicit new-action/recorded-fact phase, exclusive assignment/autonomous context, current binding, applicable real M12 assignment/case binding, or positively proved autonomous no-assignment authority. Unknown/stale/revoked/wrong-role-definition/kind/case/scope cannot qualify a new action; recorded-fact retention/idempotent receipt/reconciliation uses original pins and current native handler permission without renewing the old workflow grant. Role/task-kind identities remain open data. Applicable epoch/adoption and independent native issuer/owner proofs are preserved at the original cut; no assignment or ticket is fabricated for a native service.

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
| duty | String | 0..1 |  |
| program | String | 0..1 |  |
| period | String | 0..1 |  |
| declaration_revision | Integer | 0..1 | min: 0 |
| role | String | 0..1 |  |
| duty_declaration | JsonObject | 0..1 | |
| duty_assignment | JsonObject | 0..1 | |
| duty_case_binding | JsonObject | 0..1 | |
| duty_binding_current | Boolean | 1..1 | |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |
| missed_policy | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| artifact_reference | String | 0..1 |  |
| acceptance_reference | String | 0..1 |  |
| registered_wait | String | 0..1 |  |
| resolved_target | String | 1..1 | |
