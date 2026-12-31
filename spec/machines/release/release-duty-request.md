---
id: M74-release-duty-request
title: "M74 protected one-shot release duty request"
type: value_object
object: value_object
---
# [M74-release-duty-request] M74 protected one-shot release duty request

M74 retains this local record with T01/T02 in the same protected opening disposition. Its stable key binds the original issuer-qualified E508, the exact release and the release-duty purpose. Scope includes the opening candidate and program revision where applicable, the original declared beneficiary/role and release lane, and the protected requester authority. When the governing policy declares a one-shot deadline, retain that policy revision and its absolute deadline and clock domain. Absence leaves admission and due evidence pending. Replay or a successor candidate preserves the original key and terms.

M74 owns this request. M68-T34 admits it through the published release-request projection and M68-T35 reads the protected original-key disposition. The projection maps this protected record and revision, issuer-qualified E508, request key, release, opening candidate, scope, requester authority and declared deadline. M68 resolves the actual duty and principal/receiver profiles separately. Compare the owning admission, exact duty instance and captured deadline before using any E274 or due observation. For settlement, compare the same original terms and duty instance to the typed M68 disposition, exact Confirmed or Withdrawn source outcome and the stable acknowledgement committed with the settlement. Missing or cross-scope readback holds the affected duty. E248 is an observation only. Neither an unjoined E275/E276 nor a successor candidate changes the duty. [Published M68 source projection](https://github.com/agent-ix/ix-board/blob/c43c5e0b96ca3b003a882c5acfe68499a75bef4c/spec/contracts/M68-one-shot-duty.md#published-release-request-projection) · [Typed M68 disposition](https://github.com/agent-ix/ix-board/blob/c43c5e0b96ca3b003a882c5acfe68499a75bef4c/spec/contracts/M68-one-shot-disposition.md).

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| request_key | String | 1..1 | minLength: 1 |
| original_open | JsonObject | 1..1 | |
| release | JsonObject | 1..1 | |
| opening_candidate_revision | JsonObject | 1..1 | |
| declared_scope | JsonObject | 1..1 | |
| requester_authority | JsonObject | 1..1 | |
| declared_deadline | JsonObject | 0..1 | |

## Field bindings

`original_open` is the exact E508 occurrence. `declared_scope` resolves governing program, declared duty purpose and responsible role, and exact release lane. `requester_authority` is the scoped original protected authorization to create the request record. `declared_deadline` is the revision-pinned owning policy reference and declared clock instance terms when available. It supplies no timer or activation without the separate M68 admission record.
