---
id: M66-judgement-request
title: "Original intervention judgement request"
type: value_object
object: value_object
---
# Original intervention judgement request

M66 owns one durable local judgement intent for the issuer-qualified intervention, immutable original application record/revision, original measurement-window arming cause/clock identity and judgement-purpose definition/revision. These are the permanent core key. E488's original cause is retained; mutable sample/subject revision, wrapper/event alias, requester name, caller key or receipt time cannot create another logical request. A genuinely different authorized application/window has its own immutable scope.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| core_key | String | 1..1 | |
| intervention_application | JsonObject | 1..1 | |
| original_window | JsonObject | 1..1 | |
| purpose_definition | JsonObject | 1..1 | |
| original_E488 | JsonObject | 1..1 | |
| original_intent | JsonObject | 1..1 | |
| original_journal_receipt | JsonObject | 1..1 | |
| phase | String | 1..1 | |
| pending_owner_requirements | JsonObject | 0..* ordered | |
| issued_request | JsonObject | 0..1 | |
| original_key_readback | JsonObject | 0..1 | |

## Capture, issuance and named continuations

T17's Applied/Measuring E488 self-loops independently verify the exact intervention/application/window, actual current M66 state/revision, original Board analysis-clock identity/domain/window deadline and source cause. They record the local intent once at the expected revision, using M55's original-domain-fact append/checkpoint and exact journal receipt before commit; M66 issues no E240. Keep original intent/outbox/journal identity and key through samples, restart and repeat. Conflicting original content/window refuses; an existing core key returns its original disposition rather than making another intent.

The prerequisite append checkpoint is the durable M55 Stage A fact and exact E240 receipt. The M66 owner compares and commits its original disposition after Stage A. M55 Stage B then reads that committed disposition and checkpoints its journal projection. The same fact's Stage B checkpoint cannot be required before its owner commit. Stage C advances only the contiguous fully disposed prefix.

The measurement-window end is not the judgement-duty deadline. Missing independently declared judgement policy/deadline, supported clock, purpose, principal/receiver definitions, scope or grant leaves phase unissued with exact missing owner requirements and no M68 command/duty/E274. A policy allowing an untimed local intent leaves it local. Independent judgement under existing G66-9 remains possible without an optional duty and earns no extra verdict authority from its absence.

Fresh issuance, including later arrival of policy, uses the explicit local `M66-internal.completion_row=M66-T17-issue-judgement-request` continuation: M66_T17_issue_judgement_applied or M66_T17_issue_judgement_measuring. These same-state bindings use the native judgement_request_controller slot with independent current scoped request capability, exact existing unissued intent/core key, qualified complete terms, actual open M66 state and expected-revision comparison. The input resolves original intent/cause and policy through existing original_event/evidence references; it is a new attributable controller command, never a replay of E488 or a duplicate T19 promoted to fresh authority. Freeze terms and the one original request/outbox atomically under the original core-key uniqueness comparison. No existing issued tuple may be changed or resent by this route.

No-effect recovery uses `M66-internal.completion_row=M66-T19-original-judgement-read` through the existing T19 same-state binding for the actual current phase. This recorded-fact route requires an already recorded intent and exact original processed E488/intent identity, original issuance pins where issued, and current native read authority. It independently reads the existing M68 original key and returns its actual disposition. T19 retains zero creation/issuance effects: it cannot complete missing terms, freeze a new deadline, admit, assign or send. Unknown lookup stays pending under that original key. Terminal phases permit only this original read/reconciliation, never a new T17 issuance.

## Exact M68 projection and owner readback

`issued_request` resolves the immutable actual [M68-one-shot-duty](M68-one-shot-duty.md) tuple: request_owner is the protected M66 owner; request_key is core_key; original_request/request_revision resolve the original frozen request/outbox; purpose_definition/duty_definition resolve the approved judgement purpose and completion mapping; declared_scope retains intervention/application/window and actual program/case/role/task-kind/M12 pins, or positive autonomous no-assignment proof. requester_authority records original issuance and current independent fresh-request grant. principal_profile/receiver_profile supply actual judgement and independent acceptance capabilities, preserving G66-9. declared_deadline resolves its independently approved judgement policy/revision, absolute instant, owning clock/domain and original arming basis. Never derive it from measurement window_end or retry/reply time. A valid past original deadline follows M68's own admission/overdue rule.

M66's permanent original core-key record and M68's original owner/key/complete-term index must resolve the same request and scope. A wrapper/caller alias cannot alter the protected original key. Read M68's actual admission, original duty instance, current owner revision and terminal disposition through its original-key interface and full immutable tuple; a foreign application/window, role name, E274 or another instance cannot bind it. M68's profile-selected scope indexes remain authoritative where applicable; this source invents no M70 agreement profile for a judgement request. Missing/pruned/unknown original coverage is not permission for an alias request.

M68 independently authorizes admission to Due, actual assignment and E274, execution, independent completion acceptance and Closed/authorized Waived settlement. M66 issues zero E274 and never fabricates a duty/waiver. A declared completion mapping may use exact original M66 E270 with intervention/application/window, figures, outcome and author/grant; M68 independently accepts it. Seeing E270 does not settle custody or authorize keeping/reverting the rule, which remains under existing M66 guards/M23.

Once issued, all terms including deadline remain immutable. Lost replies retain the original request/outbox and read its original key; unknown/pending is not absence or resend authority. A judgement/withdrawal winning before issuance records a local never-sent terminal intent. If issuance may have won, retain original M68 custody and use its existing independently authorized settlement/cancellation route. Terminal M66 never erases that custody; late E488 creates nothing. Any changed request needs separate explicit authorization and old-custody accounting under M68, never an automatic successor or replacement key.
