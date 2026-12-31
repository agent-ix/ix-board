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
| duty_mode | String | 0..1 | |
| one_shot_request | JsonObject | 0..1 | |
| one_shot_admission | JsonObject | 0..1 | |
| one_shot_settlement | JsonObject | 0..1 | |
| governing_scope_definition | JsonObject | 0..1 | |
| one_shot_scope_profile_current | Boolean | 1..1 | |
| m70_method_scope | JsonObject | 0..1 | |
| m70_method_scope_required | Boolean | 1..1 | |
| m70_method_scope_current | Boolean | 1..1 | |
| one_shot_request_key | String | 0..1 | |
| one_shot_command_class | String | 0..1 | |
| one_shot_admission_current | Boolean | 1..1 | |
| one_shot_read_current | Boolean | 1..1 | |
| one_shot_refusal_current | Boolean | 1..1 | |
| one_shot_outcome_current | Boolean | 1..1 | |
| one_shot_cancel_current | Boolean | 1..1 | |
| one_shot_deadline_current | Boolean | 1..1 | |
| one_shot_attempt_current | Boolean | 1..1 | |
| one_shot_dispatch_current | Boolean | 1..1 | |
| one_shot_settlement_ready | Boolean | 1..1 | |
| duty | String | 0..1 |  |
| program | String | 0..1 |  |
| period | String | 0..1 |  |
| declaration_revision | Integer | 0..1 | min: 0 |
| role | String | 0..1 |  |
| duty_declaration | JsonObject | 0..1 | |
| duty_assignment | JsonObject | 0..1 | |
| duty_case_binding | JsonObject | 0..1 | |
| duty_binding_current | Boolean | 1..1 | |
| bound_principal | JsonObject | 0..1 | |
| principal_profile_ref | JsonObject | 0..1 | |
| principal_profile_revision | JsonObject | 0..1 | |
| principal_profile_kind | String | 0..1 | |
| principal_generation | JsonObject | 0..1 | |
| principal_lifecycle_evidence | JsonObject | 0..1 | |
| service_instance | JsonObject | 0..1 | |
| principal_profile_current | Boolean | 1..1 | |
| principal_binding_current | Boolean | 1..1 | |
| runtime_wait_binding_current | Boolean | 1..1 | |
| principal_retirement_current | Boolean | 1..1 | |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |
| missed_policy | String | 0..1 |  |
| deadline | Timestamp | 0..1 |  |
| artifact_reference | String | 0..1 |  |
| acceptance_reference | String | 0..1 |  |
| registered_wait | String | 0..1 |  |
| resolved_target | String | 1..1 | |

## Principal profile binding

bound_principal and principal_generation retain the exact principal and owner-qualified lifecycle generation selected by the immutable duty principal_profile_ref/revision. The profile kind is a qualified local proof protocol, runtime_session or service_instance, not a caller-selected mode or workflow role enum. principal_lifecycle_evidence names actual Runtime or service-owner readback; service_instance retains the actual service execution identity. Each is mandatory on rows that bind, act or retire, with no synthetic session/epoch/seat. Runtime profiles require actual bound_session and owner-required M12/seat proofs; service profiles require actual instance/generation and positive no-assignment proof when autonomous. Any additional actual profile requirement remains mandatory. principal_profile_current verifies exact owner/profile/declaration pins before the branch; principal_binding_current verifies live identity/generation for G68-3/G68-4. principal_retirement_current separately verifies G68-13 exact ended/replaced evidence and custody, not live liveness. duty_binding_current qualifies the declaration/case, not a live session. runtime_wait_binding_current requires genuine compatible profile plus the actual Runtime-owned M24 wait; an unsupported service cannot invent wait/session evidence. The established new_action/recorded_fact phase basis remains unchanged.

## Immutable one-shot bindings

M68-one-shot-duty defines the exact local request/admission/settlement view. duty_mode is derived from the immutable original request/declaration, recurring or one_shot, never caller-selected. Original key and records preserve every scope/definition/profile/deadline term. Each one_shot Boolean is independently derived for its exact command/phase/record. admission_current on existing-duty rows verifies the stored original admission, not a renewed original workflow grant. settlement_ready requires original request/admitted instance/source terminal outcome, independent acceptance or authorized waiver/cancellation, verified settled custody and one stable acknowledgement in the same terminal compare-and-commit. Unsupported projection is unknown; no synthetic E243/period/session/ticket is constructed.

## M70 governing scope capture

governing_scope_definition is the actual source/duty/task-owned definition, never a caller profile choice. one_shot_scope_profile_current proves that binding at the phase-specific cut; only then can m70_method_scope_required be true for an M70 agreed-method duty or false for another actually qualified source. m70_method_scope resolves M68-m70-method-scope's original agreement/member/subject capture and native durable reservation. m70_method_scope_current qualifies the exact logical tuple and applicable original/current evidence; source/admission/read/terminal guards make this conditional presence mandatory. A verified original reservation/retired-scope marker can supply occupied-scope and original-admission readback under current native permission after parent retirement or detail pruning; unknown detail cannot prove unused scope, full settlement or a new effect. Old grant/plan revocation never erases history; fresh admission still requires its separate current grant and original M70 current-plan/no-retirement compare.
