---
id: EVIDENCE-CLOCKS
title: "Evidence machine clock bindings"
type: value_object
object: value_object
---
# Evidence machine clock bindings

Local FR-020 bindings for M50–M57/M63/M64/M66/M68. Numerical values are sourced in EVIDENCE-OPERATIONS or supplied by the approved owner policy; no missing value is armed.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| clock_instance | String | 1..1 | |
| clock_owner | String | 1..1 | |
| subject_reference | JsonObject | 1..1 | |
| clock_domain | String | 1..1 | |
| authority_reference | JsonObject | 1..1 | |
| start_event | String | 1..1 | |
| policy_revision | String | 1..1 | |
| deadline_value | JsonObject | 1..1 | |
| binding_generation | Integer | 1..1 | min: 0 |
| boot_identity | String | 0..1 | |
| expiry_disposition | String | 0..1 | |

## Domains and comparison

Each instance uniquely binds (owner, exact subject, purpose, captured declaration/policy revision, generation). start_event is the immutable arming event; deadline_value carries value, unit and domain. Unknown authority, domain conversion, elapsed proof or generation blocks expiry and related authority.

For live RunContext E222 captures wall instant W, monotonic instant M, boot identity B, approved duration D and parent remaining allowance. Authoritative deadline is M+min(D,parent remaining) in boot B. RFC3339 absolute_deadline is its W-based display projection only. No page/client/retry restarts it; wall jumps never extend it. After process/boot restart the old run is interrupted/cancelled, not re-armed. Old reservations reconcile from their durable before-send fences; wall time proves neither refund nor nonexecution.

Durable scheduled deadlines use declared fixed-offset UTC instants and a named qualified clock authority/skew bound. Recovery reloads the same instance/generation/deadline. Unknown trustworthy comparison reports UNKNOWN and retains custody; no guessed expiry/claim. Provider reset/backoff retains original provider clock/receipt and uses only qualified domain comparison. An uncertain comparison holds admission and grants no refill.

## Local timer registry

| Owner/subject | Clock | Start / arm | Expiry | Replacement / cancellation / recovery |
|---|---|---|---|---|
| M50 source run/request | Monotonic run and shortened request bounds | E222; E224 request binds same parent | E228 | Return/cancel retires; old-boot run interrupted, never granted new duration |
| M51 projection | Original observation age + approved TTL | E227 committed collection | E002 | Only new valid publication/generation creates freshness; failed refresh never re-dates old payload |
| M51 claim/wait | Approved claim and wait bound capped by run | E440 owner/key/generation | E441 | Release/supersession retires exact instance; expiry needs qualified comparison, never silence |
| M52 dimension/window | Approved evidence horizon; provider reset/backoff | E231; E235 for backoff | E002 / E236 | New provider/reset generation supersedes; old reservations settle old window; D083 unknown holds |
| M53 reservation | Original run deadline; approved shared lease if applicable | E232 references parent E222 clock | E442 | Consumed before-send fence is never refunded from expiry/absence; old-boot attempts reconcile |
| M54 cursor | Overlap/skew are read parameters, not timers | E224 captures parameter revision | None for overlap | Watermark survives failed reads; repair schedule is M57 |
| M55 stream | Declared gap-age bound and ingest schedule | E238 exact gap; E243 schedule | E248 | E239 retires matching interval clock only; replay creates no live timer |
| M56 observation | Parent command deadline plus captured reserve | E056/E057 bind parent instance | E447 | Seal never restarts deadline; interruption preserves immutable cut |
| M57 schedule/run | Period due/deadline, claim-start, execution, known retry | E243 declaration, E245 claim, E246 execution, E460 only when retry known | M57-internal due_evaluate / due_successor / due_retry; E248 / E462 unchanged | [M57-due-record](ix://agent-ix/ix-board/M57-due-record): T04/T12 commit original due+stable E244/outbox before publication; T09 keeps same original period and emits no first-due E244; T26 reads original record only, no fresh G3/clock/event/outbox; Disabled and live/settled work stay protected. E461 future timers, exact E247 retirement and qualified E462 custody remain unchanged |
| M57 overdue | Original due record's deadline | Exact committed original E244/deadline/clock, never delivery/replay time | E248 | Recover same original instance/generation/deadline; unknown readback holds; no T26 rearm or live replay expiry |
| M63 forecast | Immutable issue horizon | E257 | E481 | New forecast is new identity; elapsed horizon never matures/voids |
| M64 series/period | Period end and original collected_at + approved freshness | E243 period, E260 collection, E482 seal | E482 / E262 | Publish/readback never re-dates expiry; late old publication stays history |
| M66 intervention | Approved post-application measurement window | E268 applied_at/policy/window_end | E488 | Withdrawal/judgement retires; after evidence never changes original application/window |
| M68 one-shot | Exact original absolute deadline, policy/revision, owner domain and instance | Qualified M68-one-shot-input admission commit only | M68-one-shot-input deadline only | A repeated/readback/start command never arms; expiry compares exact original key/admission/instance/domain and protected winner. Terminal settlement retires, with no successor or rearm; unknown comparison holds |
| M68 duty/period | Declared interval settlement anchor or fixed-offset window | E243 instance; successor settlement | E244 / E248 | Unique successor key; waiver/lapse settles one instance, not declaration; D110 provisional lapse/explicit triage-carry binding applies |

## Expiry, retirement and replay

Only the clock owner emits an expiry carrying exact instance, arming cause, subject/generation and elapsed comparison evidence. It is deduplicated by (instance, expiry kind). Stale/replaced timers remain late evidence and cannot act on current subjects. Typed cancel_on references mean the matching exact-subject event's committed, guard-qualified retirement outcome, never an unaccepted request or a child operation with a different clock scope. Thus E223 miss cannot cancel a run, an unqualified E462 suspect report cannot retire execution custody, and rejected E270 cannot cancel measurement. The duration_rule also retires a timer on its subject's committed terminal/return predicate even when no separate cancellation event is emitted. Cancellation records retirement; missing process/receipt is not proof of cancellation or nonexecution. Replay uses stored original clock evidence/cut and emits no live expiry. Late provider receipts settle only their original attempt under its still-applicable custody/receipt guards.

This binding contract is complete independently of pending numerical values. Conformance of future adapters and approved policy publication remain required.

## M68 local cancellation retirement witness

one_shot_deadline.cancel_on additionally names only M68-one-shot-cancel-settled, the exact M68-owned post-commit fact retained with a successful T38 Waived settlement/acknowledgement and original clock retirement fence. The native clock owner qualifies original owner/key/admission/duty/terminal revision, clock identity/instance/domain/arming cause/deadline and protected winner/custody from the actual committed record. The fence is checked before expiry admission; delayed physical timer removal or lost fact delivery cannot resurrect that clock. Read/start/deadline/refusal/attempt-end and uncommitted/foreign cancel inputs do not match. Exact replay is inert and preserves original deadline/miss history; no rearm or foreign/successor retirement. Existing E494 and accepted E276 retire only their original guard-qualified terminal outcome, never a rejected request. No unconditional cancellation subscription to M68-one-shot-input is admitted.
