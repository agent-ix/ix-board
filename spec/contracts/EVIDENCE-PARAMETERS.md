---
id: EVIDENCE-PARAMETERS
title: "Evidence policy parameters and code-readiness gates"
type: value_object
object: value_object
---
# Evidence policy parameters and code-readiness gates

Normative repository declarations consume the current decision register read on2026-12-30. D082/D083/D110 are coordinator-adopted provisional decisions, subject to explicit owner override. D102/D105 deliberately leave values unset until before the code ticket; these declarations complete the SPEC parameter requirement. The knowledge base is not runtime configuration.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| parameter_key | JsonObject | 1..1 | |
| owner_role | String | 0..1 | |
| owner_authority_binding | JsonObject | 1..1 | |
| subject_revision | String | 1..1 | |
| value_state | String | 1..1 | |
| value | JsonObject | 0..1 | |
| policy_revision | String | 1..1 | |
| authority_reference | JsonObject | 1..1 | |

value_state is unset or configured. Unset has no value, never zero or an implicit default. Configured carries the declared unit/domain, exact owner authority and immutable policy revision. An override must identify the superseded policy and applicable scope; ambiguous or stale authority remains unknown. Future code tickets for a dependent operation require configured values, while SPEC acceptance may use the expressly declared unset D102/D105 parameters. Runtime cannot activate a dependent timer/decision from an unset value.

## Adopted quota and missed-duty policies

owner_role is a display/profile alias. owner_authority_binding resolves EVIDENCE-AUTHORITY and the actual independently declared owner/capability at the policy revision; a new approved role with that scope can satisfy the same requirement. Assignment-driven policy work resolves the real M12 binding; an autonomous owner needs positive owning no-assignment proof. A role title cannot change a reserve, freshness, measurement or duty policy. Original policy decisions retain their original issuer/cut under native record handling; a later revoked grant does not erase history or authorize a new policy change.

| Decision | Scope | Normative value and authority | Override and safe boundary |
|---|---|---|---|
| D082 | Real shared production credential; background quota reservation | Existing Relay Redis provides atomic reservations keyed by exact quota identity, dimension and reset generation, in addition to local run accounting | Owner may override; unavailable shared reservation defers background. Operator work retains the server-evidence path and common reserve/backoff guards. Unrelated credential pools are never combined |
| D083 | Initial request reserve policy at the T1 measured request pool | Common reserve250 requests; additional operator reserve500 requests; positive server-evidence horizon60s bounded by verified provider reset | Coordinator provisional adoption2026-12-30; owner may override. Background floor750, operator floor250. Other dimensions use their declared configured policy; never reinterpret request counts as complexity quantities |
| D110 | Wake30-minute and triage2-hour missed instances | Lapse provisionally; triage may explicitly carry in a revisioned declaration | Owner may override. Lapse needs its exact captured policy and a newer due instance; it never proves completion or removes recurrence. No implicit carry |

Current implementation formulas in EVIDENCE-OPERATIONS remain source evidence, separate from the new provisional policy. Provider evidence, existing configured fallback allocation, backoff and reserve quantities must retain their actual units and reset generations. Provisional adoption is not permission to invent custody or fresh provider capacity.

## D102 per-series freshness declaration

Every exact series reference and revision registered by M64 has its own parameter key `(series_ref, series_revision, freshness_limit)`, including each producer's capacity, saturation, quota, forecast-input and status series. This is a total keyed register, not one common freshness value for a family. The producer's series declaration supplies the actual series identity, labels and scope; new series require their own row before code readiness.

| Parameter | Owner | Unit/domain | Value state | Required action |
|---|---|---|---|---|
| freshness_limit for each exact registered series | Named series producer/owner in M64; owner may set it | Positive duration and the qualified collection-clock domain | unset | Set the exact per-series value and revision before its code ticket; no guessed default |

Unset freshness prevents that series becoming decision-current and prevents arming E262 from a guessed duration. It does not erase historical records or hold unrelated series, local SPEC authoring or the complete declaration itself. Transport freshness from an existing exporter is not automatically this decision-readable-series limit.

## D105 per-measure coverage and window declaration

Each exact measure reference/revision used by an intervention has parameter keys `(measure_ref, policy_revision, minimum_samples)` and `(measure_ref, policy_revision, measurement_window)`. The declared measure determines population, sample identity and any duration-based coverage predicate; counts do not substitute for duration, and neither is inferred from an exporter polling period.

| Parameter | Owner | Unit/domain | Value state | Required action |
|---|---|---|---|---|
| minimum_samples / declared coverage predicate for each exact measure | Owner/measure owner; captured by M66 assessment owner | Count of unique qualified samples and the measure's explicitly declared coverage units | unset | Set the exact measure policy before the code ticket |
| measurement_window for each exact measure | Owner/measure owner; Board analysis owns its bound timer | Positive bounded duration in the declared qualified comparison-clock domain | unset | Set the exact measure policy before the code ticket |

M66 still requires sealed pre-application baseline, exact population/measure, post-application qualified intervals, unique samples and gap-safe coverage. An unset policy supplies neither application/window expiry nor Helped/DidNotHelp eligibility. Once configured, Inconclusive/Withdrawn remain the legal exits when the declared evidence is inadequate; no configured policy alone proves an outcome.

## M57 job parameter declaration

Every exact job and schedule revision in M57's Board register owns a declaration row containing schedule, deadline, claim-start bound, execution bound, explicit retry limit and receipt-kind/schema reference. Existing source schedules and command budgets are recorded in EVIDENCE-OPERATIONS; a schedule interval or child command budget is not automatically a claim lifetime or supervisor execution bound.

| Field | Owner | Value state where no verified source exists | Required action and safe boundary |
|---|---|---|---|
| deadline_seconds | Job owner named by the exact M57 register row | unset | Owner sets positive bound before dependent code/job activation; no timer armed from missing value |
| claim_start_bound_seconds | Same job owner; M57 owns clock | unset | Declare positive startup/claim bound; silence is not worker termination |
| execution_bound_seconds | Same job owner; supervisor supplies custody evidence | unset | Declare positive execution bound; expiry alone cannot release a still-running worker |
| retries | Same job owner | unset | Set explicit nonnegative retry limit; absence is not zero or unlimited |
| completion_receipt_kind / schema reference | Job owner and actual receipt producer | unset where the named source receipt lacks an exact schema | Name the immutable service-specific receipt contract; command exit alone is not substituted |

This record declares the fields and accountable owners. Actual unsupported numeric or receipt values are owner inputs; it authorizes no implementation, fixture, service installation or activation. M57 refuses only the unbound job declaration. Other registered jobs and independent evidence remain separately usable.
