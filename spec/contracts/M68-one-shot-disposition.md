---
id: M68-one-shot-disposition
title: "M68 original-key duty disposition"
type: value_object
object: value_object
---
# M68 original-key duty disposition

This M68-owned protected record is the original-key admission and settlement readback defined by M68-one-shot-duty. It issues no numbered event. JsonObject references retain their exact owner-qualified values and codecs; they are not equality claims against a local scalar. Required collections/terms remain complete through their referenced immutable record.

A protected lookup with verified absence returns the separate [no-admission result](M68-one-shot-absence.md). It does not manufacture the required fields of an admitted disposition.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| record_id | String | 1..1 | minLength: 1 |
| record_revision | JsonObject | 1..1 | |
| phase | String | 1..1 | |
| request_owner | JsonObject | 1..1 | |
| request_key | String | 1..1 | minLength: 1 |
| original_request | JsonObject | 1..1 | |
| request_revision | JsonObject | 1..1 | |
| admitted_terms | JsonObject | 1..1 | |
| duty_instance | JsonObject | 1..1 | |
| original_admission | JsonObject | 1..1 | |
| clock_pin | JsonObject | 1..1 | |
| deadline_missed | Boolean | 1..1 | |
| original_dispatch | JsonObject | 0..1 | |
| source_outcome | JsonObject | 0..1 | |
| terminal_disposition | JsonObject | 0..1 | |
| acceptance_or_waiver | JsonObject | 0..1 | |
| custody_disposition | JsonObject | 0..1 | |
| acknowledgement_id | String | 0..1 | |
| acknowledgement_outbox | JsonObject | 0..1 | |
| clock_retirement_fact | JsonObject | 0..1 | |

## Protected conditional bindings

phase is admitted, active or settled, derived from the protected M68 record. Admission atomically stores all required properties, the complete original tuple in admitted_terms, exact instance and original_admission/clock_pin. deadline_missed is derived from original clock/winner proof, never defaulted false. original_dispatch, when present, retains the sole persisted dispatch claim and exact attempt/custody disposition.

A settled record additionally requires source_outcome, terminal_disposition, acceptance_or_waiver, custody_disposition, acknowledgement_id and acknowledgement_outbox. terminal_disposition resolves exact M68 Closed/Waived outcome and resulting instance revision. source_outcome retains the original peer outcome or independently authorized owner waiver/cancellation and its request join; for M74 it includes the exact original E508/request_key and Confirmed/Withdrawn disposition, never only E248/E275/E276. acceptance_or_waiver resolves independent receiver acceptance or actual owner cancellation/waiver proof; withdrawal alone cannot supply it. custody_disposition proves all original waits/effects/assignments settled or actually transferred. The stable acknowledgement/outbox is committed with this settlement. It can be read after delivery loss, not recreated by a second terminal write.

An admitted/active read supplies no settled acknowledgement. Missing field, unsupported original codec, unknown custody/winner, cross-scope key or mismatched request/admission/instance/outcome leaves settlement unqualified. Compare exact original owner/key/terms and authorized reader scope; never return another duty's record. Original occurrence, source cut and clock pins remain in their owning immutable records; no reception-time fallback is permitted.

## T38 terminal retirement reference

For a settlement committed by a successful T38 arm, clock_retirement_fact is additionally mandatory and retains the one original M68-one-shot-cancel-settled fact identity/outbox and exact original clock retirement fence from that same protected commit. It joins original request/admission/duty, committed terminal revision and acknowledgement, exact clock owner/identity/instance/domain/arming cause/deadline, original protected winner and settled custody. A proposed or unreadable terminal record cannot provide it. The fence is authoritative logical retirement; publication/recovery reads the original reference and cannot create another fact, deadline, waiver or custody release. Other terminal routes retain their exact existing E494/E276 qualification; this conditional reference does not invent a T38 event for them.
