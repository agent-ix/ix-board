---
id: Evidence-M57-due-record-checks
title: "M57 original due publication bounded checks"
type: value_object
object: value_object
---
# M57 original due publication bounded checks

Focused SPEC author evidence for SWM-1616/SWM-1547 owner finding042a8f06 and remaining ledger4e85e60e. Board source baseline9674c27e25d87c8d7c8d12bd6bc902edf5114299; canonical source dev-team147d889bc17669bcd0666ad73628d68a374fbe42. The common approved pin remains aba3ce767b18eb268c1bbbb18876d9297d0da7a9. Independent review of this correction is pending.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Source joins

[M57-due-record](../contracts/M57-due-record.md) defines first commit, actual failed evaluation, same-period retry, qualified successor and original record recovery. T04/T05 take the same native due_evaluate input. T04/T09/T12 require new_action; T05 actual failure retention and T26 recovery require recorded_fact with current native handler. Both phase and applicability come from authenticated operation provenance; caller selection cannot qualify them.

Ten renamed typed operations preserve the existing source/target/actor alternatives: T04 suffixes5/6, T05 suffixes7/8, T09 suffix14, T12 suffix17 and T26 suffixes50/51/52/53 now contain M57_internal in place of E244. All ten corresponding Qualified_ clauses explicitly require their due_evaluation/due_lookup/due_record_readback Properties and new contract evidence URI. General optionality never makes a dependent capture optional at selection. T09 emits no E244; T04/T12 publish only post-commit originals; T26 permits only original pending publication, not a new identity.

The exact81 bindings,81 clauses, ten states, five actor slots, all source/target pairs, common pin and all71 unaffected transition/operation/guard semantics remain unchanged. Existing E244 consumes means reading the original committed fact, not a first-due command. Period/retry typed clocks now expire as existing M57-internal; overdue still starts on the exact original committed E244/deadline, not delivery. Only M57 rows of the shared clock and actor documents change. All canonical scheduler event declarations and their wire payloads remain unchanged.

## Model boundary and bounds

[Evidence-M57-due-record.fsl](Evidence-M57-due-record.fsl) models independent committed Due identity, canonical E244 identity, outbox identity/count, publication acknowledgement/delivery count, due projection, timer arm count, current Disabled and live custody. It separates first creation, publication, original readback, same-period retry and successor functions. Owner clock/source/model/role/task/case pins are normalized opaque references, not nested wire codecs or closed workflow-role values. Current native authority, current action grant, original authentic readback, protected lookup/compare and elapsed/retry/next-window proofs remain independently falseable inputs.

Finite bounds: periods0–2 (0 only empty), due/deadline coordinates0–9, due/event/outbox/timer counts0–3, delivery counts0–4, missed counts0–2; calls guard arithmetic at these bounds. Actual positive traces use one original period and one successor, at most two record/event/outbox commits and two deliveries. Mutation selector0 is the rule;1–14 are explicit weakened or over-restrictive alternatives tested by separate requests. Truth has Verified/Refuted/Unknown. Nine first-evaluation fault categories are checked against both Refuted and Unknown; six original-readback substitutions independently deny restoration.

These checks assume the owner can supply authenticated exact captures and serialized native compare/commit. They do not implement authentication, prove physical durability/distributed atomicity, qualify a decoder, or establish unbounded guarded liveness. Unknown original data is not replaced by a current clock or empty-history assumption. The original graph was not rerun because the states/source-target pairs are unchanged.

## Original publication interpreter results

Existing native executable: /Users/peter/.ix/ix-build/targets/petertitanfilament-driver-e95f099711af2426-160f72160c7129ae/release/fsl. Check completes S4 success/diagnostics empty. All15 native-run requests use --engine interpreter and complete exit0, S6a, diagnostics empty. Each request and exact sibling result is retained. Model SHA256: 77fc41805d112d3cb68099cd80c6659185ee2204ce29a1f9b0a4fbd561128748.

| Request | Expected and observed |
|---|---|
| checkAll | true: first commit has no publication; concurrent/repeated/changed evaluator cannot commit again; restart recovers original; lost acknowledgement redelivers same IDs; acknowledged publication stays acknowledged through recovery; historical recovery works without renewed grant; retry preserves period and emits no new first-due fact; one genuine successor commits and records the miss |
| negativeReplayCreatesDue | false: allowing creation over a committed winner increments independent commit counts |
| negativePublishBeforeCommit | false: permitting uncommitted publication increments delivery count before a record exists |
| negativeRecoveryNewIdentity | false: recovery that allocates replacement record/E244/outbox violates original identity/counts |
| negativeRecoveryRedatesClock | false: recovery that changes original deadline and arms another timer violates original stability |
| negativeMissingOriginalReadback | false: treating missing capture as recoverable restores a projection without original proof |
| negativeWrongClock | false: ignoring the original clock join admits foreign readback |
| negativeUnknownLookup | false: treating Unknown lookup as absence commits new due |
| negativeMissingFreshAuthority | false: ignoring current grant allows new first-due action |
| negativeDisabledRecovery | false: ignoring Disabled restores a Due projection |
| negativeLiveCustodyRecovery | false: ignoring live custody drops its independent protection |
| negativeRetryReissuesDue | false: retry that calls first creation again increments first-due records/events/outboxes |
| negativeDeliveryCreatesSuccessor | false: dropping genuine next-window evidence creates a successor from an unqualified observation |
| negativeRenewHistoricalGrant | false: requiring renewed old workflow grant prevents otherwise qualified original native recovery |
| negativeNativeImpersonation | false: ignoring native proof admits an unqualified producer |

## Quire and preservation checks

Native Quire0.62.1/engine0.75.0, published business0.12.0 and the four explicit upstream module roots in task-notes/i53-build-evidence/VALIDATION-STACK.md are used. The seven normative changed Markdown artifacts pass strict validation. Their seven semantic extractions against the actual Board source and private exact147d Git-archive export exit0 with semantic diagnostics empty. Thirteen inherited registry messages are retained separately; they are not document findings or a complete external registry claim.

The source comparison confirms unchanged states/actors/common metadata and81 exact source-target alternatives, plus explicit joins for all ten changed operations. A bounded plain-source comparison confirms shared edits only affect M57 rows. New proof-document validation and final whitespace/hash evidence accompany the private disposition. No old models, fixtures, implementation code, build, install, service, queue or CI run occurred.

## T3 keep/change/remove mapping

Keep the existing cadence command/job registry, declared job owner/limits, original schedule/run receipts, exclusive claim/supervision and completion/custody proofs. Change only the normative due-selection/publication/recovery join: native evaluation before one due+E244/outbox commit, original-record recovery, retry within its period and independently justified next period. Remove the ambiguous interpretation that an incoming/newly generated E244 or replay/current time can create another original due fact or reset its clock. Existing T3 mapping and source code observations are preserved; no implementation or rollout is claimed.

## Main reconciliation and combined delivery checks

The reconciliation with Board main133853ba5ae17aa731bae63e4eb05ceb53c0ac95 preserves the original committed due/E244/outbox rules. checkCombinedDelivery now publishes the original period, creates one qualified successor, then redelivers the retained old outbox. Old readback/retry/successor handling cannot overwrite the successor, repeat its predecessor's miss or arm another timer. A lost acknowledgement recovers and republishes the same original identity; an acknowledged old publication stays acknowledged. Two computed adverse controls, negativeDuplicateDueAfterSuccessor and negativePublishAckLostCreatesDue, weaken the committed-record guard and return false.

The affected model passes native check and all17 interpreter requests exit0 with empty diagnostics: checkAll is true and16 adverse controls are false. Model SHA256 f753701c77198b21cd7593a99864c3010551d6b580a2a31a90a0450fedf4357a supersedes the historical model hash above. Requests and exact new control results are retained beside the model; complete run/check logs are in /Users/peter/dev/reports/AIDLC-2026-12-31/board461. The affected M68 scope, one-shot and assessment-readback suites also run for this conflict reconciliation; no unrelated model or aggregate gate runs. This finite evidence does not prove runtime durability, authentication or physical outbox delivery.
