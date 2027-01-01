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
| FR-057-AC-18 | The scoped delivery Stop can require a ticket-wise halt declaration. Verify completion or blocker evidence, a live job and registered wake, or an acted handoff against the current assignment. A build-only wait uses the FR-057-AC-16 freshness exception only for its exact live attempt, lease and accepted Stop; it does not authorize stale completion or blocker evidence. A currently verified pending move on another assigned ticket still refuses the wait. Refuse unavailable or contradictory evidence and record declarations and refusals. Each declaration event and the final decision retain bounded typed source facts for wake and handoff checks, including the exact Acted receipt that authorizes a handoff. If any declaration is cannot_decide, the final audit answer is `cannot_decide`, even when another declaration is a verified refusal; otherwise a verified refusal yields `refuse`, and only fully verified declarations yield `allow`. Both cannot_decide and refuse continue to refuse Stop. A `cannot_decide` refusal names the unavailable fact in the native response and audit. Unavailable build inventory remains unknown. | Test |
| FR-057-AC-19 | A Codex sandbox main Stop in explicit protected assignment-file mode may end the current turn as `waiting-on-coordinator` when the persisted transcript records the native event's final assistant message for that exact session and turn. The message contains one `HALT` line for the exact assigned ticket. Accept a done declaration with a GitHub pull request URL in the assigned repository or a blocked declaration with a bounded nonempty reason. Keep blocking missing, malformed, foreign or unsupported declarations and unavailable transcript evidence. Emit the waiting status as a native system message so other Stop hooks can still refuse. Disposition verification and delivery acceptance remain with the coordinator. | Test |
| FR-057-AC-20 | `role-state` emits a single typed `ROLE_STATE` declaration and returns the stable role-result exit code. An opted-in delivery Stop requires exactly one valid declaration for the configured role in the native final assistant message. Report the declared role, state, result and next move, or the missing or invalid declaration. Refuse a pending move, an unknown or ambiguous result, no applicable transition, an invalid declaration or an unavailable role before any existing HALT effect. A compatible result only permits the existing HALT verification to run. On a registered lane a blocked result requires a HALT blocked declaration with independently verified blocker evidence. In protected assignment-file mode a blocked result with matching HALT blocked may end the turn as `waiting-on-coordinator` after the exact assignment and persisted native transcript checks. | CLI and native hook tests |
| FR-057-AC-21 | An explicitly configured Claude sandbox main Stop may use the same protected assignment and HALT declaration as the Codex sandbox. Require the persisted Claude transcript for that exact native session to record the matching final assistant text on its current main turn. Refuse absent, stale, foreign, ambiguous or malformed transcript evidence. | Native hook and transcript tests |
| FR-057-AC-22 | When a registered Codex code lead grants declared child dispatch, bind each native direct child to the exact current parent, assignment revision and declared ticket set from its paired spawn receipt or verified explicit repair. Use that binding for live worker projection and child Stop. An audit declaration occupies one slot and covers only its named in-scope tickets. Apply parent lane disposition checks only to the main lead Stop. Refuse a delivery child Stop that lacks a current single-ticket delivery binding. Missing, malformed or conflicting declared evidence cannot fall back to worktree or relay ticket attribution. A verified role without the grant retains its existing attribution rules. Unavailable or inconsistent role configuration cannot authorize the registered lead's Stop. | Native adapter tests |
| FR-057-AC-23 | `lead case-adopt` requires the verified current program coordinator, the exact registered lane, one explicit currently assigned ticket, a canonical case state and bounded traceable evidence references. Verify the target's current native session incarnation, assignment revision and ticket epoch at adoption. Atomically record the first case revision and its matching history entry. A retry reads back an identical adoption. A conflicting request leaves both records unchanged. | CLI and ledger tests |
| FR-057-AC-24 | For a stock Codex `spawn_agent` callback, verify the fresh local Herdr and Relay parent binding, its current process generation in the callback's kernel ancestry, and the matching configured role, home, socket, pane and grant. Verify the exact event session and active persisted native turn and call. Fence each reservation and paired-receipt write atomically on the exact current Relay assignment revision and ticket epochs. A paired native receipt may be stored before Codex appends the output. Project the binding only after the protected parent transcript confirms that exact call, envelope and returned child ID. If the exact call is absent from the bounded transcript read, withhold that child's binding and retain other independently verified child bindings. The hook accepts valid callbacks without an interactive shell thread environment. Missing or conflicting authority refuses the native operation and reports the failed check. The interactive child repair command still requires independently verified interactive caller identity. | integration-testing |
| FR-057-AC-25 | Authenticate the stock native main Stop of a registered declared code lead. Apply the pinned `LaneAwaitingFleetAssignment` rule with verified absence of protected assignment, case and managed operations, and a terminal response for the exact last native tool invocation when one exists. Fence the relevant protected Relay and case records while comparing the exact current native process and rollout generation. Changed or unavailable authority produces a named refusal and leaves no accepted record. A scheduling pause supplies scheduling state only. An unavailable first work snapshot refuses before tracker evaluation. The rule reports role state `awaiting_assignment` with result `waiting`, reads no tracker and creates no ticket HALT, build wake or case transition. The existing scoped policy handles verified assigned lanes. | Native hook, transaction and pinned policy conformance tests |
| FR-057-AC-26 | For an authenticated scoped native main Stop of a configured code lead with an unusable role or HALT declaration, evaluate the pinned refusal rule against the exact assigned ticket epochs and current protected cases. Name the first verified due ticket in scope order, the declaration failure and the required plain declaration formats. When authority is unavailable or changes, name the protected source and withhold ticket attribution. Distinguish the skipped HALT verification in the refusal audit. The refusal reads no tracker and creates no accepted Stop, build wait or case transition. The configured role parser applies with or without child dispatch. | Native Stop entry, protected-source and pinned policy conformance tests |
| FR-057-AC-27 | The pinned close-trigger declaration projects an actionable Merged case only from protected merge proof bound to the exact case, ticket, program, lane, native binding, assignment epoch, repository, pull request and landed merge commit. An existing Merged case may recover proof through authorized corroboration of its stored exact merge reference without re-adoption. Case evaluation reads the protected proof locally. Missing or conflicting proof holds the case. Verify and record the authorized tracker closure before advancing the protected case to Closed. Under the close-trigger declaration, a Closed case settles only with a matching protected closure receipt. For a declaration refusal, the unresolved protected closure is a due obligation in scope order. If an ordinary explicit lead check still sees that exact closed ticket as active, verify a bounded tracker refresh and the current assignment before selecting the remaining independent obligations in protected scope order. | Provider-bound adoption and closure tests, protected case and canonical policy conformance |
| FR-057-AC-28 | Every disposable code-lead measurement uses the same native fixture setup. Before launching a lead, verify the pinned executable checksums, the private Codex home, folder trust, native review of the exact configured hooks, the private Herdr socket, writable repository registration and authenticated push permission, tracker admission, build-queue reachability, and protected Fleet route support. Reject an unavailable precondition with its name and preserve the diagnostic. Before the measured step, verify the native neutral turn, exact Fleet assignment epoch, adopted case, native Fleet consumption, and Board lead check. Standalone preflight verifies the exact ordered, unspent fixture declaration against current providers and does not claim tickets or launch a lead. Before launching a lead, verify the admitted issue and dependency facts are present in the fresh complete private tracker snapshot that its native Stop will read. Preflight and execution can use the same sealed declaration with distinct private output roots. Any execution that can deliver the assignment durably claims each exact issue at most once before launching the lead, including a dry delivery. A held Fleet preflight leaves the original assignment queued and does not claim tickets. Before stopping ordinary delivery, verify both native sessions in one current directory publication. Reverify both sessions and the remaining lease immediately before starting Fleet delivery. D2 requires the approved open blocker on the first ticket and a distinct Assigned case in the exact Specced workflow, with its declared work verified at the pinned checkout. A dry Fleet exercise verifies the same setup with scoring disabled and sends no scenario-specific measured prompt. | Preflight and disposable native fixture tests |
| FR-057-AC-29 | The registered native delivery lane can submit a build for an exact Assigned case through the managed build adapter. The adapter verifies the declared coder operation, exact native worktree, and applicable protected handoff, durably reserves the case revision and native assignment, then reads the sole acceptance receipt from the pinned ix-build subprocess. Persist the attempt and exact provider/request binding before verifying the accepted request through provider status. Advance the same case to Building only for a queued, admitted or running request with matching scope, epoch, native binding and provider identity. Publish the qualifying provider observation with the protected transition fence so an interrupted local projection can recover the original result after the request ends. A changed or ambiguous source holds the case. An uncertain submission preserves its attempt without another send. Exact replay reads the original transition, including both revisions and raw request ID. Register a v2 wait for this transition only from fresh evidence of that same nonterminal request. | Native build adapter, protected commit, request wait and policy conformance tests |
| FR-057-AC-32 | For each authenticated and identifiable code-lead Stop or native child dispatch attempt, read back the protected decision by its exact attempt ID after restart and audit-stream rotation. An allowed and a refused attempt each return the evaluated declaration revision, exact rule ID, result and resolution. Missing decision authority returns a typed `cannot_decide` record with the unavailable fact and whether a rule was selected. Monitoring projects the same record and ID. | Native hook and durable readback tests |
| FR-057-AC-33 | Exact redelivery of a Stop occurrence returns its original attempt and resolution. Two distinct authenticated Stop occurrences in the same turn with identical payloads get different IDs. Native PreToolUse and the exact matching PostToolUse use one ID, including when admission was refused. Unauthenticated or uncorrelatable ingress produces diagnostics only and cannot create or attach to a protected attempt, change a decision or apply an effect. | Native correlation and ingress tests |
| FR-057-AC-34 | When a blocked Stop relies on a tracker relation, verify the exact current unresolved relation, an authenticated original creation receipt from an independently authorized creator and the current join to the protected case, assignment and registered resume. Compare the current join in the protected decision commit. Accept an otherwise eligible independently created tracker blocker and refuse one created by or on behalf of the stopping lane. An independently permitted non-tracker blocker path continues to use its own authority checks. | Protected blocker and commit-fence tests |
| FR-057-AC-35 | For tracker-relation evidence, missing, stale, conflicting or unbound creation authority yields `blocker_creation_authority_unavailable` and cannot authorize the blocked move. A recreated relation with the same endpoints, a stale case or resume reference, and a creator asserted only by tracker prose, actor name or a shared provider login all fail the exact join. A previously recorded result can be read back by its original attempt ID without supplying authority for a new blocked move. | Provider evidence, replay and refusal tests |
| FR-057-AC-36 | The owner commits the accepted decision and durable attempt index or recoverable authoritative outbox receipt together with the protected effect authorization. Interrupt before and after that commit. Before commit there is no authorized effect. After commit, read back the exact original decision and resolution by attempt ID even if the index projection was interrupted. Recovery and redelivery do not repeat the effect. | Protected commit, interrupted projection and idempotent readback tests |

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

For review-backed completion under FR-057-AC-18, use a fresh protected controller projection for the same native Stop identity, assignment and PR candidate. Use accepted review evidence attributed to the assigned reviewer and require exact-head Linear evidence for every configured review method, with no open findings. For a code lead's PR-backed completion, also require the current candidate's earlier accepted test receipt and independent provider merge evidence. An offline projection, inaccessible authority, stale or mismatched review, or incomplete disposition set cannot authorize Stop. The hook reads the controller's protected Linear readback and makes no tracker request.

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
Existing Claude waits use their native cron evidence.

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

Board owns the protected attempt record. At the native admission boundary,
authenticate the ingress and identify the exact occurrence before allocating
an opaque attempt ID or looking up an existing attempt. Retain the original
invocation reference separately from that ID. For Stop, the authenticated
ingress producer must supply a reference unique to the occurrence and stable
across redelivery. The current Stop envelope has no such authenticated
reference. Session, incarnation, turn, recursion flag and payload equality
cannot distinguish two identical same-turn occurrences from redelivery.
Unauthenticated or uncorrelatable ingress produces diagnostics only, without
creating an attempt, attaching to an existing one or applying an effect.

For a child operation, bind the original authenticated parent incarnation,
thread, turn, native call ID and operation before deciding whether to admit it.
A matching callback reads the original pre-operation record and retains its
assignment generation and dispatch identity. Comparing the current assignment
for settlement remains a separate guard. An unmatched callback cannot create
a pre-operation attempt or supply authority for a different occurrence.

Store the original invocation reference, verified subject and applicable
assignment or case reference, exact declared policy revision and rule ID when
selected, result, and resolution reference or reason. If authority required to
evaluate a rule is missing, record `cannot_decide` with the unavailable fact.
If no rule could be selected, record that fact without substituting a rule ID.
Preserve unknown identity coordinates as unknown. A known rule denied by its
guard keeps its actual rule ID. An authenticated and identifiable attempt with
missing decision authority can retain its typed refusal without publishing an
accepted case transition.

Keep the original decision immutable. Append a matched provider outcome or
settlement under the same ID with its exact original receipt and disposition.
A refused pre-operation attempt cannot acquire a successful child binding
through a later callback. Commit the accepted decision and its durable attempt
index entry or recoverable authoritative outbox receipt in the same owner
transaction as the protected effect authorization. The outbox receipt binds the
attempt ID to the original decision and resolution so a lost index projection
can be rebuilt. Before the owner commit, an interruption authorizes no effect.
After the commit, recovery reads the original decision and reconciles the
original effect. Recovery never repeats a dispatch or grants another effect
authorization. If protected persistence is unavailable, report it and follow
the existing native failure disposition without claiming a committed effect
or a durable readback. An authorized read by attempt ID returns those original
records or an explicit unknown attempt or unavailable store.
Readback and monitoring neither rerun the decision nor derive it from the
current case, counters or a retained window of observations. Only the owning
decision adapter publishes [E161](../events/E161.md) for an authorized case
commit when the governing transition requires it.

## Independent blocker creation authority

Apply this creation requirement when a blocked Stop relies on a tracker
relation. Independently permitted non-tracker blocker evidence retains its own
authority checks, including the protected assignment-file path in FR-057-AC-19
and FR-057-AC-20.

The protected tracker evidence reader qualifies the original creation under
[the evidence authority contract](../contracts/EVIDENCE-AUTHORITY.md). It must
read the immutable provider creation receipt or an authorized creation
adapter's original operation and authenticated provider return. The source
must bind the provider namespace, exact relation ID, relation kind and
direction, endpoint issue IDs, creation occurrence and authenticated creator
principal at that occurrence. Independently resolve that principal's owning
authority and, for delegated actions, the original acting lane and principal
on whose behalf the action ran. Current Linear relation records expose the
active relation UUID and endpoints without its creator. Issue history exposes
the actor and the counterpart and action without the active relation UUID.
These fields do not authenticate the join between the recorded actor and the
exact active relation. That producer evidence remains required. Do not construct
creator authority from an actor label, exact timestamps alone or an account
shared by several lanes without independent proof of the acting lane.

The protected case owner joins the qualified creation to the same unresolved
relation in current provider evidence, the exact case and revision, the current
assignment epoch, the stopping lane and its registered resume. The Stop
decision consumes that qualified join from the existing protected projection
with the freshness rules of FR-057-AC-16. A verified original operation by or
on behalf of the stopping lane gives a named self-created-blocker refusal.
Missing or unbound original or current evidence, including a revoked or
replaced current binding, gives `blocker_creation_authority_unavailable`.
Neither result authorizes the blocked move. Record the exact accepted references
or refusal reason in the original Stop attempt. A historical readback keeps the
old result while a new move must qualify the current authority independently.

## Dependencies

- [FR-055](./FR-055-one-scope.md) supplies the program roster and lane scopes.
- [FR-001](./FR-001-ready-queue.md) decides which coding starts are eligible.
