// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! One versioned strict representation decoder and deterministic encoder, without authentication.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;

use crate::{
    Validate,
    error::{ContractError, ErrorCode},
};

/// The only implemented owner-record protocol version.
pub const VERSION: u16 = 1;
/// Maximum complete original request/decision/commit encoding, including its v1 envelope.
pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;
/// Independent permission-receipt metadata bound, encoded with an empty request byte array.
pub const MAX_PERMISSION_METADATA_BYTES: usize = 1024 * 1024;
/// A JSON byte array needs at most four bytes per byte plus its brackets. Empty-array metadata
/// includes every other field and the envelope; the additional two bytes are conservative.
pub const MAX_PERMISSION_RESPONSE_BYTES: usize =
    4 * MAX_REQUEST_BYTES + MAX_PERMISSION_METADATA_BYTES + 2;
/// Group metadata composes <=1MiB domain, <=1MiB complete canonical membership, <=1MiB
/// operation/fence/native audit metadata, and fixed wrapper overhead. No member is truncated.
pub const MAX_GROUP_METADATA_BYTES: usize = 3 * MAX_PERMISSION_METADATA_BYTES + 4096;
/// Original group request byte array plus the separately bounded complete group metadata.
pub const MAX_GROUP_RESPONSE_BYTES: usize = 4 * MAX_REQUEST_BYTES + MAX_GROUP_METADATA_BYTES + 2;
/// Two <=1MiB interpreted owner records plus their two <=4MiB original byte arrays and wrapper.
pub const MAX_M29_RESPONSE_BYTES: usize = 10 * MAX_REQUEST_BYTES + 4096;
/// Absolute pre-decode bound. Each decoded class also enforces its own narrower limit.
pub const MAX_RECORD_BYTES: usize = MAX_M29_RESPONSE_BYTES;

/// Protected endpoint profile, selected by owner launch configuration rather than the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordProfile {
    /// Original M29 decision/commit reader.
    M29,
    /// Exact one-member source permission operation/readback.
    PermissionMember,
    /// Native-resolved complete affected-domain permission operation/readback.
    PermissionGroup,
}

impl RecordProfile {
    /// Maximum JSON payload bytes; the transport must separately account for its delimiter.
    #[implements("FR-1592-AC-7")]
    pub const fn request_payload_limit(self) -> usize {
        MAX_REQUEST_BYTES
    }

    /// Maximum complete response payload, excluding the transport delimiter.
    #[implements("FR-1592-AC-7")]
    pub const fn response_payload_limit(self) -> usize {
        match self {
            Self::M29 => MAX_M29_RESPONSE_BYTES,
            Self::PermissionMember => MAX_PERMISSION_RESPONSE_BYTES,
            Self::PermissionGroup => MAX_GROUP_RESPONSE_BYTES,
        }
    }
}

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
#[implements("FR-1592-AC-6", "FR-1592-AC-7")]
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
    if bytes.len() > value.encoded_limit() {
        return Err(ContractError::new(
            ErrorCode::Unreadable,
            "record exceeds its class byte bound",
        ));
    }
    Ok(value)
}

/// Encode one structurally valid record deterministically. This does not make it authentic.
#[implements("FR-1592-AC-6", "FR-1592-AC-7")]
pub fn encode<T: Serialize + Validate>(record: &T) -> Result<Vec<u8>, ContractError> {
    record.validate()?;
    let bytes = serde_json::to_vec(&Encoded {
        version: VERSION,
        record,
    })
    .map_err(|_| ContractError::new(ErrorCode::Unreadable, "record encoding failed"))?;
    if bytes.len() > record.encoded_limit() || bytes.len() > MAX_RECORD_BYTES {
        return Err(ContractError::invalid(
            "encoded record exceeds its byte bound",
        ));
    }
    Ok(bytes)
}

#[implements("FR-1592-AC-7")]
pub(crate) fn envelope_size<T: Serialize>(record: &T) -> Result<usize, ContractError> {
    serde_json::to_vec(&Encoded {
        version: VERSION,
        record,
    })
    .map(|bytes| bytes.len())
    .map_err(|_| ContractError::new(ErrorCode::Unreadable, "metadata encoding failed"))
}
