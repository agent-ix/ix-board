---
id: Evidence-journal-duty-checks
title: "Journal authority and one-shot duty bounded checks"
type: value_object
object: value_object
---
# Journal authority and one-shot duty bounded checks

Focused author evidence for SWM1547 c500d5f3 and b6fec432 on Board base041c28f96b86c3e49c43445ff35160bb88818cd3. This is specification/model validation, not implementation conformance or owner approval. Original PR439/453/455 historical evidence and all reviews remain unchanged.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Source and model boundary

[Evidence-M55-owner-authority.fsl](Evidence-M55-owner-authority.fsl) models only journal projection/checkpoint of an original owning case disposition, with four disposition values, protected/unprotected branches, seven source/cut/subject/revision/outbox/authenticity/protected-proof faults and independent native handling. Accepted history preserves original move/outbox; ordinary refused/blocked/unknown writes no divergence. Exact M32 occurrence/issuer/classification evidence is separately checked. No provider receipt is universally imposed on non-protected folds.

[Evidence-M68-one-shot.fsl](Evidence-M68-one-shot.fsl) models two original keys by two non-ticket case/role/task scopes, absolute deadline2 in finite clock coordinates0–3, original admission/dispatch/result/acceptance/acknowledgement, custody and receiver proofs. Six admission-proof faults and six immutable source/open/scope/profile/deadline/domain substitutions are rejected. The exclusive command projection prioritizes conflicts and original reads before new actions. Exact repeated read/settlement after workflow revocation preserves original identity while a fresh admission still requires its current grant. The service/Runtime profile proof remains an independently qualified input under the unchanged actual owner profile contract; this small model does not replace that owner's source codec or earlier principal-profile checks.

Finite counters are0–2. Original references are normalized concrete strings, not invented owner wire codecs. Authentic owner readback/current handler, qualified real role/task/case definitions/grants, proper original occurrence projection and real native custody/clock authorities are enabling assumptions tested as independently falseable proof inputs. These checks establish the stated finite safety/witness cases, not guarded liveness or arbitrary-domain proof.

## Native interpreter evidence

Both new models pass native fsl check with diagnostics empty. Only interpreter run is used. Each named request and sibling .result.json is retained. All18 executions complete exit0, diagnostics empty: two checkAll results true, sixteen explicit weakened-rule controls false.

| Model | Check/request functions | Expected and observed |
|---|---|---|
| M55 owner authority | checkAll | true: eight disposition/protection combinations, crash/checkpoint/cursor recovery, seven altered owner joins and M32 issuer/occurrence/classification controls |
| M55 owner authority | negativeSecondE161, negativeUnknownDivergence, negativeLaterCut, negativeSecondOutbox, negativeCursorBeforeOwner | false for each |
| M68 one-shot | checkAll | true: four key/scope traces reach Due→Assigned→InProgress→Submitted→Accepted→Closed; authorized cancel reaches Waived; deadline winner remains Overdue; exact duplicate/conflicting terms and unsupported proof controls preserve original identity/deadline |
| M68 one-shot | negativeWrongKey, negativeAutomaticCredit, negativeDeadlineEquality, negativeReplayRearm, negativeMissingIndependentReceiver, negativeRevokedHistoricalRead, negativeWrongOutcome, negativeWrongOriginalOpen, negativeForeignClock, negativeConflictingAdmission, negativeUnqualifiedOwnerOutcome | false for each |

The negative controls compare an explicitly weakened decision with the real predicate or resulting protected record. False demonstrates the mutation disagrees on a concrete adverse case. It is not a failed test or a solver refusal.

## Typed source and graph checks

The published Quire0.62.1/five-module stack validates changed Markdown strictly and extracts semantic fields/operations/transitions without document diagnostics. Its thirteen known upstream role/edge registry warnings remain separate. M55 has80 exact operating rows and34 collapsed From/To pairs before and after. M68 has92→127 operating rows but37 collapsed pairs before and after, with no added/removed pair or state; its E273 Submitted projection now stays Submitted, preserving the separate T15 independent-acceptance edge. The thirty-five new one-shot bindings have unique operation/guard/event/actor/source/target joins and explicit mutually exclusive command-class comparisons. No old graph or FSL models are rerun for those unchanged graphs.

## Acceptance and qualification

M55 no longer raises or emits E161/E211. Its T11/T12 require the original owner disposition/source/cut/outbox before checkpoint; missing accepted-decision readback stays unresolved, with no cursor advancement. T06 supplies the original conflict to M32, never an invented E211.

M68 owns the complete receiving protocol, local command and original-key disposition. Published M74 request fields map without changing M74: original E508/key/opening scope, actual duty instance/deadline and exact Confirmed/Withdrawn terminal source survive into the durable M68 settlement acknowledgement. Withdrawal or E248/E275/E276 alone cannot settle it. The M68-owned assessment request profile requires actual original plan/subject/method/run pins and an independent receiver; actual M67 E273 and M76 E319 are candidate evidence only. No M76 duty-request codec or producer adoption is claimed. Runtime source/codec qualification and real per-request owner policy/clock/grant/custody evidence remain future enabling inputs, not a circular demand to run implementation work during this SPEC pass.
