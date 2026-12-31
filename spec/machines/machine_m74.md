---
id: machine_m74
title: "M74 typed release authorization and publication"
type: state_machine
object: state_machine
relationships:
  - type: references
    target: ix://agent-ix/ix-board/subject_m74
  - type: references
    target: ix://agent-ix/ix-relay/E110
  - type: consumes
    target: ix://agent-ix/ix-board/E508
  - type: consumes
    target: ix://agent-ix/ix-board/E300
  - type: consumes
    target: ix://agent-ix/ix-board/E201
  - type: consumes
    target: ix://agent-ix/ix-board/E205
  - type: consumes
    target: ix://agent-ix/ix-board/E301
  - type: consumes
    target: ix://agent-ix/ix-board/E509
  - type: consumes
    target: ix://agent-ix/ix-board/E302
  - type: consumes
    target: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
  - type: references
    target: ix://agent-ix/ix-board/M74-release-duty-request
  - type: consumes
    target: ix://agent-ix/ix-board/m31_dispatch_claim_readback
  - type: consumes
    target: ix://agent-ix/dev-team/E005
  - type: consumes
    target: ix://agent-ix/ix-board/E303
  - type: consumes
    target: ix://agent-ix/dev-team/E008
  - type: consumes
    target: ix://agent-ix/dev-team/E009
  - type: consumes
    target: ix://agent-ix/dev-team/E007
  - type: consumes
    target: ix://agent-ix/ix-board/E304
  - type: consumes
    target: ix://agent-ix/ix-board/E510
  - type: consumes
    target: ix://agent-ix/agent-plugins/E296
  - type: consumes
    target: ix://agent-ix/agent-plugins/E297
  - type: consumes
    target: ix://agent-ix/agent-plugins/E298
  - type: consumes
    target: ix://agent-ix/agent-plugins/E299
  - type: consumes
    target: ix://agent-ix/dev-team/E006
operating_contract:
  owner: ix://agent-ix/ix-board/FR-1628
  subject: ix://agent-ix/ix-board/subject_m74
  common_contract: ix://agent-ix/dev-team/FR-020
  common_revision: "aba3ce767b18eb268c1bbbb18876d9297d0da7a9"
  initial_state: Unopened
  terminal_states: ["Confirmed", "Withdrawn"]
  actors:
    - id: coordinator
      authority: ix://agent-ix/ix-board/FR-1628
    - id: release_publisher
      authority: ix://agent-ix/ix-board/FR-1628
    - id: independent_assessor
      authority: ix://agent-ix/ix-board/FR-1628
    - id: release_authority
      authority: ix://agent-ix/ix-board/FR-1628
    - id: board_controller
      authority: ix://agent-ix/ix-board/FR-1628
    - id: claim_adapter
      authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
    - id: provider_adapter
      authority: ix://agent-ix/dev-team/E005
    - id: uncertainty_adapter
      authority: ix://agent-ix/dev-team/E008
    - id: reconciliation_controller
      authority: ix://agent-ix/dev-team/E009
    - id: publication_observer
      authority: ix://agent-ix/ix-board/E304
    - id: merge_source
      authority: ix://agent-ix/ix-board/E201
    - id: closure_source
      authority: ix://agent-ix/ix-board/E205
    - id: catalogue_publisher
      authority: ix://agent-ix/agent-plugins/E296
    - id: catalogue_independent_reviewer
      authority: ix://agent-ix/agent-plugins/E297
    - id: catalogue_maintainer
      authority: ix://agent-ix/agent-plugins/E298
    - id: catalogue_status_actor
      authority: ix://agent-ix/agent-plugins/E299
    - id: withdrawal_authority
      authority: ix://agent-ix/ix-board/E510
  transitions:
    - id: m74_open_finished
      operation: m74_open_finished
      event: ix://agent-ix/ix-board/E508
      actor: coordinator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_open_early
      operation: m74_open_early
      event: ix://agent-ix/ix-board/E508
      actor: coordinator
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_refuse_reason
      operation: m74_refuse_reason
      event: ix://agent-ix/ix-board/E508
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_refuse_overlap
      operation: m74_refuse_overlap
      event: ix://agent-ix/ix-board/E508
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_bind_evidence
      operation: m74_bind_evidence
      event: ix://agent-ix/ix-board/E300
      actor: release_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_merge
      operation: m74_observe_merge
      event: ix://agent-ix/ix-board/E201
      actor: merge_source
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_closure
      operation: m74_observe_closure
      event: ix://agent-ix/ix-board/E205
      actor: closure_source
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_accept
      operation: m74_accept
      event: ix://agent-ix/ix-board/E301
      actor: independent_assessor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_refuse_acceptance
      operation: m74_refuse_acceptance
      event: ix://agent-ix/ix-board/E301
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_hold_assessment
      operation: m74_hold_assessment
      event: ix://agent-ix/ix-board/E509
      actor: independent_assessor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_authorize
      operation: m74_authorize
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_authorize_owner
      operation: m74_authorize_owner
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_request_owner_order
      operation: m74_request_owner_order
      event: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_hold_owner_admission
      operation: m74_hold_owner_admission
      event: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_record_dispatch
      operation: m74_record_dispatch
      event: ix://agent-ix/ix-board/m31_dispatch_claim_readback
      actor: claim_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_refuse_dispatch
      operation: m74_refuse_dispatch
      event: ix://agent-ix/dev-team/E005
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_complete_entry
      operation: m74_complete_entry
      event: ix://agent-ix/ix-board/E303
      actor: release_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_record_published
      operation: m74_record_published
      event: ix://agent-ix/ix-board/E303
      actor: release_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_record_uncertainty
      operation: m74_record_uncertainty
      event: ix://agent-ix/dev-team/E008
      actor: uncertainty_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_retain_held_uncertainty
      operation: m74_retain_held_uncertainty
      event: ix://agent-ix/dev-team/E008
      actor: uncertainty_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_read_applied
      operation: m74_read_applied
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_read_held_applied
      operation: m74_read_held_applied
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_read_no_effect
      operation: m74_read_no_effect
      event: ix://agent-ix/dev-team/E009
      actor: reconciliation_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_hold_provider_refusal
      operation: m74_hold_provider_refusal
      event: ix://agent-ix/dev-team/E007
      actor: provider_adapter
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_hold_release
      operation: m74_hold_release
      event: ix://agent-ix/ix-board/E509
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_reauthorize
      operation: m74_reauthorize
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_reauthorize_owner
      operation: m74_reauthorize_owner
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_reauthorize_settled
      operation: m74_reauthorize_settled
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_reauthorize_settled_owner
      operation: m74_reauthorize_settled_owner
      event: ix://agent-ix/ix-board/E302
      actor: release_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_record_confirmation
      operation: m74_record_confirmation
      event: ix://agent-ix/ix-board/E304
      actor: publication_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_confirm_release
      operation: m74_confirm_release
      event: ix://agent-ix/ix-board/E304
      actor: publication_observer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_record_wrong_publication
      operation: m74_record_wrong_publication
      event: ix://agent-ix/ix-board/E304
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_withdraw_prepublication
      operation: m74_withdraw_prepublication
      event: ix://agent-ix/ix-board/E510
      actor: withdrawal_authority
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_refuse_partial_withdrawal
      operation: m74_refuse_partial_withdrawal
      event: ix://agent-ix/ix-board/E510
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_submission
      operation: m74_observe_submission
      event: ix://agent-ix/agent-plugins/E296
      actor: catalogue_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_review
      operation: m74_observe_review
      event: ix://agent-ix/agent-plugins/E297
      actor: catalogue_independent_reviewer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_listing
      operation: m74_observe_listing
      event: ix://agent-ix/agent-plugins/E298
      actor: catalogue_maintainer
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_observe_catalogue_status
      operation: m74_observe_catalogue_status
      event: ix://agent-ix/agent-plugins/E299
      actor: catalogue_status_actor
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_request_held_owner_order
      operation: m74_request_held_owner_order
      event: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_retain_publication_pending_pins
      operation: m74_retain_publication_pending_pins
      event: ix://agent-ix/ix-board/E303
      actor: release_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_retain_held_publication
      operation: m74_retain_held_publication
      event: ix://agent-ix/ix-board/E303
      actor: release_publisher
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_advance_after_pin_readback
      operation: m74_advance_after_pin_readback
      event: ix://agent-ix/dev-team/E006
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
    - id: m74_finish_after_pin_readback
      operation: m74_finish_after_pin_readback
      event: ix://agent-ix/dev-team/E006
      actor: board_controller
      guard_mode: clause
      permitted_effects: []
      emitted_events: []
  guards:
    - clause: m74_guard_open_finished
      evidence:
        - fact: ix://agent-ix/ix-board/E508
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-1
      on_unknown: wait-for-evidence
    - clause: m74_guard_open_early
      evidence:
        - fact: ix://agent-ix/ix-board/E508
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-1
      on_unknown: wait-for-evidence
    - clause: m74_guard_refuse_reason
      evidence:
        - fact: ix://agent-ix/ix-board/E508
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-1
      on_unknown: wait-for-evidence
    - clause: m74_guard_refuse_overlap
      evidence:
        - fact: ix://agent-ix/ix-board/E508
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-1
      on_unknown: wait-for-evidence
    - clause: m74_guard_bind_evidence
      evidence:
        - fact: ix://agent-ix/ix-board/E300
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_merge
      evidence:
        - fact: ix://agent-ix/ix-board/E201
          authority: ix://agent-ix/ix-board/E201
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_closure
      evidence:
        - fact: ix://agent-ix/ix-board/E205
          authority: ix://agent-ix/ix-board/E205
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_accept
      evidence:
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_refuse_acceptance
      evidence:
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_hold_assessment
      evidence:
        - fact: ix://agent-ix/ix-board/E509
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_authorize
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_authorize_owner
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
        - fact: ix://agent-ix/ix-relay/E110
          authority: ix://agent-ix/ix-relay/E110
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_request_owner_order
      evidence:
        - fact: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          authority: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_hold_owner_admission
      evidence:
        - fact: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          authority: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_record_dispatch
      evidence:
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_refuse_dispatch
      evidence:
        - fact: ix://agent-ix/dev-team/E005
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
      on_unknown: wait-for-evidence
    - clause: m74_guard_complete_entry
      evidence:
        - fact: ix://agent-ix/ix-board/E303
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
      on_unknown: wait-for-evidence
    - clause: m74_guard_record_published
      evidence:
        - fact: ix://agent-ix/ix-board/E303
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_record_uncertainty
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/dev-team/E008
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_retain_held_uncertainty
      evidence:
        - fact: ix://agent-ix/dev-team/E008
          authority: ix://agent-ix/dev-team/E008
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_read_applied
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/dev-team/E009
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_read_held_applied
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/dev-team/E009
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_read_no_effect
      evidence:
        - fact: ix://agent-ix/dev-team/E009
          authority: ix://agent-ix/dev-team/E009
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
        - fact: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          authority: ix://agent-ix/ix-board/m31_dispatch_claim_readback
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-7
      on_unknown: wait-for-evidence
    - clause: m74_guard_hold_provider_refusal
      evidence:
        - fact: ix://agent-ix/dev-team/E007
          authority: ix://agent-ix/dev-team/E005
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_hold_release
      evidence:
        - fact: ix://agent-ix/ix-board/E509
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_reauthorize
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_reauthorize_owner
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
        - fact: ix://agent-ix/ix-relay/E110
          authority: ix://agent-ix/ix-relay/E110
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_reauthorize_settled
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_reauthorize_settled_owner
      evidence:
        - fact: ix://agent-ix/ix-board/E302
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
        - fact: ix://agent-ix/ix-board/E301
          authority: ix://agent-ix/ix-board/E301
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
        - fact: ix://agent-ix/ix-relay/E110
          authority: ix://agent-ix/ix-relay/E110
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_record_confirmation
      evidence:
        - fact: ix://agent-ix/ix-board/E304
          authority: ix://agent-ix/ix-board/E304
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_confirm_release
      evidence:
        - fact: ix://agent-ix/ix-board/E304
          authority: ix://agent-ix/ix-board/E304
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_record_wrong_publication
      evidence:
        - fact: ix://agent-ix/ix-board/E304
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_withdraw_prepublication
      evidence:
        - fact: ix://agent-ix/ix-board/E510
          authority: ix://agent-ix/ix-board/E510
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_refuse_partial_withdrawal
      evidence:
        - fact: ix://agent-ix/ix-board/E510
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_submission
      evidence:
        - fact: ix://agent-ix/agent-plugins/E296
          authority: ix://agent-ix/agent-plugins/E296
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_review
      evidence:
        - fact: ix://agent-ix/agent-plugins/E297
          authority: ix://agent-ix/agent-plugins/E297
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_listing
      evidence:
        - fact: ix://agent-ix/agent-plugins/E298
          authority: ix://agent-ix/agent-plugins/E298
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_observe_catalogue_status
      evidence:
        - fact: ix://agent-ix/agent-plugins/E299
          authority: ix://agent-ix/agent-plugins/E299
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence
    - clause: m74_guard_request_held_owner_order
      evidence:
        - fact: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          authority: ix://agent-ix/ix-board/M74-AuthorizationAdmissionRequested
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-2
      on_unknown: wait-for-evidence
    - clause: m74_guard_retain_publication_pending_pins
      evidence:
        - fact: ix://agent-ix/ix-board/E303
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_retain_held_publication
      evidence:
        - fact: ix://agent-ix/ix-board/E303
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-4
      on_unknown: wait-for-evidence
    - clause: m74_guard_advance_after_pin_readback
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-3
      on_unknown: wait-for-evidence
    - clause: m74_guard_finish_after_pin_readback
      evidence:
        - fact: ix://agent-ix/dev-team/E006
          authority: ix://agent-ix/ix-board/FR-1628
          freshness_rule: ix://agent-ix/ix-board/FR-1628-AC-5
      on_unknown: wait-for-evidence

  clocks: []
---
# [machine_m74] M74 release authorization and publication

The model binds the SWM-1545 business types at `e8dc67c2fc852e5a40e6972e90e30474cb48d043`. The exact candidate, source authority and guard evidence come from FR-1628. The typed rows are projections and delegate provider effects to the original protected M31 operation. Their empty effect lists confer no direct provider authority. M74 declares no clock. T12 reads the owning M31 durable claim and original K31-3 pin without waiting for E005. `exact_original_claim_clock` joins the documented G20 scope, original claim, provider and clock identity. Only the exact M31 dispositions can settle the attempt. T01/T02 retain the typed request for M68-T34 admission and T35 original-key readback. M74 uses the exact admitted instance and typed original-key settlement acknowledgement under FR-1628. Missing admission or settlement evidence holds only that duty and explicitly dependent moves. E248 supplies an observation only. [M68 one-shot duty](https://github.com/agent-ix/ix-board/blob/c43c5e0b96ca3b003a882c5acfe68499a75bef4c/spec/contracts/M68-one-shot-duty.md) · [M68 original-key disposition](https://github.com/agent-ix/ix-board/blob/c43c5e0b96ca3b003a882c5acfe68499a75bef4c/spec/contracts/M68-one-shot-disposition.md).

Admission verdicts are single classifications from the exact source records and guard combinations in FR-1628. `intake_verdict` resolves G1–G4 before taking a branch. `assessment_admission` resolves G6/G7 for that candidate. `authorization_path` discriminates the already-committed standing and owner E302 branches. `recorded_current_acceptance` joins the original E301 and current candidate under G17. `current_independent_assessment` reads that original assessment and current assessor/executor bindings under G7. `owner_decision_current` joins the original E110 or its exact source readback under G16 on the owner branch only. `dispatch_verdict` uses G10/G11 and the original attempt. `publication_progress` uses G19; `entries_remain` after a publishing observation requires its matching pin effects already settled, and on held continuation it may include still-required pin work. `confirmation_verdict` uses G14 and the verified confirmation count. `withdrawal_verdict` never treats an unknown provider as verified absence. The remaining fields denote the named verified conjuncts in the linked FR.

Common refusal and exact replay rows T28/T29 are evaluated before any fresh event transition. They have no new event, provider call or state change. T11/T30 consume the separately authorized local admission request. `owner_order_readback` derives from authoritative coverage and distinguishes verified absence, current order, unknown, and invalid or stale evidence. `decision_route` resolves the scoped genuine reason ticket and its authorized route. `decision_request_unfiled` requires the exact protected candidate lookup before requesting M23. A known original request returns its existing result. Unknown request history supplies no permission to refile. E302 remains the committed qualified authorization.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| intake_verdict | String | 0..1 | |
| verified_evidence_binding | Boolean | 0..1 | |
| exact_source_observation | Boolean | 0..1 | |
| assessment_admission | String | 0..1 | |
| verified_hold_binding | Boolean | 0..1 | |
| current_authority | Boolean | 0..1 | |
| recorded_current_acceptance | Boolean | 0..1 | |
| candidate_evidence_current | Boolean | 0..1 | |
| authorization_path | String | 0..1 | |
| current_independent_assessment | Boolean | 0..1 | |
| owner_decision_current | Boolean | 0..1 | |
| exact_owner_admission_request | Boolean | 0..1 | |
| owner_order_readback | String | 0..1 | |
| decision_route | String | 0..1 | |
| decision_request_unfiled | Boolean | 0..1 | |
| dispatch_verdict | String | 0..1 | |
| exact_publication_readback | Boolean | 0..1 | |
| current_publication_snapshot | Boolean | 0..1 | |
| publication_progress | String | 0..1 | |
| original_attempt_join | Boolean | 0..1 | |
| exact_original_claim_clock | Boolean | 0..1 | |
| qualified_disposition | Boolean | 0..1 | |
| provider_outcome | String | 0..1 | |
| verified_hold_clearance | Boolean | 0..1 | |
| confirmation_verdict | String | 0..1 | |
| withdrawal_verdict | String | 0..1 | |
| original_pin_readback | Boolean | 0..1 | |

## Invariants

### m74_guard_open_finished

```filament
self.intake_verdict = "finished_candidate"
```

### m74_guard_open_early

```filament
self.intake_verdict = "early_candidate"
```

### m74_guard_refuse_reason

```filament
self.intake_verdict = "reason_refused"
```

### m74_guard_refuse_overlap

```filament
self.intake_verdict = "scope_refused"
```

### m74_guard_bind_evidence

```filament
self.verified_evidence_binding = true
```

### m74_guard_observe_merge

```filament
self.exact_source_observation = true
```

### m74_guard_observe_closure

```filament
self.exact_source_observation = true
```

### m74_guard_accept

```filament
self.assessment_admission = "accepted"
```

### m74_guard_refuse_acceptance

```filament
self.assessment_admission = "refused_or_unavailable"
```

### m74_guard_hold_assessment

```filament
self.verified_hold_binding = true
```

### m74_guard_authorize

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.authorization_path = "standing"
```

### m74_guard_authorize_owner

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.authorization_path = "owner_ordered" and self.owner_decision_current = true
```

### m74_guard_request_owner_order

```filament
self.exact_owner_admission_request = true and self.owner_order_readback = "verified_absent" and self.decision_route = "qualified_reason_ticket" and self.decision_request_unfiled = true
```

### m74_guard_hold_owner_admission

```filament
self.exact_owner_admission_request = true and ((self.owner_order_readback = "verified_absent" and self.decision_route = "unavailable_or_unqualified") or self.owner_order_readback = "unknown" or self.owner_order_readback = "invalid_or_stale")
```

### m74_guard_record_dispatch

```filament
self.dispatch_verdict = "exact_dispatched" and self.exact_original_claim_clock = true
```

### m74_guard_refuse_dispatch

```filament
self.dispatch_verdict = "wrong_binding"
```

### m74_guard_complete_entry

```filament
self.exact_publication_readback = true and self.current_publication_snapshot = true and self.publication_progress = "entries_remain"
```

### m74_guard_record_published

```filament
self.exact_publication_readback = true and self.current_publication_snapshot = true and self.publication_progress = "complete"
```

### m74_guard_record_uncertainty

```filament
self.original_attempt_join = true and self.exact_original_claim_clock = true
```

### m74_guard_retain_held_uncertainty

```filament
self.original_attempt_join = true and self.exact_original_claim_clock = true
```

### m74_guard_read_applied

```filament
self.original_attempt_join = true and self.exact_original_claim_clock = true and self.qualified_disposition = true and self.provider_outcome = "applied"
```

### m74_guard_read_held_applied

```filament
self.original_attempt_join = true and self.exact_original_claim_clock = true and self.qualified_disposition = true and self.provider_outcome = "applied"
```

### m74_guard_read_no_effect

```filament
self.original_attempt_join = true and self.exact_original_claim_clock = true and self.qualified_disposition = true and self.provider_outcome = "no_effect"
```

### m74_guard_hold_provider_refusal

```filament
self.original_attempt_join = true and self.qualified_disposition = true
```

### m74_guard_hold_release

```filament
self.verified_hold_binding = true
```

### m74_guard_reauthorize

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.verified_hold_clearance = true and self.publication_progress = "entries_remain" and self.authorization_path = "standing"
```

### m74_guard_reauthorize_owner

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.verified_hold_clearance = true and self.publication_progress = "entries_remain" and self.authorization_path = "owner_ordered" and self.owner_decision_current = true
```

### m74_guard_reauthorize_settled

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.verified_hold_clearance = true and self.publication_progress = "complete" and self.authorization_path = "standing"
```

### m74_guard_reauthorize_settled_owner

```filament
self.current_authority = true and self.recorded_current_acceptance = true and self.candidate_evidence_current = true and self.current_independent_assessment = true and self.verified_hold_clearance = true and self.publication_progress = "complete" and self.authorization_path = "owner_ordered" and self.owner_decision_current = true
```

### m74_guard_record_confirmation

```filament
self.confirmation_verdict = "confirmed_member"
```

### m74_guard_confirm_release

```filament
self.confirmation_verdict = "complete"
```

### m74_guard_record_wrong_publication

```filament
self.confirmation_verdict = "mismatch"
```

### m74_guard_withdraw_prepublication

```filament
self.withdrawal_verdict = "verified_unpublished_settled"
```

### m74_guard_refuse_partial_withdrawal

```filament
self.withdrawal_verdict = "published_or_unresolved"
```

### m74_guard_observe_submission

```filament
self.exact_source_observation = true
```

### m74_guard_observe_review

```filament
self.exact_source_observation = true
```

### m74_guard_observe_listing

```filament
self.exact_source_observation = true
```

### m74_guard_observe_catalogue_status

```filament
self.exact_source_observation = true
```

### m74_guard_request_held_owner_order

```filament
self.exact_owner_admission_request = true and self.owner_order_readback = "verified_absent" and self.decision_route = "qualified_reason_ticket" and self.decision_request_unfiled = true
```

### m74_guard_retain_publication_pending_pins

```filament
self.exact_publication_readback = true and self.current_publication_snapshot = true and self.publication_progress = "pins_pending"
```

### m74_guard_retain_held_publication

```filament
self.exact_publication_readback = true and self.current_publication_snapshot = true
```

### m74_guard_advance_after_pin_readback

```filament
self.original_pin_readback = true and self.publication_progress = "entries_remain"
```

### m74_guard_finish_after_pin_readback

```filament
self.original_pin_readback = true and self.publication_progress = "complete"
```

## Operations

### m74_open_finished

Source `M74-T01`. Commit one finished-project candidate with a verified project inventory, index comparison and scoped coordinator. Retain the exact protected one-shot duty request and hold the duty pending its owning M68 admission.

Pre: m74_guard_open_finished

### m74_open_early

Source `M74-T02`. Commit one bounded early or preauthorization owner-order candidate with its exact project, ticket and release lane. Retain the same one-shot duty request.

Pre: m74_guard_open_early

### m74_refuse_reason

Source `M74-T03`. Record the verified reason refusal without allocating a release.

Pre: m74_guard_refuse_reason

### m74_refuse_overlap

Source `M74-T04`. Refuse overlap or invalid authority and cite the existing release only when authorized.

Pre: m74_guard_refuse_overlap

### m74_bind_evidence

Source `M74-T05`. Bind the exact evidence scope. A successor candidate preserves any protected prefix or custody and invalidates prior acceptance and authority.

Pre: m74_guard_bind_evidence

### m74_observe_merge

Source `M74-T06`. Read the exact owner observation and refresh evidence only.

Pre: m74_guard_observe_merge

### m74_observe_closure

Source `M74-T06`. Read the exact owner observation and refresh evidence only.

Pre: m74_guard_observe_closure

### m74_accept

Source `M74-T07`. Record the verified independent outcome for this exact immutable candidate and declared method.

Pre: m74_guard_accept

### m74_refuse_acceptance

Source `M74-T08`. Return the reason or missing evidence with no acceptance.

Pre: m74_guard_refuse_acceptance

### m74_hold_assessment

Source `M74-T09`. Record the exact scoped hold and resume condition.

Pre: m74_guard_hold_assessment

### m74_authorize

Source `M74-T10`. Verify the current standing authority record under G9. Read the stored current original E301 under G17 and verify current independence under G7. Apply the exact committed authority to the accepted candidate.

Pre: m74_guard_authorize

### m74_authorize_owner

Source `M74-T10`. Verify the original M23 E110 or its authenticated decision readback under G16. Read the stored current original E301 under G17 and verify current independence under G7. Apply the exact committed authority to the accepted candidate.

Pre: m74_guard_authorize_owner

### m74_request_owner_order

Source `M74-T11`. Verify the original protected scope, authoritative absence and genuine reason-ticket route. Reserve the one candidate-scoped M23 request and route it once. No authorization is committed.

Pre: m74_guard_request_owner_order

### m74_hold_owner_admission

Source `M74-T11` and `M74-T30`. Keep the exact candidate Held. Record unavailable or invalid owner evidence, or the missing or unqualified owner-declared decision route after verified absence. No new E108 is issued.

Pre: m74_guard_hold_owner_admission

### m74_record_dispatch

Source `M74-T12`. Read the exact original durable dispatch claim and K31-3 pin. E005 may corroborate invocation. No clock or provider call is started by this projection.

Pre: m74_guard_record_dispatch

### m74_refuse_dispatch

Source `M74-T13`. Refuse a verified wrong lane or attempt and hand the divergence evidence to M32.

Pre: m74_guard_refuse_dispatch

### m74_complete_entry

Source `M74-T14`. Retain publication and settled pins. Check the next eligible repository before asking M31 for another intent.

Pre: m74_guard_complete_entry

### m74_record_published

Source `M74-T15`. Project Published after independent exact verification of all publication and pin effects.

Pre: m74_guard_record_published

### m74_record_uncertainty

Source `M74-T16`. Reconcile the original attempt. A lost acknowledgement does not unlock the write slot.

Pre: m74_guard_record_uncertainty

### m74_retain_held_uncertainty

Source `M74-T16`. Keep the hold and read the original attempt.

Pre: m74_guard_retain_held_uncertainty

### m74_read_applied

Source `M74-T17`. Record the original applied outcome and route exact publication evidence to its E303 issuer.

Pre: m74_guard_read_applied

### m74_read_held_applied

Source `M74-T17`. Keep the original result and hold. Qualification of E303 is separate.

Pre: m74_guard_read_held_applied

### m74_read_no_effect

Source `M74-T18`. Settle an exact verified original no-effect outcome. A new attempt requires current authority and ordinary admission.

Pre: m74_guard_read_no_effect

### m74_hold_provider_refusal

Source `M74-T19` and `M74-T33`. Retain the published prefix and hold. A refusal settles custody only when the original outcome proves no effect.

Pre: m74_guard_hold_provider_refusal

### m74_hold_release

Source `M74-T19` and `M74-T33`. Retain exact release evidence, cause and remaining custody.

Pre: m74_guard_hold_release

### m74_reauthorize

Source `M74-T20`. Verify the current standing authority record under G9. Read the stored current original E301 under G17 and verify current independence under G7. Verify the hold cleared. Resume at the first unfinished operation.

Pre: m74_guard_reauthorize

### m74_reauthorize_owner

Source `M74-T20`. Verify the original M23 E110 or its authenticated decision readback under G16. Read the stored current original E301 under G17 and verify current independence under G7. Verify the hold cleared. Resume at the first unfinished operation.

Pre: m74_guard_reauthorize_owner

### m74_reauthorize_settled

Source `M74-T20`. Verify the current standing authority record under G9. Read the stored current original E301 under G17 and verify current independence under G7. Verify the hold cleared. Project settled publication without dispatching a tag.

Pre: m74_guard_reauthorize_settled

### m74_reauthorize_settled_owner

Source `M74-T20`. Verify the original M23 E110 or its authenticated decision readback under G16. Read the stored current original E301 under G17 and verify current independence under G7. Verify the hold cleared. Project settled publication without dispatching a tag.

Pre: m74_guard_reauthorize_settled_owner

### m74_record_confirmation

Source `M74-T21`. Record the exact original verification while another confirmation remains.

Pre: m74_guard_record_confirmation

### m74_confirm_release

Source `M74-T22`. Complete the release and retain its original outcome for owning M68 settlement of the exact duty request.

Pre: m74_guard_confirm_release

### m74_record_wrong_publication

Source `M74-T23`. Ask M32 to record the qualified discrepancy. Keep the original scope and provider evidence.

Pre: m74_guard_record_wrong_publication

### m74_withdraw_prepublication

Source `M74-T24` and `M74-T25`. Fence unused authority and withdraw only when authoritative readback rules out publication and custody. Keep any original release duty for exact owner settlement.

Pre: m74_guard_withdraw_prepublication

### m74_refuse_partial_withdrawal

Source `M74-T26`. Keep the observed publication prefix and pending custody. No rollback.

Pre: m74_guard_refuse_partial_withdrawal

### m74_observe_submission

Source `M74-T27`. Read the original publisher submission under its authenticated catalogue identity. Qualify only corroboration for the exact publication; no release authority follows.

Pre: m74_guard_observe_submission

### m74_observe_review

Source `M74-T27`. Read the original independent review under its authenticated assessment authority. Qualify only corroboration for the exact publication; no release authority follows.

Pre: m74_guard_observe_review

### m74_observe_listing

Source `M74-T27`. Read the original maintainer listing under its authenticated catalogue authority. Qualify only corroboration for the exact publication; no release authority follows.

Pre: m74_guard_observe_listing

### m74_observe_catalogue_status

Source `M74-T27`. Read the original status change under its authenticated scoped status authority. Qualify only corroboration for the exact publication; no release authority follows.

Pre: m74_guard_observe_catalogue_status

### m74_request_held_owner_order

Source `M74-T30`. Verify the original protected scope, authoritative absence and genuine reason-ticket route. Reserve the one candidate-scoped M23 request and route it once. No authorization is committed.

Pre: m74_guard_request_held_owner_order

### m74_retain_publication_pending_pins

Source `M74-T31`. Retain the exact published identity while pin receipts are outstanding.

Pre: m74_guard_retain_publication_pending_pins

### m74_retain_held_publication

Source `M74-T31`. Preserve the exact original publication under the existing hold.

Pre: m74_guard_retain_held_publication

### m74_advance_after_pin_readback

Source `M74-T32`. Reconcile the exact protected pin operation before another repository is eligible.

Pre: m74_guard_advance_after_pin_readback

### m74_finish_after_pin_readback

Source `M74-T32`. Project publication after the last exact pin receipt is verified.

Pre: m74_guard_finish_after_pin_readback

## States

| State | Description |
|---|---|
| Unopened | No release committed. |
| Open | Release scope and one lane recorded. |
| GatheringEvidence | Candidate evidence checked before acceptance. |
| Accepted | Independent acceptance for the exact candidate. |
| Held | Cause and resume condition retained alongside all effects and custody. |
| Authorized | Current acceptance and release authority applied. |
| Publishing | Ordered writes, confirmation of original effects and pin readback. |
| Published | All publications and pins settled. Final independent confirmations remain. |
| Confirmed | Terminal independently verified release. |
| Withdrawn | Terminal verified withdrawal before publication. |

## Transitions

| From | To | Trigger | Guard | Emits |
|---|---|---|---|---|
| Unopened | Open | m74_open_finished | m74_guard_open_finished | |
| Unopened | Open | m74_open_early | m74_guard_open_early | |
| Unopened | Unopened | m74_refuse_reason | m74_guard_refuse_reason | |
| Unopened | Unopened | m74_refuse_overlap | m74_guard_refuse_overlap | |
| Open | GatheringEvidence | m74_bind_evidence | m74_guard_bind_evidence | |
| GatheringEvidence | GatheringEvidence | m74_bind_evidence | m74_guard_bind_evidence | |
| Held | GatheringEvidence | m74_bind_evidence | m74_guard_bind_evidence | |
| Open | Open | m74_observe_merge | m74_guard_observe_merge | |
| GatheringEvidence | GatheringEvidence | m74_observe_merge | m74_guard_observe_merge | |
| Open | Open | m74_observe_closure | m74_guard_observe_closure | |
| GatheringEvidence | GatheringEvidence | m74_observe_closure | m74_guard_observe_closure | |
| GatheringEvidence | Accepted | m74_accept | m74_guard_accept | |
| GatheringEvidence | GatheringEvidence | m74_refuse_acceptance | m74_guard_refuse_acceptance | |
| GatheringEvidence | Held | m74_hold_assessment | m74_guard_hold_assessment | |
| Accepted | Held | m74_hold_assessment | m74_guard_hold_assessment | |
| Accepted | Authorized | m74_authorize | m74_guard_authorize | |
| Accepted | Authorized | m74_authorize_owner | m74_guard_authorize_owner | |
| Accepted | Accepted | m74_request_owner_order | m74_guard_request_owner_order | |
| Accepted | Held | m74_hold_owner_admission | m74_guard_hold_owner_admission | |
| Authorized | Publishing | m74_record_dispatch | m74_guard_record_dispatch | |
| Publishing | Publishing | m74_record_dispatch | m74_guard_record_dispatch | |
| Authorized | Authorized | m74_refuse_dispatch | m74_guard_refuse_dispatch | |
| Publishing | Publishing | m74_refuse_dispatch | m74_guard_refuse_dispatch | |
| Publishing | Publishing | m74_complete_entry | m74_guard_complete_entry | |
| Publishing | Published | m74_record_published | m74_guard_record_published | |
| Authorized | Publishing | m74_record_uncertainty | m74_guard_record_uncertainty | |
| Publishing | Publishing | m74_record_uncertainty | m74_guard_record_uncertainty | |
| Held | Held | m74_retain_held_uncertainty | m74_guard_retain_held_uncertainty | |
| Authorized | Publishing | m74_read_applied | m74_guard_read_applied | |
| Publishing | Publishing | m74_read_applied | m74_guard_read_applied | |
| Held | Held | m74_read_held_applied | m74_guard_read_held_applied | |
| Authorized | Authorized | m74_read_no_effect | m74_guard_read_no_effect | |
| Publishing | Publishing | m74_read_no_effect | m74_guard_read_no_effect | |
| Held | Held | m74_read_no_effect | m74_guard_read_no_effect | |
| Publishing | Held | m74_hold_provider_refusal | m74_guard_hold_provider_refusal | |
| Authorized | Held | m74_hold_provider_refusal | m74_guard_hold_provider_refusal | |
| Publishing | Held | m74_hold_release | m74_guard_hold_release | |
| Authorized | Held | m74_hold_release | m74_guard_hold_release | |
| Held | Authorized | m74_reauthorize | m74_guard_reauthorize | |
| Held | Authorized | m74_reauthorize_owner | m74_guard_reauthorize_owner | |
| Held | Published | m74_reauthorize_settled | m74_guard_reauthorize_settled | |
| Held | Published | m74_reauthorize_settled_owner | m74_guard_reauthorize_settled_owner | |
| Published | Published | m74_record_confirmation | m74_guard_record_confirmation | |
| Published | Confirmed | m74_confirm_release | m74_guard_confirm_release | |
| Published | Published | m74_record_wrong_publication | m74_guard_record_wrong_publication | |
| Open | Withdrawn | m74_withdraw_prepublication | m74_guard_withdraw_prepublication | |
| GatheringEvidence | Withdrawn | m74_withdraw_prepublication | m74_guard_withdraw_prepublication | |
| Accepted | Withdrawn | m74_withdraw_prepublication | m74_guard_withdraw_prepublication | |
| Authorized | Withdrawn | m74_withdraw_prepublication | m74_guard_withdraw_prepublication | |
| Held | Withdrawn | m74_withdraw_prepublication | m74_guard_withdraw_prepublication | |
| Held | Held | m74_refuse_partial_withdrawal | m74_guard_refuse_partial_withdrawal | |
| Publishing | Publishing | m74_refuse_partial_withdrawal | m74_guard_refuse_partial_withdrawal | |
| Published | Published | m74_refuse_partial_withdrawal | m74_guard_refuse_partial_withdrawal | |
| Publishing | Publishing | m74_observe_submission | m74_guard_observe_submission | |
| Published | Published | m74_observe_submission | m74_guard_observe_submission | |
| Publishing | Publishing | m74_observe_review | m74_guard_observe_review | |
| Published | Published | m74_observe_review | m74_guard_observe_review | |
| Publishing | Publishing | m74_observe_listing | m74_guard_observe_listing | |
| Published | Published | m74_observe_listing | m74_guard_observe_listing | |
| Publishing | Publishing | m74_observe_catalogue_status | m74_guard_observe_catalogue_status | |
| Published | Published | m74_observe_catalogue_status | m74_guard_observe_catalogue_status | |
| Held | Held | m74_request_held_owner_order | m74_guard_request_held_owner_order | |
| Held | Held | m74_hold_owner_admission | m74_guard_hold_owner_admission | |
| Publishing | Publishing | m74_retain_publication_pending_pins | m74_guard_retain_publication_pending_pins | |
| Held | Held | m74_retain_held_publication | m74_guard_retain_held_publication | |
| Publishing | Publishing | m74_advance_after_pin_readback | m74_guard_advance_after_pin_readback | |
| Publishing | Published | m74_finish_after_pin_readback | m74_guard_finish_after_pin_readback | |
