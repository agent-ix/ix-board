---
id: M66-subject
title: "M66 subject reference"
type: value_object
object: value_object
---
# M66 subject reference

Immutable issuer-qualified subject and captured context for M66. This record references the identity issuer named in the machine Header; it issues no new identity. Current revision/generation and scope remain mandatory at every binding. authority_binding resolves the exact [EVIDENCE-AUTHORITY](ix://agent-ix/ix-board/EVIDENCE-AUTHORITY) value for the selected actor slot. The phase and five scalar authority projections are evidence-derived, not caller fields: exact slot, explicit new-action/recorded-fact phase, exclusive assignment/autonomous context, current binding, applicable real M12 assignment/case binding, or positively proved autonomous no-assignment authority. Unknown/stale/revoked/wrong-role-definition/kind/case/scope cannot qualify a new action; recorded-fact retention/idempotent receipt/reconciliation uses original pins and current native handler permission without renewing the old workflow grant. Role/task-kind identities remain open data. Applicable epoch/adoption and independent native issuer/owner proofs are preserved at the original cut; no assignment or ticket is fabricated for a native service.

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
| intervention | String | 0..1 |  |
| hypothesis | String | 0..1 |  |
| measure | String | 0..1 |  |
| scope | String | 0..1 |  |
| baseline_periods | String | 0..1 |  |
| measurement_policy_revision | String | 0..1 |  |
| window_end | Timestamp | 0..1 |  |
| minimum_samples | Integer | 0..1 | min: 0 |
| after_coverage | JsonObject | 0..1 |  |
| judgement_owner | String | 0..1 |  |
| judgement_request_intent | JsonObject | 0..1 | |
| judgement_request_command_class | String | 0..1 | |
| judgement_request_issuance_qualified | Boolean | 0..1 | |
| judgement_authority_current | Boolean | 1..1 | |
| resolved_target | String | 1..1 | |

judgement_request_intent resolves the protected [original intent/request](M66-judgement-request.md), permanent intervention/application/window/purpose key and original M55 journal receipt. Command class and issuance qualification are independently derived at the current protected compare, never caller flags. issue_unissued requires the named T17 controller continuation, exact open state/revision and complete new-action policy/grant/terms; issued/pending/read/replay cannot select it. T19 original-judgement-read is a recorded-fact no-effect lookup, including in terminal phases, and grants no issuance. Missing terms remain local unissued; measurement window_end is no judgement deadline.
