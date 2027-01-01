// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! One versioned strict representation decoder and deterministic encoder, without authentication.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;

use crate::{
    Validate,
    error::{ContractError, ErrorCode},
};

/// The only implemented owner-record protocol version.
pub const VERSION: u16 = 1;
/// Bound before allocation-heavy typed decoding at the protected transport boundary.
pub const MAX_RECORD_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    version: u16,
    #[serde(borrow)]
    record: &'a RawValue,
}

#[derive(Serialize)]
struct Encoded<'a, T> {
    version: u16,
    record: &'a T,
}

/// Decode representation only. Unknown versions and fields refuse before owner qualification.
pub fn decode<T: DeserializeOwned + Validate>(bytes: &[u8]) -> Result<T, ContractError> {
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ContractError::new(
            ErrorCode::Unreadable,
            "record exceeds its byte bound",
        ));
    }
    let envelope: Envelope<'_> = serde_json::from_slice(bytes)
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "invalid owner record envelope"))?;
    if envelope.version != VERSION {
        return Err(ContractError::new(
            ErrorCode::UnsupportedVersion,
            "unsupported owner record version",
        )
        .with_context("version", envelope.version.to_string()));
    }
    let value: T = serde_json::from_str(envelope.record.get())
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "invalid owner record fields"))?;
    value.validate()?;
    Ok(value)
}

/// Encode one structurally valid record deterministically. This does not make it authentic.
pub fn encode<T: Serialize + Validate>(record: &T) -> Result<Vec<u8>, ContractError> {
    record.validate()?;
    let bytes = serde_json::to_vec(&Encoded {
        version: VERSION,
        record,
    })
    .map_err(|_| ContractError::new(ErrorCode::Unreadable, "record encoding failed"))?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(ContractError::invalid(
            "encoded record exceeds its byte bound",
        ));
    }
    Ok(bytes)
}
