// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::fs::File;
use std::io::Read;
use std::num::{NonZeroU16, NonZeroU64};
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use ix_trace_rs::implements;
use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::super::{Event, assignment, review_authority};
use super::CALLBACK_TIMEOUT;

const CHALLENGE_ENV: &str = "IX_BOARD_HOSTED_STOP_CHALLENGE";
const MAX_CONFIG_BYTES: u64 = 4096;
const MAX_INPUT_BYTES: usize = 512 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    schema: u8,
    launcher: PathBuf,
    // The operator pins a key for this case and lead seat.
    verification_key: String,
    expected: Expected,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    case: String,
    ticket: String,
    repository: String,
    lane: String,
    controller_session: String,
    controller_generation: NonZeroU16,
    assignment_generation: NonZeroU16,
    case_revision: u64,
    candidate: String,
    hook_id: String,
    placement: Option<Placement>,
    gate_fence: Option<NonZeroU64>,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Placement {
    sandbox_id: String,
    workload_uid: String,
    supervisor_uid: String,
    gate_fence: NonZeroU64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SignedCallback {
    payload: String,
    signature: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum AuthorityKind {
    HostedOpenshellTurn,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Readback {
    schema: u8,
    authority_kind: AuthorityKind,
    case: String,
    ticket: String,
    repository: String,
    lane: String,
    controller_session: String,
    controller_generation: NonZeroU16,
    assignment_generation: NonZeroU16,
    case_revision: u64,
    candidate: String,
    native_session_id: String,
    turn_id: String,
    hook_id: String,
    placement: Placement,
    hook_input_sha256: String,
    challenge: String,
    expires_at_ms: i64,
}

impl Configuration {
    fn read(path: &Path, assignment: &assignment::Assignment) -> Option<Self> {
        let file = assignment::open_operator_file(path)?;
        let mut bytes = Vec::new();
        file.take(MAX_CONFIG_BYTES + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if u64::try_from(bytes.len()).ok()? > MAX_CONFIG_BYTES {
            return None;
        }
        let config: Self = serde_json::from_slice(&bytes).ok()?;
        (config.schema == 1 && config.expected.matches_assignment(assignment)).then_some(config)
    }
}

impl Expected {
    fn matches_assignment(&self, assignment: &assignment::Assignment) -> bool {
        self.ticket == assignment.ticket
            && self.repository == assignment.repository
            && self.lane == assignment.lane
            && self.candidate.len() == 40
            && self.candidate.bytes().all(|byte| hex_digit(byte).is_some())
            && [&self.case, &self.controller_session, &self.hook_id]
                .into_iter()
                .all(|value| valid_identifier(value))
            && self
                .placement
                .as_ref()
                .is_none_or(|placement| self.matches_placement(placement))
    }

    fn matches_placement(&self, observed: &Placement) -> bool {
        [
            &observed.sandbox_id,
            &observed.workload_uid,
            &observed.supervisor_uid,
        ]
        .into_iter()
        .all(|value| valid_identifier(value))
            && self
                .placement
                .as_ref()
                .is_none_or(|expected| expected == observed)
            && self
                .gate_fence
                .is_none_or(|expected| expected == observed.gate_fence)
    }
}

impl Readback {
    fn authenticate(output: &[u8], key: &[u8; 32]) -> Option<Self> {
        let callback: SignedCallback = serde_json::from_slice(output).ok()?;
        let signature: [u8; 64] = decode_hex(&callback.signature)?.try_into().ok()?;
        let payload = decode_hex(&callback.payload)?;
        UnparsedPublicKey::new(&ED25519, key)
            .verify(&payload, &signature)
            .ok()?;
        serde_json::from_slice(&payload).ok()
    }

    #[implements("FR-057-AC-32")]
    fn matches(
        &self,
        expected: &Expected,
        event: &Event,
        digest: &str,
        challenge: &str,
        now_ms: i64,
        deadline: Instant,
    ) -> bool {
        let max_ms = i64::try_from(CALLBACK_TIMEOUT.as_millis()).unwrap_or_default();
        self.schema == 1
            && matches!(self.authority_kind, AuthorityKind::HostedOpenshellTurn)
            && self.case == expected.case
            && self.ticket == expected.ticket
            && self.repository == expected.repository
            && self.lane == expected.lane
            && self.controller_session == expected.controller_session
            && self.controller_generation == expected.controller_generation
            && self.assignment_generation == expected.assignment_generation
            && self.case_revision == expected.case_revision
            && self.candidate == expected.candidate
            && expected.matches_placement(&self.placement)
            && self.native_session_id == event.session_id
            && event.turn_id.as_ref().and_then(serde_json::Value::as_str) == Some(&self.turn_id)
            && self.hook_id == expected.hook_id
            && self.hook_input_sha256 == digest
            && self.challenge == challenge
            && now_ms > 0
            && (1..=max_ms).contains(&self.expires_at_ms.saturating_sub(now_ms))
            && Instant::now() < deadline
    }
}

#[implements("FR-057-AC-32")]
pub(super) fn verify(
    path: &Path,
    raw_event: &[u8],
    deadline: Instant,
    assignment: &assignment::Assignment,
    event: &Event,
) -> Option<()> {
    let turn_id = event.turn_id.as_ref()?.as_str()?;
    if !event.main_stop()
        || !valid_identifier(turn_id)
        || raw_event.len() > MAX_INPUT_BYTES
        || Instant::now() >= deadline
    {
        return None;
    }

    let config = Configuration::read(path, assignment)?;
    let key: [u8; 32] = decode_hex(&config.verification_key)?.try_into().ok()?;
    let launcher = assignment::open_operator_file(&config.launcher)?;
    let mut command = pinned_command(&launcher, &config.launcher)?;
    let mut random = [0_u8; 32];
    SystemRandom::new().fill(&mut random).ok()?;
    let challenge = encode_hex(&random);
    let digest = format!("{:x}", Sha256::digest(raw_event));
    command
        .arg("hosted-openshell-stop")
        .current_dir("/")
        .env_clear()
        .env(CHALLENGE_ENV, &challenge);
    let verified = review_authority::hosted_callback(&mut command, raw_event, |output| {
        let readback = Readback::authenticate(output, &key)?;
        readback
            .matches(
                &config.expected,
                event,
                &digest,
                &challenge,
                crate::work_scope::now_ms(),
                deadline,
            )
            .then_some(())
    });
    drop(launcher);
    verified
}

#[implements("FR-057-AC-32")]
fn pinned_command(launcher: &File, installed_path: &Path) -> Option<Command> {
    let mode = launcher.metadata().ok()?.mode();
    if mode & 0o111 == 0 || mode & 0o6000 != 0 {
        return None;
    }
    // Retain the checked descriptor through spawn. The Linux ELF loader follows
    // the descriptor before closing its close-on-exec handle.
    let mut command = Command::new(format!("/proc/self/fd/{}", launcher.as_raw_fd()));
    command.arg0(installed_path);
    Some(command)
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 256
        && !value.chars().any(char::is_whitespace)
        && !value.chars().any(char::is_control)
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

fn decode_hex(value: &str) -> Option<Vec<u8>> {
    let (pairs, remainder) = value.as_bytes().as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    pairs
        .iter()
        .map(|[high, low]| Some((hex_digit(*high)? << 4) | hex_digit(*low)?))
        .collect()
}

fn encode_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

#[cfg(test)]
mod tests;
