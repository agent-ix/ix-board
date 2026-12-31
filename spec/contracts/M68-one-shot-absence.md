---
id: M68-one-shot-absence
title: "M68 original-key no-admission proof"
type: value_object
object: value_object
relationships:
  - type: references
    target: ix://agent-ix/ix-board/M68-one-shot-duty
---
# M68 original-key no-admission proof

The Board obligation controller answers an independently authorized T35 read of the protected original request, issuer-qualified owner/key, request revision and full terms. This is read-only proof over the same authoritative admission index that serializes M68 T34. It is a distinct result from M68-one-shot-disposition, issues no numbered event and allocates no duty, clock or settlement.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| request_owner | JsonObject | 1..1 | |
| request_key | String | 1..1 | minLength: 1 |
| original_request | JsonObject | 1..1 | |
| request_revision | JsonObject | 1..1 | |
| original_terms | JsonObject | 1..1 | |
| index_cut | JsonObject | 1..1 | |
| reader_scope | JsonObject | 1..1 | |
| outcome | String | 1..1 | |
| no_later_admission_fence | JsonObject | 0..1 | |

## Qualification

On one protected cut independently verify reader authority and exact requester, key, scope and complete index coverage for the original request terms. A complete cut with no matching or competing admission yields absence at that cut. A competing binding under the same original owner/key with changed terms is conflict. Missing, unreadable, stale or inconsistent index coverage or uncertain earlier application is unresolved. A foreign key or scope refuses before reading another duty.

Outcome is `absent_at_cut` or `final_nonadmission`. The latter additionally requires the independently verified no-later-admission fence on that exact original plan version and request, serialized against the T34 admission compare. The retirement fence proves the earlier admission did not win and a new delayed request cannot win afterward. If an admission did win, return its original admission or settlement rather than this proof. Absence without a fence supplies no terminal retirement proof. Replays retain the original authorized read cut; a later read may acquire stronger proof but cannot change the original result.

For an M70 agreed-method request, qualify the original agreement/member scope and both request-key and method-scope indexes under [M68-m70-scope-readback](M68-m70-scope-readback.md). This pre-creation result and that frozen-cut scope result project the same final_nonadmission only when no-admission AND no-later-application qualify together at the frozen original cut. Persist the final method-scope fence at the same admission-reservation boundary, excluding prepared, queued and alternate-key applications. An absent_at_cut observation, pending/unknown scope, separate later fence, missing deadline or pruned detail cannot supply that final verdict. If an alias admission or application-capable reservation won first, resolve its original admitted/pending/uncertain owner record instead.
