---
id: M68-m70-method-scope
title: "M68 original M70 agreed-method duty scope"
type: value_object
object: value_object
relationships:
  - type: references
    target: ix://agent-ix/quoin/E281
  - type: references
    target: ix://agent-ix/quoin/M70AssessmentPlan
  - type: references
    target: ix://agent-ix/quoin/M70EvidenceDutyHandoff
---
# M68 original M70 agreed-method duty scope

M68 owns this normalized logical receiving profile. It adds no M70 physical request payload, numbered event, producer stub or workflow role/task enum. Actual Quoin source at ea33d1ec5fd5a3c501c394318bf9d37fa0190c2a defines E281, M70AssessmentPlan and M70EvidenceDutyHandoff; a matching updated producer/decoder publication is separately qualified. JsonObject values retain their actual issuer-qualified identities, immutable revisions and owning codecs, not caller assertions or invented inner layouts.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| plan | JsonObject | 1..1 | |
| plan_revision | JsonObject | 1..1 | |
| original_e281 | JsonObject | 1..1 | |
| agreement_record | JsonObject | 1..1 | |
| agreement_revision | JsonObject | 1..1 | |
| agreement_outbox | JsonObject | 1..1 | |
| agreed_required_methods | JsonObject | 0..* ordered | |
| method_set_readback | JsonObject | 1..1 | |
| required_method_definition | JsonObject | 1..1 | |
| required_method_revision | JsonObject | 1..1 | |
| membership_evidence | JsonObject | 1..1 | |
| subject | JsonObject | 1..1 | |
| subject_revision | JsonObject | 1..1 | |
| subject_pins | JsonObject | 1..* ordered | |
| original_handoff | JsonObject | 1..1 | |
| source_admission_compare | JsonObject | 0..1 | |
| scope_reservation | JsonObject | 0..1 | |

## Exact original agreement and membership

plan/revision resolve the issuer-qualified immutable M70 plan. original_e281 resolves the actual original Quoin E281 envelope, independently authorized reviewer agreement and original occurrence; agreement_record/revision and agreement_outbox resolve that exact owning protected agreement and its original publication identity. Join E281 assessment_plan and acceptance to the same frozen plan, reviewer act, governing policy, subject/revision/full ordered pins and complete original required-method set. Method-set readback is from that original agreed record, never a caller list or today's registry. required_method_definition/revision must be an exact approved member under that original codec and source. A display method name or method on another plan/revision supplies no membership.

agreed_required_methods is a required collection property even when empty. Verified empty original set means zero required duties; missing/partial/unreadable set remains unknown and cannot admit a method. membership_evidence identifies the exact original member and readback cut. Preserve order and member identities; a repeated display alias cannot create another logical method. Unsupported owner codec or missing original agreement/outbox/member evidence blocks only the affected admission/interpretation.

original_handoff resolves the real original M70 request committed with that agreement, its stable lookup and exact plan/method/subject/governing-policy/source-authority terms. This normalized profile does not add fields to that producer artifact or claim its new M68 adapter is already published. source_admission_compare is mandatory for a fresh T34 admission: verify the same actual protected current plan version and absence of its pending-retirement fence in the governing M70 admission compare. A route unable to participate in that compare supplies no fresh admission. Historical reads and settlement retain that original admission cut and do not demand a currently unfenced or still-current old plan.

## Sole cardinality key

The logical unique scope is exactly:
(plan issuer-qualified identity, original plan revision,
 original agreement-record issuer-qualified identity, agreement-record revision,
 required-method-definition issuer-qualified identity, required-method-definition revision).

Compare the owning logical identities/revisions through their qualified codecs, not a caller-selected hash, raw JSON serialization, event wrapper or display alias. E281 original event/outbox and frozen subject pins authenticate that key; they do not add dimensions to it. Request key, requester, original-request wrapper identity, deadline, registration choice, outer event ID, additional unverified subject fields and current registry version cannot widen the scope.

M68 compares and persists both the ordinary original request-key entry and this agreed-method scope reservation with one duty/admission/clock record under the same protected admission boundary. This is an atomic unique-scope compare/reserve, not a preflight read followed by an independent insert. scope_reservation retains the exact tuple, original agreement/E281/outbox/member/subject terms, canonical original request owner/key, one admitted duty/instance/revision and source admission cut. It remains reserved after terminal settlement and is never released by replay, deadline, waiver or grant change.

Two concurrent differently keyed requests for one scope can therefore produce at most one admitted duty. Exact original replay returns that duty's original admission or settlement. A different request key or wrapper cannot create a second duty: return the original reference only under qualified scoped read authority; otherwise retain a named scope conflict. Changed requester, deadline, source request, subject pins or any other immutable terms conflict rather than overwrite or reauthorize the existing record. An alias/collision response is not admission for the alias, and never changes the canonical original request identity or creates an E274/dispatch/clock.

The same request key with changed plan/agreement/method is a request conflict even when the proposed scope is unused. A genuinely new original owning agreement/revision creates a distinct scope only after its actual source, membership, current independent admission authority and M70 current-plan/fence compare qualify. A new outer E281 identity for the same agreement record is neither a new agreement nor permission: it must join the original outbox or refuse. New scopes preserve old duty/custody/history and cannot override, settle or credit an old agreement.

## Governing profile, readback and settlement

The actual authenticated original source/purpose and duty/task definition select this profile whenever they identify an M70 agreed-method duty. one_shot_scope_profile_current proves that governing definition and source before m70_method_scope_required can be true or false. A caller cannot omit the capture, choose generic/M74 admission, supply a false required flag or downgrade the profile. Unknown source/profile has no qualified non-M70 alternative. A real non-M70 duty uses its own independently qualified existing scope profile.

m70_method_scope_current proves complete original capture and membership, immutable canonical terms and exact scope reservation at the applicable operation cut. New admission also performs the atomic reservation/current-authority/source-plan compare. An original read resolves the reservation and canonical request/duty; exact replay never renews a grant. Outcome, start/end, cancellation, acceptance and terminal settlement retain that same original scope/admission/instance, with actual independent native issuer, source result, receiver/waiver authority and custody. A foreign method, agreement/revision, source subject or alias request cannot settle it.

The agreement-level readback names the original complete required-method set and each method's existing reservation, admission/settlement or named pending/unqualified request through its cut. It cannot claim all-required complete from one method or treat unreadable/missing entries as empty. Producer intent remains one request per original required method; the receiver never creates an unrequested duty or grants source credit.

E281 agreement does not authorize M68 admission, assignment, acceptance or waiver. Fresh admission still needs the authenticated requester and independently issued current scope/capability grant plus actual role/task/case and applicable M12/native owner proof. Native historical handling uses original issuer/decision/grant pins and current native permission; it neither erases old receipts after revocation nor grants new workflow work. E274 and E276 remain their actual owning M68/native authorized results. No Quoin request, E281, evidence credit or plan retirement can fabricate either, bypass independent acceptance/custody or invent a waiver. Each admitted method duty is one-shot: no recurrence, successor or deadline rearm.

## Required logical carrier shape

```json
{
  "type": "object",
  "additionalProperties": false,
  "required": [
    "plan",
    "plan_revision",
    "original_e281",
    "agreement_record",
    "agreement_revision",
    "agreement_outbox",
    "agreed_required_methods",
    "method_set_readback",
    "required_method_definition",
    "required_method_revision",
    "membership_evidence",
    "subject",
    "subject_revision",
    "subject_pins",
    "original_handoff"
  ],
  "properties": {
    "plan": {
      "type": "object"
    },
    "plan_revision": {
      "type": "object"
    },
    "original_e281": {
      "type": "object"
    },
    "agreement_record": {
      "type": "object"
    },
    "agreement_revision": {
      "type": "object"
    },
    "agreement_outbox": {
      "type": "object"
    },
    "agreed_required_methods": {
      "type": "array",
      "items": {
        "type": "object"
      }
    },
    "method_set_readback": {
      "type": "object"
    },
    "required_method_definition": {
      "type": "object"
    },
    "required_method_revision": {
      "type": "object"
    },
    "membership_evidence": {
      "type": "object"
    },
    "subject": {
      "type": "object"
    },
    "subject_revision": {
      "type": "object"
    },
    "subject_pins": {
      "type": "array",
      "items": {
        "type": "object"
      },
      "minItems": 1
    },
    "original_handoff": {
      "type": "object"
    },
    "source_admission_compare": {
      "type": "object"
    },
    "scope_reservation": {
      "type": "object"
    }
  }
}
```

This is only the M68-owned normalized carrier. source_admission_compare is additionally required on fresh admission; scope_reservation is required on admitted/settlement views and occupied-scope reads. An actual no-instance native read instead uses M68-m70-scope-readback and its original-cut/index/retirement proofs, never a fabricated reservation/admission. Missing conditionally required data is unknown and blocks that action. No structural object alone proves source authority or an approved producer codec.

## Terminal retention and minimal native marker

Terminal settlement, expired requests and detail pruning never release the scope reservation. If detailed request/result payload is pruned, retain a native occupied/retired marker with the exact core tuple, canonical original request owner/key, original admitted duty/instance and original admission/owner/terminal references. That authenticated marker is sufficient for occupied-scope protection and authorized original-admission reference readback after the parent retires; it is not a reconstruction of missing payload or full settlement coverage. Dependent full-detail claims remain unknown until their actual source is read. The m70_method_scope reference may resolve that original qualified reservation/marker for such native historical handling, without asserting the marker is the full fresh-admission carrier schema above. Never infer unused scope from absent/expired detail, index gaps or an unreadable marker. Only complete authoritative no-admission coverage at a protected cut can establish that a genuinely unreserved scope is unused.

## Same-boundary retirement/admission exclusion

The final unadmitted scope/request fence is compared and persisted under the SAME authoritative admission-reservation boundary and revision/CAS as both request-key and method-scope admission. Every prepared, queued, deferred or alternate-key admission rechecks that fence when committing; an older positive preflight/current-parent snapshot cannot spend around it. A retirement fence winner excludes all later applications of that original scope, including aliases, and is retained after pruning. If admission or an application-capable reservation won first, no-admission is false: return the original admitted/pending/uncertain owner record and require its owning settlement or final no-application proof. Serialize both outcomes against the same native record; an empty lookup plus current parent fence is insufficient. If an actual route cannot enforce this exclusion for its in-flight claims, no_later_application_proof remains unavailable and the verdict stays pending/unknown. This is an M68 owner requirement, not a claim that the unpublished producer adapter implements it.
