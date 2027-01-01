// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Shared, strictly decoded original-record representations.
//!
//! Every decoded value is **unverified**. Representation validity is neither current native
//! permission nor original issuer/custody authentication. Only the owning protected adapter may
//! qualify a value against its actual authority. No constructor or decoder in this crate grants it.
#![forbid(unsafe_code)]

pub mod codec;
pub mod error;
pub mod event;
pub mod identity;
pub mod machine;
pub mod operations;
pub mod permission;
pub mod protected_effect;
pub mod review;
pub mod role_turn;
pub mod scope;

#[cfg(test)]
mod tests;

use error::ContractError;
use ix_trace_rs::implements;

/// Structural validation only; implementations must not infer issuer authority.
pub trait Validate {
    /// Refuse an invalid representation before it reaches an owner adapter.
    fn validate(&self) -> Result<(), ContractError>;

    /// Bound of this complete v1 record class. Readbacks compose admitted immutable requests;
    /// increasing their response bound must never increase the accepted request bound.
    #[implements("FR-1592-AC-7")]
    fn encoded_limit(&self) -> usize {
        codec::MAX_REQUEST_BYTES
    }
}

#[implements("FR-1592-AC-6")]
pub(crate) fn text(value: &str) -> Result<(), ContractError> {
    if value.trim().is_empty() || value.len() > 4096 || value.chars().any(char::is_control) {
        return Err(ContractError::invalid(
            "invalid bounded reference component",
        ));
    }
    Ok(())
}
