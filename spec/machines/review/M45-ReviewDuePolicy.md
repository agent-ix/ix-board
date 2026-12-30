---
id: M45-ReviewDuePolicy
title: "Versioned review-due policy"
type: value_object
object: value_object
---
# [M45-ReviewDuePolicy] Versioned review-due policy

## Qualification

M45 owns the review-due policy definition. The declared duration is unset and has no default. Only an approved governing policy revision with an explicit finite duration and exact scope can arm a clock. The accepted Board admission records the exact policy revision and its duration or verified unset value. E189 carries the original review request and does not supply a wire duration or deadline. M14 owns the persisted duty and evaluates the original stored deadline. A later policy change cannot implicitly reset the existing round's deadline. Issue a new deadline only under the original owning admission or a separately authorized scoped replacement.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| policy_revision | JsonObject | 1..1 | |
| scope | JsonObject | 1..1 | |
| duration | JsonObject | 0..1 | |
