---
id: M06-ManagedSubmit
title: "M06 protected managed submission"
type: value_object
object: value_object
---
# [M06-ManagedSubmit] M06 protected managed submission

This private operation binds the already permitted managed submission in FR-057-AC-29 to the target-specific `M06-SubmitManagedBuilding` or `M06-SubmitManagedFixing` proposal, M31's original protected attempt, and the existing sole `M06-CommitStart` business operation. It defines no public event kind or payload-version change. It does not equate the legacy `start_build` spelling with an M06 receipt row.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| selected_transition_ref | String | 1..1 | |
| original_selection_input_ref | String | 1..1 | |
| original_case_read_ref | String | 1..1 | |
| owning_model_revision | String | 1..1 | |
| role_definition_ref | String | 1..1 | |
| role_definition_revision | String | 1..1 | |
| task_kind_definition_ref | String | 1..1 | |
| task_kind_definition_revision | String | 1..1 | |
| bound_case_ref | String | 1..1 | |
| bound_case_revision | String | 1..1 | |
| assignment_ref | String | 1..1 | |
| assignment_epoch | String | 1..1 | |
| adopted_holder_ref | String | 1..1 | |
| native_generation_ref | String | 1..1 | |
| qualified_submit_authority_ref | String | 1..1 | |
| worktree_ref | String | 1..1 | |
| source_revision | String | 1..1 | |
| command_arguments_digest | String | 1..1 | |
| provider_namespace_ref | String | 1..1 | |
| governing_plan_revision_ref | String | 1..1 | |
| dependency_evidence_fence_ref | String | 1..1 | |
| first_e160_ref | String | 1..1 | |
| intent_ref | String | 1..1 | |
| reservation_ref | String | 1..1 | |
| admission_ref | String | 1..1 | |
| original_native_claim_ref | String | 1..1 | |
| original_adapter_attempt_ref | String | 1..1 | |
| original_attempt_lookup_ref | String | 1..1 | |
| required_receipt_declaration_ref | String | 1..1 | |
| owning_operation_definition_ref | String | 1..1 | |
| expected_start_target | String | 1..1 | |

## Stage and authority binding

Before selection, the protected Board adapter authenticates the native proposer's original managed-submit input and records its identity/immutable argument bytes in the evidence cut of the original Board E158 for the exact current case revision. E158's canonical payload is unchanged; the source owner retains the original native input separately at that same cut. A generic case read, an unrecorded or synthetic request, or later E160 cannot supply this source. Board is the read-record issuer; the native requester is the independently qualified proposer. At selection, the exact open role/task-kind declarations authorize this operation for the supported current M06 case and pinned model. Current adopted holder, active original E075, assignment ID/epoch, native generation and applicable Active grant agree on that cut. Source/worktree/command/provider, scoped approval and FR-098 plan/dependency fence are qualified under FR-057-AC-29. A role label, legacy spelling, caller Boolean or current projection without original adoption is insufficient.

E159 selects the operation definition and its declared constraints. It does not assert that an E160, admission, native claim, provider receipt or M06 commit already exists. The invocation instance's `first_e160_ref`, intent/reservation/admission, original native claim and provider attempt references are populated only by their actual original owners at the corresponding later stage. Their eventual equality to the originally selected scope is checked before invocation. Future E163, E040, request receipt IDs and scheduler placement are not selection guards.

The Properties table describes the actual pre-call invocation instance after those real stages, not a demand to fill future fields during E159 selection. `original_adapter_attempt_ref` is the designated adapter's already-durable original attempt/recovery key before its call, never a provider-assigned request ID that exists only afterward. The actual provider request/receipt IDs are retained when returned. `owning_operation_definition_ref` names the existing M06-CommitStart definition, not a future successful commit instance; the later immutable outcome records that actual original instance. No stage uses placeholders for future records.

The qualified source loader resolves `selected_transition_ref` to `M06-SubmitManagedBuilding`/`m06_submit_managed_building` or `M06-SubmitManagedFixing`/`m06_submit_managed_fixing` in `owning_model_revision`. Current authoritative target/resume evidence makes the alternatives mutually exclusive; contradictory or missing evidence is unknown. `expected_start_target` equals that selected row's declared To state. The loader verifies the same revision's approved role/task-kind eligibility, requirement predicates and producer/decoder bindings. Declarations are imported through their actual qualified owner and immutable revision; an uninstalled decoder or unverified revision leaves selection unknown. No Rust alias, row index or legacy KB export synthesizes the binding.

Board's protected case adapter owns the private input/operation decoder and the original E158/E159/E161 records; its single shared Rust representation lives in ix-board's `ix-factory-contracts`. The configured decoder and declaration revisions are pinned with the actual owning M06/role/task-kind source. Runtime's protected native owner independently authenticates the original requester/current permission, and the pinned ix-build adapter authenticates its own original provider acceptance. Decoding one owner's fields cannot establish another owner's proof. The canonical public E158/E159/E160/E040/E161 payloads retain their existing owners and versions.

Before the one provider invocation, M31 and its designated native adapter qualify the exact first E160, immutable arguments and intent, original reservation/admission, current native permission and all required source participants at the actual one-use claim boundary. Only the execution path receiving the newly committed original claim may enter the provider once. Unavailable current authority, an unadopted source, unsupported owner-clock validity or unreadable original claim leaves the route held with zero new invocation. Query/retry returns original custody and cannot issue another invocation permit.

## Receipt and sole owning commit

The selected requirement declaration describes the actual provider acceptance predicate and finite receipt cardinality; it contains no invented future receipt instance ID. After submission, authenticate the provider's original accepted request and E163 or its exact qualified original acceptance record. Join provider namespace/request/attempt, original E160/intent/claim, command/source/worktree, case/pre-revision, assignment epoch, role/task-kind/model and applicable native generation. Queue acceptance, admitted or running status concern the same original nonterminal accepted request; E164 alone, a current unrelated request or a generic effect acknowledgment is insufficient.

`owning_operation_definition_ref` resolves only the `M06-CommitStart` operation definition. `expected_start_target` is the selected row's exact Building or qualified Fixing target. M06-CommitStart rechecks current approval/grant, original case/assignment reservation, current plan/dependency fence, actor and actual managed acceptance before its one business CAS. Selection and proposal do not perform that write or increment the case. The target-specific row completes only when this existing owning operation commits the exact selected target and next revision. No generic Assigned self-loop may verify a different Building/Fixing post-state, and the row is not applied again after CommitStart.

The successful existing M06 commit retains the exact original provider evidence and journals its original E040. Where E161 applies, Board atomically records its one original M29 outcome and sole stable E161 outbox as a projection of that same owning commit, selected proposal and first E160. It performs no second M06 write. M06 T11 consumes evidence only, and T07/T08 project the original E040 read-only; none can dispatch, invoke M06-CommitStart or republish E040/E161 independently.

If provider custody is spent/uncertain, the case comparison fails or required proof is unknown, preserve the exact original attempt/intent/claim and receipt references. Do not retry submission under a fresh identity, manufacture a successful M06 commit or publish E161. Recovery reads the same original chain; changed bytes under the same original identity conflict. Qualified no-effect/absence or declared correction remains necessary before any release/reselection.

## Invariants

### OriginalSelectedAttemptBound

The actual invocation instance retains its selected definition, original attempt and sole owning operation. These nonempty references are necessary representation checks, not authenticated authority.

```filament
self.selected_transition_ref != "" and self.first_e160_ref != "" and self.owning_operation_definition_ref != ""
```
