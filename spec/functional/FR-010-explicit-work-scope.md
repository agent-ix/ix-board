---
id: FR-010
title: Resolve explicit work scope and leaf progress
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/US-001"
    type: implements
---
# FR-010: Resolve explicit work scope and leaf progress

## Description

Structured scope selection SHALL resolve initiative, project, milestone and ticket selectors
and measure leaf-task progress from one complete snapshot.

## Behavior

Selectors form a deduplicated union. Initiative selectors include their projects;
initiative selectors accept Linear UUIDs, human-readable identifiers such as
`I-10`, and exact names without case sensitivity. The source snapshot SHALL
retain the structured initiative identifier for this resolution.
Milestone selectors accept a Linear UUID, a globally unique name without case
sensitivity, or `<project identifier|name>/<milestone name>`. A slash may occur
within either name; the resolver considers the whole input and every project
separator interpretation, then requires one distinct milestone ID. A milestone
contributes only issues assigned to it and its containing project for display;
it does not select the entire project. An ambiguous name fails and
lists candidate project names and UUIDs. A project UUID or identifier takes precedence
over a colliding project name, consistently with `project-chunk`.
ticket selectors include descendants. Parent relationships are distinct from
prerequisite dependencies. Completed leaves count as done; canceled and duplicate
leaves do not count as work. Source fetch timestamps survive cached reads.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-010-AC-1 | Initiative, project and ticket selectors resolve from structured relationships; overlapping selectors count a ticket only once. | Test |
| FR-010-AC-2 | Progress excludes parents, canceled and duplicate leaves and groups remaining leaves by workflow stage. | Test |
| FR-010-AC-3 | Missing or ambiguous selectors and cyclic ancestry return explicit errors; ancestry ends at an unavailable parent (FR-046). | Test |
| FR-010-AC-4 | Transport retains initiative identities, parent IDs and workflow categories; cached reads preserve actual fetch age and forced refresh replaces it. | Test |
| FR-010-AC-5 | A team boundary selects only tickets owned by that team, including unprojected tickets when no narrower selectors exist; project, initiative and ticket selectors intersect that boundary, while leaf classification retains full snapshot ancestry. Unknown teams are refused. | Test |
| FR-010-AC-6 | Project and initiative membership follows assigned project IDs without expanding into descendants in other projects. Explicit ticket selection includes descendants across projects within the team boundary; global ancestry still prevents counting parents as leaves. | Test |
| FR-010-AC-7 | A Linear initiative identifier resolves to the same project and issue set as its UUID or exact name; missing and ambiguous selectors still fail explicitly. | Test |
| FR-010-AC-8 | A milestone UUID, unique name, or project-qualified name selects only its assigned issues, contributes its containing project for reporting, and unions without duplication with other selectors; slash characters inside either name resolve, missing names fail, and ambiguous names list project candidates. | Test |

## Dependencies

- Linear project initiatives, ticket parent relationships and workflow categories.
- The existing complete workspace snapshot and cache in ReadService.
