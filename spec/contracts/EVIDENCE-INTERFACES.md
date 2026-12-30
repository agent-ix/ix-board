---
id: EVIDENCE-INTERFACES
title: "Canonical evidence events and qualified Board projections"
type: value_object
object: value_object
---
# Canonical evidence events and qualified Board projections

Interface delta from accepted316add7d. Exact logical declarations are read from published dev-team b502f71fe0ca1480870149812fbf4231b72cb0d3 without changing its detached checkout. No canonical owner namespace, source authority, event identity or wire version is invented. Common contract stays approved aba3ce767b18eb268c1bbbb18876d9297d0da7a9; business types stay e8dc67c2fc852e5a40e6972e90e30474cb48d043.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| canonical_event | JsonObject | 1..1 | |
| projection_id | String | 1..1 | |
| decoder_revision | String | 1..1 | |

## Canonical and local artifact manifest

Workflow names in producer/authority columns are declared capability/issuer profiles, not a closed list of role_definition identities. Actual original issuer/record ownership remains mandatory. EVIDENCE-AUTHORITY separately qualifies current handling versus original-fact authority and the actual M12 Assignment/AssignmentCaseBinding. Local E243, E257 and E274 decoder outputs below carry qualified owner/population/duty reference bindings; no canonical payload fields or shared CaseBinding alias are changed. Existing ticket-order codecs apply only where real ticket bindings exist. A missing generic shared alias/profile remains an actual peer interface dependency and must not be repaired with synthetic tickets or stubs.

For the45 owned kinds, the previous expanded file becomes the distinct projection path and its original canonical path now declares exact logical fields. For the20 externally owned kinds, the canonical target remains with its actual owner and the existing local artifact remains a projection. All machine event bindings consume/raise canonical E###; no E###-board-codec is an admitted event kind.

| Kind | Canonical target and declaration | Expanded projection artifact | Canonical producer and emitting authority |
|---|---|---|---|
| E222 | ix://agent-ix/ix-board/E222; spec/contracts/events/E222-source-requested.md | spec/contracts/events/E222-board-codec.md (E222-board-codec) | Board command; M50 |
| E223 | ix://agent-ix/ix-board/E223; spec/contracts/events/E223-cache-lookup_completed.md | spec/contracts/events/E223-board-codec.md (E223-board-codec) | Cache; M51 |
| E224 | ix://agent-ix/ix-board/E224; spec/contracts/events/E224-source-fetch_started.md | spec/contracts/events/E224-board-codec.md (E224-board-codec) | Source adapter; M50 |
| E225 | ix://agent-ix/ix-board/E225; spec/contracts/events/E225-source-page_received.md | spec/contracts/events/E225-board-codec.md (E225-board-codec) | Provider adapter; M50 |
| E226 | ix://agent-ix/ix-board/E226; spec/contracts/events/E226-source-validated.md | spec/contracts/events/E226-board-codec.md (E226-board-codec) | Source validator; M50 |
| E227 | ix://agent-ix/ix-board/E227; spec/contracts/events/E227-source-published.md | spec/contracts/events/E227-board-codec.md (E227-board-codec) | Cache; M51 |
| E228 | ix://agent-ix/ix-board/E228; spec/contracts/events/E228-source-failed.md | spec/contracts/events/E228-board-codec.md (E228-board-codec) | Source adapter; M50 |
| E229 | ix://agent-ix/ix-board/E229; spec/contracts/events/E229-source-deferred.md | spec/contracts/events/E229-board-codec.md (E229-board-codec) | Admission or budget controller; M50 |
| E230 | ix://agent-ix/ix-board/E230; spec/contracts/events/E230-cache-invalidated.md | spec/contracts/events/E230-board-codec.md (E230-board-codec) | Authorized mutation adapter; M51 |
| E231 | ix://agent-ix/ix-board/E231; spec/contracts/events/E231-quota-evidence_observed.md | spec/contracts/events/E231-board-codec.md (E231-board-codec) | Provider adapter; M52/M53 |
| E232 | ix://agent-ix/ix-board/E232; spec/contracts/events/E232-quota-reserved.md | spec/contracts/events/E232-board-codec.md (E232-board-codec) | Quota gate; M52/M53 |
| E233 | ix://agent-ix/ix-board/E233; spec/contracts/events/E233-quota-held.md | spec/contracts/events/E233-board-codec.md (E233-board-codec) | Quota gate; M52/M53 |
| E234 | ix://agent-ix/ix-board/E234; spec/contracts/events/E234-quota-settled.md | spec/contracts/events/E234-board-codec.md (E234-board-codec) | Quota gate; M52/M53 |
| E235 | ix://agent-ix/ix-board/E235; spec/contracts/events/E235-quota-backoff_started.md | spec/contracts/events/E235-board-codec.md (E235-board-codec) | Provider adapter; M52/M53 |
| E236 | ix://agent-ix/ix-board/E236; spec/contracts/events/E236-quota-window_changed.md | spec/contracts/events/E236-board-codec.md (E236-board-codec) | Quota clock; M52/M53 |
| E237 | ix://agent-ix/ix-board/E237; spec/contracts/events/E237-source-cursor_committed.md | spec/contracts/events/E237-board-codec.md (E237-board-codec) | Ingestion controller; M54 |
| E238 | ix://agent-ix/ix-board/E238; spec/contracts/events/E238-source-gap_detected.md | spec/contracts/events/E238-board-codec.md (E238-board-codec) | Ingestion controller; M54 |
| E239 | ix://agent-ix/ix-board/E239; spec/contracts/events/E239-source-resumed.md | spec/contracts/events/E239-board-codec.md (E239-board-codec) | Ingestion controller; M54 |
| E240 | ix://agent-ix/ix-board/E240; spec/contracts/events/E240-journal-event_appended.md | spec/contracts/events/E240-board-codec.md (E240-board-codec) | Factory journal; M55 |
| E241 | ix://agent-ix/ix-board/E241; spec/contracts/events/E241-journal-replay_completed.md | spec/contracts/events/E241-board-codec.md (E241-board-codec) | Factory journal; M55 |
| E242 | ix://agent-ix/ix-board/E242; spec/contracts/events/E242-observation-publication_decided.md | spec/contracts/events/E242-board-codec.md (E242-board-codec) | Observation store; M56 |
| E243 | ix://agent-ix/dev-team/E243; ix://agent-ix/dev-team/E243 | spec/contracts/events/E243-schedule-declared.md (E243-board-codec) | Service or program owner; M57 cadence and job owners in participating repositories |
| E244 | ix://agent-ix/dev-team/E244; ix://agent-ix/dev-team/E244 | spec/contracts/events/E244-schedule-due.md (E244-board-codec) | Scheduler; M57 cadence and job owners in participating repositories |
| E245 | ix://agent-ix/dev-team/E245; ix://agent-ix/dev-team/E245 | spec/contracts/events/E245-schedule-claimed.md (E245-board-codec) | Scheduler; M57 cadence and job owners in participating repositories |
| E246 | ix://agent-ix/dev-team/E246; ix://agent-ix/dev-team/E246 | spec/contracts/events/E246-schedule-started.md (E246-board-codec) | Scheduled worker; M57 cadence and job owners in participating repositories |
| E247 | ix://agent-ix/dev-team/E247; ix://agent-ix/dev-team/E247 | spec/contracts/events/E247-schedule-finished.md (E247-board-codec) | Scheduled worker; M57 cadence and job owners in participating repositories |
| E248 | ix://agent-ix/dev-team/E248; ix://agent-ix/dev-team/E248 | spec/contracts/events/E248-schedule-overdue.md (E248-board-codec) | Scheduler; M57 cadence and job owners in participating repositories |
| E257 | ix://agent-ix/ix-board/E257; spec/contracts/events/E257-forecast-issued.md | spec/contracts/events/E257-board-codec.md (E257-board-codec) | Board forecast controller; M63 |
| E258 | ix://agent-ix/ix-board/E258; spec/contracts/events/E258-forecast-matured.md | spec/contracts/events/E258-board-codec.md (E258-board-codec) | Board outcome observer; M63 |
| E259 | ix://agent-ix/ix-board/E259; spec/contracts/events/E259-forecast-voided.md | spec/contracts/events/E259-board-codec.md (E259-board-codec) | Board forecast controller; M63 |
| E260 | ix://agent-ix/dev-team/E260; ix://agent-ix/dev-team/E260 | spec/contracts/events/E260-measurement-collected.md (E260-board-codec) | Exporter; M64 participating measurement producers, including M62 |
| E261 | ix://agent-ix/dev-team/E261; ix://agent-ix/dev-team/E261 | spec/contracts/events/E261-measurement-published.md (E261-board-codec) | Publisher; M64 participating measurement producers, including M62 |
| E262 | ix://agent-ix/dev-team/E262; ix://agent-ix/dev-team/E262 | spec/contracts/events/E262-measurement-expired.md (E262-board-codec) | Measurement clock; M64 participating measurement producers, including M62 |
| E267 | ix://agent-ix/ix-board/E267; spec/contracts/events/E267-improvement-proposed.md | spec/contracts/events/E267-board-codec.md (E267-board-codec) | Coordinator or assessment owner; M66 |
| E268 | ix://agent-ix/ix-board/E268; spec/contracts/events/E268-improvement-applied.md | spec/contracts/events/E268-board-codec.md (E268-board-codec) | Authorized owner; M66 |
| E269 | ix://agent-ix/ix-board/E269; spec/contracts/events/E269-improvement-measured.md | spec/contracts/events/E269-board-codec.md (E269-board-codec) | Board analysis; M66 |
| E270 | ix://agent-ix/ix-board/E270; spec/contracts/events/E270-improvement-ended.md | spec/contracts/events/E270-board-codec.md (E270-board-codec) | Assessment owner; M66 |
| E271 | ix://agent-ix/dev-team/E271; ix://agent-ix/dev-team/E271 | spec/contracts/events/E271-assessment-opened.md (E271-board-codec) | Assessment owner; M67 |
| E272 | ix://agent-ix/dev-team/E272; ix://agent-ix/dev-team/E272 | spec/contracts/events/E272-assessment-submitted.md (E272-board-codec) | Assigned assessor; M67 |
| E273 | ix://agent-ix/dev-team/E273; ix://agent-ix/dev-team/E273 | spec/contracts/events/E273-assessment-completed.md (E273-board-codec) | Assessment owner; M67 |
| E274 | ix://agent-ix/ix-board/E274; spec/contracts/events/E274-obligation-assigned.md | spec/contracts/events/E274-board-codec.md (E274-board-codec) | Board schedule controller; M68 |
| E275 | ix://agent-ix/ix-board/E275; spec/contracts/events/E275-obligation-accepted.md | spec/contracts/events/E275-board-codec.md (E275-board-codec) | Authorized receiver; M68 |
| E276 | ix://agent-ix/ix-board/E276; spec/contracts/events/E276-obligation-waived.md | spec/contracts/events/E276-board-codec.md (E276-board-codec) | Authorized owner; M68 |
| E440 | ix://agent-ix/ix-board/E440; spec/contracts/events/E440-cache-refresh_claimed.md | spec/contracts/events/E440-board-codec.md (E440-board-codec) | Cache; M51 |
| E441 | ix://agent-ix/ix-board/E441; spec/contracts/events/E441-cache-refresh_claim_ended.md | spec/contracts/events/E441-board-codec.md (E441-board-codec) | Cache or claim clock; M51 |
| E442 | ix://agent-ix/ix-board/E442; spec/contracts/events/E442-quota-reservation_expired.md | spec/contracts/events/E442-board-codec.md (E442-board-codec) | Quota gate; M52/M53 |
| E443 | ix://agent-ix/ix-board/E443; spec/contracts/events/E443-source-cursor_invalidated.md | spec/contracts/events/E443-board-codec.md (E443-board-codec) | Cache migration or ingestion controller; M54 |
| E444 | ix://agent-ix/ix-board/E444; spec/contracts/events/E444-journal-event_rejected.md | spec/contracts/events/E444-board-codec.md (E444-board-codec) | Factory journal; M55 |
| E445 | ix://agent-ix/ix-board/E445; spec/contracts/events/E445-journal-replay_requested.md | spec/contracts/events/E445-board-codec.md (E445-board-codec) | Operator, qualification harness or Board start-up; M55 |
| E446 | ix://agent-ix/ix-board/E446; spec/contracts/events/E446-observation-returned.md | spec/contracts/events/E446-board-codec.md (E446-board-codec) | Observation store; M56 |
| E447 | ix://agent-ix/ix-board/E447; spec/contracts/events/E447-observation-failed.md | spec/contracts/events/E447-board-codec.md (E447-board-codec) | Observation supervisor; M56 |
| E460 | ix://agent-ix/dev-team/E460; ix://agent-ix/dev-team/E460 | spec/contracts/events/E460-schedule-deferred.md (E460-board-codec) | Scheduler; M57 cadence and job owners in participating repositories |
| E461 | ix://agent-ix/dev-team/E461; ix://agent-ix/dev-team/E461 | spec/contracts/events/E461-schedule-control_changed.md (E461-board-codec) | Job owner; M57 cadence and job owners in participating repositories |
| E462 | ix://agent-ix/dev-team/E462; ix://agent-ix/dev-team/E462 | spec/contracts/events/E462-schedule-run_lost.md (E462-board-codec) | Scheduler clock, with supervisor evidence; M57 cadence and job owners in participating repositories |
| E480 | ix://agent-ix/ix-board/E480; spec/contracts/events/E480-forecast-item_ended.md | spec/contracts/events/E480-board-codec.md (E480-board-codec) | Board outcome observer (factory fold); M63 |
| E481 | ix://agent-ix/ix-board/E481; spec/contracts/events/E481-forecast-horizon_elapsed.md | spec/contracts/events/E481-board-codec.md (E481-board-codec) | Board forecast clock; M63 |
| E482 | ix://agent-ix/dev-team/E482; ix://agent-ix/dev-team/E482 | spec/contracts/events/E482-measurement-period_closed.md (E482-board-codec) | Measurement producer; M64 participating measurement producers, including M62 |
| E483 | ix://agent-ix/dev-team/E483; ix://agent-ix/dev-team/E483 | spec/contracts/events/E483-measurement-publication_started.md (E483-board-codec) | Publisher; M64 participating measurement producers, including M62 |
| E484 | ix://agent-ix/dev-team/E484; ix://agent-ix/dev-team/E484 | spec/contracts/events/E484-measurement-publication_failed.md (E484-board-codec) | Publisher; M64 participating measurement producers, including M62 |
| E488 | ix://agent-ix/ix-board/E488; spec/contracts/events/E488-improvement-window_elapsed.md | spec/contracts/events/E488-board-codec.md (E488-board-codec) | Board analysis clock; M66 |
| E491 | ix://agent-ix/dev-team/E491; ix://agent-ix/dev-team/E491 | spec/contracts/events/E491-assessment-actions_recorded.md (E491-board-codec) | Assessment owner; M67 |
| E492 | ix://agent-ix/ix-board/E492; spec/contracts/events/E492-obligation-returned.md | spec/contracts/events/E492-board-codec.md (E492-board-codec) | Authorized receiver; M68 |
| E493 | ix://agent-ix/ix-runtime/E493; ix://agent-ix/ix-runtime/E493 | spec/contracts/events/E493-obligation-wait_changed.md (E493-board-codec) | Duty owner through Runtime; M24 registration, M68 duty projection |
| E494 | ix://agent-ix/ix-board/E494; spec/contracts/events/E494-obligation-closed.md | spec/contracts/events/E494-board-codec.md (E494-board-codec) | Board schedule controller; M68 |
| E495 | ix://agent-ix/ix-board/E495; spec/contracts/events/E495-obligation-lapsed.md | spec/contracts/events/E495-board-codec.md (E495-board-codec) | Board schedule controller; M68 |

## Exact field and presence manifest

A ? suffix means conditional under the named catalogue rule; [] means a required collection property with source order/item attribution preserved. Explicit enum(...) lists are closed. Named non-kernel logical types remain visible even where Quire uses JsonObject; the referenced record/provider owner supplies the actual inner codec and issuer authority. This is an interface declaration, not a fabricated nested codec. Scalar occurrence is the qualified projection of original occurrence, and observed_at retains original observation independently; unsupported unknown is held.

| Kind | Exact canonical logical fields | Prior expanded local fields |
|---|---|---|
| E222 | `run:SourceRun`; `operation:SourceOperation`; `caller_class:CallerClass`; `budget:BudgetRef` | source_run, operation, operation_sequence, caller_class, absolute_deadline, source_budget, purpose, deadline_instance |
| E223 | `key:CacheKey`; `coverage:Coverage`; `freshness:Freshness`; `generation:ProviderGeneration` | cache_key, coverage, collected_at, freshness_seconds, generation, lookup_outcome, invalid_reason |
| E224 | `run:SourceRun`; `reservation:QuotaReservation`; `page:PageRef` | source_run, reservation, page, dispatch_at |
| E225 | `page_identity:PageRef`; `revision:Revision`; `cost:QuotaQuantity`; `continuation:CursorValue?` | source_run, reservation, page_key, provider_revision, actual_cost, continuation |
| E226 | `entity:SourceEntityRef`; `coverage:Coverage`; `validation_evidence:EvidenceRef[]` | subject_key, coverage, validation_evidence, generation |
| E227 | `projection:ProjectionRef`; `generation:ProviderGeneration`; `published_at:Instant` | projection, generation, collected_at |
| E228 | `operation:SourceOperation`; `failure_category:SourceFailureKind`; `affected_keys:CacheKey[]` | operation, failure_category, affected_keys, source_run, response_received |
| E229 | `operation:SourceOperation`; `reason:Reason`; `retry_at:Instant?` | operation, reason, retry_at, source_run |
| E230 | `entity:SourceEntityRef`; `previous_generation:ProviderGeneration`; `current_generation:ProviderGeneration` | entity, previous_generation, current_generation, effect_intent |
| E231 | `pool:QuotaPool`; `dimension:QuotaDimension`; `capacity:QuotaQuantity`; `remaining:QuotaQuantity`; `reset_at:Instant?` | quota_pool, dimension, capacity, remaining, reset_at, reset_generation, response_at |
| E232 | `pool:QuotaPool`; `dimension:QuotaDimension`; `request:SourceRun`; `cost:QuotaQuantity` | quota_pool, dimension, reservation, source_run, request_key, estimated_cost, reset_generation, policy_revision |
| E233 | `pool:QuotaPool`; `caller:CallerClass`; `hold_reason:Reason`; `retry_at:Instant?` | quota_pool, caller_class, hold_reason, retry_at, policy_revision |
| E234 | `reservation:QuotaReservation`; `actual_cost:QuotaQuantity`; `provider_evidence:EvidenceRef[]` | reservation, actual_cost, settlement_kind, provider_evidence, reset_generation |
| E235 | `pool:QuotaPool`; `limit_type:QuotaDimension`; `reset_at:Instant` | quota_pool, limit_type, reset_at, reset_generation, provider_evidence |
| E236 | `pool:QuotaPool`; `previous_window:TimeWindow`; `current_window:TimeWindow`; `deadline:DeadlineRef` | quota_pool, previous_window, current_window, reset_at |
| E237 | `stream:SourceStreamRef`; `coverage:Coverage`; `watermark:Watermark` | stream, coverage, watermark, checkpoint_revision |
| E238 | `stream:SourceStreamRef`; `missing_interval:TimeWindow`; `consequence:Reason` | stream, missing_from, missing_to, consequence, cause |
| E239 | `stream:SourceStreamRef`; `repaired_coverage:Coverage`; `watermark:Watermark` | stream, repaired_coverage, watermark |
| E240 | `event_identity:EventRef`; `sequence:Ordinal`; `model_revision:ModelRevision` | appended_event, sequence, model_revision, source_stream |
| E241 | `interval:ReplayInterval`; `resulting_projection:ProjectionRef`; `coverage:Coverage` | interval_from, interval_to, projection, coverage, model_revision, known_at |
| E242 | `run:SourceRun`; `outcome:enum(published,older_than_current)` | observation, source_run, outcome, evidence_cut, current_pointer_revision |
| E243 | `job:ScheduledJob`; `owner:Principal`; `schedule:ScheduleRef`; `limits:PolicyRef` | job, owner_authority_binding, owner_role (optional display), host_set, schedule_revision, interval_seconds, clock_times, fixed_offset, deadline_seconds, execution_bound_seconds, claim_start_bound_seconds, receipt_kind, retries, backfill |
| E244 | `job:ScheduledJob`; `due_at:Instant`; `period:TimeWindow`; `deadline:DeadlineRef` | job, due_at, period, schedule_revision |
| E245 | `job:ScheduledJob`; `run:ScheduleRun`; `claim:ScheduleClaimRef` | job, source_run, period, claim, claim_generation, expires_at |
| E246 | `run:ScheduleRun`; `service:ServiceInstance`; `execution_identity:SubjectRef` | source_run, service, execution_identity, claim, claim_generation |
| E247 | `run:ScheduleRun`; `result:Outcome`; `evidence:EvidenceRef[]` | source_run, result, receipt, claim, claim_generation, failure_category |
| E248 | `job:ScheduledJob`; `deadline:DeadlineRef`; `missing_receipt:ProofKind` | job, period, deadline, missing_receipt |
| E257 | `population:ScopeRef`; `horizon:TimeWindow`; `prediction:ForecastValue`; `baseline:EvidenceRef` | forecast, forecast_kind, population_binding, plan_revision (conditional plan-backed profile), population, horizon_at, prediction, baseline |
| E258 | `forecast:Forecast`; `actual_outcomes:ForecastOutcome[]` | forecast, actual_outcomes, coverage |
| E259 | `forecast:Forecast`; `invalidating_evidence:EvidenceRef[]` | forecast, invalidating_evidence, reason |
| E260 | `series:SeriesRef`; `samples:MeasurementRef[]`; `sampled_at:Instant`; `coverage:Coverage` | series, period, samples, collected_at, coverage |
| E261 | `series:SeriesRef`; `period:TimeWindow`; `publication_evidence:EvidenceRef[]` | series, period, publication_attempt, publication_receipt, collected_at, coverage, target, sealed_revision, sealed_cut, sample_set_reference, expires_at, current |
| E262 | `series:SeriesRef`; `previous_at:Instant`; `freshness_limit:Duration`; `deadline:DeadlineRef` | series, period, previous_time, freshness_seconds, policy_revision |
| E267 | `hypothesis:HypothesisRef`; `scope:ScopeRef`; `baseline:EvidenceRef` | intervention, hypothesis, measure, scope, expected_direction, expected_size, baseline_reference |
| E268 | `intervention:Improvement`; `applied_at:Instant`; `expected_effect:MeasurementTarget` | intervention, applied_at, expected_effect, baseline, policy_revision, window_end, minimum_samples |
| E269 | `before_evidence:EvidenceRef[]`; `after_evidence:EvidenceRef[]`; `sample_coverage:Coverage` | intervention, before_evidence, after_evidence, sample_coverage, measurement_round, baseline_interval, after_interval, sample_keys, applied_at, policy_revision |
| E270 | `outcome:enum(helped,did_not_help,inconclusive,withdrawn)` | intervention, verdict, figures, reason, policy_revision |
| E271 | `assessment:Assessment`; `scope:ScopeRef`; `period:TimeWindow` | assessment, scope, period, duty_instance |
| E272 | `assessment:Assessment`; `evidence:EvidenceRef[]`; `findings:Finding[]` | assessment, evidence, findings, duty_instance |
| E273 | `assessment:Assessment`; `result:Outcome`; `action_references:ActionRecordRef[]` | assessment, result, action_references, duty_instance |
| E274 | `duty:Obligation`; `role:Role`; `due_at:Instant` | duty_instance, authority_binding, duty_declaration, bound_principal, principal_profile_ref/revision/kind, principal_generation, principal_lifecycle_evidence, service_instance (service profile), duty_assignment (conditional), duty_case_binding (conditional), role (optional display), due_at, bound_session (conditional), assignment_epoch (conditional legacy projection) |
| E275 | `duty:Obligation`; `artifact:ArtifactRef`; `acceptance:DecisionRef` | duty_instance, artifact, acceptance, receiver_authority |
| E276 | `duty:Obligation`; `reason:Reason`; `authority:AuthorityRef` | duty_instance, reason, decision_receipt |
| E440 | `key:CacheKey`; `owner_run:SourceRun`; `generation:ProviderGeneration`; `claim_expires_at:Instant` | cache_key, owner_run, generation, claim, claim_expires_at |
| E441 | `key:CacheKey`; `claim:CacheRefreshClaim`; `outcome:enum(published,released,expired,superseded,wait_bound_reached)` | cache_key, claim, generation, outcome |
| E442 | `reservation:QuotaReservation`; `run:SourceRun`; `returned_cost:QuotaQuantity`; `deadline:DeadlineRef` | reservation, source_run, returned_cost, reset_generation |
| E443 | `stream:SourceStreamRef`; `scope:ScopeRef`; `cause:Reason` | stream, canonical_scope, cause, previous_watermark |
| E444 | `source:SourceIdentity`; `raw_kind:EventKind`; `cause:enum(unknown_kind,producer_not_permitted,unknown_model_revision)` | source, raw_kind, raw_record_reference, cause, divergence |
| E445 | `interval:ReplayInterval`; `pinned_model_revision:ModelRevision`; `purpose:ReplayPurpose` | interval_from, interval_to, pinned_model_revision, purpose, known_at |
| E446 | `observation:Observation`; `requester:Principal`; `joined_callers:Principal[]` | observation, requesters, evidence_cut |
| E447 | `observation:Observation`; `cause:Reason`; `collected:EvidenceRef[]` | observation, cause, collected_evidence |
| E460 | `job:ScheduledJob`; `period:TimeWindow`; `reason:Reason`; `retry_at:Instant?` | job, period, reason, retry_at, schedule_revision |
| E461 | `job:ScheduledJob`; `enabled:Bool`; `schedule_revision:Revision` | job, enabled, schedule_revision, owner_authority |
| E462 | `job:ScheduledJob`; `run:ScheduleRun`; `last_evidence:EvidenceRef[]`; `worker_proven_gone:Truth`; `deadline:DeadlineRef` | job, source_run, last_evidence, worker_proven_gone, supervisor_receipt, claim_generation |
| E480 | `forecast:Forecast`; `item:ForecastItemRef`; `final_state:StateId`; `finished_at:Instant` | forecast, item, final_state, finish_at, process_move_receipt |
| E481 | `forecast:Forecast`; `horizon:TimeWindow`; `items_not_ended:ForecastItemRef[]`; `deadline:DeadlineRef` | forecast, horizon_at, unfinished_items |
| E482 | `series:SeriesRef`; `period:TimeWindow`; `coverage:enum(complete,partial)`; `sample_count:Count` | series, period, coverage, sample_count |
| E483 | `series:SeriesRef`; `period:TimeWindow`; `target:PublicationTarget`; `attempt:AttemptRef` | series, period, target, publication_attempt, sealed_revision, sealed_cut, sample_set_reference, collected_at, expires_at, target_revision |
| E484 | `series:SeriesRef`; `period:TimeWindow`; `attempt:AttemptRef`; `cause:Reason`; `certainty:enum(certain,uncertain)` | series, period, publication_attempt, cause, certainty |
| E488 | `intervention:Improvement`; `window:TimeWindow`; `samples_seen:Count`; `deadline:DeadlineRef` | intervention, window_start, window_end, samples_seen, policy_revision |
| E491 | `assessment:Assessment`; `finding_actions:FindingAction[]` | assessment, finding_dispositions |
| E492 | `duty_instance:Obligation`; `rejected_artifact:ArtifactRef`; `reason:Reason` | duty_instance, rejected_artifact, reason, receiver_authority |
| E493 | `duty_instance:Obligation`; `wait_id:Wait`; `action:enum(entered,left)` | duty_instance, wait, state, resume_authority |
| E494 | `duty_instance:Obligation`; `outcome:enum(done,done_late,lapsed)`; `evidence:EvidenceRef[]` | duty_instance, outcome, evidence |
| E495 | `duty_instance:Obligation`; `replacing_instance:Obligation` | duty_instance, newer_instance, declaration_revision |

## Conditional and decoder obligations

E225 continuation is required for a nonfinal page; finality must be proved by the adapter. E229/E233/E460 retry_at exists only with the owner-established next permitted retry, never for an indefinite hold. E231 reset_at exists only with verified reset evidence for that exact dimension; omission grants no replenishment. Every closed enum is exactly the listed arm. No selected65 logical payload has a Choice arm beyond these recorded optionals and enums; a decoder must never invent one from a local variant. E491 finding_actions is ordered, one original attributable outcome per assessed finding, action+owner or no-action reason, empty only with verified-empty source. E491 supplies no M66 publication or M68 disposition authority.

Canonical requiredness precedes local decoding. In particular, an E223 local absent-cache view cannot manufacture canonical Coverage/Freshness/ProviderGeneration: it must obtain the actual declared owner representation or stay unqualified. E480 canonical finished_at is required even when a local cancellation view omitted finish_at; no missing time is filled from reception or invented. The decoder must recover actual qualified terminal-time evidence or retain that local input without admitting canonical E480. E269 canonical before_evidence/after_evidence are required EvidenceRef arrays; local string keys must resolve to those exact attributable records and may not replace them. A decoder proving those joins can construct local guard inputs only for the original canonical identity, model revision and captured evidence cut. Unknown code/record/type/authority/conditional binding leaves dependent eligibility unknown. Future implementation conformance is separate from authoring these canonical outer shapes.

## Truth and narrower local Boolean selectors

Canonical Truth is true/false/unknown, never a Boolean default. In particular shared E462 worker_proven_gone is Truth in the canonical registry. The local Boolean selector can be supplied only for a qualified actual true/false value; canonical unknown never becomes false. Unsupported decoding leaves that selector and its dependent guard unknown while preserving the original canonical event and every other independently qualified fact. An unavailable full expanded view does not discard independent canonical facts or authorize a custody release.
