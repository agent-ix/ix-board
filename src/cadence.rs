// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Deterministic recurring jobs backed by the fleet ledger (FR-049).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::fleet::FleetConfig;
use crate::fleet::ledger::{CadenceRun, Ledger, LedgerError};

const CHECKER_JOB_ID: &str = "cadence-checker";

/// Errors reading cadence configuration or recording/running a job.
#[derive(Debug, Error)]
pub enum CadenceError {
    /// Manifest I/O failed.
    #[error("cadence manifest {path}: {source}")]
    Read {
        /// Manifest path.
        path: PathBuf,
        /// I/O source.
        source: std::io::Error,
    },
    /// Manifest data failed validation.
    #[error("cadence manifest: {0}")]
    Manifest(String),
    /// A requested job is missing or ambiguous.
    #[error("cadence job {0:?} is missing or ambiguous")]
    Job(String),
    /// Ledger read/write failed.
    #[error(transparent)]
    Ledger(#[from] LedgerError),
    /// The executable could not be started or its status could not be read.
    #[error("cadence job {job}: {message}")]
    Execute {
        /// Job identifier.
        job: String,
        /// Process error.
        message: String,
    },
    /// The alert notification could not be delivered.
    #[error("cadence alert notification: {0}")]
    Notification(String),
}

/// A configured cadence job.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Job {
    /// Registered program name.
    pub program: String,
    /// Ledger team key: the registered program name in lower case, resolved when the manifest is
    /// loaded; never read from or written to the manifest.
    #[serde(skip)]
    pub team: String,
    /// Stable job identifier.
    pub id: String,
    /// Interval between completed runs, in seconds.
    pub interval_secs: u64,
    /// Deterministic job category.
    pub kind: JobKind,
    /// Arguments passed to this ix-board executable, without shell expansion.
    pub command: Vec<String>,
    /// Optional configured `retro delta` command run only after success.
    #[serde(default)]
    pub after_success: Option<Vec<String>>,
    /// Role responsible for this job.
    pub owner_role: String,
}

/// Supported cadence job categories.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    /// Run a configured retro snapshot.
    RetroSnapshot,
    /// Run one fleet tick.
    FleetTick,
    /// Compare fleet status with current host evidence.
    FleetSelfTest,
    /// Run the hygiene command.
    Hygiene,
    /// Run the local no-argument host check.
    HostCheck,
    /// Collect local agent events into a node_exporter textfile.
    LaneEvents,
}

/// Cadence manifest containing program/team job entries.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Single relay address used by explicitly requested interactive notifications.
    #[serde(default)]
    pub alert_recipient: Option<String>,
    /// Jobs in the manifest.
    pub jobs: Vec<Job>,
}

/// Due state of one job.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DueState {
    /// The interval has not elapsed.
    NotDue,
    /// The interval has elapsed, but less than two intervals have elapsed.
    Due,
    /// Two or more intervals have elapsed.
    Overdue,
}

/// One job's computed due state.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DueJob {
    /// Job identifier.
    pub id: String,
    /// Job kind.
    pub kind: JobKind,
    /// Job owner role.
    pub owner_role: String,
    /// Due classification.
    pub state: DueState,
    /// Latest ledger run, if present.
    pub last_run: Option<CadenceRun>,
}

/// Due report for one program and team.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DueReport {
    /// Program identifier.
    pub program: String,
    /// Team identifier.
    pub team: String,
    /// Matching jobs in stable id order.
    pub jobs: Vec<DueJob>,
    /// Whether `--alert` found the checker missing or due/overdue.
    pub alert: bool,
}

impl DueReport {
    /// Required process exit code: 0 clear, 1 due, 2 overdue.
    #[implements("FR-049-AC-1")]
    pub fn exit_code(&self) -> u8 {
        if self.jobs.iter().any(|job| job.state == DueState::Overdue) {
            2
        } else if self.jobs.iter().any(|job| job.state == DueState::Due) {
            1
        } else {
            0
        }
    }

    /// Renders a stable human-readable report.
    #[implements("FR-049-AC-1")]
    pub fn render_text(&self) -> String {
        let mut lines = self
            .jobs
            .iter()
            .map(|job| {
                format!(
                    "{} {} owner={}",
                    job.id,
                    state_name(job.state),
                    job.owner_role
                )
            })
            .collect::<Vec<_>>();
        if self.alert {
            lines.push("alert cadence checker is missing or due".to_owned());
        }
        lines.join("\n")
    }
}

/// Sends the checker alert only when the due report requests one.
///
/// # Errors
/// Returns an error when the notification transport refuses the alert.
#[implements("FR-049-AC-5")]
pub fn notify_if_alert(
    report: &DueReport,
    recipient: Option<&str>,
    notify: impl FnOnce(&str, &str) -> Result<(), String>,
) -> Result<(), CadenceError> {
    if report.alert {
        let recipient = recipient
            .filter(|address| crate::relay_address::is_valid(address))
            .ok_or_else(|| {
                CadenceError::Notification(
                    "manifest must configure one alert_recipient as server:workspace:tab"
                        .to_owned(),
                )
            })?;
        notify(
            recipient,
            &format!(
                "ix-board cadence checker needs attention for {}/{}",
                report.program, report.team
            ),
        )
        .map_err(CadenceError::Notification)?;
    }
    Ok(())
}

/// Resolves the manifest from an explicit override, environment or user config directory.
pub fn manifest_path(override_path: Option<&Path>) -> Result<PathBuf, CadenceError> {
    if let Some(path) = override_path {
        return Ok(path.to_owned());
    }
    if let Some(path) = std::env::var_os("IX_BOARD_CADENCE_MANIFEST") {
        return Ok(PathBuf::from(path));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .map(|home| home.join(".config"))
        })
        .ok_or_else(|| CadenceError::Manifest("cannot resolve config directory".to_owned()))?;
    Ok(base.join("ix-board").join("cadence.json"))
}

/// Loads and validates a cadence manifest, resolving each job's team from the program registry
/// of the ix-board configuration.
#[implements("FR-049-AC-4", "FR-049-AC-13")]
pub fn load_manifest(path: &Path) -> Result<Manifest, CadenceError> {
    let settings =
        crate::settings_value().map_err(|error| CadenceError::Manifest(error.to_string()))?;
    load_manifest_from(path, settings.as_ref())
}

/// Loads and validates a cadence manifest against a parsed ix-board configuration.
#[implements("FR-049-AC-4", "FR-049-AC-13")]
pub fn load_manifest_from(
    path: &Path,
    settings: Option<&toml::Value>,
) -> Result<Manifest, CadenceError> {
    let content = std::fs::read_to_string(path).map_err(|source| CadenceError::Read {
        path: path.to_owned(),
        source,
    })?;
    let value: serde_json::Value = serde_json::from_str(&content)
        .map_err(|error| CadenceError::Manifest(error.to_string()))?;
    for job in value
        .get("jobs")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_object)
    {
        crate::program_registry::refuse_moved(
            job.keys().map(String::as_str),
            "jobs[].",
            &[(
                "team",
                "the team is the job's registered program name in lower case",
            )],
        )
        .map_err(CadenceError::Manifest)?;
    }
    let mut manifest: Manifest =
        serde_json::from_value(value).map_err(|error| CadenceError::Manifest(error.to_string()))?;
    let mut teams = std::collections::BTreeMap::new();
    for job in &mut manifest.jobs {
        if !teams.contains_key(&job.program) {
            teams.insert(job.program.clone(), program_team(settings, &job.program)?);
        }
        job.team.clone_from(&teams[&job.program]);
    }
    validate_manifest(&manifest)?;
    Ok(manifest)
}

/// The ledger team key of a registered program's cadence jobs: the program name in lower case,
/// so a job's run history does not depend on how the program name is spelled.
///
/// # Errors
///
/// The program is not registered.
#[implements("FR-049-AC-13")]
pub fn program_team(settings: Option<&toml::Value>, program: &str) -> Result<String, CadenceError> {
    crate::program_registry::resolve(settings, program)
        .map(|definition| definition.name().to_lowercase())
        .map_err(|error| CadenceError::Manifest(error.to_string()))
}

/// Creates the local program jobs once, without replacing an existing manifest.
#[implements("FR-034-AC-30", "FR-049-AC-4", "FR-049-AC-8", "FR-049-AC-10")]
#[implements("FR-051-AC-5")]
pub fn generate_default_manifest(
    path: &Path,
    settings: Option<&toml::Value>,
    program: &str,
) -> Result<Manifest, CadenceError> {
    let team = program_team(settings, program)?;
    let team = team.as_str();
    let manifest = Manifest {
        alert_recipient: None,
        jobs: vec![
            Job {
                program: program.to_owned(),
                team: team.to_owned(),
                id: format!("retro-{}", program.to_ascii_lowercase()),
                interval_secs: 30 * 60,
                kind: JobKind::RetroSnapshot,
                command: vec![
                    "retro".into(),
                    "snapshot".into(),
                    "--program".into(),
                    program.to_owned(),
                ],
                after_success: Some(vec![
                    "retro".into(),
                    "delta".into(),
                    "--program".into(),
                    program.to_owned(),
                ]),
                owner_role: "minder".into(),
            },
            Job {
                program: program.to_owned(),
                team: team.to_owned(),
                id: CHECKER_JOB_ID.to_owned(),
                interval_secs: 300,
                kind: JobKind::HostCheck,
                command: vec!["host".into(), "check".into()],
                after_success: None,
                owner_role: "minder".into(),
            },
            Job {
                program: program.to_owned(),
                team: team.to_owned(),
                id: "hygiene-check".to_owned(),
                interval_secs: 300,
                kind: JobKind::Hygiene,
                command: vec!["hygiene".into(), "clean".into(), "--apply".into()],
                after_success: None,
                owner_role: "minder".into(),
            },
            Job {
                program: program.to_owned(),
                team: team.to_owned(),
                id: "fleet-self-test".into(),
                interval_secs: 3600,
                kind: JobKind::FleetSelfTest,
                command: vec!["fleet".into(), "self-test".into()],
                after_success: None,
                owner_role: "minder".into(),
            },
        ],
    };
    validate_manifest(&manifest)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        std::fs::create_dir_all(parent).map_err(|source| CadenceError::Read {
            path: parent.to_owned(),
            source,
        })?;
    }
    let bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|error| CadenceError::Manifest(error.to_string()))?;
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => {
            use std::io::Write;
            file.write_all(&bytes)
                .map_err(|source| CadenceError::Read {
                    path: path.to_owned(),
                    source,
                })?;
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(source) => {
            return Err(CadenceError::Read {
                path: path.to_owned(),
                source,
            });
        }
    }
    load_manifest_from(path, settings)
}

/// Validates cadence job identity, interval and supported argv shape.
#[implements("FR-049-AC-4")]
#[implements("FR-049-AC-7")]
#[implements("FR-049-AC-9")]
pub fn validate_manifest(manifest: &Manifest) -> Result<(), CadenceError> {
    if manifest
        .alert_recipient
        .as_deref()
        .is_some_and(|address| !crate::relay_address::is_valid(address))
    {
        return Err(CadenceError::Manifest(
            "alert_recipient must be one server:workspace:tab address".to_owned(),
        ));
    }
    let mut identities = BTreeSet::new();
    for job in &manifest.jobs {
        if job.program.trim().is_empty()
            || job.team.trim().is_empty()
            || job.id.trim().is_empty()
            || job.owner_role.trim().is_empty()
        {
            return Err(CadenceError::Manifest(
                "program, team, id and owner_role must be non-empty".to_owned(),
            ));
        }
        if job.interval_secs == 0 || i64::try_from(job.interval_secs).is_err() {
            return Err(CadenceError::Manifest(format!(
                "job {} interval_secs must fit a positive signed timestamp interval",
                job.id
            )));
        }
        let key = (job.program.as_str(), job.team.as_str(), job.id.as_str());
        if !identities.insert(key) {
            return Err(CadenceError::Manifest(format!(
                "duplicate job {} for {}/{}",
                job.id, job.program, job.team
            )));
        }
        if !command_matches_kind(job.kind, &job.command) {
            return Err(CadenceError::Manifest(format!(
                "job {} command does not match kind {:?}",
                job.id, job.kind
            )));
        }
        let valid_delta = job.after_success.as_deref().is_some_and(|command| {
            matches!(
                command,
                [root, sub, scope, value, options @ ..]
                    if root == "retro"
                        && sub == "delta"
                        && (scope == "--config" || scope == "--program")
                        && !value.is_empty()
                        && !value.starts_with("--")
                        && (options.is_empty() || options == ["--notify"])
            )
        });
        if job.after_success.is_some() && (job.kind != JobKind::RetroSnapshot || !valid_delta) {
            return Err(CadenceError::Manifest(format!(
                "job {} after_success must be retro delta with --config or --program and optional --notify",
                job.id
            )));
        }
    }
    Ok(())
}

#[implements("FR-034-AC-30", "FR-049-AC-9", "FR-049-AC-10", "FR-049-AC-14")]
#[implements("FR-052-AC-5")]
fn command_matches_kind(kind: JobKind, command: &[String]) -> bool {
    match (kind, command) {
        (JobKind::RetroSnapshot, [root, sub, ..]) => root == "retro" && sub == "snapshot",
        (JobKind::FleetTick, [root, sub, ..]) => root == "fleet" && sub == "tick",
        (JobKind::FleetSelfTest, [root, sub]) => root == "fleet" && sub == "self-test",
        (JobKind::Hygiene, [root, sub, rest @ ..]) => {
            (root == "focus" && sub == "hygiene")
                || (root == "hygiene" && sub == "check" && !rest.iter().any(|arg| arg == "--apply"))
                || (root == "hygiene" && sub == "clean")
        }
        (JobKind::HostCheck, [root, sub]) => root == "host" && sub == "check",
        (JobKind::LaneEvents, [root, sub, ..]) => root == "lane-events" && sub == "collect",
        _ => false,
    }
}

/// Computes due state for the exact requested program and team.
#[implements("FR-049-AC-1")]
pub fn due(
    manifest: &Manifest,
    ledger: &Ledger,
    program: &str,
    team: &str,
    now_ms: i64,
    alert: bool,
) -> Result<DueReport, CadenceError> {
    let mut jobs = manifest
        .jobs
        .iter()
        .filter(|job| job.program == program && job.team == team)
        .map(|job| {
            let last_run = ledger.cadence_last_run(program, team, &job.id)?;
            let state = classify_due(job.interval_secs, last_run.as_ref(), now_ms);
            Ok(DueJob {
                id: job.id.clone(),
                kind: job.kind,
                owner_role: job.owner_role.clone(),
                state,
                last_run,
            })
        })
        .collect::<Result<Vec<_>, CadenceError>>()?;
    jobs.sort_by(|left, right| left.id.cmp(&right.id));
    let checker_missing_or_due = jobs
        .iter()
        .find(|job| job.id == CHECKER_JOB_ID)
        .is_none_or(|job| job.state != DueState::NotDue);
    Ok(DueReport {
        program: program.to_owned(),
        team: team.to_owned(),
        jobs,
        alert: alert && checker_missing_or_due,
    })
}

fn classify_due(interval_secs: u64, last_run: Option<&CadenceRun>, now_ms: i64) -> DueState {
    let Some(reference_at_ms) = last_run.map(|run| run.finished_at_ms.unwrap_or(run.started_at_ms))
    else {
        return DueState::Due;
    };
    let interval_ms = i64::try_from(interval_secs)
        .unwrap_or(i64::MAX)
        .saturating_mul(1000);
    let elapsed_ms = now_ms.saturating_sub(reference_at_ms);
    if elapsed_ms >= interval_ms.saturating_mul(2) {
        DueState::Overdue
    } else if elapsed_ms >= interval_ms {
        DueState::Due
    } else {
        DueState::NotDue
    }
}

/// Runs one uniquely identified job and records its process outcome.
#[implements("FR-049-AC-3")]
#[implements("FR-049-AC-7")]
#[implements("FR-049-AC-9")]
pub fn run_job(
    manifest: &Manifest,
    open_ledger: impl FnMut() -> Result<Ledger, CadenceError>,
    job_id: &str,
    now_ms: i64,
) -> Result<JobRunReport, CadenceError> {
    run_job_with_manifest_path(manifest, None, open_ledger, job_id, now_ms)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RunOutcome {
    succeeded: bool,
    exit_status: Option<i32>,
}

#[implements("FR-049-AC-9")]
#[cfg(test)]
fn run_job_with_executor(
    manifest: &Manifest,
    mut open_ledger: impl FnMut() -> Result<Ledger, CadenceError>,
    job_id: &str,
    now_ms: i64,
    execute_job: impl FnOnce(&Job) -> Result<RunOutcome, std::io::Error>,
) -> Result<JobRunReport, CadenceError> {
    run_job_with_manifest_path_and_executor(manifest, &mut open_ledger, job_id, now_ms, execute_job)
}

/// Runs one job while binding its follow-up delta to the manifest that selected the job.
#[implements("FR-049-AC-7", "FR-049-AC-9")]
pub fn run_job_with_manifest_path(
    manifest: &Manifest,
    manifest_path: Option<&Path>,
    open_ledger: impl FnMut() -> Result<Ledger, CadenceError>,
    job_id: &str,
    now_ms: i64,
) -> Result<JobRunReport, CadenceError> {
    run_job_with_manifest_path_and_executor(manifest, open_ledger, job_id, now_ms, |job| {
        execute(job, manifest_path).map(|status| RunOutcome {
            succeeded: status.success(),
            exit_status: status.code(),
        })
    })
}

#[implements("FR-049-AC-7", "FR-049-AC-9")]
fn run_job_with_manifest_path_and_executor(
    manifest: &Manifest,
    mut open_ledger: impl FnMut() -> Result<Ledger, CadenceError>,
    job_id: &str,
    now_ms: i64,
    execute_job: impl FnOnce(&Job) -> Result<RunOutcome, std::io::Error>,
) -> Result<JobRunReport, CadenceError> {
    validate_manifest(manifest)?;
    let mut matching = manifest.jobs.iter().filter(|job| job.id == job_id);
    let Some(job) = matching.next() else {
        return Err(CadenceError::Job(job_id.to_owned()));
    };
    if matching.next().is_some() {
        return Err(CadenceError::Job(job_id.to_owned()));
    }
    let mut ledger = open_ledger()?;
    ledger.cadence_start(&job.program, &job.team, &job.id, now_ms)?;
    drop(ledger);
    let result = execute_job(job);
    let finished_at_ms = unix_time_ms();
    match result {
        Ok(outcome) => {
            let code = outcome.exit_status.map(|code| code.to_string());
            open_ledger()?.cadence_finish(
                &job.program,
                &job.team,
                &job.id,
                finished_at_ms,
                outcome.succeeded,
                code.as_deref(),
            )?;
            Ok(JobRunReport {
                id: job.id.clone(),
                kind: Some(job.kind),
                succeeded: outcome.succeeded,
                exit_status: outcome.exit_status,
                finished_at_ms,
            })
        }
        Err(error) => {
            let detail = error.to_string();
            open_ledger()?.cadence_finish(
                &job.program,
                &job.team,
                &job.id,
                finished_at_ms,
                false,
                Some(&detail),
            )?;
            Err(CadenceError::Execute {
                job: job.id.clone(),
                message: detail,
            })
        }
    }
}

#[implements("FR-049-AC-7")]
fn execute(
    job: &Job,
    manifest_path: Option<&Path>,
) -> Result<std::process::ExitStatus, std::io::Error> {
    let executable = std::env::current_exe()?;
    let status = Command::new(&executable).args(&job.command).status()?;
    if status.success()
        && let Some(after_success) = &job.after_success
    {
        let mut command = Command::new(executable);
        command.args(after_success);
        if after_success.iter().any(|arg| arg == "--notify")
            && let Some(manifest_path) = manifest_path
        {
            command.arg("--manifest").arg(manifest_path);
        }
        return command.status();
    }
    Ok(status)
}

fn unix_time_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_millis()).ok())
        .unwrap_or(i64::MAX)
}

/// Result of running a cadence job.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JobRunReport {
    /// Job category; absent in older reports.
    #[serde(default)]
    pub kind: Option<JobKind>,
    /// Job identifier.
    pub id: String,
    /// Whether the process exited successfully.
    pub succeeded: bool,
    /// Process exit status, absent if terminated by signal.
    pub exit_status: Option<i32>,
    /// Completion time in Unix milliseconds.
    pub finished_at_ms: i64,
}

fn state_name(state: DueState) -> &'static str {
    match state {
        DueState::NotDue => "not_due",
        DueState::Due => "due",
        DueState::Overdue => "overdue",
    }
}

/// Opens the fleet ledger at its configured path or the default state path.
pub fn open_ledger(settings: Option<&toml::Value>) -> Result<Ledger, CadenceError> {
    let config = FleetConfig::from_toml(settings, std::env::var("IX_PROMETHEUS_URL").ok())
        .map_err(|error| CadenceError::Manifest(error.to_string()))?;
    let path = config
        .ledger_path
        .clone()
        .unwrap_or(crate::fleet::ledger::default_path()?);
    Ok(Ledger::open(&path, &config)?)
}

#[cfg(test)]
mod tests {
    use super::{
        DueState, Job, JobKind, Manifest, RunOutcome, classify_due, due, notify_if_alert,
        run_job_with_executor, validate_manifest,
    };
    use crate::fleet::FleetConfig;
    use crate::fleet::ledger::Ledger;
    use ix_trace_rs::trace;
    use serde_json::json;

    fn job(id: &str) -> Job {
        Job {
            program: "QSL".to_owned(),
            team: "qsl".to_owned(),
            id: id.to_owned(),
            interval_secs: 1800,
            kind: JobKind::RetroSnapshot,
            command: vec![
                "retro".to_owned(),
                "snapshot".to_owned(),
                "--config".to_owned(),
                "/tmp/retro.json".to_owned(),
            ],
            owner_role: "minder".to_owned(),
            after_success: None,
        }
    }

    #[test]
    #[trace("FR-049-AC-1")]
    fn due_classification_distinguishes_missing_due_and_overdue() {
        assert_eq!(classify_due(1800, None, 0), DueState::Due);
        let recent = crate::fleet::ledger::CadenceRun {
            started_at_ms: 0,
            finished_at_ms: Some(1000),
            outcome: "succeeded".to_owned(),
            detail: None,
        };
        assert_eq!(classify_due(1800, Some(&recent), 1_801_000), DueState::Due);
        assert_eq!(
            classify_due(1800, Some(&recent), 3_601_000),
            DueState::Overdue
        );
        assert_eq!(
            classify_due(1800, Some(&recent), 1_800_999),
            DueState::NotDue
        );
    }

    #[test]
    #[trace("FR-049-AC-1", "FR-049-AC-5")]
    fn due_report_exit_codes_and_checker_alert_are_explicit() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ledger.sqlite3");
        let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        let checker = job("cadence-checker");
        let manifest = Manifest {
            alert_recipient: None,
            jobs: vec![checker.clone()],
        };
        let absent = due(&manifest, &ledger, "elsewhere", "qsl", 0, true).unwrap();
        assert_eq!(absent.exit_code(), 0);
        let first = due(&manifest, &ledger, "QSL", "qsl", 0, true).unwrap();
        assert_eq!(first.exit_code(), 1);
        assert!(first.alert);

        ledger
            .cadence_start(&checker.program, &checker.team, &checker.id, 0)
            .unwrap();
        ledger
            .cadence_finish(
                &checker.program,
                &checker.team,
                &checker.id,
                1000,
                true,
                None,
            )
            .unwrap();
        let overdue = due(&manifest, &ledger, "QSL", "qsl", 3_601_000, true).unwrap();
        assert_eq!(overdue.exit_code(), 2);
        assert!(overdue.alert);
    }

    #[test]
    #[trace("FR-049-AC-5")]
    fn checker_notification_is_sent_only_when_report_alerts() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ledger.sqlite3");
        let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        let manifest_path = directory.path().join("cadence.json");
        std::fs::write(
            &manifest_path,
            serde_json::to_vec(&json!({
                "alert_recipient": "host-a:SWM:minder",
                "jobs": [{
                    "program": "QSL",
                    "id": "cadence-checker",
                    "interval_secs": 1800,
                    "kind": "retro_snapshot",
                    "command": ["retro", "snapshot", "--config", "/tmp/retro.json"],
                    "owner_role": "minder"
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        let scope = directory.path().join("QSL.toml");
        std::fs::write(&scope, "program = \"QSL\"\nlinear_team = \"qsl\"\n").unwrap();
        let settings: toml::Value = toml::from_str(&format!(
            "[programs.QSL]\nscope = {:?}\n",
            scope.display().to_string()
        ))
        .unwrap();
        let manifest = super::load_manifest_from(&manifest_path, Some(&settings)).unwrap();
        assert_eq!(manifest.jobs[0].team, "qsl");
        let checker = &manifest.jobs[0];
        ledger
            .cadence_start(&checker.program, &checker.team, &checker.id, 0)
            .unwrap();
        ledger
            .cadence_finish(
                &checker.program,
                &checker.team,
                &checker.id,
                1000,
                true,
                None,
            )
            .unwrap();

        let on_time = due(&manifest, &ledger, "QSL", "qsl", 1001, true).unwrap();
        let mut on_time_notified = false;
        notify_if_alert(&on_time, manifest.alert_recipient.as_deref(), |_, _| {
            on_time_notified = true;
            Ok(())
        })
        .unwrap();
        assert!(!on_time_notified);

        let overdue = due(&manifest, &ledger, "QSL", "qsl", 3_601_000, true).unwrap();
        let mut sent = None;
        notify_if_alert(
            &overdue,
            manifest.alert_recipient.as_deref(),
            |recipient, message| {
                sent = Some((recipient.to_owned(), message.to_owned()));
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(
            sent,
            Some((
                "host-a:SWM:minder".to_owned(),
                "ix-board cadence checker needs attention for QSL/qsl".to_owned()
            ))
        );
    }

    #[test]
    #[trace("FR-049-AC-2")]
    fn ledger_reopen_preserves_outcome_and_running_job_ages_to_overdue() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("ledger.sqlite3");
        {
            let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
            ledger.cadence_start("QSL", "qsl", "retro", 0).unwrap();
            ledger
                .cadence_finish("QSL", "qsl", "retro", 1000, false, Some("exit 4"))
                .unwrap();
        }
        let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        let last = ledger
            .cadence_last_run("QSL", "qsl", "retro")
            .unwrap()
            .unwrap();
        assert_eq!(last.finished_at_ms, Some(1000));
        assert_eq!(last.outcome, "failed");
        assert_eq!(last.detail.as_deref(), Some("exit 4"));

        ledger.cadence_start("QSL", "qsl", "stopped", 0).unwrap();
        let manifest = Manifest {
            alert_recipient: None,
            jobs: vec![job("stopped")],
        };
        let report = due(&manifest, &ledger, "QSL", "qsl", 3_600_000, false).unwrap();
        assert_eq!(report.jobs[0].state, DueState::Overdue);
    }

    #[test]
    #[trace("FR-049-AC-4")]
    fn manifest_rejects_duplicate_and_invalid_job_entries() {
        let mut manifest = Manifest {
            alert_recipient: None,
            jobs: vec![job("retro")],
        };
        manifest.jobs.push(job("retro"));
        assert!(validate_manifest(&manifest).is_err());
        manifest.jobs.pop();
        manifest.jobs[0].interval_secs = 0;
        assert!(validate_manifest(&manifest).is_err());
        manifest.jobs[0].interval_secs = 1800;
        manifest.alert_recipient = Some("all".to_owned());
        assert!(validate_manifest(&manifest).is_err());
    }

    #[test]
    #[trace("FR-052-AC-5", "FR-049-AC-3")]
    fn lane_events_cadence_records_collector_outcome() {
        let directory = tempfile::tempdir().unwrap();
        let ledger_path = directory.path().join("ledger.sqlite3");
        let manifest = Manifest {
            alert_recipient: None,
            jobs: vec![Job {
                program: "example-program".to_owned(),
                team: "example-team".to_owned(),
                id: "lane-events".to_owned(),
                interval_secs: 60,
                kind: JobKind::LaneEvents,
                command: vec![
                    "lane-events".to_owned(),
                    "collect".to_owned(),
                    "--textfile".to_owned(),
                    "metrics.prom".to_owned(),
                ],
                after_success: None,
                owner_role: "minder".to_owned(),
            }],
        };
        validate_manifest(&manifest).unwrap();
        let report = run_job_with_executor(
            &manifest,
            || Ok(Ledger::open(&ledger_path, &FleetConfig::default())?),
            "lane-events",
            1000,
            |job| {
                assert_eq!(
                    job.command,
                    ["lane-events", "collect", "--textfile", "metrics.prom"]
                );
                Ok(RunOutcome {
                    succeeded: true,
                    exit_status: Some(0),
                })
            },
        )
        .unwrap();
        assert!(report.succeeded);
        let ledger = Ledger::open(&ledger_path, &FleetConfig::default()).unwrap();
        let last = ledger
            .cadence_last_run("example-program", "example-team", "lane-events")
            .unwrap()
            .unwrap();
        assert_eq!(last.outcome, "succeeded");
        let mut invalid = manifest;
        invalid.jobs[0].command = vec!["lane-events".to_owned(), "emit".to_owned()];
        assert!(validate_manifest(&invalid).is_err());
    }

    #[test]
    #[trace("FR-049-AC-9", "FR-050-AC-5")]
    fn host_check_cadence_job_records_its_injected_child_outcome() {
        let directory = tempfile::tempdir().unwrap();
        let ledger_path = directory.path().join("ledger.sqlite3");
        let manifest = Manifest {
            alert_recipient: None,
            jobs: vec![Job {
                program: "QSL".to_owned(),
                team: "qsl".to_owned(),
                id: "host-check".to_owned(),
                interval_secs: 3600,
                kind: JobKind::HostCheck,
                command: vec!["host".to_owned(), "check".to_owned()],
                after_success: None,
                owner_role: "minder".to_owned(),
            }],
        };
        validate_manifest(&manifest).expect("host check command accepted");
        let report = run_job_with_executor(
            &manifest,
            || Ok(Ledger::open(&ledger_path, &FleetConfig::default())?),
            "host-check",
            1000,
            |job| {
                assert_eq!(job.command, ["host", "check"]);
                Ok(RunOutcome {
                    succeeded: false,
                    exit_status: Some(1),
                })
            },
        )
        .expect("record host-check result");
        assert!(!report.succeeded);
        assert_eq!(report.exit_status, Some(1));
        let ledger = Ledger::open(&ledger_path, &FleetConfig::default()).unwrap();
        let last = ledger
            .cadence_last_run("QSL", "qsl", "host-check")
            .unwrap()
            .unwrap();
        assert_eq!(last.outcome, "failed");
        assert_eq!(last.detail.as_deref(), Some("1"));
    }

    #[test]
    #[trace("FR-049-AC-4", "FR-049-AC-7")]
    fn manifest_rejects_malformed_delta_argv_before_snapshot_execution() {
        let malformed = [
            vec!["retro", "delta", "--team", "--notify"],
            vec![
                "retro",
                "delta",
                "--team",
                "qsl",
                "--config",
                "retro.json",
                "--notify",
            ],
            vec![
                "retro",
                "delta",
                "--team",
                "qsl",
                "--manifest",
                "other.json",
                "--notify",
            ],
        ];
        for command in malformed {
            let mut manifest = Manifest {
                alert_recipient: None,
                jobs: vec![job("retro")],
            };
            manifest.jobs[0].after_success = Some(command.into_iter().map(str::to_owned).collect());
            assert!(validate_manifest(&manifest).is_err());
        }
    }
}
