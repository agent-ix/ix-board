---
id: Evidence-M68-clock-retirement-checks
title: "M68 focused terminal clock-retirement checks"
type: value_object
object: value_object
---
# M68 focused terminal clock-retirement checks

Author evidence for PR457 SR018/FND001 only, against reviewed head1ce61fdda3adc7050535750a780e5735d032642c. The other fifteen accepted criteria and prior models remain unchanged. Independent fix-diff acceptance belongs to the same reviewer.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| check_command | String | 1..1 | |
| observed_result | String | 1..1 | |
| bounded_scope | String | 1..1 | |
| assumptions | String | 1..1 | |

## Typed fix and source invariants

All five existing T38 operating arms now emit [M68-one-shot-cancel-settled](../contracts/events/M68-one-shot-cancel-settled.md), the sole added local cancellation target for one_shot_deadline. The fact is the readout of the same original protected Waived settlement, acknowledgement, exact clock retirement fence and stable outbox. No mixed M68-one-shot-input command is a cancel_on target, and no canonical E###/E276 is invented.

Actual published MachineClockBinding0.12.0 admits only id, authority, starts_on, expires_as, duration_rule and cancel_on; cancellation entries are SemanticIds and the object is closed. The fix uses the actual local event artifact, not an unsupported condition key or URI fragment. MachineTransitionBinding uses its admitted emitted_events array. The native clock owner verifies actual original request/admission/duty/revision, clock owner/identity/instance/domain/arming cause/deadline, protected winner, settlement acknowledgement and custody before qualification.

The original terminal fence logically dearms the clock even if physical timer removal or fact delivery is delayed. Native expiry admission checks that exact fence; unknown fence evidence cannot prove eligibility. Recovery reads the original fact/outbox and cannot create another identity, reset the deadline, release independent custody or rearm. Historical receipt handling uses original authority plus current native permission; it does not renew the old workflow grant.

The remaining122 transition bindings, all127 guard declarations/Filament clauses, actors, states, terminals, From/To table and both recurring clocks remain byte-equivalent to the reviewed source. Existing E494/accepted E276 cancellation references keep their exact qualified scope. M55 and canonical numbered event/codec schemas are untouched. The EVIDENCE-EVENTS existing JSON block is byte-identical.

## Bounded native model

[Evidence-M68-clock-retirement.fsl](Evidence-M68-clock-retirement.fsl) checks only the retirement qualification/effect. The expected Pin is a normalized join of the actual original clock and terminal ledger read at retirement, not new values allocated at admission or an invented owner wire format. The authentic original protected record, grant at commit, winner and custody remain independent explicit proof inputs; their failures are tested. The earlier T38 admission/deadline/waiver policy is not redefined or reproved.

The finite positive domain has two original request keys, two clock instances and two domains, with each of five typed T38 binding references: forty conditional original-terminal-record witnesses. These witnesses assume the prior full guard actually qualified that original record; they make no new reachability claim for a source arm or an already expired cancellation. They prove the clock-dearming/readback consequence, stable original fact and deadline, lost-delivery fence and idempotent native replay. Existing qualified E494 close and E276 waiver witnesses retain their original history, including a prior miss.

Adverse cases include seven mixed/nonterminal input kinds, sixteen mismatched original identity/clock/winner/ack/outbox coordinates, and eight failed native issuer/handler/commit/original grant/winner/custody/ack/source-binding proofs. No false input is allowed to retire an armed clock. A current workflow grant revoked after the original protected commit does not block native receipt/recovery under original proof.

## Interpreter checks

Native fsl check passes with diagnostics empty; its .check.result.json is retained. Ten declarative native-run/1 requests execute using the interpreter only, all exit0/completed/diagnostics empty. checkAll returns true. The following nine explicit weakened-rule controls return false:

| Function | Mutant detected |
|---|---|
| negativeMixedRead | Treating a read input as a terminal cancellation |
| negativeMixedStart | Treating a start input as a terminal cancellation |
| negativeMixedDeadline | Treating a deadline input as a terminal cancellation |
| negativeUncommittedCancel | Accepting a terminal-looking payload without the original protected commit |
| negativeForeignClock | Ignoring the exact original clock instance |
| negativeForeignDomain | Accepting the same instance label in a different clock domain |
| negativeWrongWinner | Ignoring the original protected winner qualification |
| negativeReplayRearm | Rearming after original terminal retirement or exact replay |
| negativeNeedRenewedGrant | Requiring a renewed workflow grant for native original-fact receipt/recovery |

Each request and sibling result JSON is retained beside the model. False is the expected concrete disagreement between the real rule and a weaker mutant, not an interpreter failure. These finite checks are not arbitrary-domain proof, implementation conformance or guarded liveness.

## Structural checks

Strict validation and semantic extraction cover only the eight changed/new Markdown artifacts using the existing published native Quire0.62.1/five-module stack. Known upstream registry warnings remain separate. M68 still has99 fields,127 operations,10 states and127 transitions. The new local event has22 fields; M68-one-shot-disposition gains only its conditional clock_retirement_fact reference. Exact event URI, five typed emissions and one_shot_deadline.cancel_on resolve to the same actual local artifact. No old graph/model suite, source implementation tests, build, installation, fixture, service, queue or CI run is part of this focused fix.
