---
id: EVIDENCE-AUTHORITY
title: "Board evidence actor authority"
type: value_object
object: value_object
---
# Board evidence actor authority

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| principal_reference | JsonObject | 1..1 | |
| role | String | 1..1 | |
| subject_scope | JsonObject | 1..1 | |
| generation | Integer | 1..1 | min: 0 |
| evidence_cut | Timestamp | 1..1 | |
| authority_receipt | JsonObject | 1..1 | |

This is a captured authority value, not a grant or a concrete unverified principal. Each machine actor binding resolves its named role from the authenticated program/provider/runtime/clock authority at the captured cut. The exact source Actor cell supplies the permitted role and scope. Unknown actor, scope, generation, policy or approved common revision blocks the row. A forged label/Boolean cannot satisfy it. Any/unknown actors may only receive refusals or inert duplicate receipts; no effect is thereby permitted.
