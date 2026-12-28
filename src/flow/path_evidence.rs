// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, Serializer};

/// Keeps ordinary paths as JSON strings and preserves platform units when Unicode is unavailable.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub(super) enum PathEvidence {
    Text(String),
    Native(NativePath),
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum NativePath {
    UnixBytes(Vec<u8>),
    WindowsWide(Vec<u16>),
    EncodedBytes(Vec<u8>),
}

impl PathEvidence {
    #[implements("FR-073-AC-5", "FR-080-AC-3")]
    pub(super) fn new(path: &Path) -> Self {
        if let Some(text) = path.to_str() {
            return Self::Text(text.to_owned());
        }
        let native = path.as_os_str();
        #[cfg(unix)]
        let value = NativePath::UnixBytes(native.as_encoded_bytes().to_vec());
        #[cfg(windows)]
        let value = {
            use std::os::windows::ffi::OsStrExt;
            NativePath::WindowsWide(native.encode_wide().collect())
        };
        #[cfg(not(any(unix, windows)))]
        let value = NativePath::EncodedBytes(native.as_encoded_bytes().to_vec());
        Self::Native(value)
    }
}

pub(super) fn serialize_paths<S: Serializer>(
    paths: &[PathBuf],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(paths.iter().map(|path| PathEvidence::new(path)))
}
