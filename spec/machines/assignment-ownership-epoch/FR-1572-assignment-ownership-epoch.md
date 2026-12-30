---
id: FR-1572
title: Bind assignment and transfer to exclusive ticket epochs
type: FR
relationships:
  - target: ix://agent-ix/dev-team/FR-020
    type: depends_on
  - target: ix://agent-ix/ix-board/M05
    type: depends_on
---
# FR-1572: Bind assignment and transfer to exclusive ticket epochs

## Description

The ix-board assignment authority shall maintain one current epoch per ticket and one nonterminal assignment per lane role. An assignment has an opaque ID, program, lane address, role, plan and scope revisions, an ordered set of ticket bindings and an optional current adoption. Reservation, committed order, native adoption and active case ownership are different facts. Each ticket member carries its own current epoch, grant and verified custody. Scope membership and a delivered order by themselves confer no protected ownership.

Proposed is the initial state once the proposal is recorded. Released, Superseded, Refused and Cancelled are terminal for that assignment identity. Any post-terminal redelivery, readback or repeated command uses the original outcome and cannot mint an epoch.

## Behavior

| Draft row | Source and input | Guard and authoritative effect | Result |
|---|---|---|---|
| M12-T01 | New coordinator proposal | Working scoped M07 pass, exact current program/plan, named lane, role, and ordered tickets | Proposed. Board records E071 with original proposal identity |
| M12-T02 | Proposed, reservation request | Eligible first member, valid grant per member, Enabled control, capacity, scope, exclusive Board reservation and appropriate provider custody evidence. All members reserved or none, with no duplicate outstanding claim on any one grant | Reserved. Atomic ticket claims and linked grant reservations, E072 with M05 accounting via E035. M05 may then record its durable, non-spending preparation for those exact claims |
| M12-T03 | Proposed, attempted reservation with verified false guard | Board evaluates only applicable facts | Refused with exact cause per ticket and E340 when the refusal schema is approved. Nothing was claimed |
| M12-T04 | Proposed, applicable evidence unknown | Name each gap and source owner. No reservation or provider effect | Retain Proposed with a recorded unknown diagnostic. Optional final refusal needs separate qualified command and event. M14 may investigate the missing source |
| M12-T05 | Reserved, commit original reservation | Exact original lookup, current reservation and exclusive claims, and independently issued current M05 preparation receipt for every grant consumption. Compare all ticket, grant and reservation revisions together | One Board transaction records the full ordered set, issues exact epochs, records the corresponding M05 spends and records stable E073/E036 outbox identities. Publish each from the same verified durable commit under its stable identity |
| M12-T06 | Reserved, write unanswered or uncertain | Pin original proposal, lookup key and exact member list | Stay Reserved pending exact reconciliation. If readback proves the original joint settlement committed, return T05's original outcome and recover pending E073/E036 publication using the stable identities. If readback proves final nonapplication, a separately qualified E078 can withdraw |
| M12-T07 | Reserved, authorized withdrawal or qualified reservation expiry request | Verify the original joint settlement did not commit and can no longer apply, with the exact grant claim unused | Cancelled and E078. Release the exact unused claims. Otherwise retain original reservation in reconciliation |
| M12-T08 | Committed, E094 | Queued message is bound to the exact assignment ID, member epochs and intended lane generation | DispatchPending and original message reference |
| M12-T09 | Committed, E095 | Refusal belongs to the exact original dispatch attempt | Committed. Count attempt in owning M14 only if qualified. No epoch change |
| M12-T10 | DispatchPending, E098 | Original message and route identity, exact current delivery generation | Delivered. Store delivery proof without treating it as adoption |
| M12-T11 | DispatchPending or Delivered, E101 | Exact intended recipient, active generation, original message, order revision and every relevant epoch | Unchanged. Record consumption independently of acceptance |
| M12-T12 | DispatchPending or Delivered, E107 | Verified successor binding at same address and matching order, with previous generation fenced where required | DispatchPending. Old proof remains historical and cannot verify the successor |
| M12-T13 | DispatchPending or Delivered, E342 | Qualified terminal Relay disposition for exact dispatch. M20 does not infer unread from missing evidence | Committed. Keep original order and member epochs. A new permitted dispatch uses a distinct message |
| M12-T14 | Delivered, E105 | Qualified acceptance evidence for the same ticket/assignment, message and native generation | Delivered. Record acceptance evidence |
| M12-T15 | Delivered, adoption request | Current consumption, explicit acceptance, and case revisions; compare exact role/lane/session, assignment epochs and message | Adopted. E075 records generation and receipts |
| M12-T16 | Delivered, failed adoption evidence | Verified false gives refusal; unknown names required producer | Delivered without case ownership or external effect |
| M12-T17–T18 | Adopted, first member's start selected by owning case | Current M06 case authority records a distinct activation qualification after the exact E075 adoption. Verify assignment and order revision, case revision, member epoch, actor generation and receipt | Active for that member only. If blocked or unknown stay Adopted and expose cause |
| M12-T19–T20 | Committed, DispatchPending, Delivered, Adopted or Active, append request | Current assignment, all added members eligible or expressly deferred by ordering, approved grant per member, Enabled, capacity, scoped exclusive claim. Existing accepted bindings do not change | On success the same jointly authorized transaction records new epochs and M05 spends just for additions with stable E074/E036 outbox identities. On failed or unknown guard retain the old order and record exact failing append |
| M12-T21 | Active, later member's post-adoption activation qualification | Same current adoption and generation, exact assignment/order revision, case and member epoch, and verified predecessor settlement | Active. Activate that one member |
| M12-T22 | Active, E049 change returned | Exact ticket and current epoch, M06 recorded outcome and qualified required resource dispositions | Active. Close just this member's epoch and retain other epochs |
| M12-T23 | Committed, DispatchPending, Delivered, Adopted or Active, E076 | Current coordinator authority, named eligible successor and scoped member set. Board fences proposed transfer members atomically before any successor issuance | TransferPending with prior state, transfer identity and exact fence. Retained members keep their original authority |
| M12-T24–T25 | TransferPending, committed transfer | Independent M21/M49 custody and surviving effect readback, current transfer identity, exact Board fence, and verified successor start conditions and approval where required | Atomic old authority disposition and successor epoch issue. E077 and successor E073 after commit. Whole transfer becomes Superseded; partial restores legal prior state for retained members rather than manufacturing Active |
| M12-T26 | TransferPending, custody or fence uncertain | Exact missing authorities or conflicts named | Stay TransferPending. Selected old epochs remain fenced. No successor epoch can issue |
| M12-T27 | TransferPending, authorized cancellation | Compare transfer identity and revision. Verify no successor epoch was issued and no transfer can still apply. Read back provider fences | Restore exact legal prior state and remove just this transfer fence. E341 preserves original attempt identity. If prior adoption invalidated, reacquire proof before any protected action |
| M12-T28 | Committed, DispatchPending or Delivered, E106 | Relay message supersession names exact dispatch. Board independently proves newer committed assignment covers all affected members with disposition of original epochs | Superseded upon both proofs. A superseded message alone cannot change Board ownership |
| M12-T29 | Committed, DispatchPending, Delivered or Adopted, E078 | Qualified Board withdrawal and absence or settlement of provider custody per ticket, with pre-active path still requiring check | Cancelled with exact returned member results. A consumed grant cannot be restored |
| M12-T30–T31 | Active, E078 request or replay | Exact current epochs plus independent verified dispositions for children, provider intents, waits, worktree and resources | Cancelled only if all acted-on memberships are disposed. Otherwise retain Active or existing fences and show unmet conditions |
| M12-T32 | Active, exact E208 | All member epochs closed and M49 verified Released for this same assignment | Released. A capacity event by itself conveys no case completion |
| M12-T33 | Any nonterminal, conflicting current epochs discovered | Verify discrepancy at Board authority | Keep scope in reconciliation. Block authority for affected ticket under both observed claims and record E211. M32/M14 handle correction |
| M12-T34 | Adopted or Active, actor generation replaced | M16/M26 independently read current session. Earlier adoption cannot prove current protection | Hold protected work for changed generation until M21 consent/consumption or qualified reassignment. Preserve evidence and untouched epoch |

## Evidence and authority

| Guard | Source | Unknown outcome |
|---|---|---|
| Pass, scope, ordered eligibility | M07 coordinator, M03 current scope, M04 dependency/plan and M06 per-ticket eligibility | No reservation or new effect |
| Grant | M05 current grant per ticket at reservation. At commit read the owning controller's durable preparation by original lookup, exact claim, member, reservation and compared revisions | No reservation when eligibility is missing. No spend or epoch issue when preparation is missing, stale or conflicting |
| Enabled and capacity | M09 control and scoped M13 work-kind proof | Hold reservation/append/transfer as applicable |
| Exclusivity | Board compare-and-write current ticket ownership records plus qualified external worktree, review, unresolved claim and custody observations | No first claim or successor epoch |
| Adoption | M20 successful consumption, M21 qualified acceptance, current Board case, and M16/M26 session generation | No adoption |
| Activation | Accepted E075 and a distinct current M06 case-owner qualification recorded after that adoption for the exact member and order; verify prior member settlement where applicable | No activation |
| Custody | M28 children, M31 original effects, M24 wait settlement, M35 worktree and M49/M59 granted release or named retained owner | Keep existing authority fenced or safely held. No second current owner |

Board is the only writer of current assignment epochs. Relay reservation or consumption is independently attributable evidence and cannot independently issue an epoch. Reserve, compare, issue and replace use the same durable, per-ticket authority. M05 owns the durable preparation and eligible spend decision. M12 owns the reservation, ticket revision compare and exclusive epoch decision. One Board transaction verifies both owners' decisions and writes both dispositions, the full ordered outcome and stable E073/E036 outbox identities. It exposes no current epoch or permanent M05 spend before commit. If the storage boundary cannot commit both owners' records atomically, hold Reserved. Under FR-020, independently authorized provider actions keep separate intents and verified receipts. Reconcile unresolved effects against the original operation before joint settlement. After an uncertain reply, retain Reserved as unresolved until exact original lookup proves full durable commit or final nonapplication. A verified commit recovers the recorded grant and assignment outcomes and any unpublished events. No second spend or epoch may be issued. A lane can enter Active only through its first verified case owner binding. Appending never changes a retained epoch. A transferred ticket always acquires a distinct new epoch; its previous record is fenced before replacement and cannot return as current. An adopted chain never implies permission to start an unready member. A transfer retains original spend evidence. If successor policy separately requires a fresh grant consumption, use the same joint boundary before issuing its successor epoch.

## Events and clocks

E071/E072/E073 bind one proposal, exact ordered ticket revisions, reservation/grant references, program and plan revisions, and new ticket-epoch pairs on commit. E074 binds the additional tickets and their epochs. E075 binds case, recipient generation, original delivery/consumption and acceptance receipts. E076/E077 bind the transfer ID, exact affected set, prior and successor authority, closure of the affected epochs and custody proof. E078 binds reason and retained obligations. Candidate E340 records qualified refusal and reason/evidence. E341 binds the original transfer and proved cancellation without successor. E342 uses the original assignment/epoch, Relay terminal disposition and message when present. E039, E049, E094/E095/E098/E101/E105/E106/E107, E116, E127, E207/E208 and E211 retain their catalogue issuers. E039 remains historical assignment evidence. The local candidate M12-MemberActivationQualified projects a distinct recorded case-owner qualification bound to the exact current E075 adoption and member authority. It does not issue E039 or M06's independently committed first-work E040. Replies, commands and observations do not re-emit an unchanged fact under a new identity. The draft payloads require grouped per-member correspondence and exact original command/operation identity where those are unresolved. M05 preparation is a local authority record, separate from publishing E035, E072, E036 or E073. Catalogue and codec approval is pending for the exact per-member correlation and recovery lookup between E035/E036/E072/E073/E074.

| Clock | Owner and scope | Expiry effect |
|---|---|---|
| Reservation hold | M12 declares `reservation_hold` under D-127, with no value or default. The M12 policy owner sets it before implementation and pins it to the exact proposal and claim IDs. | No timeout is inferred while unset. A qualified expiry request proposes settlement. E078 records only a qualified unused withdrawal, never assumes no commit from silence |
| Unread delivery | M20 Relay order/delivery clock | Relay terminal outcome is source evidence for E342. Does not itself withdraw an order or declare a session dead |
| Adoption due | M14 scoped action policy | Proposed intervention after exact evidence. Cannot deliver, adopt, withdraw or issue epochs |

## Migration and checks

Rewrite fleet assign and block assignment using the assignment controller while preserving fleet-ledger records and the existing epoch mechanisms in src/lead/epochs.rs. Keep case-adopt, case-close, Relay assignment state and supersession readback as boundaries. Remove alternate epoch issuance and the independent status-to-authority shortcut. These changes are the T3 §9.3 specification for later implementation.

The m12-assignment.run.json witness exercises one ticket, two claimant orders and three custody proof values under serialized compare-and-write. It checks verified fencing and successor issuance and rejection of stale or conflicted custody. FSL 0.4.1 returned true. A mutation allowing the competing stale reservation to overwrite the first pending claimant returned false. Quire semantic extraction gave 52 transition bindings over 12 states. A traversal preserving exact prior transfer source covered all 12 projected states and five TransferPending contexts, with an exit for every nonterminal state. The activation witness requires a distinct qualified observation after exact current adoption and rejects historical assignment evidence and stale scope. The commit witness separates current reservation and prepared grant authorization from durable settlement, rejects uncertain readback and suppresses publication on replay. The joint M05 grant witness separately checks that grant and assignment authority become visible together, with rejection of stale or missing preparations and duplicate observations. The model abstracts serialization and provider evidence. It does not establish real storage or multi-ticket atomicity.

## Proposed decisions

M12-P1 applies D-039 and keeps order adoption separate from the first ticket reaching Active. M12-P2 applies D-040 and permits a pass-free replenishment watcher only when the fixed scoped grant explicitly delegates append and Board rechecks every addition. M12-P3 restores a partial transfer's legal prior state and makes unknown a diagnostic with no state advance. M12-P4 declares the finite reservation duration as an unset owning-policy parameter under D-127. An absent value holds a time-dependent operation. E340–E342 and per-member grouped codec fields remain candidate contracts. No catalogue or role policy is executed from the knowledge base.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-1572-AC-1 | A competing or stale claim cannot yield a second current epoch for the same ticket, before or after transfer or recovery. | Test |
| FR-1572-AC-2 | Reserve, commit, delivery, consumption, adoption and activation remain separate evidence. A stale generation cannot reuse positive consumption or acceptance on an obsolete order. | Test |
| FR-1572-AC-3 | Partial transfer, rollback, withdrawal and uncertain commit preserve members and consume or release their exact grant and custody records once. | Test |
| FR-1572-AC-4 | Every state has a bounded reachability witness and every nonterminal state has a named admissible exit. | Test |

## Dependencies

FR-020 defines evidence, identity, idempotency and reconciliation. M03–M06, M07, M09, M11, M13, M16–M21, M24, M26, M28, M31, M32, M35, M49 and M59 supply the qualified authorities and facts. The shared catalogue and type modules need approved revisions before publishing the final binding.
