---
id: M11-LaneObligationResult
title: M11 lane obligation result
type: enumeration
object: enumeration
---
# [M11-LaneObligationResult] M11 lane obligation result

The [owning decision table](FR-1571-lane-obligation-decision.md) evaluates the exact declared role and assignment revision on sealed evidence. The resulting value carries the verified M12 role and task kind definitions, case and their revisions for an assigned subject, or the lane declaration and verified-empty proof for an unassigned subject. It retains the observation revision, authority facts and evidence references. It grants no claim, wait or provider effect.

## Values

| Value | Description |
|---|---|
| Paused | Verified control suppresses the available duties under the role's scoped policy |
| Continue | At least one due independently authorized candidate is available, with the ordered selection and evidence |
| Unknown | A required fact or proof is missing, conflicting, stale or insufficient to establish a safe classification |
| Unassigned | Delivery role has verified empty assignment and applicable idle proof |
| InFlight | Verified owned resource or declared current wait exists, with separate resume proof status |
| Blocked | Remaining duties depend on named external events, with verified responsible owner and condition |
| Available | Request-only specialist has current subscription and eligible measured capacity |
| Complete | Every held case and its effect, child, resource and wait custody have qualified discharge evidence |
