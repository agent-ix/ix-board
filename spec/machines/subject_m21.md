---
id: subject_m21
title: "M21 m21 subject"
type: entity
object: entity
---
# [subject_m21] M21 subject

The subject is one issuer-qualified handoff offer at an immutable revision. Its assignment and epoch identify exactly one case. Both definition references record the declaring issuer, definition identity and immutable revision. The case's task-kind reference must equal the offered task-kind reference. The current recipient's granted role must equal the offered role.

The assignment grant references its separate settled Board ledger entry. A declared policy can also bind a distinct transfer approval to this offer. A missing optional approval is usable only together with a verified policy disposition that no separate approval applies.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_id | String | 1..1 | identity |
| offer_revision | String | 1..1 | minLength: 1 |
| assignment | JsonObject | 1..1 | |
| assignment_epoch | JsonObject | 1..1 | |
| case | JsonObject | 1..1 | |
| role_definition | JsonObject | 1..1 | |
| task_kind_definition | JsonObject | 1..1 | |
| assignment_grant | JsonObject | 1..1 | |
| transfer_policy | JsonObject | 1..1 | |
| transfer_approval | JsonObject | 0..1 | |
