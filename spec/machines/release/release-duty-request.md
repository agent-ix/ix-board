---
id: M74-release-duty-request
title: "M74 protected one-shot release duty request"
type: value_object
object: value_object
---
# [M74-release-duty-request] M74 protected one-shot release duty request

M74 retains this local record with T01/T02 in the same protected opening disposition. Its stable key binds the original issuer-qualified E508, the exact release and the release-duty purpose. Scope includes the opening candidate and program revision where applicable, the original declared beneficiary/role and release lane, and the protected requester authority. When the governing policy declares a one-shot deadline, retain that policy revision and its absolute deadline and clock domain. Absence leaves admission and due evidence pending. Replay or a successor candidate preserves the original key and terms.

This is an M74-owned request, with no catalogue allocation or M68 admission authority. The owning M68 one-shot admission and settlement interface is required and has yet to be declared. On admission, compare the exact original key, candidate and scope to the owner record, actual duty instance and captured deadline before accepting any E274 or due observation. On settlement, compare the same key and admitted instance to the owning acknowledgement and original Confirmed or Withdrawn disposition. Neither E248 nor an unjoined E275/E276 supplies this evidence. Missing or cross-scope owner readback holds the affected duty. No recurrence is requested.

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
