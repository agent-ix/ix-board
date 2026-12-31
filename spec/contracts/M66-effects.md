---
id: M66-effects
title: "M66 permitted effect contract"
type: value_object
object: value_object
---
# M66 permitted effects

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| transition_binding | String | 1..1 | |
| subject_reference | JsonObject | 1..1 | |
| expected_revision | Integer | 1..1 | min: 0 |
| authority_receipt | JsonObject | 1..1 | |
| original_event | String | 1..1 | |

## Effect scope

A reference to this contract is qualified by the exact operating transition_binding and original Mnn-Tnn decision row below. It permits only that row's effects for its current subject/revision after its full guard and authority are established; it grants no sibling effects. No effect is enabled by this artifact's presence or by a named interface alone. M31 alone executes protected external provider effects. authority_receipt resolves the exact phase-qualified EVIDENCE-AUTHORITY binding and selected local capability/issuer slot. New actions need current declared-role/task-kind/case grant evidence where applicable; an autonomous native operation needs positive owning no-assignment proof. Recorded-fact handling keeps original issuer/cut/decision pins under current native handler authority and permits only original receipt/reconciliation/checkpoint recovery, never a new workflow/provider effect. A later grant or role name cannot reinterpret an old fact. Owner-profile-required epoch/adoption/custody evidence remains independent; delivery or acknowledgement is not a universal grant.

| Row | Exact effect boundary |
|---|---|
| M66-T01 | Record hypothesis, measure, scope and expected change; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T02 | Refuse |
| M66-T03 | Capture immutable baseline sample set, exact population/measure, application instant and approved post-application window/minimum policy; do not relabel pre-change data; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T04 | Refuse (kb `ApplyNeedsBaseline`) |
| M66-T05 | Refuse; name the missing authority |
| M66-T06 | Record the reason; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T07 | Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count |
| M66-T08 | Set-union uniquely keyed qualified after samples only; preserve original collection periods, revisions and coverage; exact repeats add no count |
| M66-T09 | Refuse the measurement |
| M66-T10 | Record the judgement and its figures; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T11 | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T12 | Record the coverage that was reached; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T13 | Same; local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T14 | Refuse: a verdict needs the minimum coverage. Inconclusive is the legal exit |
| M66-T15 | Refuse, except withdrawn |
| M66-T16 | Record the reason (change reverted, superseded, baseline invalid); local effect: request M55 append of original domain fact and await exact journal receipt before committing; this actor issues no E240 |
| M66-T17 | E488 captures one original local judgement intent under M55 append/checkpoint with no E240/E274. Only the explicit qualified T17 issue continuation freezes complete immutable terms and one original outbox for M68-one-shot-duty; no deadline/grant is inferred. M68 independently owns admission/assignment/acceptance/settlement. See M66-judgement-request. |
| M66-T18 | Refuse; nothing is applied |
| M66-T19 | No effects. Exact duplicate/original-judgement-read returns the original intent/request/M68 owner-key disposition under current native handling authority; it cannot complete terms, issue, admit, assign or send. |
| M66-T20 | Refuse the move; keep E269 as late evidence |
| M66-T21 | The first commit wins; the second is refused as stale |
| M66-T22 | Refuse verdict; require comparable evidence or choose Inconclusive after window close |
| M66-T23 | Recover immutable baseline, policy revision and accepted samples; retain judgement duty |
