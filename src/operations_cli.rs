// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Explicit operating input route. Native source qualification is never loaded from a file.
use crate::cadence::owner::{
    ports::{Closed, Owners},
    store::Store,
};
use ix_factory_contracts::{
    error::{ContractError, ErrorCode},
    operations::{Command, Decision},
};
use ix_trace_rs::implements;
use std::io::Read;
use std::path::Path;

/// Apply a bounded original input through the installed owning source adapter.
#[implements("FR-1693-AC-5", "FR-1695-AC-5", "FR-1628-AC-2")]
pub fn apply(
    path: &Path,
    store: &mut Store,
    owners: &mut impl Owners,
) -> Result<Decision, ContractError> {
    let metadata = std::fs::symlink_metadata(path)
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "operating input unavailable"))?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || metadata.len()
            > u64::try_from(ix_factory_contracts::codec::MAX_REQUEST_BYTES).unwrap_or(u64::MAX)
    {
        return Err(ContractError::new(
            ErrorCode::InvalidInput,
            "operating input is not a bounded regular file",
        ));
    }
    #[cfg(unix)]
    let file = std::fs::File::from(
        rustix::fs::open(
            path,
            rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::NOFOLLOW,
            rustix::fs::Mode::empty(),
        )
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "operating input unreadable"))?,
    );
    #[cfg(not(unix))]
    let file = std::fs::File::open(path)
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "operating input unreadable"))?;
    let limit = u64::try_from(ix_factory_contracts::codec::MAX_REQUEST_BYTES).map_err(|_| {
        ContractError::new(
            ErrorCode::InvalidInput,
            "operating input bound is unsupported",
        )
    })?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ContractError::new(ErrorCode::Unreadable, "operating input unreadable"))?;
    if bytes.len() > ix_factory_contracts::codec::MAX_REQUEST_BYTES {
        return Err(ContractError::new(
            ErrorCode::InvalidInput,
            "operating input exceeds bound",
        ));
    }
    let command: Command = serde_json::from_slice(&bytes).map_err(|_| {
        ContractError::new(
            ErrorCode::InvalidInput,
            "operating input does not match the strict command contract",
        )
    })?;
    store.execute(&command, owners)
}

/// Installed route with explicit stand-ins until native owner bindings are qualified.
#[implements("FR-1693-AC-5", "FR-1695-AC-5", "FR-1628-AC-2")]
pub fn installed(path: &Path, database: &Path) -> Result<Decision, ContractError> {
    let mut store = Store::open(database)?;
    apply(path, &mut store, &mut Closed)
}
