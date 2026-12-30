---
id: EVIDENCE-AUTHORITY
title: "Board evidence actor authority"
type: value_object
object: value_object
---
# Board evidence actor authority

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| principal_reference | JsonObject | 1..1 | |
| authority_phase | String | 1..1 | |
| original_fact_authority | JsonObject | 0..1 | |
| recorded_fact_receipt | JsonObject | 0..1 | |
| role | String | 0..1 | |
| role_definition | JsonObject | 0..1 | |
| role_definition_revision | JsonObject | 0..1 | |
| capability_grant | JsonObject | 1..1 | |
| selected_slot | String | 1..1 | |
| context | String | 1..1 | |
| assignment | JsonObject | 0..1 | |
| assignment_case_binding | JsonObject | 0..1 | |
| autonomous_declaration | JsonObject | 0..1 | |
| no_assignment_proof | JsonObject | 0..1 | |
| owner_readback | JsonObject | 1..1 | |
| subject_scope | JsonObject | 1..1 | |
| generation | Integer | 1..1 | min: 0 |
| evidence_cut | Timestamp | 1..1 | |
| authority_receipt | JsonObject | 1..1 | |

This is captured, positively qualified authority evidence, not a grant issuer or a role registry. `role` is an optional display/profile alias and is never compared to authorize a transition. `role_definition` and its immutable revision resolve under their actual independent declaration authority; their identities are open data. A new approved role/task-kind declaration and compatible grant uses the existing capability slot without a machine edit. A title, profile name, self-asserted capability, dispatched message or caller Boolean supplies no authority.

## Qualified binding

`selected_slot` is the existing machine-local `actor_N` requirement, selected from the exact row/event join in [EVIDENCE-ACTORS](ix://agent-ix/ix-board/EVIDENCE-ACTORS). It is a capability/issuer slot, not a role identity. `principal_reference` is the current executing/handling principal, distinct from the original fact's issuer. `capability_grant` is the independently issued, currently effective permission for that handler's exact operation and scope. Verify its issuer, approval, current validity, generation and absence of revocation/replacement from `owner_readback` at the handling cut. Self-assertion cannot issue or extend a grant. Which workflow pins must be current is determined by the phase below, not by a fact's arrival time or role label.

## Current execution and original fact phases

| authority_phase | Authority basis | Permitted handling |
|---|---|---|
| `new_action` | Current authenticated acting principal; independently effective workflow/native capability grant; exact current declaration/task-kind/case/context and owning revision comparisons. | Original row's newly authorized operation only. A revoked, stale, mismatched or unresolved grant holds new workflow work and effects. A stored old grant cannot authorize a new action. |
| `recorded_fact` | Current native journal/controller/record/custody owner's handling permission, plus `original_fact_authority` and `recorded_fact_receipt` resolving the original immutable issuer, fact/operation identity, evidence cut and captured decision/declaration/grant pins under their actual owners. The original workflow grant is checked as it existed at that original cut, not required to remain live now. | Retain an authentic original fact, return the already-recorded idempotent receipt, reconcile original outcome, or recover the original-cut fold/checkpoint authorized by its recorded inputs. Preserve original identity, original refusal/accepted outcome and effect fences. This phase grants no new workflow action, external effect, replacement identity or reinterpretation under later truth. Any new causal action requires its own new_action qualification. |

The actual owner proves phase from the immutable original operation/fact and durable readback. A caller cannot label a fresh request historical, reuse an old receipt for a different scope/payload/subject, or supply its own phase Boolean. A replayed original action may return/recover only its original result and pending recorded outbox/checkpoint identities; it does not spend a new grant, issue a new effect intent or select a new workflow operation. A conflicting identity is retained/reconciled by the current native owner without overwriting the original. Original receipt lookup/retention and inert refusal need no renewed workflow capability; current handling/storage/issuer/custody authority remains required. An unqualified request may receive a diagnostic or inert refusal outside a qualified state move, never a new effect. Revocation cannot erase an already-recorded fact or block its authorized native retention/idempotent receipt/reconciliation. Conversely native handling permission cannot replace the current workflow grant required for a new action.

There are exactly two qualified context arms; unknown is neither. For new_action compare their current governing evidence. For recorded_fact preserve the original fact's assignment/autonomous context and pins while independently checking the current native handler; do not demand that the original assignment still be active. Context is determined by the owning operation/declaration and phase-qualified readback, never by a caller selecting the easier arm.

| Context | Required positive evidence | Protected comparison |
|---|---|---|
| `assignment` | `assignment` resolves the real [Assignment](ix://agent-ix/ix-board/Assignment); `assignment_case_binding` resolves its exact [AssignmentCaseBinding](ix://agent-ix/ix-board/AssignmentCaseBinding), both under M12. | Read and compare all six original coordinates: role_definition/revision, task_kind_definition/revision, case/revision. Verify declared compatibility and the case owner's current revision/qualified continuity. Compare exact Board-issued epoch and active_adoption_receipt only where the actual governing owner profile requires them, plus current principal/session generation, program/scope and operation grant. The role fields here equal that actual binding's independently qualified role pins. Assignment authority binds at owner issuance; dispatch, acknowledgement, native-seat adoption or recipient acceptance is not an extra universal grant. A profile-required receipt cannot be omitted; a profile that does not require one must not acquire a fabricated receipt prerequisite. |
| `autonomous` | `autonomous_declaration` and `no_assignment_proof` resolve the actual program/service/record owner's revisioned authority for this exact operation and subject scope. | Positively verify that this operation is owned as an autonomous service/controller action and requires no M12 assignment/adoption, and that no conflicting assignment or assignment-required policy governs it at the cut. An absent assignment field, failed lookup, cache miss or generic service name is not proof. Verify actual owner-issued capability, native principal/generation and independent source/effect/clock/custody evidence. A workflow action requiring assignment cannot fall back to this arm. |

This contract references M12's definitions; it does not define another Assignment, CaseBinding, role or task-kind registry and does not redefine the shared ticket-oriented `CaseBinding` alias. Assignment references and all JsonObject values above retain their actual owner-qualified logical types and immutable inner codecs; no nested wire representation is invented here. Native service actors need no fabricated workflow role, task kind, assignment or tracker ticket. If an autonomous owner binds an action to a declared case, its exact kind/case authority and current revision still apply; autonomy does not start assigned work.

## Selector projections and independent authority

All twelve subjects carry this exact captured binding through `authority_binding`. The qualified decoder derives `authority_binding_current`, `assignment_binding_current`, `autonomous_authority_current`, `authority_context`, `authority_phase` and `selected_authority_slot` only after the phase-specific comparisons above. The legacy suffix current means the current handler and correct phase basis are qualified; in recorded_fact it never demands a currently live original workflow grant/assignment. The assignment/autonomous projections compare current pins for new_action and exact original pins for recorded_fact. `assignment_binding_current` is true only in the qualified assignment arm; `autonomous_authority_current` only in the qualified autonomous arm. Unknown proofs have no true projection, and the arms cannot both be true. These are verified projections, never caller permissions. Every typed transition compares its expected slot, an explicitly qualified phase and one qualified context arm before its original guard can select a move.

Workflow capability qualification never replaces the catalogue event's authentic issuer, M12 epoch/adoption authority, M31 protected effect owner, M55 journal sole-producer rule, M23 decision owner, actual provider evidence, Runtime wait/session owner, record owner, clock owner or custody proof. The twelve workflow profile aliases, two contextual predicates and sixty native profiles are classified in EVIDENCE-ACTORS. Original event identity/cut and grant/declaration pins are retained through dedup/replay; old facts are not reauthorized using a later grant or definition. A new authorized action under a replacement declaration has a new causal identity and exact new pins. Refusal or inert duplicate handling grants no effects to an unqualified principal.
