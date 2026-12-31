---
id: EVIDENCE-EVENTS
title: "Evidence and measurement event payloads"
type: event
object: event
relationships:
  - type: uses_envelope
    target: ix://agent-ix/dev-team/factory-event-envelope
---
# Evidence and measurement event payloads

Board producer/consumer payload projection register for M50–M57, M63/M64/M66/M68. Canonical event identity, owner, logical fields and version follow merged [FR-1546](ix://agent-ix/dev-team/FR-1546) at d17b591747af216e08640e344bb2626105a05607. The common contract/envelope are approved at aba3ce767b18eb268c1bbbb18876d9297d0da7a9. The expanded fields below are local decoded representations; they are not second canonical declarations of shared kinds. Exact issuer/consumer, reference-alias, nested-value and timestamp codecs still require owner qualification before dependent moves. Runtime event identity remains the original issuer-qualified event identity. An unknown or incompatible codec/version is refused.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| occurred_at | Timestamp | 0..1 | |
| observed_at | Timestamp | 1..1 | |
| catalogue_kind | String | 1..1 | |
| payload | JsonObject | 1..1 | |

## Invariants

An exact catalogue kind selects exactly the corresponding payload below. Event timestamps and issuer-qualified references are immutable. occurred_at conditionally projects only the original producer occurrence, never observed_at or reception time. The separate observed_at preserves the original envelope observation. An unknown occurrence retains its original declared envelope representation and cannot establish duration; unsupported/undeclared unknown or an unresolved source projection is held/unqualified. No missing occurrence is filled from reception time. A numeric zero requires evidence; it is never substituted for missing capacity/sample counts. Optional means absent is permitted only for the named cases below.

## Local decoded payload variants

The tables in this section define E###-board-codec local representations, not canonical event payloads. Canonical root branches and E### schema definitions below use the exact FR-1546 logical fields; E###-board-codec definitions and BoardDecodedView are separate local decoder outputs. See [EVIDENCE-INTERFACES](ix://agent-ix/ix-board/EVIDENCE-INTERFACES). All String references are exact issuer-qualified keys, not display names; Integer revisions/counts/costs are nonnegative. Coverage objects contain status Complete or Partial and a gaps array of source/key/cause references; Complete requires an empty gaps list and verified enumeration. Structured prediction/figures/samples/actual_outcomes preserve their owning FR-089/FR-091/FR-095 typed contracts and are not authority-bearing opaque prose. Before enabling an adapter, its provider variant must be qualified against that installed contract; unknown nested shape blocks dependent interpretation.

Caller class is operator or background, derived from the parsed command and scheduler context. Purpose is Observation, Repair, Verification or Mutation. Lookup outcome is absent, fresh, expired, dirty or invalid. Quota dimensions are the exact configured provider dimensions; no unknown dimension is admitted. Settlement kind is actual or uncertain_full_estimate. Failure category is undeclared, deadline, gap, authentication, permission, transport, decode, cancelled, store or policy. Deferral reason is command_limit, cache_only, claim_wait, policy, backoff, queue_held or host_unavailable. E242 outcome is published or older. E247 result is succeeded, failed or cancelled; succeeded requires the declared immutable receipt, all others require a cause. E441 outcome is published, released, expired, superseded or wait_bound. E270 verdict is helped, did_not_help, inconclusive or withdrawn. E484 certainty is certain or uncertain. E493 state is entered or left. E494 outcome is done, done_late or lapsed.

E243 exactly one of interval_seconds or nonempty clock_times is required; clock_times additionally requires fixed_offset. Every bound is positive and supplied by the declared owner, retries is explicit, and backfill defaults only to the coordinator-approved false (D087). An unsupplied bound refuses declaration. E462 may release a claimed run on expiry, but a Running run requires worker_proven_gone true and a supervisor_receipt. In E480-board-codec only, missing local finish_at may describe an unqualified cancelled item excluded from scoring; canonical E480 still requires actual finished_at evidence and no decoder may fabricate it. An unavailable retry time remains absent and creates no synthetic retry. E231 reset_at is present only with a verified provider reset for that dimension; absence grants no replenishment and cannot arm E236. D110 provisionally declares lapse for wake/triage; triage may explicitly carry in its revisioned declaration, and the owner may override. E495 still requires the captured policy and a newer due instance.

### E222-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source_run | String | 1..1 |  |
| operation | String | 1..1 |  |
| operation_sequence | Integer | 1..1 | min: 0 |
| caller_class | String | 1..1 |  |
| absolute_deadline | Timestamp | 1..1 |  |
| source_budget | Integer | 1..1 | min: 0 |
| purpose | String | 1..1 |  |

| deadline_instance | JsonObject | 1..1 |  |

### E223-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| cache_key | String | 1..1 |  |
| coverage | JsonObject | 0..1 |  |
| collected_at | Timestamp | 0..1 |  |
| freshness_seconds | Integer | 0..1 | min: 0 |
| generation | Integer | 0..1 | min: 0 |
| lookup_outcome | String | 1..1 |  |

| invalid_reason | String | 0..1 | |

absent forbids cached observation metadata; fresh/expired/dirty require actual metadata; invalid requires invalid_reason and cannot imply current evidence. occurred_at is the original lookup-completed occurrence when its qualified projection exists; observed_at is separate original observation time, and collected_at is the cached observation's own collection time.

### E224-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source_run | String | 1..1 |  |
| reservation | String | 1..1 |  |
| page | Integer | 1..1 | min: 0 |
| dispatch_at | Timestamp | 1..1 |  |

### E225-board-codec

Catalogue binding:  ·  E225 `continuation`  ·  Required for a nonfinal page. The adapter declares whether a complete page is final.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source_run | String | 1..1 |  |
| reservation | String | 1..1 |  |
| page_key | String | 1..1 |  |
| provider_revision | String | 1..1 |  |
| actual_cost | Integer | 1..1 | min: 0 |
| continuation | String | 0..1 |  |

### E226-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| subject_key | String | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| validation_evidence | String | 1..1 |  |
| generation | Integer | 1..1 | min: 0 |

### E227-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| projection | String | 1..1 |  |
| generation | Integer | 1..1 | min: 0 |
| collected_at | Timestamp | 1..1 |  |

### E228-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| operation | String | 1..1 |  |
| failure_category | String | 1..1 |  |
| affected_keys | String | 0..* |  |
| source_run | String | 1..1 |  |
| response_received | Boolean | 1..1 |  |

### E229-board-codec

Catalogue binding:  ·  E229, E233, E460 `retry_at`  ·  Present when the owner has established the next permitted scheduled retry. An indefinite hold carries its reason.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| operation | String | 1..1 |  |
| reason | String | 1..1 |  |
| retry_at | Timestamp | 0..1 |  |
| source_run | String | 1..1 |  |

### E230-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| entity | String | 1..1 |  |
| previous_generation | Integer | 1..1 | min: 0 |
| current_generation | Integer | 1..1 | min: 0 |
| effect_intent | String | 1..1 |  |

### E231-board-codec

Catalogue binding:  ·  E231 `reset_at`  ·  Present for a quota dimension with a verified provider reset. No reset time grants replenishment.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| quota_pool | String | 1..1 |  |
| dimension | String | 1..1 |  |
| capacity | Integer | 1..1 | min: 0 |
| remaining | Integer | 1..1 | min: 0 |
| reset_at | Timestamp | 0..1 |  |
| reset_generation | String | 1..1 |  |
| response_at | Timestamp | 1..1 |  |

### E232-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| quota_pool | String | 1..1 |  |
| dimension | String | 1..1 |  |
| reservation | String | 1..1 |  |
| source_run | String | 1..1 |  |
| request_key | String | 1..1 |  |
| estimated_cost | Integer | 1..1 | min: 0 |
| reset_generation | String | 1..1 |  |
| policy_revision | String | 1..1 |  |

### E233-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| quota_pool | String | 1..1 |  |
| caller_class | String | 1..1 |  |
| hold_reason | String | 1..1 |  |
| retry_at | Timestamp | 0..1 |  |
| policy_revision | String | 0..1 |  |

### E234-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| reservation | String | 1..1 |  |
| actual_cost | Integer | 1..1 | min: 0 |
| settlement_kind | String | 1..1 |  |
| provider_evidence | String | 0..1 |  |
| reset_generation | String | 1..1 |  |

### E235-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| quota_pool | String | 1..1 |  |
| limit_type | String | 1..1 |  |
| reset_at | Timestamp | 1..1 |  |
| reset_generation | String | 1..1 |  |
| provider_evidence | String | 1..1 |  |

### E236-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| quota_pool | String | 1..1 |  |
| previous_window | String | 1..1 |  |
| current_window | String | 1..1 |  |
| reset_at | Timestamp | 1..1 |  |

### E237-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| stream | String | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| watermark | String | 1..1 |  |
| checkpoint_revision | Integer | 1..1 | min: 0 |

### E238-board-codec

Catalogue binding:  ·  Source gap, resumed and conflict  ·  E238, E239 and E003  ·  A guessed cursor or expired cache does not manufacture source coverage.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| stream | String | 1..1 |  |
| missing_from | String | 1..1 |  |
| missing_to | String | 1..1 |  |
| consequence | String | 1..1 |  |
| cause | String | 1..1 |  |

### E239-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| stream | String | 1..1 |  |
| repaired_coverage | JsonObject | 1..1 |  |
| watermark | String | 1..1 |  |

### E240-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| appended_event | String | 1..1 |  |
| sequence | Integer | 1..1 | min: 0 |
| model_revision | String | 1..1 |  |
| source_stream | String | 1..1 |  |

### E241-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| interval_from | String | 1..1 |  |
| interval_to | String | 1..1 |  |
| projection | String | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| model_revision | String | 1..1 |  |
| known_at | Timestamp | 1..1 |  |

### E242-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| observation | String | 1..1 |  |
| source_run | String | 1..1 |  |
| outcome | String | 1..1 |  |
| evidence_cut | Timestamp | 1..1 |  |
| current_pointer_revision | Integer | 1..1 | min: 0 |

### E243-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| owner_role | String | 0..1 |  |
| host_set | String | 0..* |  |
| schedule_revision | Integer | 1..1 | min: 0 |
| interval_seconds | Integer | 0..1 | min: 0 |
| clock_times | String | 0..* |  |
| fixed_offset | String | 0..1 |  |
| deadline_seconds | Integer | 1..1 | min: 0 |
| execution_bound_seconds | Integer | 1..1 | min: 0 |
| claim_start_bound_seconds | Integer | 1..1 | min: 0 |
| receipt_kind | String | 1..1 |  |
| retries | Integer | 1..1 | min: 0 |
| backfill | Boolean | 1..1 |  |

### E244-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| due_at | Timestamp | 1..1 |  |
| period | String | 1..1 |  |
| schedule_revision | Integer | 1..1 | min: 0 |

### E245-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| source_run | String | 1..1 |  |
| period | String | 1..1 |  |
| claim | String | 1..1 |  |
| claim_generation | Integer | 1..1 | min: 0 |
| expires_at | Timestamp | 1..1 |  |

### E246-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source_run | String | 1..1 |  |
| service | String | 1..1 |  |
| execution_identity | String | 1..1 |  |
| claim | String | 1..1 |  |
| claim_generation | Integer | 1..1 | min: 0 |

### E247-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source_run | String | 1..1 |  |
| result | String | 1..1 |  |
| receipt | String | 0..1 |  |
| claim | String | 1..1 |  |
| claim_generation | Integer | 1..1 | min: 0 |
| failure_category | String | 0..1 |  |

### E248-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| period | String | 1..1 |  |
| deadline | Timestamp | 1..1 |  |
| missing_receipt | String | 1..1 |  |

### E257-board-codec

Catalogue binding:  ·  Forecast issuance/outcomes, intervention and rounds  ·  E257–E259, E267–E270 and E271–E273  ·  A forecast result is not an access or execution grant. Retain forecast/population and observed period.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| forecast | String | 1..1 |  |
| forecast_kind | String | 1..1 |  |
| plan_revision | Integer | 0..1 | min: 0 |
| population | String | 0..* |  |
| horizon_at | Timestamp | 1..1 |  |
| prediction | JsonObject | 1..1 |  |
| baseline | String | 1..1 |  |

### E258-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| forecast | String | 1..1 |  |
| actual_outcomes | JsonObject | 1..1 |  |
| coverage | JsonObject | 1..1 |  |

### E259-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| forecast | String | 1..1 |  |
| invalidating_evidence | String | 1..1 |  |
| reason | String | 1..1 |  |

### E260-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| samples | JsonObject | 1..1 |  |
| collected_at | Timestamp | 1..1 |  |
| coverage | JsonObject | 1..1 |  |

### E261-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| publication_attempt | String | 1..1 |  |
| publication_receipt | String | 1..1 |  |
| collected_at | Timestamp | 1..1 |  |
| coverage | JsonObject | 1..1 |  |

| target | String | 1..1 |  |
| sealed_revision | Integer | 1..1 | min: 0 |
| sealed_cut | Timestamp | 1..1 |  |
| sample_set_reference | String | 1..1 |  |
| expires_at | Timestamp | 1..1 |  |
| current | Boolean | 1..1 |  |

### E262-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| previous_time | Timestamp | 1..1 |  |
| freshness_seconds | Integer | 1..1 | min: 0 |
| policy_revision | String | 1..1 |  |

### E267-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intervention | String | 1..1 |  |
| hypothesis | String | 1..1 |  |
| measure | String | 1..1 |  |
| scope | String | 1..1 |  |
| expected_direction | String | 1..1 |  |
| expected_size | String | 1..1 |  |
| baseline_reference | String | 1..1 |  |

### E268-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intervention | String | 1..1 |  |
| applied_at | Timestamp | 1..1 |  |
| expected_effect | String | 1..1 |  |
| baseline | String | 1..1 |  |
| policy_revision | String | 1..1 |  |
| window_end | Timestamp | 1..1 |  |
| minimum_samples | Integer | 1..1 | min: 0 |

### E269-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intervention | String | 1..1 |  |
| before_evidence | String | 1..1 |  |
| after_evidence | String | 1..1 |  |
| sample_coverage | JsonObject | 1..1 |  |
| measurement_round | String | 1..1 |  |

| baseline_interval | JsonObject | 1..1 |  |
| after_interval | JsonObject | 1..1 |  |
| sample_keys | String | 0..* |  |
| applied_at | Timestamp | 1..1 |  |
| policy_revision | String | 1..1 |  |

### E270-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intervention | String | 1..1 |  |
| verdict | String | 1..1 |  |
| figures | JsonObject | 1..1 |  |
| reason | String | 0..1 |  |
| policy_revision | String | 1..1 |  |

### E271-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assessment | String | 1..1 |  |
| scope | String | 1..1 |  |
| period | String | 1..1 |  |
| duty_instance | String | 0..1 |  |

### E272-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assessment | String | 1..1 |  |
| evidence | String | 0..* |  |
| findings | String | 0..* |  |
| duty_instance | String | 0..1 |  |

### E273-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assessment | String | 1..1 |  |
| result | String | 1..1 |  |
| action_references | String | 0..* |  |
| duty_instance | String | 0..1 |  |

### E274-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| role | String | 0..1 |  |
| due_at | Timestamp | 1..1 |  |
| bound_session | String | 0..1 |  |
| assignment_epoch | Integer | 0..1 | min: 0 |

### E275-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| artifact | String | 1..1 |  |
| acceptance | String | 1..1 |  |
| receiver_authority | String | 1..1 |  |

### E276-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| reason | String | 1..1 |  |
| decision_receipt | String | 1..1 |  |

### E440-board-codec

Catalogue binding:  ·  [5.7-evidence-and-processing](machines/5.7-evidence-and-processing.md)  ·  8  ·  E440–E447, each retained provisionally with the row-specific reconciliation above.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| cache_key | String | 1..1 |  |
| owner_run | String | 1..1 |  |
| generation | Integer | 1..1 | min: 0 |
| claim | String | 1..1 |  |
| claim_expires_at | Timestamp | 1..1 |  |

### E441-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| cache_key | String | 1..1 |  |
| claim | String | 1..1 |  |
| generation | Integer | 1..1 | min: 0 |
| outcome | String | 1..1 |  |

### E442-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| reservation | String | 1..1 |  |
| source_run | String | 1..1 |  |
| returned_cost | Integer | 1..1 | min: 0 |
| reset_generation | String | 1..1 |  |

### E443-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| stream | String | 1..1 |  |
| canonical_scope | String | 1..1 |  |
| cause | String | 1..1 |  |
| previous_watermark | String | 0..1 |  |

### E444-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| source | String | 1..1 |  |
| raw_kind | String | 1..1 |  |
| raw_record_reference | String | 1..1 |  |
| cause | String | 1..1 |  |
| divergence | String | 1..1 |  |

### E445-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| interval_from | String | 1..1 |  |
| interval_to | String | 1..1 |  |
| pinned_model_revision | String | 1..1 |  |
| purpose | String | 1..1 |  |
| known_at | Timestamp | 1..1 |  |

### E446-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| observation | String | 1..1 |  |
| requesters | String | 0..* |  |
| evidence_cut | Timestamp | 1..1 |  |

### E447-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| observation | String | 1..1 |  |
| cause | String | 1..1 |  |
| collected_evidence | String | 0..* |  |

### E460-board-codec

Catalogue binding:  ·  [5.8-resource-and-host-operation](machines/5.8-resource-and-host-operation.md)  ·  15  ·  E460–E474, each retained provisionally with the row-specific reconciliation above.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| period | String | 1..1 |  |
| reason | String | 1..1 |  |
| retry_at | Timestamp | 0..1 |  |
| schedule_revision | Integer | 1..1 | min: 0 |

### E461-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| enabled | Boolean | 1..1 |  |
| schedule_revision | Integer | 1..1 | min: 0 |
| owner_authority | String | 1..1 |  |

### E462-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| job | String | 1..1 |  |
| source_run | String | 1..1 |  |
| last_evidence | String | 1..1 |  |
| worker_proven_gone | Boolean | 1..1 |  |
| supervisor_receipt | String | 0..1 |  |
| claim_generation | Integer | 1..1 | min: 0 |

### E480-board-codec

Catalogue binding:  ·  [5.9-measurement-and-views](machines/5.9-measurement-and-views.md)  ·  16  ·  E480–E495, each retained provisionally with the row-specific reconciliation above.  ·

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| forecast | String | 1..1 |  |
| item | String | 1..1 |  |
| final_state | String | 1..1 |  |
| finish_at | Timestamp | 0..1 |  |
| process_move_receipt | String | 1..1 |  |

### E481-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| forecast | String | 1..1 |  |
| horizon_at | Timestamp | 1..1 |  |
| unfinished_items | String | 0..* |  |

### E482-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| coverage | JsonObject | 1..1 |  |
| sample_count | Integer | 1..1 | min: 0 |

### E483-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| target | String | 1..1 |  |
| publication_attempt | String | 1..1 |  |
| sealed_revision | Integer | 1..1 | min: 0 |

| sealed_cut | Timestamp | 1..1 |  |
| sample_set_reference | String | 1..1 |  |
| collected_at | Timestamp | 1..1 |  |
| expires_at | Timestamp | 1..1 |  |
| target_revision | String | 1..1 |  |

### E484-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| series | String | 1..1 |  |
| period | String | 1..1 |  |
| publication_attempt | String | 1..1 |  |
| cause | String | 1..1 |  |
| certainty | String | 1..1 |  |

### E488-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intervention | String | 1..1 |  |
| window_start | Timestamp | 1..1 |  |
| window_end | Timestamp | 1..1 |  |
| samples_seen | Integer | 1..1 | min: 0 |
| policy_revision | String | 1..1 |  |

### E491-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| assessment | String | 1..1 |  |
| finding_dispositions | JsonObject | 0..* ordered | |

Canonical E491 semantic rules at dev-team b502f71fe0ca1480870149812fbf4231b72cb0d3: The local finding_dispositions sequence is an order-preserving projection of canonical finding_actions: local index i represents exactly canonical index i and the same assessed finding. Preserve every finding's original issuer-qualified identity and attribution from the immutable assessed finding set. Each finding has exactly one recorded outcome: an action with its owner, or an explicit no-action reason. Do not drop, combine, reorder or reattribute findings. An empty list is valid only when authoritative readback verifies the assessed finding set is empty; absent or incomplete finding coverage is unknown, never empty. The Assessment/FindingAction inner codecs remain owned by the M67 assessment producer; an unresolved inner field/identity codec cannot establish coverage. This event records M67 actions only: it neither publishes a downstream M66 improvement nor accepts, closes, waives or otherwise disposes an M68 obligation. Those owners require their own guarded records.

### E492-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| rejected_artifact | String | 1..1 |  |
| reason | String | 1..1 |  |
| receiver_authority | String | 1..1 |  |

### E493-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| wait | String | 1..1 |  |
| state | String | 1..1 |  |
| resume_authority | String | 1..1 |  |

### E494-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| outcome | String | 1..1 |  |
| evidence | String | 0..* |  |

### E495-board-codec

Binding: Board decoded producer/consumer projection; canonical owner and SemanticId are in the target map below. The owning machine grants only the explicitly declared authority.

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| duty_instance | String | 1..1 |  |
| newer_instance | String | 1..1 |  |
| declaration_revision | Integer | 1..1 | min: 0 |

## Schema

The variant map below is a derived JSON Schema payload library. The Properties tables above declare the types; the normative variant rules above constrain enumerations/conditional requirements. An implementation must enforce both. This schema does not claim to validate shared-envelope or nested neighbor contract internals.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Evidence and measurement payload variants",
  "$defs": {
    "E222": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "run",
        "operation",
        "caller_class",
        "budget"
      ],
      "properties": {
        "run": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "operation": {
          "type": "object",
          "description": "SourceOperation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "caller_class": {
          "type": "object",
          "description": "CallerClass exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "budget": {
          "type": "object",
          "description": "BudgetRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E223": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "key",
        "coverage",
        "freshness",
        "generation"
      ],
      "properties": {
        "key": {
          "type": "object",
          "description": "CacheKey exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "freshness": {
          "type": "object",
          "description": "Freshness exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "generation": {
          "type": "object",
          "description": "ProviderGeneration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E224": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "run",
        "reservation",
        "page"
      ],
      "properties": {
        "run": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reservation": {
          "type": "object",
          "description": "QuotaReservation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "page": {
          "type": "object",
          "description": "PageRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E225": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "page_identity",
        "revision",
        "cost"
      ],
      "properties": {
        "page_identity": {
          "type": "object",
          "description": "PageRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "revision": {
          "type": "object",
          "description": "Revision exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cost": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "continuation": {
          "type": "object",
          "description": "CursorValue exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E226": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "entity",
        "coverage",
        "validation_evidence"
      ],
      "properties": {
        "entity": {
          "type": "object",
          "description": "SourceEntityRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "validation_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E227": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "projection",
        "generation",
        "published_at"
      ],
      "properties": {
        "projection": {
          "type": "object",
          "description": "ProjectionRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "generation": {
          "type": "object",
          "description": "ProviderGeneration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "published_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E228": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "operation",
        "failure_category",
        "affected_keys"
      ],
      "properties": {
        "operation": {
          "type": "object",
          "description": "SourceOperation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "failure_category": {
          "type": "object",
          "description": "SourceFailureKind exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "affected_keys": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "CacheKey exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E229": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "operation",
        "reason"
      ],
      "properties": {
        "operation": {
          "type": "object",
          "description": "SourceOperation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reason": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "retry_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E230": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "entity",
        "previous_generation",
        "current_generation"
      ],
      "properties": {
        "entity": {
          "type": "object",
          "description": "SourceEntityRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "previous_generation": {
          "type": "object",
          "description": "ProviderGeneration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "current_generation": {
          "type": "object",
          "description": "ProviderGeneration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E231": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "pool",
        "dimension",
        "capacity",
        "remaining"
      ],
      "properties": {
        "pool": {
          "type": "object",
          "description": "QuotaPool exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "dimension": {
          "type": "object",
          "description": "QuotaDimension exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "capacity": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "remaining": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reset_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E232": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "pool",
        "dimension",
        "request",
        "cost"
      ],
      "properties": {
        "pool": {
          "type": "object",
          "description": "QuotaPool exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "dimension": {
          "type": "object",
          "description": "QuotaDimension exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "request": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cost": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E233": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "pool",
        "caller",
        "hold_reason"
      ],
      "properties": {
        "pool": {
          "type": "object",
          "description": "QuotaPool exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "caller": {
          "type": "object",
          "description": "CallerClass exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "hold_reason": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "retry_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E234": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "reservation",
        "actual_cost",
        "provider_evidence"
      ],
      "properties": {
        "reservation": {
          "type": "object",
          "description": "QuotaReservation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "actual_cost": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "provider_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E235": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "pool",
        "limit_type",
        "reset_at"
      ],
      "properties": {
        "pool": {
          "type": "object",
          "description": "QuotaPool exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "limit_type": {
          "type": "object",
          "description": "QuotaDimension exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reset_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E236": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "pool",
        "previous_window",
        "current_window",
        "deadline"
      ],
      "properties": {
        "pool": {
          "type": "object",
          "description": "QuotaPool exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "previous_window": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "current_window": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E237": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "coverage",
        "watermark"
      ],
      "properties": {
        "stream": {
          "type": "object",
          "description": "SourceStreamRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "watermark": {
          "type": "object",
          "description": "Watermark exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E238": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "missing_interval",
        "consequence"
      ],
      "properties": {
        "stream": {
          "type": "object",
          "description": "SourceStreamRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "missing_interval": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "consequence": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E239": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "repaired_coverage",
        "watermark"
      ],
      "properties": {
        "stream": {
          "type": "object",
          "description": "SourceStreamRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "repaired_coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "watermark": {
          "type": "object",
          "description": "Watermark exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E240": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "event_identity",
        "sequence",
        "model_revision"
      ],
      "properties": {
        "event_identity": {
          "type": "object",
          "description": "EventRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "sequence": {
          "type": "integer",
          "minimum": 0
        },
        "model_revision": {
          "type": "object",
          "description": "ModelRevision exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E241": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "interval",
        "resulting_projection",
        "coverage"
      ],
      "properties": {
        "interval": {
          "type": "object",
          "description": "ReplayInterval exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "resulting_projection": {
          "type": "object",
          "description": "ProjectionRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E242": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "run",
        "outcome"
      ],
      "properties": {
        "run": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "outcome": {
          "type": "string",
          "enum": [
            "published",
            "older_than_current"
          ]
        }
      }
    },
    "E243": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "owner",
        "schedule",
        "limits"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "owner": {
          "type": "object",
          "description": "Principal exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "schedule": {
          "type": "object",
          "description": "ScheduleRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "limits": {
          "type": "object",
          "description": "PolicyRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E244": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "due_at",
        "period",
        "deadline"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "due_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E245": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "run",
        "claim"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "run": {
          "type": "object",
          "description": "ScheduleRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "claim": {
          "type": "object",
          "description": "ScheduleClaimRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E246": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "run",
        "service",
        "execution_identity"
      ],
      "properties": {
        "run": {
          "type": "object",
          "description": "ScheduleRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "service": {
          "type": "object",
          "description": "ServiceInstance exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "execution_identity": {
          "type": "object",
          "description": "SubjectRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E247": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "run",
        "result",
        "evidence"
      ],
      "properties": {
        "run": {
          "type": "object",
          "description": "ScheduleRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "result": {
          "type": "object",
          "description": "Outcome exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E248": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "deadline",
        "missing_receipt"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "missing_receipt": {
          "type": "object",
          "description": "ProofKind exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E257": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "population",
        "horizon",
        "prediction",
        "baseline"
      ],
      "properties": {
        "population": {
          "type": "object",
          "description": "ScopeRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "horizon": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "prediction": {
          "type": "object",
          "description": "ForecastValue exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "baseline": {
          "type": "object",
          "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E258": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "actual_outcomes"
      ],
      "properties": {
        "forecast": {
          "type": "object",
          "description": "Forecast exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "actual_outcomes": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "ForecastOutcome exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E259": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "invalidating_evidence"
      ],
      "properties": {
        "forecast": {
          "type": "object",
          "description": "Forecast exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "invalidating_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E260": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "samples",
        "sampled_at",
        "coverage"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "samples": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "MeasurementRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "sampled_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E261": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "publication_evidence"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "publication_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E262": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "previous_at",
        "freshness_limit",
        "deadline"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "previous_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "freshness_limit": {
          "type": "object",
          "description": "Duration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E267": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "hypothesis",
        "scope",
        "baseline"
      ],
      "properties": {
        "hypothesis": {
          "type": "object",
          "description": "HypothesisRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "scope": {
          "type": "object",
          "description": "ScopeRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "baseline": {
          "type": "object",
          "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E268": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "applied_at",
        "expected_effect"
      ],
      "properties": {
        "intervention": {
          "type": "object",
          "description": "Improvement exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "applied_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "expected_effect": {
          "type": "object",
          "description": "MeasurementTarget exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E269": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "before_evidence",
        "after_evidence",
        "sample_coverage"
      ],
      "properties": {
        "before_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "after_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "sample_coverage": {
          "type": "object",
          "description": "Coverage exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E270": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "outcome"
      ],
      "properties": {
        "outcome": {
          "type": "string",
          "enum": [
            "helped",
            "did_not_help",
            "inconclusive",
            "withdrawn"
          ]
        }
      }
    },
    "E271": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "scope",
        "period"
      ],
      "properties": {
        "assessment": {
          "type": "object",
          "description": "Assessment exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "scope": {
          "type": "object",
          "description": "ScopeRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E272": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "evidence",
        "findings"
      ],
      "properties": {
        "assessment": {
          "type": "object",
          "description": "Assessment exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "findings": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "Finding exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E273": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "result",
        "action_references"
      ],
      "properties": {
        "assessment": {
          "type": "object",
          "description": "Assessment exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "result": {
          "type": "object",
          "description": "Outcome exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "action_references": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "ActionRecordRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E274": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty",
        "role",
        "due_at"
      ],
      "properties": {
        "duty": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "role": {
          "type": "object",
          "description": "Role exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "due_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E275": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty",
        "artifact",
        "acceptance"
      ],
      "properties": {
        "duty": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "artifact": {
          "type": "object",
          "description": "ArtifactRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "acceptance": {
          "type": "object",
          "description": "DecisionRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E276": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty",
        "reason",
        "authority"
      ],
      "properties": {
        "duty": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reason": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "authority": {
          "type": "object",
          "description": "AuthorityRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E440": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "key",
        "owner_run",
        "generation",
        "claim_expires_at"
      ],
      "properties": {
        "key": {
          "type": "object",
          "description": "CacheKey exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "owner_run": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "generation": {
          "type": "object",
          "description": "ProviderGeneration exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "claim_expires_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E441": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "key",
        "claim",
        "outcome"
      ],
      "properties": {
        "key": {
          "type": "object",
          "description": "CacheKey exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "claim": {
          "type": "object",
          "description": "CacheRefreshClaim exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "outcome": {
          "type": "string",
          "enum": [
            "published",
            "released",
            "expired",
            "superseded",
            "wait_bound_reached"
          ]
        }
      }
    },
    "E442": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "reservation",
        "run",
        "returned_cost",
        "deadline"
      ],
      "properties": {
        "reservation": {
          "type": "object",
          "description": "QuotaReservation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "run": {
          "type": "object",
          "description": "SourceRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "returned_cost": {
          "type": "object",
          "description": "QuotaQuantity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E443": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "scope",
        "cause"
      ],
      "properties": {
        "stream": {
          "type": "object",
          "description": "SourceStreamRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "scope": {
          "type": "object",
          "description": "ScopeRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cause": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E444": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source",
        "raw_kind",
        "cause"
      ],
      "properties": {
        "source": {
          "type": "object",
          "description": "SourceIdentity exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "raw_kind": {
          "type": "object",
          "description": "EventKind exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cause": {
          "type": "string",
          "enum": [
            "unknown_kind",
            "producer_not_permitted",
            "unknown_model_revision"
          ]
        }
      }
    },
    "E445": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "interval",
        "pinned_model_revision",
        "purpose"
      ],
      "properties": {
        "interval": {
          "type": "object",
          "description": "ReplayInterval exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "pinned_model_revision": {
          "type": "object",
          "description": "ModelRevision exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "purpose": {
          "type": "object",
          "description": "ReplayPurpose exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E446": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observation",
        "requester",
        "joined_callers"
      ],
      "properties": {
        "observation": {
          "type": "object",
          "description": "Observation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "requester": {
          "type": "object",
          "description": "Principal exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "joined_callers": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "Principal exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E447": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observation",
        "cause",
        "collected"
      ],
      "properties": {
        "observation": {
          "type": "object",
          "description": "Observation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cause": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "collected": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E460": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "period",
        "reason"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reason": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "retry_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E461": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "enabled",
        "schedule_revision"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "enabled": {
          "type": "boolean"
        },
        "schedule_revision": {
          "type": "object",
          "description": "Revision exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E462": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "run",
        "last_evidence",
        "worker_proven_gone",
        "deadline"
      ],
      "properties": {
        "job": {
          "type": "object",
          "description": "ScheduledJob exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "run": {
          "type": "object",
          "description": "ScheduleRun exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "last_evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "worker_proven_gone": {
          "type": "object",
          "description": "Truth exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E480": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "item",
        "final_state",
        "finished_at"
      ],
      "properties": {
        "forecast": {
          "type": "object",
          "description": "Forecast exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "item": {
          "type": "object",
          "description": "ForecastItemRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "final_state": {
          "type": "object",
          "description": "StateId exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "finished_at": {
          "type": "object",
          "description": "Instant exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E481": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "horizon",
        "items_not_ended",
        "deadline"
      ],
      "properties": {
        "forecast": {
          "type": "object",
          "description": "Forecast exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "horizon": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "items_not_ended": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "ForecastItemRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E482": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "coverage",
        "sample_count"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "coverage": {
          "type": "string",
          "enum": [
            "complete",
            "partial"
          ]
        },
        "sample_count": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E483": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "target",
        "attempt"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "target": {
          "type": "object",
          "description": "PublicationTarget exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "attempt": {
          "type": "object",
          "description": "AttemptRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E484": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "attempt",
        "cause",
        "certainty"
      ],
      "properties": {
        "series": {
          "type": "object",
          "description": "SeriesRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "period": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "attempt": {
          "type": "object",
          "description": "AttemptRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "cause": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "certainty": {
          "type": "string",
          "enum": [
            "certain",
            "uncertain"
          ]
        }
      }
    },
    "E488": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "window",
        "samples_seen",
        "deadline"
      ],
      "properties": {
        "intervention": {
          "type": "object",
          "description": "Improvement exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "window": {
          "type": "object",
          "description": "TimeWindow exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "samples_seen": {
          "type": "integer",
          "minimum": 0
        },
        "deadline": {
          "type": "object",
          "description": "DeadlineRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E491": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "finding_actions"
      ],
      "properties": {
        "assessment": {
          "type": "object",
          "description": "Assessment exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "finding_actions": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "FindingAction exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E492": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "rejected_artifact",
        "reason"
      ],
      "properties": {
        "duty_instance": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "rejected_artifact": {
          "type": "object",
          "description": "ArtifactRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "reason": {
          "type": "object",
          "description": "Reason exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E493": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "wait_id",
        "action"
      ],
      "properties": {
        "duty_instance": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "wait_id": {
          "type": "object",
          "description": "Wait exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "action": {
          "type": "string",
          "enum": [
            "entered",
            "left"
          ]
        }
      }
    },
    "E494": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "outcome",
        "evidence"
      ],
      "properties": {
        "duty_instance": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "outcome": {
          "type": "string",
          "enum": [
            "done",
            "done_late",
            "lapsed"
          ]
        },
        "evidence": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "EvidenceRef exact catalogue logical value; named owner/provider codec and issuer constraints required."
          }
        }
      }
    },
    "E495": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "replacing_instance"
      ],
      "properties": {
        "duty_instance": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        },
        "replacing_instance": {
          "type": "object",
          "description": "Obligation exact catalogue logical value; named owner/provider codec and issuer constraints required."
        }
      }
    },
    "E222-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source_run",
        "operation",
        "operation_sequence",
        "caller_class",
        "absolute_deadline",
        "source_budget",
        "purpose",
        "deadline_instance"
      ],
      "properties": {
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "operation": {
          "type": "string",
          "minLength": 1
        },
        "operation_sequence": {
          "type": "integer",
          "minimum": 0
        },
        "caller_class": {
          "type": "string",
          "minLength": 1
        },
        "absolute_deadline": {
          "type": "string",
          "format": "date-time"
        },
        "source_budget": {
          "type": "integer",
          "minimum": 0
        },
        "purpose": {
          "type": "string",
          "minLength": 1
        },
        "deadline_instance": {
          "type": "object"
        }
      }
    },
    "E223-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "cache_key",
        "lookup_outcome"
      ],
      "properties": {
        "cache_key": {
          "type": "string",
          "minLength": 1
        },
        "coverage": {
          "type": "object"
        },
        "collected_at": {
          "type": "string",
          "format": "date-time"
        },
        "freshness_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "generation": {
          "type": "integer",
          "minimum": 0
        },
        "lookup_outcome": {
          "type": "string",
          "minLength": 1
        },
        "invalid_reason": {
          "type": "string",
          "minLength": 1
        }
      },
      "allOf": [
        {
          "oneOf": [
            {
              "properties": {
                "lookup_outcome": {
                  "const": "absent"
                }
              },
              "not": {
                "anyOf": [
                  {
                    "required": [
                      "coverage"
                    ]
                  },
                  {
                    "required": [
                      "collected_at"
                    ]
                  },
                  {
                    "required": [
                      "freshness_seconds"
                    ]
                  },
                  {
                    "required": [
                      "generation"
                    ]
                  }
                ]
              }
            },
            {
              "properties": {
                "lookup_outcome": {
                  "enum": [
                    "fresh",
                    "expired",
                    "dirty"
                  ]
                }
              },
              "required": [
                "coverage",
                "collected_at",
                "freshness_seconds",
                "generation"
              ]
            },
            {
              "properties": {
                "lookup_outcome": {
                  "const": "invalid"
                }
              },
              "required": [
                "invalid_reason"
              ]
            }
          ]
        }
      ]
    },
    "E224-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source_run",
        "reservation",
        "page",
        "dispatch_at"
      ],
      "properties": {
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "reservation": {
          "type": "string",
          "minLength": 1
        },
        "page": {
          "type": "integer",
          "minimum": 0
        },
        "dispatch_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E225-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source_run",
        "reservation",
        "page_key",
        "provider_revision",
        "actual_cost"
      ],
      "properties": {
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "reservation": {
          "type": "string",
          "minLength": 1
        },
        "page_key": {
          "type": "string",
          "minLength": 1
        },
        "provider_revision": {
          "type": "string",
          "minLength": 1
        },
        "actual_cost": {
          "type": "integer",
          "minimum": 0
        },
        "continuation": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E226-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "subject_key",
        "coverage",
        "validation_evidence",
        "generation"
      ],
      "properties": {
        "subject_key": {
          "type": "string",
          "minLength": 1
        },
        "coverage": {
          "type": "object"
        },
        "validation_evidence": {
          "type": "string",
          "minLength": 1
        },
        "generation": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E227-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "projection",
        "generation",
        "collected_at"
      ],
      "properties": {
        "projection": {
          "type": "string",
          "minLength": 1
        },
        "generation": {
          "type": "integer",
          "minimum": 0
        },
        "collected_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E228-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "operation",
        "failure_category",
        "affected_keys",
        "source_run",
        "response_received"
      ],
      "properties": {
        "operation": {
          "type": "string",
          "minLength": 1
        },
        "failure_category": {
          "type": "string",
          "minLength": 1
        },
        "affected_keys": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "response_received": {
          "type": "boolean"
        }
      }
    },
    "E229-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "operation",
        "reason",
        "source_run"
      ],
      "properties": {
        "operation": {
          "type": "string",
          "minLength": 1
        },
        "reason": {
          "type": "string",
          "minLength": 1
        },
        "retry_at": {
          "type": "string",
          "format": "date-time"
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E230-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "entity",
        "previous_generation",
        "current_generation",
        "effect_intent"
      ],
      "properties": {
        "entity": {
          "type": "string",
          "minLength": 1
        },
        "previous_generation": {
          "type": "integer",
          "minimum": 0
        },
        "current_generation": {
          "type": "integer",
          "minimum": 0
        },
        "effect_intent": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E231-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "quota_pool",
        "dimension",
        "capacity",
        "remaining",
        "reset_generation",
        "response_at"
      ],
      "properties": {
        "quota_pool": {
          "type": "string",
          "minLength": 1
        },
        "dimension": {
          "type": "string",
          "minLength": 1
        },
        "capacity": {
          "type": "integer",
          "minimum": 0
        },
        "remaining": {
          "type": "integer",
          "minimum": 0
        },
        "reset_at": {
          "type": "string",
          "format": "date-time"
        },
        "reset_generation": {
          "type": "string",
          "minLength": 1
        },
        "response_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E232-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "quota_pool",
        "dimension",
        "reservation",
        "source_run",
        "request_key",
        "estimated_cost",
        "reset_generation",
        "policy_revision"
      ],
      "properties": {
        "quota_pool": {
          "type": "string",
          "minLength": 1
        },
        "dimension": {
          "type": "string",
          "minLength": 1
        },
        "reservation": {
          "type": "string",
          "minLength": 1
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "request_key": {
          "type": "string",
          "minLength": 1
        },
        "estimated_cost": {
          "type": "integer",
          "minimum": 0
        },
        "reset_generation": {
          "type": "string",
          "minLength": 1
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E233-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "quota_pool",
        "caller_class",
        "hold_reason"
      ],
      "properties": {
        "quota_pool": {
          "type": "string",
          "minLength": 1
        },
        "caller_class": {
          "type": "string",
          "minLength": 1
        },
        "hold_reason": {
          "type": "string",
          "minLength": 1
        },
        "retry_at": {
          "type": "string",
          "format": "date-time"
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E234-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "reservation",
        "actual_cost",
        "settlement_kind",
        "reset_generation"
      ],
      "properties": {
        "reservation": {
          "type": "string",
          "minLength": 1
        },
        "actual_cost": {
          "type": "integer",
          "minimum": 0
        },
        "settlement_kind": {
          "type": "string",
          "minLength": 1
        },
        "provider_evidence": {
          "type": "string",
          "minLength": 1
        },
        "reset_generation": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E235-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "quota_pool",
        "limit_type",
        "reset_at",
        "reset_generation",
        "provider_evidence"
      ],
      "properties": {
        "quota_pool": {
          "type": "string",
          "minLength": 1
        },
        "limit_type": {
          "type": "string",
          "minLength": 1
        },
        "reset_at": {
          "type": "string",
          "format": "date-time"
        },
        "reset_generation": {
          "type": "string",
          "minLength": 1
        },
        "provider_evidence": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E236-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "quota_pool",
        "previous_window",
        "current_window",
        "reset_at"
      ],
      "properties": {
        "quota_pool": {
          "type": "string",
          "minLength": 1
        },
        "previous_window": {
          "type": "string",
          "minLength": 1
        },
        "current_window": {
          "type": "string",
          "minLength": 1
        },
        "reset_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E237-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "coverage",
        "watermark",
        "checkpoint_revision"
      ],
      "properties": {
        "stream": {
          "type": "string",
          "minLength": 1
        },
        "coverage": {
          "type": "object"
        },
        "watermark": {
          "type": "string",
          "minLength": 1
        },
        "checkpoint_revision": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E238-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "missing_from",
        "missing_to",
        "consequence",
        "cause"
      ],
      "properties": {
        "stream": {
          "type": "string",
          "minLength": 1
        },
        "missing_from": {
          "type": "string",
          "minLength": 1
        },
        "missing_to": {
          "type": "string",
          "minLength": 1
        },
        "consequence": {
          "type": "string",
          "minLength": 1
        },
        "cause": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E239-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "repaired_coverage",
        "watermark"
      ],
      "properties": {
        "stream": {
          "type": "string",
          "minLength": 1
        },
        "repaired_coverage": {
          "type": "object"
        },
        "watermark": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E240-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "appended_event",
        "sequence",
        "model_revision",
        "source_stream"
      ],
      "properties": {
        "appended_event": {
          "type": "string",
          "minLength": 1
        },
        "sequence": {
          "type": "integer",
          "minimum": 0
        },
        "model_revision": {
          "type": "string",
          "minLength": 1
        },
        "source_stream": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E241-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "interval_from",
        "interval_to",
        "projection",
        "coverage",
        "model_revision",
        "known_at"
      ],
      "properties": {
        "interval_from": {
          "type": "string",
          "minLength": 1
        },
        "interval_to": {
          "type": "string",
          "minLength": 1
        },
        "projection": {
          "type": "string",
          "minLength": 1
        },
        "coverage": {
          "type": "object"
        },
        "model_revision": {
          "type": "string",
          "minLength": 1
        },
        "known_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E242-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observation",
        "source_run",
        "outcome",
        "evidence_cut",
        "current_pointer_revision"
      ],
      "properties": {
        "observation": {
          "type": "string",
          "minLength": 1
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "outcome": {
          "type": "string",
          "minLength": 1
        },
        "evidence_cut": {
          "type": "string",
          "format": "date-time"
        },
        "current_pointer_revision": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E243-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "host_set",
        "schedule_revision",
        "clock_times",
        "deadline_seconds",
        "execution_bound_seconds",
        "claim_start_bound_seconds",
        "receipt_kind",
        "retries",
        "backfill",
        "owner_authority_binding"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "owner_role": {
          "type": "string",
          "minLength": 1
        },
        "host_set": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "schedule_revision": {
          "type": "integer",
          "minimum": 0
        },
        "interval_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "clock_times": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "fixed_offset": {
          "type": "string",
          "minLength": 1
        },
        "deadline_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "execution_bound_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "claim_start_bound_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "receipt_kind": {
          "type": "string",
          "minLength": 1
        },
        "retries": {
          "type": "integer",
          "minimum": 0
        },
        "backfill": {
          "type": "boolean"
        },
        "owner_authority_binding": {
          "type": "object",
          "description": "Qualified EVIDENCE-AUTHORITY reference resolving the original Principal and exact declared owner/grant; no nested wire format is invented."
        }
      }
    },
    "E244-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "due_at",
        "period",
        "schedule_revision"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "due_at": {
          "type": "string",
          "format": "date-time"
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "schedule_revision": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E245-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "source_run",
        "period",
        "claim",
        "claim_generation",
        "expires_at"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "claim": {
          "type": "string",
          "minLength": 1
        },
        "claim_generation": {
          "type": "integer",
          "minimum": 0
        },
        "expires_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E246-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source_run",
        "service",
        "execution_identity",
        "claim",
        "claim_generation"
      ],
      "properties": {
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "service": {
          "type": "string",
          "minLength": 1
        },
        "execution_identity": {
          "type": "string",
          "minLength": 1
        },
        "claim": {
          "type": "string",
          "minLength": 1
        },
        "claim_generation": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E247-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source_run",
        "result",
        "claim",
        "claim_generation"
      ],
      "properties": {
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "result": {
          "type": "string",
          "minLength": 1
        },
        "receipt": {
          "type": "string",
          "minLength": 1
        },
        "claim": {
          "type": "string",
          "minLength": 1
        },
        "claim_generation": {
          "type": "integer",
          "minimum": 0
        },
        "failure_category": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E248-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "period",
        "deadline",
        "missing_receipt"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "deadline": {
          "type": "string",
          "format": "date-time"
        },
        "missing_receipt": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E257-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "forecast_kind",
        "population",
        "horizon_at",
        "prediction",
        "baseline",
        "population_binding"
      ],
      "properties": {
        "forecast": {
          "type": "string",
          "minLength": 1
        },
        "forecast_kind": {
          "type": "string",
          "minLength": 1
        },
        "plan_revision": {
          "type": "integer",
          "minimum": 0
        },
        "population": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "horizon_at": {
          "type": "string",
          "format": "date-time"
        },
        "prediction": {
          "type": "object"
        },
        "baseline": {
          "type": "string",
          "minLength": 1
        },
        "population_binding": {
          "type": "object",
          "description": "Immutable declared population/source/task-kind/case/lifecycle-evidence profile reference under its actual owner; plan revision is required only by a plan-backed profile."
        }
      }
    },
    "E258-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "actual_outcomes",
        "coverage"
      ],
      "properties": {
        "forecast": {
          "type": "string",
          "minLength": 1
        },
        "actual_outcomes": {
          "type": "object"
        },
        "coverage": {
          "type": "object"
        }
      }
    },
    "E259-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "invalidating_evidence",
        "reason"
      ],
      "properties": {
        "forecast": {
          "type": "string",
          "minLength": 1
        },
        "invalidating_evidence": {
          "type": "string",
          "minLength": 1
        },
        "reason": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E260-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "samples",
        "collected_at",
        "coverage"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "samples": {
          "type": "object"
        },
        "collected_at": {
          "type": "string",
          "format": "date-time"
        },
        "coverage": {
          "type": "object"
        }
      }
    },
    "E261-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "publication_attempt",
        "publication_receipt",
        "collected_at",
        "coverage",
        "target",
        "sealed_revision",
        "sealed_cut",
        "sample_set_reference",
        "expires_at",
        "current"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "publication_attempt": {
          "type": "string",
          "minLength": 1
        },
        "publication_receipt": {
          "type": "string",
          "minLength": 1
        },
        "collected_at": {
          "type": "string",
          "format": "date-time"
        },
        "coverage": {
          "type": "object"
        },
        "target": {
          "type": "string",
          "minLength": 1
        },
        "sealed_revision": {
          "type": "integer",
          "minimum": 0
        },
        "sealed_cut": {
          "type": "string",
          "format": "date-time"
        },
        "sample_set_reference": {
          "type": "string",
          "minLength": 1
        },
        "expires_at": {
          "type": "string",
          "format": "date-time"
        },
        "current": {
          "type": "boolean"
        }
      }
    },
    "E262-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "previous_time",
        "freshness_seconds",
        "policy_revision"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "previous_time": {
          "type": "string",
          "format": "date-time"
        },
        "freshness_seconds": {
          "type": "integer",
          "minimum": 0
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E267-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "hypothesis",
        "measure",
        "scope",
        "expected_direction",
        "expected_size",
        "baseline_reference"
      ],
      "properties": {
        "intervention": {
          "type": "string",
          "minLength": 1
        },
        "hypothesis": {
          "type": "string",
          "minLength": 1
        },
        "measure": {
          "type": "string",
          "minLength": 1
        },
        "scope": {
          "type": "string",
          "minLength": 1
        },
        "expected_direction": {
          "type": "string",
          "minLength": 1
        },
        "expected_size": {
          "type": "string",
          "minLength": 1
        },
        "baseline_reference": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E268-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "applied_at",
        "expected_effect",
        "baseline",
        "policy_revision",
        "window_end",
        "minimum_samples"
      ],
      "properties": {
        "intervention": {
          "type": "string",
          "minLength": 1
        },
        "applied_at": {
          "type": "string",
          "format": "date-time"
        },
        "expected_effect": {
          "type": "string",
          "minLength": 1
        },
        "baseline": {
          "type": "string",
          "minLength": 1
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        },
        "window_end": {
          "type": "string",
          "format": "date-time"
        },
        "minimum_samples": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E269-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "before_evidence",
        "after_evidence",
        "sample_coverage",
        "measurement_round",
        "baseline_interval",
        "after_interval",
        "sample_keys",
        "applied_at",
        "policy_revision"
      ],
      "properties": {
        "intervention": {
          "type": "string",
          "minLength": 1
        },
        "before_evidence": {
          "type": "string",
          "minLength": 1
        },
        "after_evidence": {
          "type": "string",
          "minLength": 1
        },
        "sample_coverage": {
          "type": "object"
        },
        "measurement_round": {
          "type": "string",
          "minLength": 1
        },
        "baseline_interval": {
          "type": "object"
        },
        "after_interval": {
          "type": "object"
        },
        "sample_keys": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "applied_at": {
          "type": "string",
          "format": "date-time"
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E270-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "verdict",
        "figures",
        "policy_revision"
      ],
      "properties": {
        "intervention": {
          "type": "string",
          "minLength": 1
        },
        "verdict": {
          "type": "string",
          "minLength": 1
        },
        "figures": {
          "type": "object"
        },
        "reason": {
          "type": "string",
          "minLength": 1
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E271-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "scope",
        "period"
      ],
      "properties": {
        "assessment": {
          "type": "string",
          "minLength": 1
        },
        "scope": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "duty_instance": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E272-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "evidence",
        "findings"
      ],
      "properties": {
        "assessment": {
          "type": "string",
          "minLength": 1
        },
        "evidence": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "findings": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "duty_instance": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E273-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "result",
        "action_references"
      ],
      "properties": {
        "assessment": {
          "type": "string",
          "minLength": 1
        },
        "result": {
          "type": "string",
          "minLength": 1
        },
        "action_references": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "duty_instance": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E274-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "due_at",
        "authority_binding",
        "duty_declaration",
        "bound_principal",
        "principal_profile_ref",
        "principal_profile_revision",
        "principal_profile_kind",
        "principal_generation",
        "principal_lifecycle_evidence"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "role": {
          "type": "string",
          "minLength": 1
        },
        "due_at": {
          "type": "string",
          "format": "date-time"
        },
        "bound_session": {
          "type": "string",
          "minLength": 1
        },
        "assignment_epoch": {
          "type": "integer",
          "minimum": 0
        },
        "authority_binding": {
          "type": "object",
          "description": "Phase-qualified EVIDENCE-AUTHORITY for actual handling; original issuer remains independent."
        },
        "duty_declaration": {
          "type": "object",
          "description": "Original owner-qualified duty role/task-kind/case declaration and revision; no inner wire codec is invented."
        },
        "bound_principal": {
          "type": "object",
          "description": "Actual duty principal under the declared Role and governing owner profile."
        },
        "duty_assignment": {
          "type": "object",
          "description": "Actual M12 Assignment reference when assigned; never fabricated for an autonomous duty."
        },
        "duty_case_binding": {
          "type": "object",
          "description": "Actual M12 AssignmentCaseBinding when assigned, preserving all six pins and applicable epoch/adoption."
        },
        "principal_profile_ref": {
          "type": "object",
          "description": "Exact immutable owning principal/lifecycle profile reference from duty_declaration; not a caller mode."
        },
        "principal_profile_revision": {
          "type": "object",
          "description": "Actual owner-qualified immutable profile revision."
        },
        "principal_profile_kind": {
          "type": "string",
          "description": "Qualified local proof protocol: runtime_session or service_instance, selected by the actual owner profile.",
          "enum": [
            "runtime_session",
            "service_instance"
          ]
        },
        "principal_generation": {
          "type": "object",
          "description": "Exact lifecycle generation under its actual Runtime or service owner; no inner codec is invented."
        },
        "principal_lifecycle_evidence": {
          "type": "object",
          "description": "Authentic owning lifecycle readback for the bound principal/generation and actual instance/session."
        },
        "service_instance": {
          "type": "object",
          "description": "Actual owner-qualified service execution identity, required for a service_instance profile."
        }
      },
      "allOf": [
        {
          "if": {
            "properties": {
              "principal_profile_kind": {
                "const": "runtime_session"
              }
            },
            "required": [
              "principal_profile_kind"
            ]
          },
          "then": {
            "required": [
              "bound_session"
            ]
          }
        },
        {
          "if": {
            "properties": {
              "principal_profile_kind": {
                "const": "service_instance"
              }
            },
            "required": [
              "principal_profile_kind"
            ]
          },
          "then": {
            "required": [
              "service_instance"
            ]
          }
        }
      ]
    },
    "E275-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "artifact",
        "acceptance",
        "receiver_authority"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "artifact": {
          "type": "string",
          "minLength": 1
        },
        "acceptance": {
          "type": "string",
          "minLength": 1
        },
        "receiver_authority": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E276-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "reason",
        "decision_receipt"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "reason": {
          "type": "string",
          "minLength": 1
        },
        "decision_receipt": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E440-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "cache_key",
        "owner_run",
        "generation",
        "claim",
        "claim_expires_at"
      ],
      "properties": {
        "cache_key": {
          "type": "string",
          "minLength": 1
        },
        "owner_run": {
          "type": "string",
          "minLength": 1
        },
        "generation": {
          "type": "integer",
          "minimum": 0
        },
        "claim": {
          "type": "string",
          "minLength": 1
        },
        "claim_expires_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E441-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "cache_key",
        "claim",
        "generation",
        "outcome"
      ],
      "properties": {
        "cache_key": {
          "type": "string",
          "minLength": 1
        },
        "claim": {
          "type": "string",
          "minLength": 1
        },
        "generation": {
          "type": "integer",
          "minimum": 0
        },
        "outcome": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E442-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "reservation",
        "source_run",
        "returned_cost",
        "reset_generation"
      ],
      "properties": {
        "reservation": {
          "type": "string",
          "minLength": 1
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "returned_cost": {
          "type": "integer",
          "minimum": 0
        },
        "reset_generation": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E443-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "stream",
        "canonical_scope",
        "cause"
      ],
      "properties": {
        "stream": {
          "type": "string",
          "minLength": 1
        },
        "canonical_scope": {
          "type": "string",
          "minLength": 1
        },
        "cause": {
          "type": "string",
          "minLength": 1
        },
        "previous_watermark": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E444-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "source",
        "raw_kind",
        "raw_record_reference",
        "cause",
        "divergence"
      ],
      "properties": {
        "source": {
          "type": "string",
          "minLength": 1
        },
        "raw_kind": {
          "type": "string",
          "minLength": 1
        },
        "raw_record_reference": {
          "type": "string",
          "minLength": 1
        },
        "cause": {
          "type": "string",
          "minLength": 1
        },
        "divergence": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E445-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "interval_from",
        "interval_to",
        "pinned_model_revision",
        "purpose",
        "known_at"
      ],
      "properties": {
        "interval_from": {
          "type": "string",
          "minLength": 1
        },
        "interval_to": {
          "type": "string",
          "minLength": 1
        },
        "pinned_model_revision": {
          "type": "string",
          "minLength": 1
        },
        "purpose": {
          "type": "string",
          "minLength": 1
        },
        "known_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E446-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observation",
        "requesters",
        "evidence_cut"
      ],
      "properties": {
        "observation": {
          "type": "string",
          "minLength": 1
        },
        "requesters": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        },
        "evidence_cut": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    "E447-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observation",
        "cause",
        "collected_evidence"
      ],
      "properties": {
        "observation": {
          "type": "string",
          "minLength": 1
        },
        "cause": {
          "type": "string",
          "minLength": 1
        },
        "collected_evidence": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        }
      }
    },
    "E460-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "period",
        "reason",
        "schedule_revision"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "reason": {
          "type": "string",
          "minLength": 1
        },
        "retry_at": {
          "type": "string",
          "format": "date-time"
        },
        "schedule_revision": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E461-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "enabled",
        "schedule_revision",
        "owner_authority"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "enabled": {
          "type": "boolean"
        },
        "schedule_revision": {
          "type": "integer",
          "minimum": 0
        },
        "owner_authority": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E462-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "job",
        "source_run",
        "last_evidence",
        "worker_proven_gone",
        "claim_generation"
      ],
      "properties": {
        "job": {
          "type": "string",
          "minLength": 1
        },
        "source_run": {
          "type": "string",
          "minLength": 1
        },
        "last_evidence": {
          "type": "string",
          "minLength": 1
        },
        "worker_proven_gone": {
          "type": "boolean"
        },
        "supervisor_receipt": {
          "type": "string",
          "minLength": 1
        },
        "claim_generation": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E480-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "item",
        "final_state",
        "process_move_receipt"
      ],
      "properties": {
        "forecast": {
          "type": "string",
          "minLength": 1
        },
        "item": {
          "type": "string",
          "minLength": 1
        },
        "final_state": {
          "type": "string",
          "minLength": 1
        },
        "finish_at": {
          "type": "string",
          "format": "date-time"
        },
        "process_move_receipt": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E481-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "forecast",
        "horizon_at",
        "unfinished_items"
      ],
      "properties": {
        "forecast": {
          "type": "string",
          "minLength": 1
        },
        "horizon_at": {
          "type": "string",
          "format": "date-time"
        },
        "unfinished_items": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        }
      }
    },
    "E482-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "coverage",
        "sample_count"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "coverage": {
          "type": "object"
        },
        "sample_count": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "E483-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "target",
        "publication_attempt",
        "sealed_revision",
        "sealed_cut",
        "sample_set_reference",
        "collected_at",
        "expires_at",
        "target_revision"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "target": {
          "type": "string",
          "minLength": 1
        },
        "publication_attempt": {
          "type": "string",
          "minLength": 1
        },
        "sealed_revision": {
          "type": "integer",
          "minimum": 0
        },
        "sealed_cut": {
          "type": "string",
          "format": "date-time"
        },
        "sample_set_reference": {
          "type": "string",
          "minLength": 1
        },
        "collected_at": {
          "type": "string",
          "format": "date-time"
        },
        "expires_at": {
          "type": "string",
          "format": "date-time"
        },
        "target_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E484-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "series",
        "period",
        "publication_attempt",
        "cause",
        "certainty"
      ],
      "properties": {
        "series": {
          "type": "string",
          "minLength": 1
        },
        "period": {
          "type": "string",
          "minLength": 1
        },
        "publication_attempt": {
          "type": "string",
          "minLength": 1
        },
        "cause": {
          "type": "string",
          "minLength": 1
        },
        "certainty": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E488-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "intervention",
        "window_start",
        "window_end",
        "samples_seen",
        "policy_revision"
      ],
      "properties": {
        "intervention": {
          "type": "string",
          "minLength": 1
        },
        "window_start": {
          "type": "string",
          "format": "date-time"
        },
        "window_end": {
          "type": "string",
          "format": "date-time"
        },
        "samples_seen": {
          "type": "integer",
          "minimum": 0
        },
        "policy_revision": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E491-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "assessment",
        "finding_dispositions"
      ],
      "properties": {
        "assessment": {
          "type": "string",
          "minLength": 1
        },
        "finding_dispositions": {
          "type": "array",
          "items": {
            "type": "object",
            "description": "Exact indexed canonical FindingAction under the qualified M67 owner codec; preserve original finding identity/attribution and action-plus-owner or no-action reason."
          }
        }
      }
    },
    "E492-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "rejected_artifact",
        "reason",
        "receiver_authority"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "rejected_artifact": {
          "type": "string",
          "minLength": 1
        },
        "reason": {
          "type": "string",
          "minLength": 1
        },
        "receiver_authority": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E493-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "wait",
        "state",
        "resume_authority"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "wait": {
          "type": "string",
          "minLength": 1
        },
        "state": {
          "type": "string",
          "minLength": 1
        },
        "resume_authority": {
          "type": "string",
          "minLength": 1
        }
      }
    },
    "E494-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "outcome",
        "evidence"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "outcome": {
          "type": "string",
          "minLength": 1
        },
        "evidence": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1
          }
        }
      }
    },
    "E495-board-codec": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "duty_instance",
        "newer_instance",
        "declaration_revision"
      ],
      "properties": {
        "duty_instance": {
          "type": "string",
          "minLength": 1
        },
        "newer_instance": {
          "type": "string",
          "minLength": 1
        },
        "declaration_revision": {
          "type": "integer",
          "minimum": 0
        }
      }
    },
    "BoardDecodedView": {
      "description": "Separate local decoded representation; never admitted as a canonical event by its projection_id.",
      "oneOf": [
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E222-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E222-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E223-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E223-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E224-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E224-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E225-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E225-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E226-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E226-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E227-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E227-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E228-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E228-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E229-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E229-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E230-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E230-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E231-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E231-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E232-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E232-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E233-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E233-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E234-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E234-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E235-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E235-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E236-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E236-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E237-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E237-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E238-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E238-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E239-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E239-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E240-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E240-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E241-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E241-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E242-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E242-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E243-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E243-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E244-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E244-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E245-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E245-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E246-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E246-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E247-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E247-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E248-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E248-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E257-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E257-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E258-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E258-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E259-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E259-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E260-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E260-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E261-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E261-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E262-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E262-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E267-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E267-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E268-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E268-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E269-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E269-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E270-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E270-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E271-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E271-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E272-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E272-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E273-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E273-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E274-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E274-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E275-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E275-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E276-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E276-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E440-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E440-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E441-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E441-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E442-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E442-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E443-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E443-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E444-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E444-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E445-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E445-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E446-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E446-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E447-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E447-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E460-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E460-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E461-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E461-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E462-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E462-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E480-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E480-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E481-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E481-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E482-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E482-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E483-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E483-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E484-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E484-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E488-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E488-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E491-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E491-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E492-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E492-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E493-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E493-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E494-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E494-board-codec"
            }
          }
        },
        {
          "type": "object",
          "additionalProperties": false,
          "required": [
            "projection_id",
            "canonical_event",
            "observed_at",
            "payload"
          ],
          "properties": {
            "projection_id": {
              "const": "E495-board-codec"
            },
            "canonical_event": {
              "type": "object",
              "description": "Exact original issuer-qualified canonical event identity. This view grants no event-kind or issuer authority."
            },
            "occurred_at": {
              "type": "string",
              "format": "date-time"
            },
            "observed_at": {
              "type": "string",
              "format": "date-time"
            },
            "payload": {
              "$ref": "#/$defs/E495-board-codec"
            }
          }
        }
      ]
    }
  },
  "oneOf": [
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E222"
        },
        "payload": {
          "$ref": "#/$defs/E222"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E223"
        },
        "payload": {
          "$ref": "#/$defs/E223"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E224"
        },
        "payload": {
          "$ref": "#/$defs/E224"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E225"
        },
        "payload": {
          "$ref": "#/$defs/E225"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E226"
        },
        "payload": {
          "$ref": "#/$defs/E226"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E227"
        },
        "payload": {
          "$ref": "#/$defs/E227"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E228"
        },
        "payload": {
          "$ref": "#/$defs/E228"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E229"
        },
        "payload": {
          "$ref": "#/$defs/E229"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E230"
        },
        "payload": {
          "$ref": "#/$defs/E230"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E231"
        },
        "payload": {
          "$ref": "#/$defs/E231"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E232"
        },
        "payload": {
          "$ref": "#/$defs/E232"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E233"
        },
        "payload": {
          "$ref": "#/$defs/E233"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E234"
        },
        "payload": {
          "$ref": "#/$defs/E234"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E235"
        },
        "payload": {
          "$ref": "#/$defs/E235"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E236"
        },
        "payload": {
          "$ref": "#/$defs/E236"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E237"
        },
        "payload": {
          "$ref": "#/$defs/E237"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E238"
        },
        "payload": {
          "$ref": "#/$defs/E238"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E239"
        },
        "payload": {
          "$ref": "#/$defs/E239"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E240"
        },
        "payload": {
          "$ref": "#/$defs/E240"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E241"
        },
        "payload": {
          "$ref": "#/$defs/E241"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E242"
        },
        "payload": {
          "$ref": "#/$defs/E242"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E243"
        },
        "payload": {
          "$ref": "#/$defs/E243"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E244"
        },
        "payload": {
          "$ref": "#/$defs/E244"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E245"
        },
        "payload": {
          "$ref": "#/$defs/E245"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E246"
        },
        "payload": {
          "$ref": "#/$defs/E246"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E247"
        },
        "payload": {
          "$ref": "#/$defs/E247"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E248"
        },
        "payload": {
          "$ref": "#/$defs/E248"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E257"
        },
        "payload": {
          "$ref": "#/$defs/E257"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E258"
        },
        "payload": {
          "$ref": "#/$defs/E258"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E259"
        },
        "payload": {
          "$ref": "#/$defs/E259"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E260"
        },
        "payload": {
          "$ref": "#/$defs/E260"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E261"
        },
        "payload": {
          "$ref": "#/$defs/E261"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E262"
        },
        "payload": {
          "$ref": "#/$defs/E262"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E267"
        },
        "payload": {
          "$ref": "#/$defs/E267"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E268"
        },
        "payload": {
          "$ref": "#/$defs/E268"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E269"
        },
        "payload": {
          "$ref": "#/$defs/E269"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E270"
        },
        "payload": {
          "$ref": "#/$defs/E270"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E271"
        },
        "payload": {
          "$ref": "#/$defs/E271"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E272"
        },
        "payload": {
          "$ref": "#/$defs/E272"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E273"
        },
        "payload": {
          "$ref": "#/$defs/E273"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E274"
        },
        "payload": {
          "$ref": "#/$defs/E274"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E275"
        },
        "payload": {
          "$ref": "#/$defs/E275"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E276"
        },
        "payload": {
          "$ref": "#/$defs/E276"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E440"
        },
        "payload": {
          "$ref": "#/$defs/E440"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E441"
        },
        "payload": {
          "$ref": "#/$defs/E441"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E442"
        },
        "payload": {
          "$ref": "#/$defs/E442"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E443"
        },
        "payload": {
          "$ref": "#/$defs/E443"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E444"
        },
        "payload": {
          "$ref": "#/$defs/E444"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E445"
        },
        "payload": {
          "$ref": "#/$defs/E445"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E446"
        },
        "payload": {
          "$ref": "#/$defs/E446"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E447"
        },
        "payload": {
          "$ref": "#/$defs/E447"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E460"
        },
        "payload": {
          "$ref": "#/$defs/E460"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E461"
        },
        "payload": {
          "$ref": "#/$defs/E461"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E462"
        },
        "payload": {
          "$ref": "#/$defs/E462"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E480"
        },
        "payload": {
          "$ref": "#/$defs/E480"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E481"
        },
        "payload": {
          "$ref": "#/$defs/E481"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E482"
        },
        "payload": {
          "$ref": "#/$defs/E482"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E483"
        },
        "payload": {
          "$ref": "#/$defs/E483"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E484"
        },
        "payload": {
          "$ref": "#/$defs/E484"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E488"
        },
        "payload": {
          "$ref": "#/$defs/E488"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E491"
        },
        "payload": {
          "$ref": "#/$defs/E491"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E492"
        },
        "payload": {
          "$ref": "#/$defs/E492"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E493"
        },
        "payload": {
          "$ref": "#/$defs/E493"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E494"
        },
        "payload": {
          "$ref": "#/$defs/E494"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    },
    {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "observed_at",
        "catalogue_kind",
        "payload"
      ],
      "properties": {
        "occurred_at": {
          "type": "string",
          "format": "date-time"
        },
        "catalogue_kind": {
          "const": "E495"
        },
        "payload": {
          "$ref": "#/$defs/E495"
        },
        "observed_at": {
          "type": "string",
          "format": "date-time"
        }
      }
    }
  ]
}
```

## Compatibility and authority

The canonical index retains these T3 names and records accepted dispositions of the reserved-range proposals. This file supplies the Board-owned payload declarations and the explicitly identified local decoded projections; it does not allocate or reassign numbered kinds. Neighbor events outside these variants retain the common catalogue payload, producer and consumer declarations and require matching qualified versions. The machine rows do not transform a diagnostic source record into a provider receipt. D079 remains inert pending qualified typed-handoff semantic mapping; D080 dispatch is batch E217; D081 rounds are improvement E269.

## Board declarations and local codec projections

- [E222 source.requested](../events/E222.md): Board command; consumers M50, M53, M65.
- [E223 cache.lookup_completed](../events/E223.md): Cache; consumers M50, M51, M65.
- [E224 source.fetch_started](../events/E224.md): Source adapter; consumers M50, M51, M53, M54.
- [E225 source.page_received](../events/E225.md): Provider adapter; consumers M50, M51, M53, M54.
- [E226 source.validated](../events/E226.md): Source validator; consumers M50, M51, M54, M65.
- [E227 source.published](../events/E227.md): Cache; consumers M50, M51, M54, M56, M65.
- [E228 source.failed](../events/E228.md): Source adapter; consumers M08, M50, M51, M52, M53, M54, M55, M56, M65.
- [E229 source.deferred](../events/E229.md): Admission or budget controller; consumers M50, M51, M52, M53, M54, M65.
- [E230 cache.invalidated](../events/E230.md): Authorized mutation adapter; consumers M50, M51, M54, M65.
- [E231 quota.evidence_observed](../events/E231.md): Provider adapter; consumers M52, M53.
- [E232 quota.reserved](../events/E232.md): Quota gate; consumers M52, M53.
- [E233 quota.held](../events/E233.md): Quota gate; consumers M50, M52, M53.
- [E234 quota.settled](../events/E234.md): Quota gate; consumers M52, M53.
- [E235 quota.backoff_started](../events/E235.md): Provider adapter; consumers M52, M53, M57.
- [E236 quota.window_changed](../events/E236.md): Quota clock; consumers M52, M53.
- [E237 source.cursor_committed](../events/E237.md): Ingestion controller; consumers M54, M55.
- [E238 source.gap_detected](../events/E238.md): Ingestion controller; consumers M08, M32, M54, M55.
- [E239 source.resumed](../events/E239.md): Ingestion controller; consumers M54, M55.
- [E240 journal.event_appended](../events/E240.md): Factory journal; consumers M55, M56, M65.
- [E241 journal.replay_completed](../events/E241.md): Factory journal; consumers M55, M56, M65.
- [E242 observation.publication_decided](../events/E242.md): Observation store; consumers M56, M65.
- [E243 schedule.declared Board codec projection](events/E243-schedule-declared.md); canonical [E243](ix://agent-ix/dev-team/E243): Service or program owner; consumers M57, M58, M64, M67, M68.
- [E244 schedule.due Board codec projection](events/E244-schedule-due.md); canonical [E244](ix://agent-ix/dev-team/E244): Scheduler; consumers M07, M08, M57, M64, M67, M68.
- [E245 schedule.claimed Board codec projection](events/E245-schedule-claimed.md); canonical [E245](ix://agent-ix/dev-team/E245): Scheduler; consumers M57, M64, M67, M68.
- [E246 schedule.started Board codec projection](events/E246-schedule-started.md); canonical [E246](ix://agent-ix/dev-team/E246): Scheduled worker; consumers M57, M58, M64, M67, M68.
- [E247 schedule.finished Board codec projection](events/E247-schedule-finished.md); canonical [E247](ix://agent-ix/dev-team/E247): Scheduled worker; consumers M57, M58, M64, M67, M68.
- [E248 schedule.overdue Board codec projection](events/E248-schedule-overdue.md); canonical [E248](ix://agent-ix/dev-team/E248): Scheduler; consumers M14, M57, M58, M64, M67, M68.
- [E257 forecast.issued](../events/E257.md): Board forecast controller; consumers M63, M64, M66.
- [E258 forecast.matured](../events/E258.md): Board outcome observer; consumers M63, M64, M66.
- [E259 forecast.voided](../events/E259.md): Board forecast controller; consumers M63, M66.
- [E260 measurement.collected Board codec projection](events/E260-measurement-collected.md); canonical [E260](ix://agent-ix/dev-team/E260): Exporter; consumers M13, M64.
- [E261 measurement.published Board codec projection](events/E261-measurement-published.md); canonical [E261](ix://agent-ix/dev-team/E261): Publisher; consumers M64, M65, M66.
- [E262 measurement.expired Board codec projection](events/E262-measurement-expired.md); canonical [E262](ix://agent-ix/dev-team/E262): Measurement clock; consumers M13, M64, M65.
- [E267 improvement.proposed](../events/E267.md): Coordinator or assessment owner; consumers M66, M67.
- [E268 improvement.applied](../events/E268.md): Authorized owner; consumers M66, M67.
- [E269 improvement.measured](../events/E269.md): Board analysis; consumers M66, M67.
- [E270 improvement.ended](../events/E270.md): Assessment owner; consumers M66, M67.
- [E271 assessment.opened Board codec projection](events/E271-assessment-opened.md); canonical [E271](ix://agent-ix/dev-team/E271): Assessment owner; consumers M67, M68, M69.
- [E272 assessment.submitted Board codec projection](events/E272-assessment-submitted.md); canonical [E272](ix://agent-ix/dev-team/E272): Assigned assessor; consumers M67, M68, M69.
- [E273 assessment.completed Board codec projection](events/E273-assessment-completed.md); canonical [E273](ix://agent-ix/dev-team/E273): Assessment owner; consumers M67, M68, M69.
- [E274 obligation.assigned](../events/E274.md): Board schedule controller; consumers M07, M29, M68, M69.
- [E275 obligation.accepted](../events/E275.md): Authorized receiver; consumers M68, M69.
- [E276 obligation.waived](../events/E276.md): Authorized owner; consumers M68, M69.
- [E440 cache.refresh_claimed](../events/E440.md): Cache; consumers M50, M51.
- [E441 cache.refresh_claim_ended](../events/E441.md): Cache or claim clock; consumers M50, M51.
- [E442 quota.reservation_expired](../events/E442.md): Quota gate; consumers M50, M52, M53.
- [E443 source.cursor_invalidated](../events/E443.md): Cache migration or ingestion controller; consumers M54, M55.
- [E444 journal.event_rejected](../events/E444.md): Factory journal; consumers M55, M32.
- [E445 journal.replay_requested](../events/E445.md): Operator, qualification harness or Board start-up; consumers M55, M76.
- [E446 observation.returned](../events/E446.md): Observation store; consumers M56, M08.
- [E447 observation.failed](../events/E447.md): Observation supervisor; consumers M08, M56, M14.
- [E460 schedule.deferred Board codec projection](events/E460-schedule-deferred.md); canonical [E460](ix://agent-ix/dev-team/E460): Scheduler; consumers M57, M58.
- [E461 schedule.control_changed Board codec projection](events/E461-schedule-control_changed.md); canonical [E461](ix://agent-ix/dev-team/E461): Job owner; consumers M57, M58.
- [E462 schedule.run_lost Board codec projection](events/E462-schedule-run_lost.md); canonical [E462](ix://agent-ix/dev-team/E462): Scheduler clock, with supervisor evidence; consumers M57, M58.
- [E480 forecast.item_ended](../events/E480.md): Board outcome observer (factory fold); consumers M63, M64.
- [E481 forecast.horizon_elapsed](../events/E481.md): Board forecast clock; consumers M63, M64, M66.
- [E482 measurement.period_closed Board codec projection](events/E482-measurement-period_closed.md); canonical [E482](ix://agent-ix/dev-team/E482): Measurement producer; consumers M64.
- [E483 measurement.publication_started Board codec projection](events/E483-measurement-publication_started.md); canonical [E483](ix://agent-ix/dev-team/E483): Publisher; consumers M64.
- [E484 measurement.publication_failed Board codec projection](events/E484-measurement-publication_failed.md); canonical [E484](ix://agent-ix/dev-team/E484): Publisher; consumers M64.
- [E488 improvement.window_elapsed](../events/E488.md): Board analysis clock; consumers M66, M68.
- [E491 assessment.actions_recorded Board codec projection](events/E491-assessment-actions_recorded.md); canonical [E491](ix://agent-ix/dev-team/E491): Assessment owner; consumers M67, M68.
- [E492 obligation.returned](../events/E492.md): Authorized receiver; consumers M68.
- [E493 obligation.wait_changed Board codec projection](events/E493-obligation-wait_changed.md); canonical [E493](ix://agent-ix/ix-runtime/E493): Duty owner through Runtime; consumers M68.
- [E494 obligation.closed](../events/E494.md): Board schedule controller; consumers M68, M07.
- [E495 obligation.lapsed](../events/E495.md): Board schedule controller; consumers M68, M14.

## Published catalogue and remaining codec qualification

The 45 canonical Board declarations and 65 explicitly named Board codec projections (45 Board kinds and 20 external kinds) preserve the catalogue producer/consumer/subject/coordinate declarations and list its logical field names beside each local expanded payload. Logical reference aliases and local expanded fields require an explicit owner codec agreement; no approved wire compatibility is claimed. A missing or incompatible binding rejects the event for dependent moves. Registry and individual declarations now use published SWM-1545 operating/envelope bindings; exact SWM-1546 codec agreement remains pending.

## Post-review variant bindings

E223 uses explicit absent/invalid/present variants; no lookup fabricates observation metadata. E460 unknown retry is absent and unarmed. E222 carries the original deadline_instance from EVIDENCE-CLOCKS. E261/E483 bind exact sealed revision/cut/sample-set/target/attempt and original collection/expiry; a later readback never refreshes collection age. E269 names baseline/after intervals, unique qualified sample keys, exact application time and policy revision; M66 excludes gaps, duplicates and pre-change/out-of-window samples.

For a Dirty cache key with no prior observation, use lookup_outcome invalid with invalid_reason dirty_without_observation and only independently known generation metadata; never fabricate collected_at/coverage to serialize the present-dirty branch. E240 is issued solely by journal stage A and is a receipt for the original appended fact/sequence, never recursively appended.

## Published canonical target map

Exact Owner repository/Event SemanticId pairs read from merged FR-1546 at d17b591747af216e08640e344bb2626105a05607 (dev-team147); the approved FR-020 and envelope bytes remain unchanged from aba3ce767b18eb268c1bbbb18876d9297d0da7a9. A catalogue namespace is not an issuer grant or a qualified inner codec.

| Kind | Canonical target |
|---|---|
| E001 | ix://agent-ix/dev-team/E001 |
| E002 | ix://agent-ix/dev-team/E002 |
| E003 | ix://agent-ix/dev-team/E003 |
| E004 | ix://agent-ix/dev-team/E004 |
| E005 | ix://agent-ix/dev-team/E005 |
| E006 | ix://agent-ix/dev-team/E006 |
| E007 | ix://agent-ix/dev-team/E007 |
| E008 | ix://agent-ix/dev-team/E008 |
| E009 | ix://agent-ix/dev-team/E009 |
| E056 | ix://agent-ix/ix-board/E056 |
| E057 | ix://agent-ix/ix-board/E057 |
| E058 | ix://agent-ix/ix-board/E058 |
| E059 | ix://agent-ix/ix-board/E059 |
| E066 | ix://agent-ix/ix-runtime/E066 |
| E079 | ix://agent-ix/ix-board/E079 |
| E080 | ix://agent-ix/ix-build/E080 |
| E081 | ix://agent-ix/ix-board/E081 |
| E082 | ix://agent-ix/ix-board/E082 |
| E083 | ix://agent-ix/ix-board/E083 |
| E116 | ix://agent-ix/ix-relay/E116 |
| E161 | ix://agent-ix/ix-board/E161 |
| E211 | ix://agent-ix/dev-team/E211 |
| E222 | ix://agent-ix/ix-board/E222 |
| E223 | ix://agent-ix/ix-board/E223 |
| E224 | ix://agent-ix/ix-board/E224 |
| E225 | ix://agent-ix/ix-board/E225 |
| E226 | ix://agent-ix/ix-board/E226 |
| E227 | ix://agent-ix/ix-board/E227 |
| E228 | ix://agent-ix/ix-board/E228 |
| E229 | ix://agent-ix/ix-board/E229 |
| E230 | ix://agent-ix/ix-board/E230 |
| E231 | ix://agent-ix/ix-board/E231 |
| E232 | ix://agent-ix/ix-board/E232 |
| E233 | ix://agent-ix/ix-board/E233 |
| E234 | ix://agent-ix/ix-board/E234 |
| E235 | ix://agent-ix/ix-board/E235 |
| E236 | ix://agent-ix/ix-board/E236 |
| E237 | ix://agent-ix/ix-board/E237 |
| E238 | ix://agent-ix/ix-board/E238 |
| E239 | ix://agent-ix/ix-board/E239 |
| E240 | ix://agent-ix/ix-board/E240 |
| E241 | ix://agent-ix/ix-board/E241 |
| E242 | ix://agent-ix/ix-board/E242 |
| E243 | ix://agent-ix/dev-team/E243 |
| E244 | ix://agent-ix/dev-team/E244 |
| E245 | ix://agent-ix/dev-team/E245 |
| E246 | ix://agent-ix/dev-team/E246 |
| E247 | ix://agent-ix/dev-team/E247 |
| E248 | ix://agent-ix/dev-team/E248 |
| E253 | ix://agent-ix/ix-build/E253 |
| E254 | ix://agent-ix/ix-build/E254 |
| E255 | ix://agent-ix/ix-build/E255 |
| E256 | ix://agent-ix/ix-build/E256 |
| E257 | ix://agent-ix/ix-board/E257 |
| E258 | ix://agent-ix/ix-board/E258 |
| E259 | ix://agent-ix/ix-board/E259 |
| E260 | ix://agent-ix/dev-team/E260 |
| E261 | ix://agent-ix/dev-team/E261 |
| E262 | ix://agent-ix/dev-team/E262 |
| E267 | ix://agent-ix/ix-board/E267 |
| E268 | ix://agent-ix/ix-board/E268 |
| E269 | ix://agent-ix/ix-board/E269 |
| E270 | ix://agent-ix/ix-board/E270 |
| E271 | ix://agent-ix/dev-team/E271 |
| E272 | ix://agent-ix/dev-team/E272 |
| E273 | ix://agent-ix/dev-team/E273 |
| E274 | ix://agent-ix/ix-board/E274 |
| E275 | ix://agent-ix/ix-board/E275 |
| E276 | ix://agent-ix/ix-board/E276 |
| E440 | ix://agent-ix/ix-board/E440 |
| E441 | ix://agent-ix/ix-board/E441 |
| E442 | ix://agent-ix/ix-board/E442 |
| E443 | ix://agent-ix/ix-board/E443 |
| E444 | ix://agent-ix/ix-board/E444 |
| E445 | ix://agent-ix/ix-board/E445 |
| E446 | ix://agent-ix/ix-board/E446 |
| E447 | ix://agent-ix/ix-board/E447 |
| E460 | ix://agent-ix/dev-team/E460 |
| E461 | ix://agent-ix/dev-team/E461 |
| E462 | ix://agent-ix/dev-team/E462 |
| E464 | ix://agent-ix/dev-team/E464 |
| E480 | ix://agent-ix/ix-board/E480 |
| E481 | ix://agent-ix/ix-board/E481 |
| E482 | ix://agent-ix/dev-team/E482 |
| E483 | ix://agent-ix/dev-team/E483 |
| E484 | ix://agent-ix/dev-team/E484 |
| E488 | ix://agent-ix/ix-board/E488 |
| E492 | ix://agent-ix/ix-board/E492 |
| E493 | ix://agent-ix/ix-runtime/E493 |
| E494 | ix://agent-ix/ix-board/E494 |
| E495 | ix://agent-ix/ix-board/E495 |

## Shared-kind local projection identities

These20 externally owned-kind artifacts are local codec projections; the additional45 Board-kind projections are listed in EVIDENCE-INTERFACES. These artifacts and cannot satisfy a missing canonical declaration. All consumes/raises and operating event bindings target the canonical SemanticId. Local projection schema version 1 is not an alternative wire version. The canonical schema version is the string `1`; an exact decoder must prove every local expanded/reference field and preserve all applicable envelope coordinates.

| Kind | Local projection ID | Sole canonical declaration |
|---|---|---|
| E243 | E243-board-codec | ix://agent-ix/dev-team/E243 |
| E244 | E244-board-codec | ix://agent-ix/dev-team/E244 |
| E245 | E245-board-codec | ix://agent-ix/dev-team/E245 |
| E246 | E246-board-codec | ix://agent-ix/dev-team/E246 |
| E247 | E247-board-codec | ix://agent-ix/dev-team/E247 |
| E248 | E248-board-codec | ix://agent-ix/dev-team/E248 |
| E260 | E260-board-codec | ix://agent-ix/dev-team/E260 |
| E261 | E261-board-codec | ix://agent-ix/dev-team/E261 |
| E262 | E262-board-codec | ix://agent-ix/dev-team/E262 |
| E271 | E271-board-codec | ix://agent-ix/dev-team/E271 |
| E272 | E272-board-codec | ix://agent-ix/dev-team/E272 |
| E273 | E273-board-codec | ix://agent-ix/dev-team/E273 |
| E460 | E460-board-codec | ix://agent-ix/dev-team/E460 |
| E461 | E461-board-codec | ix://agent-ix/dev-team/E461 |
| E462 | E462-board-codec | ix://agent-ix/dev-team/E462 |
| E482 | E482-board-codec | ix://agent-ix/dev-team/E482 |
| E483 | E483-board-codec | ix://agent-ix/dev-team/E483 |
| E484 | E484-board-codec | ix://agent-ix/dev-team/E484 |
| E491 | E491-board-codec | ix://agent-ix/dev-team/E491 |
| E493 | E493-board-codec | ix://agent-ix/ix-runtime/E493 |

## Original occurrence projection

Published [FR-023](ix://agent-ix/spec-objects-business/FR-023), business0.12.0 at e8dc67c2fc852e5a40e6972e90e30474cb48d043, requires an envelope-bound event occurrence to project the original occurrence. This rule applies to all45 Board declarations,20 named codec projections,12 local controller inputs and this registry view. It changes neither the canonical wire schema version nor the original envelope.

| Original source and codec evidence | occurred_at projection | observed_at and disposition |
|---|---|---|
| Known original occurrence with exact qualified source projection | Required; preserve that original instant exactly | Preserve original observation Timestamp separately; ordinary guards still need their own authority |
| Catalogue-declared unknown occurrence, original unknown representation preserved by qualified codec | Omit the optional scalar projection | Preserve original observed_at and event identity; unknown occurrence cannot satisfy duration guards |
| Unknown occurrence not declared for this kind, unsupported unknown codec, unresolved clock/type projection, or divergent candidate | No fabricated normalized occurrence | Hold/unqualify dependent interpretation; retain original source/envelope and observed_at as evidence |

For an original occurrence at 10:00 observed at 10:01, occurred_at projects 10:00 and observed_at remains 10:01. If the original occurrence is unknown, occurred_at never becomes 10:01. A known but unrepresentable occurrence is also held; optionality is not permission to discard known source truth. The qualified codec must name the actual source path, clock domain and exact conversion/equality rule; this SPEC supplies no new clock profile, JsonObject layout or implicit coercion. The source JsonObject and Timestamp are not claimed literally equal. JSON Schema permits occurrence omission structurally, while the conditional presence and exact-value reader rules above remain mandatory.

The complete immutable envelope carries the original clock-qualified occurrence (including only an actually declared unknown representation). observed_at is the original observation, not the time of the current retry/reception. Per-delivery or replay observation times belong in separately attributed delivery evidence. Neither reception nor replay changes original occurrence, observed_at, producer/issued event identity, causation or applicable coordinates. A local completion that forwards original_event preserves that event unchanged; a new causal controller fact needs its own attributable occurrence evidence and identity.

## Canonical and expanded interface split

All65 canonical E### branches now use exact logical fields/types/requiredness from published FR-1546 b502f71fe0ca1480870149812fbf4231b72cb0d3. The45 Board-owned canonical files carry those same shapes; all65 prior expanded representations are separate E###-board-codec artifacts/definitions. BoardDecodedView is a local projection_id-discriminated definition, outside the root canonical event union, and requires the exact original canonical_event identity. It cannot mint another event kind or replace its original envelope. Required collections remain required JSON properties even with zero lower multiplicity. Closed enum arms remain exact; conditional fields retain their catalogue conditions and unknown never supplies a missing branch. A qualified decoder validates canonical requiredness/owner authority before local predicate evaluation; an unsupported expanded arm stays unqualified. The complete old→canonical/projection manifest is EVIDENCE-INTERFACES.

Canonical Truth fields retain true/false/unknown under their owner codec. E462 worker_proven_gone unknown cannot become false in its narrower local Boolean projection; preserve the original event and independent facts, and keep only the dependent selector/guard unqualified.

## Declared role and case qualification

All local role/owner labels are profile aliases. Actual role_definition and task-kind identities are open data under their independent declaration authorities. Local decoder authority resolves EVIDENCE-AUTHORITY, actual M12 Assignment/AssignmentCaseBinding where assigned and positive owning no-assignment proof where autonomous. Canonical payloads and their owning codecs remain unchanged. E243 owner_authority_binding, E257 population_binding and E274 duty/authority/principal references are qualified local outputs only. E257 plan_revision is conditional on a plan-backed profile. E274 role/session/numeric epoch are optional legacy/display projections, with actual Role/declaration/M12 pins retained in referenced owner records; only a governing profile can require their exact qualified values. No synthetic ticket, plan, epoch or native-seat receipt fills a gap. Current handler authority and original fact authority have distinct phase bases; revocation cannot erase retained facts or grant new effects through replay.

## M68 principal lifecycle qualification

E274-board-codec principal_profile_ref/revision/kind, principal_generation and principal_lifecycle_evidence qualify the actual immutable duty owner profile and bound principal. Runtime-session mode requires real bound_session; service-instance mode requires actual service_instance. These minimum local schema arms never override the actual owner's additional epoch/seat/session/custody requirements. Profile kind comes from authenticated duty/profile owner readback, not a caller choice. Service principals with genuine grant, lifecycle instance/generation and autonomous no-assignment proof need no synthetic Runtime evidence. Actual Runtime E493 waits require a compatible profile and actual Runtime-owned registration. Retirement checks exact owner-proven ended/replaced identity/generation, independent of live-action liveness. Canonical E274 and every other canonical definition remain unchanged.

## Journal owner readback and local one-shot protocol

[M55-owner-disposition](ix://agent-ix/ix-board/M55-owner-disposition) joins original M29 decision/E161 and M32 divergence/E211 under their existing canonical authority. M55 consumes original owner facts; no local fold raises either kind. Ordinary refusal/block/unknown keeps its original disposition.

[M68-one-shot-input](ix://agent-ix/ix-board/M68-one-shot-input) is a non-numbered local command/readback whose exact closed command discriminator, required fields and source qualification are declared in its own artifact. [M68-one-shot-duty](ix://agent-ix/ix-board/M68-one-shot-duty) owns original-key admission, absolute deadline, dispatch, settlement and cancellation/winner semantics; [M68-one-shot-disposition](ix://agent-ix/ix-board/M68-one-shot-disposition) is the typed receiver readback. It supplies no E243/E244/peer event or alternate canonical registry definition. Existing numbered-event schema branches and codecs remain unchanged.

## Local one-shot cancellation retirement fact

[M68-one-shot-cancel-settled](ix://agent-ix/ix-board/M68-one-shot-cancel-settled) is a non-numbered native M68 post-commit fact from the five successful T38 arms. It reads the one original Waived settlement/acknowledgement/clock retirement fence and original fact/outbox, under exact request/admission/instance/revision/clock/domain/winner/custody qualification. Only that kind is the added local cancellation reference; mixed one-shot commands are excluded. It creates no canonical E###, E276, alternate numbered schema branch or new issuing role.
