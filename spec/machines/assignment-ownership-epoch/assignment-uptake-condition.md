---
id: M12-AssignmentUptakeCondition
title: "Original issued assignment uptake condition"
type: value_object
object: value_object
---
# [M12-AssignmentUptakeCondition] Original issued assignment uptake condition

M12 exposes the exact original protected issued Assignment and qualified original Runtime E333 readback, with the verified E067 cause and original M26 protected ingress binding checked independently of the current M27 seat and generation. M14 owns the scoped Coordinator obligation and optional uptake clock. A configured policy and exact original issuance clock/domain establish one original deadline for this binding. The policy value is unset here, with no default. Unset, missing or unreadable policy supplies no elapsed condition and does not block binding issuance. A delivery retry or out-of-order event does not replace or reset the deadline.

On the exact configured elapsed instance, M14 reads the still-current issued Assignment and authoritative M29/M27 coverage for the intended recipient, seat/generation and native turn. A verified missing qualifying E333 creates or brings the exact Coordinator duty due through the owned M14 condition, elapsed readback and E085 operation. One obligation and ordinal attach to the original issue within this policy. Assess the native turn's authenticated original occurrence against the pinned cut, independently of transport arrival. If protected readback later discovers an earlier uptake, reconcile the same original duty through M14 while preserving its recorded deadline and evidence history. Unknown readback does not prove absence. A late exact E333 or qualified retirement of the original scoped issue drives only M14's independent condition-clearance procedure. M14-T22 retains the original duty when exact terminal accounting for its claim and ordinal lacks the required independently qualified M31 custody evidence. An unrelated notification, a stale receipt, or an old offer action supplies no positive uptake evidence. The clock qualifies original native E333 independently of Relay evidence.

The duty concerns investigation of native uptake by the Coordinator. Its issuance, retry or settlement cannot reprioritize a plan, treat the assignment as a lapsed offer, withdraw/supersede an order, activate a case, mint an epoch, repeat grant spend, or change the intended recipient. Any such authorized action uses its own guard and custody boundary. M12 neither owns a second timer nor emits E085.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| original_issue | JsonObject | 1..1 | |
| issuing_revision | JsonObject | 1..1 | |
| recipient_scope | JsonObject | 1..1 | |
| coordinator_obligation | JsonObject | 0..1 | |
| clock_policy_revision | JsonObject | 0..1 | |
| original_deadline | JsonObject | 0..1 | |
| current_native_readback | JsonObject | 0..1 | |
