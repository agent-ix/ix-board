---
id: FR-057
title: Evaluate an assigned code lead at a Stop attempt
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-055"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-001"
    type: depends_on
---
# FR-057: Evaluate an assigned code lead at a Stop attempt

## Description

The lead guard SHALL evaluate one registered delivery lane with an explicit
ticket scope, a verified local relay snapshot and fresh cached tracker evidence.
It SHALL leave other hooks intact. It SHALL prioritize outstanding assigned duties before new coding starts.
An empty start queue carries no claim that the lead has completed its duties.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-057-AC-1 | `lead check` reports explicit assigned, completed, canceled, remaining and occupied counts plus one next duty in lane order. For coding starts it excludes closed tickets, non-coding steps, inactive projects, unresolved blockers and work already reported in flight. It never mutates scope or consumes an attempt. | Test |
| FR-057-AC-2 | A pause or missing, stale, foreign, ambiguous or conflicting evidence prevents a block on affected work. Exhausted capacity prevents new starts. Program membership and lane address must match. Enforced Stop also requires the current local session and pane. | Test |
| FR-057-AC-3 | Only a main Stop event with an explicit false recursion flag and explicit `--enforce` can block. Other events, subagents, malformed input, storage failures and deadlines allow Stop. Output is a JSON object and a continuation identifies one ticket. Observation mode reports UNKNOWN with a reason on stderr for unavailable evidence. | Test |
| FR-057-AC-4 | Concurrent enforced attempts against the same program, lane, ticket assignment epoch, ticket, action and subject transition share at most one persistent nudge. Restarted sessions cannot claim it again. A replacement assignment with identical ticket IDs and a new relay write time has a new budget. | Test |
| FR-057-AC-5 | Prefer unfinished work in scope order, including when all slots are occupied. Check returned reviews and failed builds from the current assignment within 30 minutes. Never infer approval from worker status. Exclude running or waiting workers, unresolved blockers and inactive projects. | Test |
| FR-057-AC-6 | Use exact registered repository and linked PR, matching lifecycle state and a GitHub head younger than 60 seconds for PR-specific duties. Surface change requests, failed checks and merge checks. Check cleanup for a completed ticket's merge in the past 30 minutes under this assignment or an exact bound cleanup request. Show gaps on missing or conflicting facts. Stop never fetches GitHub. A current lead may explicitly attest the other cleanup is done for a completed ticket and its exact merged PR head. Record a typed deferral only when read-only ix-build previews associate one exact canonical remaining target with that ticket and verify it is in use under the exact lane owner. Authorize the deferral with the caller's read-only work snapshot and preserve the reminder budget. Waive only that cleanup duty under the same verified assignment and ticket epoch. Retain the target, all independent duties and all other Stop checks. | Test |
| FR-057-AC-7 | A roster binding restricts a lane to a named role and repository domain. Only an explicit request in the same scope write and on the same ticket can recommend a service or slice. Coder and reviewer requests use respectively `CODE` and `REVIEW`. Match the requested PR when given; a GitHub record of that PR in the bound repository proves it without a tracker attachment. Withdrawal leaves the lane request-only. | Test |
| FR-057-AC-8 | Retain independently eligible duties when earlier work lacks evidence or has already received its nudge. An unavailable claim does not grant permission to try another candidate. | Test |
| FR-057-AC-9 | For a running or waiting relay assignment use a complete, fresh native lifecycle sample from the verified lead incarnation. Require a unique direct child by immutable ID, exact path or bare task key matching the exact direct /root path. Accept a ticket suffix only for the reported ticket. A pane worker, lead placeholder, display name, unrelated parent, partial graph or active descendant cannot prove a terminal transition. An authenticated local Codex role may reuse only a previously clean terminal child projection whose exact transcript generation is unchanged; it always reads the current parent and active children fresh. Changed, missing, ambiguous or unverified generations are freshly checked or remain unavailable. | Test |
| FR-057-AC-10 | A timestamped completion or stop later than the relay report can release that worker in the decision only. Reject reordered, conflicting, synthetic snapshot and superseded terminal evidence. Keep the original relay report. A completion can prompt a result check only for a started ticket, a report in the current assignment and a transition within 30 minutes. Never infer review approval or ticket completion. | Test |
| FR-057-AC-11 | Identify reconciled and unresolved reports without transcript or worker name disclosure. An unresolved stale or closed worker blocks new starts and its own ticket, while independent scoped duties remain eligible. An unresolved worker outside scope vetoes all reminders. Source failure never clears a worker. Membership, pause, capacity and claim fences still apply. | Test |
| FR-057-AC-12 | Observe the verified native graph even with no lead reports. A complete sample can retire absent historical native reports. Preserve separate pane uncertainty and reports concurrent with sampling. Derive attribution from matching linked worktree and branch IDs in the current generation's structured tool directories. A verified linked worktree on branch `block/<slug>` (any directory name) binds to the lane holding that Block's token; a worktree whose directory ticket and branch ticket are both tickets of the lane's scope binds to that lane. Do not retain paths in worker output. An active unattributed or foreign child prevents a reminder. Count concurrent children independently, detect resumption, and preserve separate result checks from distinct recent terminal children on started tickets. A verified local Codex role may keep a bounded owner-only cache of unchanged clean terminal child lifecycle/ancestry projections, keyed by file identity and full metadata generation; it stores no transcript contents, assistant text, prompts or tool outputs, and cache paths are not emitted. Reuse only when the current per-record limit is at least the cached parse limit. Bound serialization by the remaining probe budget and cache-size ceiling; failed, oversized or expired writes are optional cache misses. Continue fresh directory/header discovery so new branches are found. For an active local Codex child, carry its last exact verified ticket binding across later neutral/root-only turns only when the exact child and parent identities match; a newer verified ticket replaces it, and a terminal child clears it. Store only the ticket and verification timestamp in the protected role-home cache, never transcript content or paths. Emit `worktree_binding_carried_at:<unix seconds>` with the carried ticket so consumers can show its age; conflicting or unavailable current attribution cannot use the carried binding. Unavailable or invalid cache data falls back to ordinary bounded reads. Never infer approval from completion. | Test |
| FR-057-AC-13 | For a verified approved append, retain each existing ticket's assignment time for evidence cutoffs and claim identity. Continue fencing delivery on the current scope write and full ordered assignment. A stale, mismatched or partial epoch record cannot authorize a reminder. | Test |
| FR-057-AC-14 | Distinguish an unassigned lane, an operator pause, all work settled and all remaining work waiting on known external dependencies. Never claim completion or a confirmed external blocker merely because the ready queue is empty. | Test |
| FR-057-AC-15 | For a started general delivery ticket with multiple linked PRs, validate every distinct link and recommend a PR-specific check only for the sole actionable open non-draft PR with a fresh exact matching GitHub head. The verified tracker snapshot can identify closed or merged history without a fresh GitHub head. A fresh exact linked PR disagreement yields `RECONCILE_PR` naming its URL and head; multiple verified open candidates yield `SCOPE_PR` naming each URL and head. Neither diagnostic authorizes a merge, close or build wake. A sole matching non-draft open PR without an actionable verdict remains unresolved. A complete set of one or more exact, distinct merged attachments on a started general delivery ticket yields `CONTINUE_TICKET` with subject `linear:<TICKET>` to advance remaining ticket work. A sole verified draft is known to have no PR duty. Missing required, duplicate, stale or ambiguous evidence yields no duty for that ticket. Historical links on a started general delivery ticket cannot supply a cleanup prompt. Bound roles still require their exact request. | Test |
| FR-057-AC-16 | When the platform cache is selected by default, lead check and Stop use the newest complete tracker snapshot for the same source namespace across that cache and the existing private per-user fallback. An explicit IX_BOARD_CACHE_PATH selects only that path. Equal timestamps with conflicting snapshots and future timestamps are unknown. Expired evidence cannot authorize ticket-derived starts, blocked claims or close dispositions. The sole freshness exception is a build-only wait: registration, lease renewal, waiting Stop and delivery may use the last complete tracker snapshot at any age without a fresh tracker read only while the authenticated live lane, native session, full scope and assignment epoch still match and the exact attributed build attempt and lease are live. Wake delivery also requires an accepted Stop for the same native session and assignment epoch. This exception authorizes only that wait and cannot authorize another ticket transition. A non-Stop lead check refreshes a snapshot older than the cache TTL once within a bounded deadline before a ticket-derived decision. Stop makes no tracker request; its reason names the snapshot age when a ticket decision depends on it. | Test |
| FR-057-AC-17 | A worker bound to the lane's Block occupies one slot and marks every open ticket of the Block as executing. | Test |
| FR-057-AC-18 | The scoped delivery Stop can require a ticket-wise halt declaration. Verify completion or blocker evidence, a wait using its applicable build or wake rule, or an acted handoff against the current assignment. A build-only wait uses the FR-057-AC-16 freshness exception only for its exact live attempt, lease and accepted Stop; it does not authorize stale completion or blocker evidence. A currently verified pending move on another assigned ticket still refuses the wait. Refuse unavailable or contradictory evidence and record declarations and refusals. Each declaration event and the final decision retain bounded typed source facts for wake and handoff checks, including the exact Acted receipt that authorizes a handoff. If any declaration is cannot_decide, the final audit answer is `cannot_decide`, even when another declaration is a verified refusal; otherwise a verified refusal yields `refuse`, and only fully verified declarations yield `allow`. Both cannot_decide and refuse continue to refuse Stop. A `cannot_decide` refusal names the unavailable fact in the native response and audit. Unavailable build inventory remains unknown. | Test |
| FR-057-AC-19 | A Codex sandbox main Stop in explicit protected assignment-file mode may end the current turn as `waiting-on-coordinator` when the persisted transcript records the native event's final assistant message for that exact session and turn. The message contains one `HALT` line for the exact assigned ticket. Accept a done declaration with a GitHub pull request URL in the assigned repository or a blocked declaration with a bounded nonempty reason. Keep blocking missing, malformed, foreign or unsupported declarations and unavailable transcript evidence. Emit the waiting status as a native system message so other Stop hooks can still refuse. Disposition verification and delivery acceptance remain with the coordinator. | Test |
| FR-057-AC-20 | `role-state` emits a single typed `ROLE_STATE` declaration and returns the stable role-result exit code. An opted-in delivery Stop requires exactly one valid declaration for the configured role in the native final assistant message. Report the declared role, state, result and next move, or the missing or invalid declaration. Refuse a pending move, an unknown or ambiguous result, no applicable transition, an invalid declaration or an unavailable role before any existing HALT effect. A compatible result only permits the existing HALT verification to run. On a registered lane a blocked result requires a HALT blocked declaration with independently verified blocker evidence. In protected assignment-file mode a blocked result with matching HALT blocked may end the turn as `waiting-on-coordinator` after the exact assignment and persisted native transcript checks. | CLI and native hook tests |
| FR-057-AC-21 | An explicitly configured Claude sandbox main Stop may use the same protected assignment and HALT declaration as the Codex sandbox. Require the persisted Claude transcript for that exact native session to record the matching final assistant text on its current main turn. Refuse absent, stale, foreign, ambiguous or malformed transcript evidence. | Native hook and transcript tests |
| FR-057-AC-22 | When a registered Codex code lead grants declared child dispatch, bind each native direct child to the exact current parent, assignment revision and declared ticket set from its paired spawn receipt or verified explicit repair. Use that binding for live worker projection and child Stop. An audit declaration occupies one slot and covers only its named in-scope tickets. Apply parent lane disposition checks only to the main lead Stop. Refuse a delivery child Stop that lacks a current single-ticket delivery binding. Missing, malformed or conflicting declared evidence cannot fall back to worktree or relay ticket attribution. A verified role without the grant retains its existing attribution rules. Unavailable or inconsistent role configuration cannot authorize the registered lead's Stop. | Native adapter tests |
| FR-057-AC-23 | `lead case-adopt` requires the verified current program coordinator, the exact registered lane, one explicit currently assigned ticket, a canonical case state and bounded traceable evidence references. Verify the target's current native session incarnation, assignment revision and ticket epoch at adoption. Atomically record the first case revision and its matching history entry. A retry reads back an identical adoption. A conflicting request leaves both records unchanged. | CLI and ledger tests |
| FR-057-AC-24 | For a stock Codex `spawn_agent` callback, verify the fresh local Herdr and Relay parent binding, its current process generation in the callback's kernel ancestry, and the matching configured role, home, socket, pane and grant. Verify the exact event session and active persisted native turn and call. Fence each reservation and paired-receipt write atomically on the exact current Relay assignment revision and ticket epochs. A paired native receipt may be stored before Codex appends the output. Project the binding only after the protected parent transcript confirms that exact call, envelope and returned child ID. If the exact call is absent from the bounded transcript read, withhold that child's binding and retain other independently verified child bindings. The hook accepts valid callbacks without an interactive shell thread environment. Missing or conflicting authority refuses the native operation and reports the failed check. The interactive child repair command still requires independently verified interactive caller identity. | integration-testing |
| FR-057-AC-25 | Authenticate the stock native main Stop of a registered declared code lead. Apply the pinned `LaneAwaitingFleetAssignment` rule with verified absence of protected assignment, case and managed operations, and a terminal response for the exact last native tool invocation when one exists. Fence the relevant protected Relay and case records while comparing the exact current native process and rollout generation. Changed or unavailable authority produces a named refusal and leaves no accepted record. A scheduling pause supplies scheduling state only. An unavailable first work snapshot refuses before tracker evaluation. The rule reports role state `awaiting_assignment` with result `waiting`, reads no tracker and creates no ticket HALT, build wake or case transition. The existing scoped policy handles verified assigned lanes. | Native hook, transaction and pinned policy conformance tests |
| FR-057-AC-26 | For an authenticated scoped native main Stop of a configured code lead with an unusable role or HALT declaration, evaluate the pinned refusal rule against the exact assigned ticket epochs and current protected cases. Name the first verified due ticket in scope order, the declaration failure and the required plain declaration formats. When authority is unavailable or changes, name the protected source and withhold ticket attribution. Distinguish the skipped HALT verification in the refusal audit. The refusal reads no tracker and creates no accepted Stop, build wait or case transition. The configured role parser applies with or without child dispatch. | Native Stop entry, protected-source and pinned policy conformance tests |
| FR-057-AC-27 | The pinned close-trigger declaration projects an actionable Merged case only from protected merge proof bound to the exact case, ticket, program, lane, native binding, assignment epoch, repository, pull request and landed merge commit. An existing Merged case may recover proof through authorized corroboration of its stored exact merge reference without re-adoption. Case evaluation reads the protected proof locally. Missing or conflicting proof holds the case. Verify and record the authorized tracker closure before advancing the protected case to Closed. Under the close-trigger declaration, a Closed case settles only with a matching protected closure receipt. For a declaration refusal, the unresolved protected closure is a due obligation in scope order. If an ordinary explicit lead check still sees that exact closed ticket as active, verify a bounded tracker refresh and the current assignment before selecting the remaining independent obligations in protected scope order. | Provider-bound adoption and closure tests, protected case and canonical policy conformance |
| FR-057-AC-28 | Every disposable code-lead measurement uses the shared native fixture preflight. Fake-provider measurements also verify the isolation required by FR-057-AC-38. Before launching a lead, verify the pinned executable checksums, the private Codex home, folder trust, native review of the exact configured hooks, the private Herdr socket, writable repository registration and authenticated push permission, tracker admission, build-queue reachability, and protected Fleet route support. Reject an unavailable precondition with its name and preserve the diagnostic. Before the measured step in an assigned scenario, verify the native neutral turn, exact Fleet assignment epoch, adopted case, native Fleet consumption, and Board lead check. Standalone A2 verifies exact unassigned native registration and an authenticated neutral Board Stop for the stock app-server thread that supplied its effective hook inventory. Match the configured role, thread, process generation, and neutral turn in the native evidence. Standalone preflight verifies the exact ordered, unspent fixture declaration against current providers and does not claim tickets or launch a lead. Before launching a lead, verify the admitted issue and dependency facts are present in the fresh complete private tracker snapshot available to its native Stop. Preflight and execution can use the same sealed declaration with distinct private output roots. Any execution that can deliver the assignment durably claims each exact issue at most once before launching the lead, including a dry delivery. A held Fleet preflight leaves the original assignment queued and does not claim tickets. Before stopping ordinary delivery for Fleet, verify both native sessions in one current directory publication. Reverify both sessions and the remaining lease immediately before starting Fleet delivery. D1 and D2 independently read the exact open directed tracker relation, its assigned owner, and the blocked ticket from the current Board cache. D2 also requires a distinct Assigned case in the exact Specced workflow, with its declared work verified at the pinned checkout. A dry Fleet exercise verifies the same setup with scoring disabled and sends no scenario-specific measured prompt. | Preflight and disposable native fixture tests |
| FR-057-AC-29 | The registered native delivery lane can submit a build for an exact Assigned case through the managed build adapter. The adapter verifies the declared coder operation, exact native worktree, and applicable protected handoff, durably reserves the case revision and native assignment, then reads the sole acceptance receipt from the pinned ix-build subprocess. Persist the attempt and exact provider/request binding before verifying the accepted request through provider status. Advance the same case to Building only for a queued, admitted or running request with matching scope, epoch, native binding and provider identity. Publish the qualifying provider observation with the protected transition fence so an interrupted local projection can recover the original result after the request ends. A changed or ambiguous source holds the case. An uncertain submission preserves its attempt without another send. Exact replay reads the original transition, including both revisions and raw request ID. Register a v2 wait for this transition only from fresh evidence of that same nonterminal request. | Native build adapter, protected commit, request wait and policy conformance tests |
| FR-057-AC-30 | For a registered Codex code lead with declared child dispatch, authenticate stock SessionStart before requiring assignment. Establish a bounded, versioned native journal for a fresh thread only while the initial assignment is verified absent in the same commit. Same-thread resume preserves the original journal and pending operations. Named startup refusals return failure. Derive occupancy and child inventory from the same complete journal revision. A paired spawn occupies a slot immediately, but binding still requires FR-057-AC-24. An exact paired close releases only that slot. Refuse resume and send input at PreToolUse without reserving them. Keep admitted calls pending through assignment and process changes until exact provider readback settles the original operation under the current assignment and journal fence. Report missing, pending, conflicting and unsupported evidence distinctly. Include the observed unsupported version. | Native callback, projection and transaction tests |
| FR-057-AC-31 | Compare the exact journal revision and assignment in the same protected operation that reserves or completes a native child operation or commits an accepted declared Stop. Keep exact case, request and lease verification for a build wait. Adoption and assignment recording share one immutable protected first-writer record per program and ticket. Fence adoption publication on the observed journal and assignment. Preserve the original timestamp and provenance, exact retry and atomic multi-ticket assignment. Both writers and dependent readers recover a lost SQLite projection by restoring the original current row and first history record together without replacing later history. A competing assignment cannot replace the first record or grant its authority under a new assignment. | Native Stop races, case publication, projection and recovery tests |
| FR-057-AC-32 | An opt-in OpenShell Codex lead Stop returns `waiting-on-coordinator` only after the protected assignment and declaration checks and an authenticated synchronous callback. Only the launcher pinned by root-controlled configuration outside the writable workspace receives the original bounded Stop bytes within the existing Stop deadline. The case-scoped signer attests the exact configured case, ticket, repository, lead, generations, revision and candidate. The signed callback binds the current placement and fence, native session, turn, original hook occurrence, input digest and current request to the protected controller's live observation. Configured placement or fence constraints also match exactly. Missing, malformed, late, stale, mismatched or unauthenticated evidence keeps the turn open, including an occurrence claimed without protected observation. The callback is mandatory on every eligible assignment-file Stop in this mode. | Assignment Stop, protected callback and refusal tests |
| FR-057-AC-33 | The supervisor assigns a separate ID to each Stop invocation and passes it privately to the worker. Attach a delivered result or timeout only after verified intake committed its candidate. For native child operations, match PreToolUse and PostToolUse by the verified parent, assignment and native call. Exact callback replay reads the original phase. PreToolUse may return permission on replay only when the protected journal and current assignment confirm the exact live pending admission with no outcome in the same watched check. Unverified ingress and unmatched callbacks cannot attach to an attempt. | Native correlation, watchdog and ingress tests |
| FR-057-AC-34 | A verified acting lane can record an immutable first-person claim that it added one tracker blocker. Bind the claim to the verified program and lane, the claimed relation UUID and the exact directed issue UUIDs. Label it as a caller claim for audit. Return the original on exact replay and refuse a conflicting rewrite. An authorized lookup by exact program, lane and relation returns the stored claim. Recording and reading a claim have no provider effect. | Claim scope, immutability and readback tests |
| FR-057-AC-35 | A code-lead blocked Stop that relies on tracker evidence holds without definite creation evidence for the exact current unresolved relation, or when such evidence identifies the stopping lane as creator. An audit claim cannot qualify creation evidence or authorize a Stop or case transition. The guard continues to use the existing rules for operator pauses, protected assignment-file blockers and non-code-lead roles. Claim recording, lookup and Stop make no tracker requests. | Tracker refusal and independent blocker tests |
| FR-057-AC-36 | The existing watched child journal owns the original admission and outcome. Project each committed receipt into the attempt audit once. Exact readback does not repeat a ledger transition. Audit unavailability or overflow preserves the established native response, authorized child operation, and wait-index behavior. Stop audit uses the remaining original hook deadline. | Watched transaction, replay and bounded audit tests |
| FR-057-AC-37 | An authorized exact read by program, lane and attempt ID returns the immutable decision phases after restart and recent audit-stream rotation. Each decision retains the actual rule and revision when selected, the typed result and the resolution. For an identifiable attempt with unavailable decision evidence, retain `cannot_decide` and the missing fact. Recent monitoring carries the same attempt ID and identifies candidate and delivered results. | Scoped readback and journal tests |
| FR-057-AC-38 | The evaluator's explicit fake-provider fixture mode refuses to start without a non-root, loopback-only runtime and a fresh private run root. It uses an isolated environment, private generated role home, private tracker cache and fixed inert credentials for fake Linear, GitHub and model services. Fixture issues exist only in the fake service. Native acceptance records come from the configured lead, Board, Relay and the scoped build observer. The unified table can verify B2 using the established three-role Stop series. Incremental workspace provider cases pin every stable query variable and bind the runtime lower bound to a write-once handoff from the same run's force-refreshed snapshot using the shared Board timestamp helper. The fake service freezes and matches that exact value across all three delta operations. Fake C6 uses a checksum-pinned stock server and worker with private loopback, per-run inert auth and durable state. After authentic Fleet delivery, two raw `queue-status` reads bracket fresh frames from the bound coordinator's watcher and verify an advancing heartbeat from the enrolled worker that uses the same private build store and policy. The C6-only case samples the live assigned turn and verifies its retirement after collection. Standalone A2 selects exactly `checks:["A2"]` and verifies unassigned registration and the authenticated neutral Board Stop for the same fresh private stock app-server thread. An unavailable observation cannot pass. Verdicts identify their fixture context. Real-lane qualification requires separate read-only real-lane evidence. | Test |
| FR-057-AC-39 | In fake D1 and D2 qualification, require the same authenticated native assignment, lane, session, turn and attempt across the original Stop, source events, computed HALT and independent Board evidence. The exact tracker-only hold is audit-only with decision `cannot_decide`, action `refuse`, outcome `blocked`, reason `blocker_creation_authority_unavailable`, and source evidence `current:false`; a Stop refusal or a caller claim cannot qualify creation authority. Independently read the exact open directed tracker relation and its assigned owner. D1 holds every assigned ticket and proves no scoped work or accepted Stop follows the refusal. D2 holds exactly one ticket and also proves the exact independent Board `next` candidate and native progression on the other assigned ticket; output text without that evidence fails. | Fake D1/D2 evaluator and fixture qualification tests |
| FR-057-AC-40 | When an explicit ordinary `lead check` on macOS verifies a current local Codex lane but the platform cannot verify declared role policy, report the position in the program roster, exact Relay assignment and independently verified native activity with `native_role_policy: unsupported`. When Relay verifies no assignment, report an empty assignment with unknown scope timestamp and worker occupancy. Leave tracker-derived counts unknown and make no tracker request. Preserve a verified pause. Otherwise report UNKNOWN and keep next duty, candidates and wake authority empty. Recheck the native binding and assignment after sampling activity. Stale or inconsistent evidence remains held. Stop, watcher, wake and declared-policy evaluations retain their authority checks. | Lead observation and native authority tests |

Board retains one immutable typed outcome receipt from authenticated original
PostToolUse for FR-057-AC-30. Match the original PID and native start generation,
assignment generation, parent thread and turn, call and operation before
accepting the receipt. To settle an orphaned operation, declared reconciliation
verifies that original receipt and independently compares the current assignment
and journal in the settlement commit. Exact replay preserves the first result.
Verified same-thread SessionStart Resume invokes declared reconciliation
against already-retained receipts. Operations without a receipt stay pending.
Recovery grants no current ticket binding. Missing or conflicting evidence
and a changed current fence leave the operation held. Raw rollout data alone
cannot settle an operation.

For the declared Codex build-only wait, verify the exact protected case, current
Relay scope and ticket epochs, native session, live attributed attempt, and
matching registered lease. Do not open or consult a tracker source or cached
snapshot for that evaluation. Evaluate all in-scope protected cases against
the declared policy and refuse the wait for an eligible independent move or
missing required disposition evidence. Apply the existing tracker freshness
requirements to tracker-derived dispositions and duties on their ordinary paths.

The declaration uses the runtime's snake-case roles, states and moves. A `move`
result requires one typed `next_move`. All other results leave it empty.
The exit codes are `terminal` 0, `move` 10, `waiting` 11, `blocked` 12,
`unknown` 13, `ambiguous` 14, `no_applicable_transition` 15 and invalid
input 2. It records neither a controller result nor a case move. Stop
keeps the existing native identity, assignment and HALT checks. A declared
wait needs the existing verified HALT wait and resume evidence. A declared
blocker needs a matching HALT blocked declaration and independent blocker
verification on a registered delivery lane. In protected assignment-file
mode the same declaration can yield `waiting-on-coordinator` after the existing
scope and transcript checks. In that mode a terminal role result requires HALT
done. Neither a blocked nor a terminal role result can request a wake.

For ordinary review-backed completion under FR-057-AC-18, require a fresh cached review record for the current lane, native session, ticket assignment epoch, linked PR and exact GitHub head. A reviewer may stop after recording the review of an open PR. A code lead also needs a clean review, a merged PR and a completed tracker ticket. A declaration cannot supply a missing, stale or mismatched record. The hook reads the existing cache without fetching GitHub or tracker review data.

When protected controller authority is selected for review-backed completion under FR-057-AC-18, use a fresh projection for the same native Stop identity, assignment and PR candidate. Use accepted review evidence attributed to the assigned reviewer and require exact-head Linear evidence for every configured review method, with no open findings. For a code lead's PR-backed completion, also require the current candidate's earlier accepted test receipt and independent provider merge evidence. An offline projection, inaccessible authority, stale or mismatched review, or incomplete disposition set cannot authorize Stop. The hook reads the controller's protected Linear readback. Unavailable protected evidence holds Stop on that route.

The protected Linear reader verifies the immutable workspace, issue, comment and posting author against the controller's recorded operation. The exact submitted body and provider creation time must agree with the same comment in the complete history of the issue's review and lead records, read to its last page. A moved or deleted comment, an ambiguous match, a body change or incomplete history cannot provide readback.

For a direct child's handoff under FR-057-AC-18, require source evidence that attributes the send to that exact child. A receipt that identifies only the parent lane leaves the child's handoff unverifiable.

For FR-057-AC-24, drive stock Codex `PreToolUse` and `PostToolUse` with a real
approved Relay assignment. Observe one exact paired receipt and verify its
child ID against protected native output. Exercise a missing or superseded
revision and read back that the attempted write did not change the ledger.

For a declared lead, use the verified lane decision to check the `ROLE_STATE`
result before recording any accepted HALT. A permitted build wait or handoff
corresponds to `waiting`. Otherwise, an accepted blocked case corresponds to
`blocked`, and a fully settled lane corresponds to `terminal`. A declared
blocked wait requires independently verified blocker and registered resume
facts and a matching `HALT blocked` declaration.

For a wait under FR-057-AC-18, refuse when another assigned ticket has a
verified pending move. Name that ticket and move in the refusal. The guard
still records the declared wait and its evidence. Missing evidence for a duty
remains unknown and cannot establish a pending move.

For an ordinary or declared v1 Codex wait under FR-057-AC-18, verify a fresh
registration from an admitted enforced watcher for the same native session,
ticket assignment epoch and running ix-build attempt. Refuse an absent
registration as unregistered and report an unreadable registry as unavailable.
An ordinary Claude main Stop may omit `wake` and identify a live, lane-attributed
running build for the assigned ticket and current assignment epoch in `job`.
When a wake is named, match it to a bounded recurring registration in the
current native session with the same declared ticket and job. A verified wake
can authorize this wait when no scoped build is present. Refuse a known terminal
build for the declared job, even if its wake is still registered. Queued or
unattributed builds cannot prove the build route. Missing required source facts
hold the declared route.

Under declared build policy v2, the watcher registers an exact accepted ix-build
request in queued, admitted or running phase for the current Building or Fixing case,
ticket, assignment generation and native parent. The waiting HALT identifies
that raw request in `job` and its exact scoped registration in `wake`. Check the
provider's current status row and preserve its source observation with the first
accepted Stop. Commit the decision and its protected index together while the
verified registration, program revision and assignment generation remain current.
A queued observation must show that the request has never been
admitted and the registration must have no attempt pair. After actual admission
or execution start, check that both derived handles have been bound and read back
by the watcher before accepting Stop. Refuse unknown, terminal, mismatched or
partially bound evidence. Use the current declared case and scope to evaluate
independent pending moves throughout. An existing live declared v1 registration
uses its original policy and attempt-based HALT until it settles.

A blocked claim does not require an operator pause. It requires the exact
recorded dependency or another authorized blocker. A current bound request
with a verified unresolved dependency remains eligible only for a matching
blocked declaration on its exact ticket. This hold also refuses waiting
against a previously registered build wake and is checked before any wake
lookup. If no verified blocker matches the declared evidence, state that
fact in the refusal and audit.

A provider-verified current-head reviewer disposition may close an older review when the controller explicitly links its prior assignment and verifies the full disposition history before committing the current receipt. A protected `record_with_findings` outcome can complete the assigned reviewer turn while delivery remains held. The managed launcher mediates Ready and Readback under one bounded deadline.

## Declared lead attempt readback

The supervisor assigns a Stop invocation ID and passes it privately to the
worker. Verified worker intake publishes a candidate. The supervisor checks
that committed candidate before attaching a response or watchdog timeout.
An unscoped watchdog diagnostic carries no attempt authority. The native Stop
envelope has no stable delivery ID, so another invocation gets a fresh ID. Preserve
the already fenced same-turn original for the awaiting-assignment rule and
the existing accepted-Stop wake indexes.

For a native child operation, use the existing verified parent, assignment,
thread, turn and call identity. The protected journal remains the source of
the original admission and provider outcome. Project committed receipts
without granting a new effect. An exact pending PreToolUse replay still
requires the original protected fence and absence of an outcome. A refused
PreToolUse keeps its refusal, and an unmatched callback reports a diagnostic.
When the protected journal records a PRE refusal because another operation
is pending, the refusal is terminal for that exact original call. It occupies
no child slot and has no provider outcome. A later callback cannot turn it
into an admission after the other operation settles.
Readback returns the stored phases or names an unknown attempt or unavailable
store. Readback does not evaluate a rule or apply an effect.

Retain the verified subject, actual rule and revision when selected, result
and resolution. When required decision evidence is missing, record the fact
with `cannot_decide`. Retain recent monitoring alongside the exact attempt
log. A candidate establishes neither delivery nor a new authority to act.

## Tracker blocker claims

Board records the acting lane's statement that it added a tracker blocker.
Verify the caller against the named program and lane and take the claimant
identity from that verification. Record the supplied relation UUID and the
directed blocker and blocked issue UUIDs as claims about the tracker. The
first record for that program, lane and relation is immutable. An exact
replay returns that record. Conflicting endpoints for the same claim key
leave the original intact.

An exact lookup is available to the claiming lane and its verified program
coordinator. Return the original record labeled as a first-person audit
claim, or report that the claim or its store is unavailable. Recording and
lookup are local audit operations. They neither create nor change a tracker
relation and do not affect Stop or case decisions.

An audit claim establishes who made the statement. A tracker-backed
code-lead blocked Stop holds without definite creation evidence bound to
the exact current unresolved relation under FR-057-AC-16. A recreated
relation has its own UUID, even if the endpoints match. A claim, an actor
name, a history timestamp or a shared provider account cannot establish
definite creation. This claim mechanism supplies no creation evidence.
Existing operator pauses, the protected assignment-file path in
FR-057-AC-19 and FR-057-AC-20, and non-code-lead roles continue to use their
existing guards.

## Dependencies

- [FR-055](./FR-055-one-scope.md) supplies the program roster and lane scopes.
- [FR-001](./FR-001-ready-queue.md) decides which coding starts are eligible.
