---
id: M43-BatchReviewSubject
title: "M43 frozen batch review subject"
type: value_object
object: value_object
---
# [M43-BatchReviewSubject] M43 frozen batch review subject

The Board delivery controller stores this immutable record for one M43 batch review governed by D-001. [E189](https://github.com/agent-ix/dev-team/blob/b502f71fe0ca1480870149812fbf4231b72cb0d3/spec/events/E189.md) resolves its `subject` and original authority evidence to this exact record. M43 and M45 both verify the whole frozen ordered set. The scalar E189 head equals the commit of the recorded anchor member.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| batch | JsonObject | 1..1 | |
| membership_revision | JsonObject | 1..1 | |
| member_heads | JsonObject | 1..* ordered | |
| anchor_member | JsonObject | 1..1 | |
| verification_receipt | JsonObject | 1..1 | |
| freeze_receipt | JsonObject | 1..1 | |

Each `member_heads` entry pins the exact case and case revision, repository, pull request or declared candidate and Git commit. It identifies one original member in the scope and order frozen by `membership_revision`. The complete set has exactly one entry for each member and no foreign, duplicated, or missing member. The field uses the existing owner codecs for these references.

`anchor_member` identifies the unique member whose commit is copied to the wire field. The original M43 verification receipt proves the required verified coverage of the same set. The freeze receipt binds the captured subject to the protected Board membership revision and exact E189 request authority. Sealing uses the current approved evidence and a subsequent changed head or membership does not rewrite this record. A changed scope requires a new exact review binding and preserves previously accepted per-member findings attributed to their original heads. An inaccessible or foreign member, unavailable freeze receipt, missing verification, or mismatch with the anchor holds the affected decision.

A review assessment and every actionable finding keep the exact case and frozen member head. Any authorized correction-delta evidence names the original finding and precisely which current member it qualifies. A single member's head or finding cannot satisfy other members.
