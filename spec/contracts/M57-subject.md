---
id: M57-subject
title: "M57 subject reference"
type: value_object
object: value_object
---
# M57 subject reference

Immutable issuer-qualified subject and captured context for M57. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding. authority_binding resolves the exact [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) value for the selected actor slot. The phase and five scalar authority projections are evidence-derived, not caller fields: exact slot, explicit new-action/recorded-fact phase, exclusive assignment/autonomous context, current binding, applicable real M12 assignment/case binding, or positively proved autonomous no-assignment authority. Unknown/stale/revoked/wrong-role-definition/kind/case/scope cannot qualify a new action; recorded-fact retention/idempotent receipt/reconciliation uses original pins and current native handler permission without renewing the old workflow grant. Role/task-kind identities remain open data. Applicable epoch/adoption and independent native issuer/owner proofs are preserved at the original cut; no assignment or ticket is fabricated for a native service.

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
| job | String | 0..1 |  |
| owner_binding_current | Boolean | 1..1 | |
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
| due_evaluation | JsonObject | 0..1 | |
| due_lookup | JsonObject | 0..1 | |
| due_record_readback | JsonObject | 0..1 | |
| resolved_target | String | 1..1 | |

## Due evidence capture joins

Optional due_evaluation, due_lookup and due_record_readback are actual owner captures governed by [M57-due-record](ix://agent-ix/ix-board/M57-due-record), not caller verdicts. T04 requires evaluation+lookup; T05 actual attempted-evaluation/failure evidence; T09 evaluation+original readback; T12 evaluation+lookup+old readback; T26 original readback only. Each corresponding Qualified_M57_Tnn_M57_internal_actor_2 clause and operation explicitly requires these Properties. Missing mandatory capture remains unknown; presence cannot bypass a guard. The committed record binds original canonical E244/outbox. No current clock or renewed workflow grant substitutes for original historical proof.
