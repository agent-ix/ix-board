---
id: M55-owner-disposition
title: "M55 original owner disposition join"
type: value_object
object: value_object
relationships:
  - type: references
    target: ix://agent-ix/ix-board/E161
  - type: references
    target: ix://agent-ix/dev-team/E211
---
# M55 original owner disposition join

This is the journal's normalized readback, not another decision, event or owner wire codec. Resolve each JsonObject through its actual owning declaration and qualified decoder. Unreadable or unsupported original proof is unknown. M55 cannot synthesize the owner's receipt, reinterpret the original cut or infer a committed move from a provider observation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| original_fact | JsonObject | 1..1 | |
| source_record | JsonObject | 1..1 | |
| model_revision | JsonObject | 1..1 | |
| evidence_cut | JsonObject | 1..1 | |
| decision_inputs | JsonObject | 1..1 | |
| routed_subject | JsonObject | 1..1 | |
| owner_disposition | JsonObject | 1..1 | |
| owner_disposition_kind | String | 1..1 | |
| original_move | JsonObject | 0..1 | |
| original_outbox | JsonObject | 0..1 | |
| divergence_record | JsonObject | 0..1 | |
| journal_checkpoint | JsonObject | 0..1 | |

## Original decision authority

original_fact retains issuer-qualified identity, content and original occurrence/observation. source_record retains the exact immutable producer record/revision. model_revision, evidence_cut and decision_inputs are the original decision cut, never today's truth. routed_subject compares exact case kind/id/revision and the original role/task-kind/case pins, applicable assignment epoch, causal attempt, selected transition and post-state. Role/task/case identities remain open data; no synthetic ticket is required.

For a case acceptance, owner_disposition resolves the original M29 Board decision adapter result. original_move resolves its exact E161 and original_outbox resolves the sole owning compare-and-commit outbox. For protected effects that is the original M31 commit joined to original E160, intent, claim and owning receipts, as [E161](../events/E161.md) and [M31](../machines/protected-effect/machine_m31.md) require. The issuer, original decision source and cut, exact pre/post revision and immutable move/outbox identity must all match. An independent journal observation cannot commit another case move or issue E161. If live processing must request a decision, it routes only the original causal request to that owner under its own admission rules and recovers that same result; fold/replay supplies no decision or provider authority.

For refused, blocked or unknown, owner_disposition names the original owning transition evaluation and its reason/missing evidence at that cut. M55 retains that outcome with no E211. An unavailable accepted-decision readback is unresolved stage B, not a verified refusal or a completed cursor checkpoint. A later grant or evidence cut cannot replace the recorded decision.

## Divergence authority

T06 retains an exact E003 conflict and supplies original competing records to [M32](../machines/divergence/machine_m32.md). The sole occurrence and original observation key are preserved. M32 qualifies its observation/classification and any E211 through its own owner protocol. divergence_record, when present, resolves that exact original M32 record, original E211 issuer/outbox if one exists, affected identities, supported types, evidence and containment. An E003, rejection, unknown guard, refusal or missing provider read alone is never an E211 grant. M55 reads/appends the original fact without republishing it. Missing classification stays an investigation with its original custody.

## Stage and recovery boundary

Stage A appends the original fact/cut. Stage B atomically writes only the journal's projection of this original owner outcome and immutable checkpoint; it does not atomically claim a transaction across the independent owner store. A crash after the owning commit but before checkpoint recovers the original owner receipt/outbox by original causal key. A crash before that owner commit proves no completion. Stage C advances only a contiguous prefix whose owner joins and journal checkpoints are complete. Exact duplicates return the same records; conflicting content/key/subject/cut refuses and retains the unresolved prefix. Current native journal handler permission remains required; a revoked workflow grant cannot erase an authentic historical disposition or authorize a new effect.
