---
id: FR-1573
title: Measure lane capacity and bound discovery campaigns
type: FR
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
---
# FR-1573: Measure lane capacity and bound discovery campaigns

## Description

The ix-board capacity controller shall publish attributable capacity facts by program, lane, host, resource/work kind, interval, and policy revision. M13 has two independent subjects. A continuous lane/resource status starts Unmeasured. A discovery campaign starts in Discovering after a guarded creation and settles in Ended. The subjects share measurement policy but have separate IDs, revision fences and transitions. Disabled and retired lanes are displayed as Unavailable. Retirement is terminal for the corresponding M09 control subject.

## Lane capacity transitions

| Draft rows | Source and input | Guard and owner | Next state and effects |
|---|---|---|---|
| M13-T01–T03 | Unmeasured, current E080 host sample or E130 inventory | Board joins both sources under Fresh and Complete. Room selects Available or Full only when known | Available, Full, or retain Unmeasured with deficiencies. Record E081 on a changed capacity fact |
| M13-T04 | Available, E141 exact seat request or E130 updated inventory | Board joins stable reservation/owner identity and measured headroom | When the added unique reservation exhausts headroom, publish Full in E081. No seat grant |
| M13-T05 | Full, E208 verified release, E207 cleanup confirmation, or E130 inventory | Board verifies complete joined measurement and remaining space for the exact resource | When Room is true, record Available and E081. Release for another kind or unknown sampling cannot free capacity |
| M13-T06 | Available or Full, E082 typed overload | Exact host/source, policy revision and fresh values over a declared limit | Overloaded. Record affected allocations. M14 may adjudicate a separate authorized E084 using the original overload |
| M13-T07–T08 | Overloaded, E080 for the affected limit and allocation | Qualified measurements at or below the limit throughout the configured recovery rule | Confirmed clearance goes to Unmeasured, with no E081 Full or Available and no admission. Only a separate fresh complete reclassification can leave that hold. Unknown or still-over-limit evidence retains Overloaded |
| M13-T09–T10 | Available, Full or Overloaded, E062 drain then E063 completed drain | Match current M09 control revision and exact resources. Completion requires resource-owner disposition | Draining suppresses offers and preserves current allocations. Completed drain yields Unavailable. Publish changed status E081 |
| M13-T11 | Draining, exact E061 cancelling a drain | Verified M09 Enabled. Preserve existing custody | Unmeasured pending fresh evidence |
| M13-T12–T13 | Non-drained status receives E060 pause or E064 retirement. Unavailable receives E061 | Verify the exact current M09 control revision and lane. Retired identity cannot be resumed | A verified pause or retirement yields E081 `unavailable` for the affected resource while preserving allocations. Verified Enabled for the same unretired lane restarts at Unmeasured |
| M13-T14 | Available or Full loses current sample authority under E002 | Exact measurement/deadline, or verified incomplete snapshot | Unmeasured and E081 marking unavailable measurement. Expiry supplies no release or cancellation |
| M13-T15 | Any status, E206 cleanup request | Exact custody remains until E207/E208 and complete current assessment | Keep pending usage charged. Preserve the status where unchanged. No new capacity |
| M13-T16 | Unavailable after E064 retirement | Exact M09 retired identity | Retain historical snapshot. No reactivation or request admission for that identity |

An identical input keeps its original result. A stale input, missing mandatory coordinate or conflicting producer payload cannot admit a reservation or change measured state. If current evidence becomes unavailable, report an explicit gap and remove any affected Available projection. A stale release record cannot free another epoch or a replacement seat. A control restriction wins over measurements, and overload continues to prohibit admission until positive recovery evidence and a separate current classification that allows capacity.

## Campaign transitions

| Draft rows | Source and input | Guard and owner | Next state and effects |
|---|---|---|---|
| M13-T17–T18 | Campaign creation request | Authorized coordinator for the named program hosts or capacity operator for those hosts. Reject an overlapping claim in the same atomic host-set record update | Create Discovering and publish E079 under Board capacity authority, or record refusal with no campaign |
| M13-T19 | Discovering, E080 | Exact host set, measurement kind, campaign ID and open sample window, with attributable data | Keep Discovering. Record sample identity and receipt once |
| M13-T20–T21 | Discovering, a step/window request corresponding to candidate E343 | Authorized operator, prior step sealed complete, exact campaign and revision, compatible requested target and bounded next sample window | Record next step and attributable E343, or hold with reason and unchanged campaign |
| M13-T22 | Discovering, E082 | Qualified overload concerning an in-window host | Record the found limit. Status machine observes original E082. Campaign issues no independent capacity offer |
| M13-T23 | Discovering, verified end request or qualified campaign deadline | Current campaign and exact closing observation or deadline evidence. `complete` requires verified full coverage | Ended with E083. Record the verified disposition, ending evidence and every accepted observation in order, including for an incomplete campaign. Retain unaccepted evidence separately. Status projects E081 after its own complete current assessment |

Concurrent campaign requests over the same host set choose at most one successful lease. A cancelled or interrupted runner must read and reconcile exact accepted samples and release only its own campaign lease. After Ended, replay returns the original disposition and a new discovery uses a new ID. Restarted process custody alone cannot restart a sealed campaign.

## Guard evidence and clocks

| Guard | Source and evidence | Missing or stale |
|---|---|---|
| Fresh | E080 qualified source sample time and source revision. M56 publishes source coverage and E002 freshness expiry with exact original deadline identity | Unmeasured or a retained control/overload hold |
| Complete | M12 current assignment facts, M25 seat custody, M28 child facts, M37 placement/reservations, M49 release records and E130 complete local inventory. Assignment-backed facts bind the exact role and task kind definitions and revisions and the matching case of that kind and case revision | Unmeasured. Unknown pending reservations or mismatched assignment bindings invalidate the dependent capacity offer |
| Room | Current policy in Board, exact declared role and task kind compatibility for the scoped offer, and positive measured headroom for every limiting resource, counting allocation and pending reservations once | Unmeasured where the scoped assessment, declaration or required policy is unavailable. Full requires authoritative evidence of insufficiency. Overloaded requires a positive limit breach |
| Operator | M03 scoped coordinator/host operator authority plus exact campaign lease | Refuse the command and keep current state |

A quote covers only the named work kind and snapshot. Proposal priority and lease admission belong to other owners, including M39 for build resources. The capacity controller shall record sample freshness under the owning source profile and its clock. A campaign pins a finite window, deadline and policy revision at creation, and its monotonic clock emits only its exact due event. Site-configured policy supplies freshness, accepted host limits and overload hysteresis under the repository contract.

The owning compatibility policy resolves task and role definitions by identity and revision. It can cover newly declared kinds through the same resource rules. An unassigned capacity query uses its explicitly declared prospect and policy. When a quote depends on current assigned work, match the authoritative M12 declaration and case binding. Physical usage and retained custody continue to count when an assignment kind is unresolved.

## Event bindings

E060–E064 bind the lane, exact M09 control revision and applicable disposition. E079 binds campaign and hosts with policy reference. E080 binds source, sample time, resources, compatible work kinds and coverage. E081 binds `lane`, `resource_type`, the closed `status`, `source:EvidenceRef` and `policy:RuleRef`. E082 binds affected hosts or resources and evidence of overload. E083 binds the campaign, `disposition`, `ending_evidence` and the ordered `accepted_observations`. Proposed E343 binds campaign, step ordinal, host scope, approved policy/target reference and next window. E130, E141 and E206–E208 retain their original inventory, request and custody receipts. Board adds no shadow copies of the external facts.

E081 includes `available_capacity` when verified current measurement supplies it for the exact resource, including measured zero. Omit it when measurement is unmeasured or expired. A current M09 Paused disposition maps to resource status `unavailable` under the matching M13 control guard and policy. Preserve separately current measurement when verified, without granting offers or releasing custody. E083 uses `complete` only with full coverage and `incomplete` for a qualified deadline with incomplete coverage. The campaign clock supplies exact ending evidence. The capacity controller publishes the original E083. E079, E083 and E343 are committed facts.

## Migration and checks

Keep measured saturation data and remove duplicate capacity lifecycle decisions from command rendering. Map fleet capacity start, step/window and end to campaign T17, T20 and T23. Map drain and remove to M09. Keep ix-runtime capacity simulation as M76 qualification evidence only. This follows T3 §9.3 and compares the retained behavior with ix-board FR-041.

The m13-capacity.run.json request checks 16 measurement/freshness/completeness combinations plus control, retirement, overload recovery, campaign overlap and deadline traces. FSL 0.4.1 returned true. The mutation reporting Full on missing measurement returned false. Traversal of the Quire semantic records found all six lane-capacity states and both discovery-campaign states with no missing nonterminal exit. A retired identity stays unavailable in the FSL control witness, despite the Unavailable projection's normal exit for a non-retired identity. Abstract evidence does not establish measurements or authority of a real host.

## Proposed decisions

M13-P1 applies D-042 and retains one M number with separate typed subjects, state records and validation projections. D-041 declares `overload_return_margin` without a value or default pending measurements and the owner setting it before implementation. Qualified recovery under the set policy enters Unmeasured, and a separate fresh complete assessment is required to declare Full or Available. While the margin is unset, the overload hold stays. M13-P3 pins a finite sample maximum age per source/domain and campaign deadline per admitted request, each with exact work type and expiry issuer. Existing requirement and current design material establish no universal duration. Unconfigured clocks leave the affected guard unknown.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1573-AC-1 | Only a fresh complete joined snapshot classifies positive headroom or authoritative insufficiency. Missing policy and custody evidence cannot manufacture Full, Available or released capacity. | Test |
| FR-1573-AC-2 | Request, spend, release and drain evidence bind exact resource and custody. An unverified, expired or mismatched receipt cannot free a slot or defeat control. | Test |
| FR-1573-AC-3 | Atomic overlap exclusion, complete sample windows and exact deadline information govern campaign creation, step and end without granting capacity. | Test |
| FR-1573-AC-4 | Both subjects' states and exits have bounded witnesses, including a retired identity that cannot be resumed. | Test |

## Dependencies

FR-020 defines freshness, authority and replay. M08–M12, M14, M25, M28, M37, M49, M56 and M64 supply or consume the facts. SWM-1546 and SWM-1545 require approved catalogue and type revisions before production event binding.
