---
id: M47-MergeGuardEvidence
title: "Exact merge guard evidence"
type: value_object
object: value_object
---
# [M47-MergeGuardEvidence] Exact merge guard evidence

Each GateT assertion uses this one definition of a qualified merge evidence cut. The cut binds the immutable candidate, repository/PR/head, target, case/design revision and applicable tested group to independently retrieved, authenticated owner records. Each member of `source_record` identifies its owner, original record identity, source revision and qualified currentness fence; `source_authority` identifies the issuer and authority for that member. `scope_revision` identifies this immutable decision cut, not a substitute for the member revisions. Missing, unreadable, stale or mismatched scope, applicability, authority, revision or fence is unknown or false and holds with the named member and owner; it cannot authorize a fresh provider call.

M04 supplies exact blockers and holds; M12 exact Assignment/capability/epoch; Runtime M27 current actor generation and grants, including required reviewer-use authority; M31 original intent, lease, provider attempt key and full custody; M43 exact PR or full immutable Batch review subject and per-member/head dispositions; M44 exact tested group; M45 exact applicable Resolved independent assessment or approved delta with its original record and reviewer independence from author and lead; M46 current dispositions for every applicable blocking finding; M36 original successful policy-required test results and outputs; Quoin M70 the exact agreed plan, required methods and accepted evidence; dev-team M76 original applicable passing qualification. The cut also retains the governing policy revision, current declared merge capability, GitHub target/head/mergeability readback, usable expiry, approved provider boundary and M31 proof of no unresolved competing same-PR effect. M36 qualification follows the same successful-original-result rule as M06 `G06-tests`, including exact request/source/operation and applicable placement/attempt, head and prescribed environment. M35's record of a terminal result alone supplies no passing credit.

The complete required method set is derived independently from the governing policy and exact M70 agreed plan revisions, including the method definitions/revisions and their applicability. It is never derived from submitted passing methods, generic E282/E283, completed duties or receipt presence. Every required member has original M70-accepted evidence for the same subject/head and exact method definition/revision. An empty set qualifies only with an independently verified policy/plan decision that requires none. Unknown applicability, a missing member, withdrawn acceptance or changed method/plan scope holds. A matching authoritative Failed M76 qualification denies fresh use; a duty receipt or Inconclusive result grants no passing credit.

At E198 authorization, retain this immutable qualified cut with the original M47 decision. At E199 admission and M31 T10's first pre-call compare-and-claim, independently resolve that exact cut through the protected owner records and compare its revisions/fences with current qualified owner readbacks. E198 alone cannot preserve stale authority. A changed cut requires a separately qualified current M47 decision for the same still-unused original intent; it cannot silently rewrite the old decision or allocate another attempt. If the owner interface cannot establish currentness at the protected comparison, hold as unknown with zero fresh calls.

`M47-ConditionalMergeEffect.qualified_guard_snapshot` resolves this exact protected E199 decision and cut. Its owner-record join through M31's admission and claim is defined in [M31 protected operating records](../protected-effect/machine_m31.md). Truthful authenticated readbacks and serialization of relevant owner invalidation with that comparison are explicit enabling obligations; this value object asserts no distributed transaction or installed-provider qualification. After a claim may have dispatched, later invalidation preserves original intent, attempt, spend receipt and uncertain custody, with no retry. A missing dispatch observation, incomplete source readback, raw elapsed timer or generic outcome cannot prove final nonapplication.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject | JsonObject | 1..1 | |
| scope_revision | String | 1..1 | Immutable qualified decision-cut identity; every member retains its own source revision. |
| source_authority | JsonObject | 1..1 | Attributed owner and authenticated issuer/grant for every required member. |
| source_record | JsonObject | 1..1 | Resolvable original owner identities, revisions/fences and exact scope, including the independently derived complete required method set. |
| qualification | String | 1..1 | |
| verdict | String | 1..1 | |
