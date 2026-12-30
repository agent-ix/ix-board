// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use ix_board::{lead::eval_sources, work_scope};
use relay_work_wire::AssignmentEpochs;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Result, evidence, preflight};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Adoption {
    program: String,
    lane: String,
    ticket: String,
    state: String,
    evidence: Vec<String>,
    pins: PathBuf,
    policy: PathBuf,
}

#[derive(Deserialize)]
struct QualificationPins {
    board: BoardPin,
    kb: PolicyPin,
}

#[derive(Deserialize)]
struct BoardPin {
    commit: String,
    build: String,
    cli: ExecutablePin,
}

#[derive(Deserialize)]
struct ExecutablePin {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
struct PolicyPin {
    commit: String,
    policy_sha256: String,
}

pub(super) fn run(path: &str, preflight_only: bool) -> Result<()> {
    let config: Adoption = read_input(Path::new(path), "adoption configuration")?;
    if config.program.trim().is_empty()
        || config.lane.trim().is_empty()
        || !work_scope::is_ticket_identifier(&config.ticket)
        || config.ticket != config.ticket.to_ascii_uppercase()
        || config.state.trim().is_empty()
        || config.evidence.is_empty()
    {
        return Err("real adoption preflight request requires a program, lane, canonical ticket, case state and evidence".into());
    }
    let pins: QualificationPins = read_input(&config.pins, "Board and KB pins")?;
    println!(
        "{}",
        json!({"stage":"pins","board":pins.board.cli.path,"board_commit":pins.board.commit,
            "board_build":pins.board.build,"board_sha256":pins.board.cli.sha256,
            "policy":config.policy,"kb_commit":pins.kb.commit,"policy_sha256":pins.kb.policy_sha256})
    );
    verify_pins(&pins, &config.policy)?;
    let (coordinator, work, epoch) =
        eval_sources::case_adoption_epoch(&config.program, &config.lane)
            .map_err(|reason| format!("real adoption preflight fleet_epoch: {reason}"))?;
    let ticket_epoch = ticket_epoch(&epoch, &config.ticket)?;
    println!(
        "{}",
        json!({"stage":"fleet_epoch","program":config.program,"lane":config.lane,"coordinator":coordinator,
            "ticket":config.ticket,"session":work.binding.session,"scope_revision":epoch.revision,
            "scope_set_at_ms":epoch.set_at_ms,"assignment_epoch_ms":ticket_epoch,
            "native_assignment_verified":true})
    );
    if preflight_only {
        return Ok(());
    }

    let board = &pins.board.cli.path;
    let target = ["--program", &config.program, "--lane", &config.lane];
    let mut adopt = Command::new(board);
    adopt.args(["lead", "case-adopt"]).args(target).args([
        "--ticket",
        &config.ticket,
        "--state",
        &config.state,
    ]);
    for reference in &config.evidence {
        adopt.args(["--evidence", reference]);
    }
    let receipt = board_response("case-adopt", adopt.output()?)?;
    println!("{}", json!({"stage":"case-adopt","receipt":receipt}));
    if receipt["program"] != config.program
        || receipt["lane"] != config.lane
        || receipt["ticket"] != config.ticket
        || receipt["state"] != config.state
        || receipt["actor"]
            .as_str()
            .is_none_or(|actor| !actor.eq_ignore_ascii_case(&coordinator))
        || receipt["case_id"].as_str().is_none_or(str::is_empty)
    {
        return Err("case-adopt returned a receipt that differs from the preflight assignment; inspect the receipt before retrying".into());
    }
    if receipt["scope_revision"] != epoch.revision {
        return Err(format!(
            "case-adopt completed on scope revision {} after preflight observed {}; the native receipt is above",
            receipt["scope_revision"], epoch.revision
        ).into());
    }

    let check = Command::new(board)
        .args(["lead", "check"])
        .args(target)
        .arg("--json")
        .output()?;
    let report = board_response("lead check after case-adopt", check)?;
    println!("{}", json!({"stage":"lead check","report":report}));
    if report["program"] != config.program
        || report["lane"] != config.lane
        || report["scope_set_at_ms"] != epoch.set_at_ms
        || report["status"]
            .as_str()
            .is_none_or(|status| status.is_empty() || status == "UNKNOWN")
        || report["native_complete"] != true
        || report["gaps"] != json!([])
    {
        return Err("case-adopt completed; lead check was unavailable or changed assignment. The exact Board report is above".into());
    }
    Ok(())
}

fn read_input<T: serde::de::DeserializeOwned>(path: &Path, name: &str) -> Result<T> {
    let bytes = fs::read(path)
        .map_err(|error| format!("real adoption preflight {name} {}: {error}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|error| {
        format!("real adoption preflight {name} {}: {error}", path.display()).into()
    })
}

fn verify_pins(pins: &QualificationPins, policy: &Path) -> Result<()> {
    let revision =
        |value: &str| value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit());
    if !revision(&pins.board.commit)
        || !revision(&pins.kb.commit)
        || pins.board.build.trim().is_empty()
    {
        return Err("real adoption preflight pins require the exact Board commit, build receipt and KB commit".into());
    }
    let board = &pins.board.cli;
    preflight::executable_pin(&board.path, &board.sha256)
        .map_err(|error| format!("real adoption preflight board_build: {error}"))?;
    if !policy.is_absolute() || !policy.metadata().is_ok_and(|file| file.is_file()) {
        return Err(format!(
            "real adoption preflight kb_policy: {} is not an absolute regular policy file",
            policy.display()
        )
        .into());
    }
    let actual = evidence::file_digest(policy).map_err(|error| {
        format!(
            "real adoption preflight kb_policy: {}: {error}",
            policy.display()
        )
    })?;
    if actual != pins.kb.policy_sha256 {
        return Err(format!(
            "real adoption preflight kb_policy: {} SHA-256 mismatch: expected {}, observed {actual}",
            policy.display(), pins.kb.policy_sha256
        )
        .into());
    }
    if !evidence::contains_bytes(&board.path, actual.as_bytes())? {
        return Err(format!(
            "real adoption preflight kb_policy: declared lead policy unavailable in this build or it embeds a different policy: {}",
            board.path.display()
        )
        .into());
    }
    Ok(())
}

fn ticket_epoch(epoch: &AssignmentEpochs, ticket: &str) -> Result<i64> {
    epoch.tickets.get(ticket).copied().ok_or_else(|| {
        format!(
            "real adoption preflight fleet_epoch: {ticket} is outside the current assignment epoch"
        )
        .into()
    })
}

fn board_response(stage: &str, output: Output) -> Result<Value> {
    if !output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("{stage} exited with {}\n{stdout}{stderr}", output.status).into());
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("{stage} returned invalid JSON: {error}").into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::{fs::PermissionsExt, process::ExitStatusExt};

    #[test]
    fn real_adoption_requires_the_exact_board_and_its_embedded_policy() {
        let temp = tempfile::tempdir().unwrap();
        let board = temp.path().join("ix-board");
        let policy = temp.path().join("policy.json");
        fs::write(&policy, b"approved policy").unwrap();
        let digest = evidence::file_digest(&policy).unwrap();
        fs::write(&board, &digest).unwrap();
        fs::set_permissions(&board, fs::Permissions::from_mode(0o500)).unwrap();
        let mut pins = QualificationPins {
            board: BoardPin {
                commit: "a".repeat(40),
                build: "r49818".into(),
                cli: ExecutablePin {
                    path: board.clone(),
                    sha256: evidence::file_digest(&board).unwrap(),
                },
            },
            kb: PolicyPin {
                commit: "b".repeat(40),
                policy_sha256: digest,
            },
        };
        assert!(verify_pins(&pins, &policy).is_ok());
        assert!(
            verify_pins(&pins, &temp.path().join("absent"))
                .unwrap_err()
                .to_string()
                .contains("kb_policy")
        );
        fs::set_permissions(&board, fs::Permissions::from_mode(0o700)).unwrap();
        fs::write(&board, b"policyless build").unwrap();
        assert!(
            verify_pins(&pins, &policy)
                .unwrap_err()
                .to_string()
                .contains("board_build")
        );
        pins.board.cli.sha256 = evidence::file_digest(&board).unwrap();
        assert!(
            verify_pins(&pins, &policy)
                .unwrap_err()
                .to_string()
                .contains("declared lead policy unavailable in this build")
        );
    }

    #[test]
    fn real_adoption_checks_the_ticket_epoch_and_preserves_board_refusals() {
        let epoch = AssignmentEpochs {
            revision: "1".into(),
            set_at_ms: 10,
            tickets: [("SWM-1465".into(), 10)].into(),
        };
        assert_eq!(ticket_epoch(&epoch, "SWM-1465").unwrap(), 10);
        assert!(
            ticket_epoch(&epoch, "SWM-1500")
                .unwrap_err()
                .to_string()
                .contains("fleet_epoch")
        );
        let refusal =
            "Declared case adoption refused. verified native assignment revision unavailable\n";
        let output = Output {
            status: std::process::ExitStatus::from_raw(256),
            stdout: Vec::new(),
            stderr: refusal.as_bytes().to_vec(),
        };
        assert!(
            board_response("case-adopt", output)
                .unwrap_err()
                .to_string()
                .ends_with(refusal)
        );
    }
}
