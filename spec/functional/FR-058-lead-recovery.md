---
id: FR-058
title: Reconcile actionable obligations after a turn ends
type: FR
relationships:
  - target: "ix://agent-ix/ix-board/FR-057"
    type: depends_on
  - target: "ix://agent-ix/ix-board/FR-059"
    type: depends_on
---
# FR-058. Reconcile actionable obligations after a turn ends

## Description

A program can recover an idle lead when a request, review, build or dependency
changes or when an earlier obligation is still actionable. Each path SHALL
evaluate current scoped evidence. Historical events only trigger a recheck.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-058-AC-1 | Stop, recovery and scheduled reconciliation use the same stable claim per program, lane, ticket assignment epoch, ticket, duty and subject. An observation timestamp, approved append retaining the ticket or replacement session does not reset it. Skip a spent duty only after verified duplication. Unknown transport permits no effect. | Test |
| FR-058-AC-2 | Only an idle, unpaused lane with a closed turn, verified work inactivity, empty input, current session, exact ticket assignment and an actionable decision can receive one reminder. Recheck the scope and session before the request. Observation cannot spend a claim. A queued outcome does not establish delivery. | Test |
| FR-058-AC-3 | `lead recover` reconciles an explicit program or lane. `--watch` anchors its work-event cursor before the initial read, coalesces a batch, and reconciles on the fleet tick interval for transitions without an event. `fleet tick --recovery` uses the same evaluation and requires an explicit program. Only explicit enforcement permits a wake. Preserve unknown evidence and handle replay without repeating a duty. | Test |
| FR-058-AC-4 | Anchor work and coordination streams before reading live state. Coalesce relevant lane events and refresh only affected roster members. Discard raw tool chatter, foreign programs and unsupported event versions. Program changes, reconnects and the independent periodic deadline trigger full reconciliation. Events cannot authorize a wake. | Test |
| FR-058-AC-5 | A declared accepted build wait can continue across process replacements on the same verified host, lane, pane and attached thread, with the originally accepted and immediately previous recipient processes absent and the exact program, scope revision, ticket epoch, case and build attempt current. Relay changes only the recipient process on the unexpired lease. The first accepted Stop for that lease and its case lease remain the proof across replacements and later Stop decisions. A reminder and its recipient readback require the exact terminal attempt, and the readback requires the verified recipient and same spent claim. A failed readback leaves ordinary lead check available. | Board and pinned Relay integration tests, independent native end-to-end gate |

An enforced watch may explicitly register a wait for a Codex lead after verifying
the program authority, current native session, exact live lane and scope, ticket
assignment epoch and attributed running build attempt. For the legacy build-only
route, registration, lease renewal, waiting Stop and delivery reuse the last complete
tracker snapshot at any age without a fresh tracker read. The exact scope and
assignment epoch must remain current, and the exact build attempt and lease must
remain live. Delivery requires an accepted Stop for that same native session
and assignment epoch. This exception cannot authorize a ticket start, blocked
claim or close disposition; those retain their ticket-evidence freshness
requirements. A currently verified pending move on another assigned ticket
still refuses the wait. The watcher registration expires without renewal. The
legacy recovery watch and its Stop hook use a separate latest-main-Stop
record for the exact lane and native session, with the original audit reference.
A later main Stop of that same session supersedes it. The watch refreshes this
record while checking the current lease. Audit rotation and elapsed build time
do not expire an accepted wait while its exact build lease continues to renew.
The watcher returns a version-2 wake reference. A hook that cannot retain its
Stop refuses that reference, and the current hook refuses a version-1 wake.
Resume an accepted native Stop only after a terminal observation of
that same attempt and a fresh check of the live lease, idle session, and current
assignment. The legacy route verifies the active tracker assignment. The accepted Stop and attempt identify the continuation for
both PR-linked and role-bound deliveries. A restarted watcher may recover it
from the durable Stop record and the original unexpired lease. Use the existing
one-shot recovery fence. The wake audit records the Stop and exact attempt
identity, lifecycle timestamps, and queue outcome. The running watch also reports
the matching accepted Stop while it renews the lease. A terminal event only
schedules a fresh evidence read.

The opt-in watch confines transcript and per-lane collection to the selected
lane's verified native session. It retains host topology for ambiguity checks
and producer attribution. On a local Linux host, derive the configured Codex
role-home source from the verified recipient process and bind the resulting
native observation to that incarnation. Read the same lane and Herdr socket's
role history for children that predate resuming into the configured home.
An unbound process or a source that changed during the probe cannot qualify a
registration or wake. Verify build freshness from the time ix-build status was
read, including when the status sample and fleet report have different
observation times.

The scoped wake names an explicit `lead check --build-wake` receipt. The
verified native recipient can use that lease ID to select this continuation on
single-ticket and multi-ticket assignments. Ordinary lead checks retain their
ticket duties. Legacy shared reminders use their existing lead check.
Show the exact already-prompted build candidate only while the original
assignment and lease remain current, the terminal attempt is locally verified,
and relay records the same spent claim. Other tickets retain their own decisions.
The explicit declared recipient check obtains one bounded, fresh local ix-build
status observation for the verified recipient lane. It uses that observation
to select the scoped ticket and verify the terminal attempt without a Fleet
watch sample or native Stop event.

For the declared Codex build-only route, registration, renewal, terminal wake
and matching recipient readback use the current protected case, Relay
assignment, native evidence, exact ix-build attempt and, when applicable, the
registered lease and accepted Stop. Do not open or consult a tracker source or
cached snapshot for this route. Journal the native decision with the same
scope, attempt and receipt identities. Legacy wake behavior and ordinary
tracker-derived duties retain their current evidence requirements.

When Codex resumes the same thread, verify the session attached to the current
Herdr pane, the current process's native activity and the absence of the former
process on that host. A local shell completion used to report the attached
thread does not advance the model turn. The accepted Stop and the case lease
remain bound to the former process. The protected case projection for that
process is scoped to the accepted build continuation, including the check for
independent canonical moves. Applying this projection does not authorize
ordinary case moves or another Stop on the replacement process. A resumed wait
uses the existing Relay lease and its remaining retention window. The rebind
preserves expiry and the one delivery claim. On a later watch observation,
within two 20-second watch intervals of expiry, a verified running attempt
can renew that exact live, unspent scoped lease and its original case receipt.
Before Relay renews the lease, Board conditionally retains the exact existing
case receipt through the latest possible renewal expiry. A process exit after
the Relay commit leaves the original receipt available. Retention cannot
authorise recovery without the same live lease. Renewal keeps the lease ID and
attempt. An expired lease cannot be renewed.
The first accepted
declared Stop is indexed by the exact scoped lease and verified build attempt.
Later Stops cannot supersede that receipt. Lease expiry, removal or replacement
ends its authority, as does a change to the program revision, assignment revision,
ticket epoch, case, native thread, or build attempt. A spent claim ends reminder
eligibility while the valid lease still permits the authenticated readback.

Before rebinding a still-running accepted build wait, verify that the replacement
is quiescent on the exact attached thread and assignment. Verify a closed native
turn, complete native worker history, no open tool call or live child, and no
pending Relay input. The lane's fresh build snapshot must account for exactly
the leased running build, with no other running or queued request and no
foreground build client. Rebinding only updates the recipient PID. Terminal
reminder delivery retains its independent idle-lane check.

For a declared Codex build wake in either protocol version, use the
non-provisional protected child journal from the verified native sample.
Only known-empty child occupancy on the current parent and complete assignment
permits the wake effect. Relay compares the exact stored journal bytes and
current assignment in the same transaction as recipient replacement or
terminal enqueue. Missing, pending, changed, or conflicting evidence holds
the effect. A refused guard cannot spend the terminal claim. The existing
case, accepted Stop, recipient and lease checks remain required.

For declared policy v2, a wake registration begins on the exact accepted
nonterminal ix-build status row. The protected evidence includes provider host
and store, attributed owner and ticket, raw request ID, queue time, phase and the
provider snapshot's event cut. The watch may renew this same registration while
the exact request remains queued, admitted or running. A queued request has no
derived handles. When the producer records admission or running, bind and read
back the full digest of the raw request ID and its first sixteen characters as
one pair, retaining the original source evidence for that binding. A conflicting
pair or unavailable source leaves the wait unresolved.

After an accepted Stop, resolve the same request using a fresh terminal status
row and its retained same-store transition, refusal or correction event. The event must
fall at or after the next event sequence from the accepted nonterminal snapshot,
and before the current snapshot's next sequence. A terminal transition between
the accepted source observation and Stop journal commit can qualify. A terminal
observation requires either explicit never-admitted evidence with both handles
absent, or the exact bound admission pair. A missing transition, inconsistent
source or unverified identity leaves the wake unresolved. Rebind and renew only
the exact live registration when all original case, scope and native proof still
hold. Relay's one claim is for the raw request, including after an outcome
correction or an admitted-phase binding. The authenticated receipt readback uses
the same request and claim without a tracker lookup. Existing live v1 waits
renew and settle using their retained v1 authority, with no conversion to v2.
Keep the original live registration readable through expiry. A computed result
and a drained, acknowledged wake mailbox do not establish that the recipient
received the result of its board check. The recipient can retry the exact
readback while the lease remains live, and expiry releases the registration.

Board integration verifies that its persisted first accepted Stop survives a
later refusal and is selected only for its exact live lease and terminal
attempt. Against the pinned Relay implementation, verify that rebinding
changes only the recipient PID across consecutive replacements, that a
refused or expired lease cannot wake, and that replay preserves the original
expiry and delivery claim. The native end-to-end gate independently verifies
the exact Herdr pane and native Codex session association, one delivered wake,
and recipient readback.

When the selected declared local Codex pane has no native session report,
verify the protected native shell completion for its exact registered program,
live process, role, lane, socket and pane. The completion must match the command prepared
from the protected rollout and the execution proof from inside that Codex
process. An absent, ambiguous or conflicting association cannot authorize
rebind or delivery. Fresh verification of this proof supplies the same thread
and PID to Relay and the exact-lane Board watch.

## Dependencies


- FR-057 and FR-059, declared in the frontmatter relationships.
