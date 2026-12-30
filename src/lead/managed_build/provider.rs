// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::Value;

use super::{AMBIGUOUS, CONFLICT, StartArgs, TIMEOUT, UNKNOWN};
use crate::fleet::{
    contract::ixbuild::{RequestObservation, status},
    ledger::declared_cases::adopt::BuildProvider,
};

pub(super) struct BuildTool {
    executable: PathBuf,
    device: u64,
    inode: u64,
}

impl BuildTool {
    pub(super) fn configured(settings: Option<&toml::Value>) -> Result<Self, String> {
        let path = settings
            .and_then(|settings| settings.get("managed_build"))
            .and_then(|managed| managed.get("executable"))
            .and_then(toml::Value::as_str)
            .map(Path::new)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| {
                format!("{UNKNOWN}: configure managed_build.executable as an absolute ix-build pin")
            })?;
        let executable = path.canonicalize().map_err(|_| UNKNOWN)?;
        let metadata = trusted_executable(&executable)?;
        Ok(Self {
            executable,
            device: metadata.dev(),
            inode: metadata.ino(),
        })
    }

    fn command(&self) -> Result<Command, String> {
        let metadata = trusted_executable(&self.executable)?;
        if (metadata.dev(), metadata.ino()) != (self.device, self.inode) {
            return Err(CONFLICT.into());
        }
        Ok(Command::new(&self.executable))
    }

    fn status(&self) -> Result<String, String> {
        crate::agents::run_with_output_limit(
            self.command()?.arg("status"),
            None,
            TIMEOUT,
            16 * 1024 * 1024,
        )
        .map_err(|_| UNKNOWN.into())
    }

    pub(super) fn submit(&self, checkout: &Path, args: &StartArgs) -> Result<String, String> {
        let mut command = self.command()?;
        command
            .current_dir(checkout)
            .args([
                "submit",
                "--owner",
                &args.target.lane,
                "--ticket",
                &args.ticket,
                "--class",
                &args.class,
                "--units",
                "4",
                "--memory",
                "8GB",
                "--",
            ])
            .args(&args.command);
        let receipt = crate::agents::run_with_output_limit(&mut command, None, TIMEOUT, 4096)
            .map_err(|error| match error {
                crate::agents::AgentsError::CommandFailed {
                    exit_code: Some(2),
                    stderr,
                    ..
                } if namespace_refusal(&stderr) => "build_start_request_ineligible",
                _ => UNKNOWN,
            })?;
        acceptance(&receipt).map(str::to_owned)
    }

    pub(super) fn request(&self, id: &str) -> Result<RequestObservation, String> {
        let output = self.status()?;
        let status = status(&output).map_err(|_| UNKNOWN)?;
        let cut: Value = serde_json::from_str(&output).map_err(|_| UNKNOWN)?;
        let count = cut["requests"]
            .as_array()
            .ok_or(UNKNOWN)?
            .iter()
            .filter(|row| row["request_id"] == id)
            .count();
        if count > 1 {
            return Err(AMBIGUOUS.into());
        }
        if !super::super::fresh_ms(
            crate::work_scope::now_ms(),
            status.observed_at_ms.ok_or(UNKNOWN)?,
            10_000,
        ) {
            return Err(UNKNOWN.into());
        }
        status
            .rows
            .into_iter()
            .filter_map(|row| row.evidence)
            .find(|row| row.request_id == id)
            .ok_or_else(|| UNKNOWN.into())
    }

    pub(super) fn provider(&self, machine: &str) -> Result<BuildProvider, String> {
        let cut: Value = serde_json::from_str(&self.status()?).map_err(|_| UNKNOWN)?;
        if cut["schema_version"] != 1
            || !super::super::fresh_ms(
                crate::work_scope::now_ms(),
                cut["observed_at_ms"].as_i64().ok_or(UNKNOWN)?,
                10_000,
            )
            || !cut["requests"].is_array()
        {
            return Err(UNKNOWN.into());
        }
        let host = cut["host"].as_str().and_then(exact_word).ok_or(UNKNOWN)?;
        if !host.eq_ignore_ascii_case(machine) {
            return Err(CONFLICT.into());
        }
        let store_id = cut["store_id"]
            .as_str()
            .and_then(exact_word)
            .filter(|id| *id != "00000000000000000000000000000000")
            .ok_or(UNKNOWN)?;
        Ok(BuildProvider {
            host: host.into(),
            store_id: store_id.into(),
        })
    }
}

fn acceptance(output: &str) -> Result<&str, String> {
    let mut lines = output.lines();
    let request = lines
        .next()
        .and_then(|line| line.strip_prefix("request="))
        .ok_or(UNKNOWN)?;
    if lines.next().is_some() {
        return Err(AMBIGUOUS.into());
    }
    exact_word(request).ok_or_else(|| UNKNOWN.into())
}

fn exact_word(text: &str) -> Option<&str> {
    (!text.is_empty() && text.len() <= 256 && text.bytes().all(|byte| byte.is_ascii_graphic()))
        .then_some(text)
}

fn namespace_refusal(stderr: &str) -> bool {
    // ix-build checks the installed host namespace before enqueue. Other
    // nonzero exits can follow enqueue and cannot establish a refusal.
    stderr.strip_prefix("ix-build: IB_INVALID_REQUEST request=unadmitted-")
        .and_then(|record| record.split_once(" limit=policy.valid_request=true measured=unavailable "))
        .is_some_and(|(id, detail)| exact_word(id).is_some()
            && detail == "(Request: submit requires the verified host PID namespace; use ix-build run in a sandbox or when the host namespace cannot be verified) killed=not-started/command")
}

fn trusted_executable(path: &Path) -> Result<fs::Metadata, String> {
    let metadata = fs::symlink_metadata(path).map_err(|_| UNKNOWN)?;
    let mode = metadata.permissions().mode();
    if !metadata.is_file()
        || mode & 0o022 != 0
        || mode & 0o100 == 0
        || metadata.uid() != 0 && metadata.uid() != rustix::process::geteuid().as_raw()
    {
        return Err(UNKNOWN.into());
    }
    Ok(metadata)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-29")]
    fn receipt_acceptance_cannot_select_a_request_from_extra_output() {
        assert_eq!(
            acceptance("request=raw-store:r42\n").unwrap(),
            "raw-store:r42"
        );
        assert_eq!(
            acceptance("request=raw-store:r42\nrequest=other\n").unwrap_err(),
            AMBIGUOUS
        );
        assert_eq!(
            acceptance("diagnostic request=raw-store:r42\n").unwrap_err(),
            UNKNOWN
        );
        assert_eq!(acceptance("request=multi word\n").unwrap_err(), UNKNOWN);
        assert!(namespace_refusal(
            "ix-build: IB_INVALID_REQUEST request=unadmitted-2-10 limit=policy.valid_request=true measured=unavailable (Request: submit requires the verified host PID namespace; use ix-build run in a sandbox or when the host namespace cannot be verified) killed=not-started/command"
        ));
        assert!(!namespace_refusal(
            "ix-build: IB_INVALID_REQUEST request=unadmitted-2-10 limit=policy.valid_request=true measured=unavailable (Request: worker could not start after enqueue) killed=not-started/command"
        ));
    }
}
