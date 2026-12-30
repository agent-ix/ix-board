---
id: subject_m74
title: "M74 release candidate and custody subject"
type: entity
object: entity
---
# [subject_m74] M74 release candidate and custody subject

Board owns the release identity and its append-only candidate history. An exact candidate revision binds the project, scoped ticket when applicable, reason and evidence, one assigned lane, and the complete repository, commit and tag sequence. The ordered plan also names required channels and each dependent pin change. A successor revision cannot discard settled publication or unresolved custody.

The role and task-kind references each bind their own declaring issuer and immutable revision. Current M12 assignment and effect authority must qualify the same candidate and lane. The acceptance source and the authority source remain independent records.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| release_id | String | 1..1 | identity |
| candidate_revision | JsonObject | 1..1 | |
| project | JsonObject | 1..1 | |
| early_release_ticket | JsonObject | 0..1 | |
| reason_class | String | 1..1 | |
| reason_evidence | JsonObject | 1..1 | |
| release_lane | JsonObject | 1..1 | |
| role_definition | JsonObject | 1..1 | |
| task_kind_definition | JsonObject | 1..1 | |
| ordered_repository_tuple | JsonObject | 1..* ordered | |
| dependency_and_pin_plan | JsonObject | 1..1 | |
| independent_acceptance | JsonObject | 0..1 | |
| authority | JsonObject | 0..1 | |
| original_active_attempt | JsonObject | 0..1 | |
| published_prefix | JsonObject | 0..* ordered | |
| confirmed_publication | JsonObject | 0..* | |
| hold | JsonObject | 0..1 | |

## Field bindings

Each repository tuple carries its issuer-qualified repository, immutable Git commit, exact proposed tag, required publication channels and dependency references. The pin plan records each dependent's governing pin and compares the exact previous commit and verified target tag. The order is meaningful. Copying the tuple list with a different order forms a new candidate.

The candidate stores the accepted reason under FR-1628 and evidence identities with their exact source revisions. An early-release ticket links to the same project and scoped candidates. Acceptance binds the independent assessor, declared method, original evidence, full ordered scope and candidate revision. Authority binds either the exact revisioned Quire/Board standing record or the original exact M23 owner decision. Neither applies to a successor revision on its own.

The active attempt stores the M31 original effect intent, operation, attempt key, relevant case revision, release lane and generation, target repository/commit/tag or exact pin operation and actual outcome or unresolved boundary. The published prefix keeps every exact verified effect and receipt, including a tag when its required package or pin work is still held. Independent confirmations reference those original records. The hold names its current cause and exact trigger for reconciliation or reauthorization.
