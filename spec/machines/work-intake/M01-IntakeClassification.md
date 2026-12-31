---
id: M01-IntakeClassification
title: "Original advisory intake classification"
type: value_object
object: value_object
---
# Original advisory intake classification

The authenticated Planner or tooling lead classifies one original E010/WorkRequest under its exact applicable request revision and classifier role/scope. M01's intake controller owns the durable original advisory classification and its one E500 outbox occurrence. This is an evidence-record boundary outside the lifecycle transition selector; it neither creates an intake nor adds a consumes edge, transition or provider permission. M69 starts at Planned under D-112 and owns no such intake record.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| record_id | String | 1..1 | |
| original_request | JsonObject | 1..1 | |
| request_revision | String | 1..1 | |
| classifier | JsonObject | 1..1 | |
| classification | String | 1..1 | |
| searches | JsonObject | 0..* ordered | |
| payload_digest | String | 1..1 | |
| original_outbox | JsonObject | 1..1 | |

## Qualification and original issuance

`original_request` resolves the issuer-qualified original E010 identity, WorkRequest, original cause and applicable revision. `classifier` resolves the authenticated Planner/tooling-lead role, exact subject/scope, current permitted session/grant and source authority at classification. `searches` retains the immutable ordered bounded-search observations, their original source identities/revisions, query bounds and independently verified coverage revisions. Verify the declared search requirements and complete coverage independently; missing observations or unknown completeness never count as an empty completed search and never imply real. Unknown or incompatible WorkRequest/SourceRun codecs or unavailable original records leave the fresh classification unqualified. A foreign request or stale revision/actor remains attributed history without current credit.

For a qualified fresh classification, the controller commits the advisory record, immutable payload digest and stable E500 outbox identity together before publication. The retained outbox resolves that record, original E010/cause and the original v1 request/classification/searches payload and occurrence; publication/recovery preserves the same issuer-qualified event identity and ordering. No new canonical payload field or peer inner codec is declared here. The four closed values are real, fold, duplicate and cancel.

Equal issuer-qualified classification identity and equal content returns the original record, result and outbox without another record, occurrence or effect. Changed content under that identity refuses and preserves the original. Lost commit/publication replies recover by original record/outbox readback rather than repeating issuance. Missing original readback remains unknown, with no invented replay or current credit. Later source changes do not edit the old record; current applicability is independently qualified when advice is consulted.

Every classification is advice only. It grants no tracker creation/fold/close/cancel, plan membership, M69 verification record or disposition, intake transition or provider call. E010 owns intake creation; E012/E013/E014 and protected M31 action routes still require their own exact current guards and original provider evidence. A real label is never E012 acceptance. The matching dev-team FR-1546 E500 producer/advisory/non-subscription publication remains a named peer dependency until its actual resolution receipt exists; this source does not claim a deployed producer.
