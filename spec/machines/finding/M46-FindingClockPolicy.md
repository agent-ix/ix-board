---
id: M46-FindingClockPolicy
title: "Finding duty clock policy"
type: value_object
object: value_object
---
# [M46-FindingClockPolicy] Finding duty clock policy

M14 supplies the original clock issuer, domain and duty/clock record for finding_unanswered and finding_verification. M46 binds each durably verified original arm to the exact finding/verification commit and policy revision. Both durations are declared unset, with no default. Exact elapsed duty is projected by M14 as E085; M46 does not subscribe to E085. Only M46-FindingSettled can cancel the matching original clock. StillOpen and read receipts leave original age and deadline intact.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| clock_issuer | String | 1..1 | |
| clock_domain | String | 1..1 | |
| clock_kind | String | 1..1 | |
| policy_revision | String | 1..1 | |
| absolute_deadline | String | 0..1 | |
