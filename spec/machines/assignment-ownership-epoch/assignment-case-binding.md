---
id: AssignmentCaseBinding
title: "Assignment case binding"
type: value_object
object: value_object
---
# [AssignmentCaseBinding] Assignment case binding

The Board assignment controller records these values as a unit in [Assignment](assignment.md). Versioned declarations supply the kind-specific owner, eligibility, authority, lifecycle and evidence requirements. The role and task kind resolve under their independent declared authority and revision. A newly approved declaration can use the same assignment transitions.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| role_definition | JsonObject | 1..1 | |
| role_definition_revision | JsonObject | 1..1 | |
| task_kind_definition | JsonObject | 1..1 | |
| task_kind_definition_revision | JsonObject | 1..1 | |
| case | JsonObject | 1..1 | |
| case_revision | JsonObject | 1..1 | |
| assignment_epoch | JsonObject | 0..1 | |
| active_adoption_receipt | JsonObject | 0..1 | |

## Invariants

### AdoptionRequiresIssuedEpoch

```filament
present(self.active_adoption_receipt) implies present(self.assignment_epoch)
```

## Field bindings

| Field | Verified reference |
|---|---|
| `role_definition` | Exact role declaration identity under its issuing authority. |
| `role_definition_revision` | Governing immutable revision of that role declaration. |
| `task_kind_definition` | Exact task-kind declaration identity under its issuing authority. |
| `task_kind_definition_revision` | Governing immutable revision of that task-kind declaration. |
| `case` | Exact FR-020 case identity of the declared task kind under its owning case authority. |
| `case_revision` | Owner-issued revision of that same case verified at the protected compare. |
| `assignment_epoch` | Board-issued epoch for this assignment and exact case. Absent before commit. A fenced or replaced epoch remains attributable historical evidence. |
| `active_adoption_receipt` | Exact durable Board adoption receipt binding this assignment, applicable case scope, issued epoch, recipient generation and original acceptance evidence. A later ticket member must prove its exact membership and epoch under the same adopted order revision. The receipt does not replace current authority readback. |

The owning sources establish whether the case belongs to the exact task-kind declaration and revision and whether the role revision is authorized for it. Proposal records all six required coordinates. Commit compares those same proposal coordinates against governing declarations and current case evidence before issuing an epoch. Adoption and transfer independently recheck their exact current scope, definitions, case revision and epoch. For a Change case on first adoption, M06's original E039 may have moved the committed Ready revision to its exact Assigned successor. Accept that successor only from the owning case move and durable readback that bind the original and successor revisions, same case, assignment, epoch, lane and both declaration identities and revisions. Record the verified successor revision in the adoption binding and retain the original commit. Absence, mismatch, revocation or an unresolved replacement holds the affected operation. A declaration revision change does not silently rebind an existing assignment. An authorized replacement pins its new declaration and case revisions under the same custody, fencing and approval checks.
