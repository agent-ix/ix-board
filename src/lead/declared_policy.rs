// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Opt-in runtime readback of the policy approved by the release build.

#[cfg_attr(not(feature = "declared-lead-policy"), allow(dead_code))]
mod engine;
pub(crate) mod operating_source;

#[allow(unused_imports)]
pub(crate) use engine::{
    BuildIdentity, BuildPhase, CaseTriggerSource, Decision, Delivery, Disposition, Effect,
    EffectResult, ExecutionBinding, ExecutionRole, FactSource, Facts, Input, Instruction,
    Lifecycle, OperationEvidence, OperationMode, Owner, Policy, PolicyError, PolicyFormat,
    RequestBuildIdentity, Resolution, Substate, TrackerRead, Transition,
};

/// Read the exact policy and authority bytes evaluated by the conformance gate.
#[cfg(feature = "declared-lead-policy")]
pub(crate) fn embedded() -> Result<&'static Policy, PolicyError> {
    static POLICY: std::sync::OnceLock<Result<Policy, PolicyError>> = std::sync::OnceLock::new();
    POLICY
        .get_or_init(|| {
            Policy::parse(
                include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-policy.json")),
                include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-lifecycle.json")),
                include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-execution.json")),
            )
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Ordinary public builds carry no private policy.
#[cfg(not(feature = "declared-lead-policy"))]
pub(crate) fn embedded() -> Result<&'static Policy, PolicyError> {
    Err(PolicyError::Unavailable)
}

/// Digest of the exact policy bytes evaluated and embedded by the release build.
pub(crate) const fn embedded_sha256() -> Option<&'static str> {
    #[cfg(feature = "declared-lead-policy")]
    {
        Some(env!("IX_BOARD_EMBEDDED_LEAD_POLICY_SHA256"))
    }
    #[cfg(not(feature = "declared-lead-policy"))]
    {
        None
    }
}

/// Policy retained for previously registered v1 build waits.
#[cfg(feature = "declared-lead-policy")]
pub(crate) fn embedded_legacy() -> Result<&'static Policy, PolicyError> {
    static POLICY: std::sync::OnceLock<Result<Policy, PolicyError>> = std::sync::OnceLock::new();
    POLICY
        .get_or_init(|| {
            Policy::parse(
                include_bytes!(concat!(
                    env!("OUT_DIR"),
                    "/declared-lead-legacy-policy.json"
                )),
                include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-lifecycle.json")),
                include_bytes!(concat!(env!("OUT_DIR"), "/declared-lead-execution.json")),
            )
        })
        .as_ref()
        .map_err(Clone::clone)
}

#[cfg(not(feature = "declared-lead-policy"))]
pub(crate) fn embedded_legacy() -> Result<&'static Policy, PolicyError> {
    Err(PolicyError::Unavailable)
}

pub(crate) const fn embedded_legacy_sha256() -> Option<&'static str> {
    #[cfg(feature = "declared-lead-policy")]
    {
        Some(env!("IX_BOARD_EMBEDDED_LEAD_LEGACY_POLICY_SHA256"))
    }
    #[cfg(not(feature = "declared-lead-policy"))]
    {
        None
    }
}

#[cfg(test)]
mod conformance;
#[cfg(test)]
mod tests;
