---
id: m31_original_divergence_observation
title: "Qualified original protected divergence observation"
type: value_object
object: value_object
---
# Qualified original protected divergence observation

This logical reference names the existing protected Board/Runtime FR-019 original-observation publication boundary used with M32 G32-1/G32-2. It adds no taxonomy, peer codec, catalogue event or T32 conditional-output schema member. Board or Runtime may be the actual writer; no separate M32 process is required to physically issue every receipt.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| original_observation | JsonObject | 1..1 | |
| original_case_revision | JsonObject | 1..1 | |
| original_intent_attempt | JsonObject | 1..1 | |
| original_provider_operation | JsonObject | 1..1 | |
| expected_lifecycle_move_evidence | JsonObject | 1..1 | |
| observed_boundary_record | JsonObject | 1..1 | |
| complete_absence_proof | JsonObject | 0..1 | |
| qualified_comparison | JsonObject | 1..1 | |
| supported_types | JsonObject | 0..* ordered | |
| original_E211_outbox | JsonObject | 0..1 | |

## Original comparison and once-only publication

Independently authenticate the stable original observation identity, exact case revision, original intent/attempt/provider operation and expected lifecycle/move/required-evidence obligation. observed_boundary_record resolves its actual original authoritative provider or native record; a missing artifact is established only by complete authoritative source/coverage proof, never unreadability. qualified_comparison binds those expected/observed records at the same attributable source cut and each actually confirmed FR-019 type, retaining immutable proof for every supported type. A caller Boolean, Board label or M32 caption is no comparison. False/unknown proof gives no fresh E211. Type-specific enforcement qualification remains separate from recording, and observe-only control policy cannot invent a discrepancy or drop a proved type.

The actual protected Board/Runtime writer commits the qualified original observation/discrepancy and its one original E211 event/outbox atomically under that observation identity and expected current source/case revision. original_E211_outbox resolves the committed occurrence with exact original causal observation, scope, intent/attempt/provider and all supported types/evidence. Equal identity/content reads that original disposition/outbox without another occurrence; conflicting identity reuse refuses. Lost replies read the original owner record/outbox. This is the existing FR-019 publication interface, not permission for a T32 reconciliation adapter to issue a new event or substitute a second writer.

All 36 ordinary T32 cancellation/fence/interruption continuations reconcile and retain key/custody/readback/no-second-call even when this publication comparison is unknown. A legitimate earlier authorized effect followed by a fence is not retroactive authority divergence. Separately confirmed effect-without-recorded-move, authority, evidence or timing discrepancies remain publishable by their qualified actual writer. T18's exact conflicting provider readback and T20's known failed exact commit compare retain their existing source/output eligibility. T08's no-claim local refusal remains no-divergence for unknown authority or legitimate revocation alone.
