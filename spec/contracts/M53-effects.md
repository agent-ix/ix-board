---
id: M53-effects
title: "M53 permitted effect contract"
type: value_object
object: value_object
---
# M53 permitted effects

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
| M53-T01 | Compute cost estimate per dimension |
| M53-T02 | One SQLite transaction: decrement run budget, insert reservation; for shared-production-credential background work also an atomic Relay Redis reservation keyed by real quota identity, dimension and reset generation (D082/T1 8.5); operator work retains the server-evidence path without a background Redis reservation |
| M53-T03 | Record hold reason and retry time; nothing dispatched |
| M53-T04 | Record `CommandLimit`; unfinished work retained |
| M53-T05 | Shared-production-credential background work defers while its atomic Relay Redis reservation is unavailable; operator work retains M52 server-evidence admission and no background-store bypass is granted |
| M53-T06 | Before any provider call, atomically consume reservation and commit Dispatched with immutable invocation fence, owner and original deadline; only that fenced worker may invoke once. Sending follows the committed fence, never precedes it |
| M53-T07 | Expire/refund only the verified unconsumed reservation; missing or unreadable evidence does not prove absence |
| M53-T08 | Record actual complexity and server evidence |
| M53-T09 | A failed attempt still costs its request |
| M53-T10 | Keep the reservation charged |
| M53-T11 | Replace estimate with actual cost; release any excess |
| M53-T12 | Settle at the full estimated cost; never refund an uncertain request |
| M53-T13 | Drop the charge with the old window; record as uncertain in `source_attempts` |
| M53-T14 | Refused; a retry needs a new reservation |
| M53-T15 | As T07 only for proven unconsumed reservation; unknown fence/store remains charged and blocked for reconciliation, never refunded |
| M53-T16 | Stay charged at full estimate; M31 reconciles Mutation. Crash before actual call is still uncertain unless final nonexecution is proved |
| M53-T17 | No shared-credential spend, including operator bypass; name missing policy |
| M53-T18 | Return recorded settlement; no second refund |
