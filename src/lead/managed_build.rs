// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Normal submission for a protected native Assigned case.

mod provider;

use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::{Duration, Instant},
};

use clap::Args;
use ix_trace_rs::implements;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{Target, declared_policy, epochs, native};
use crate::{
    fleet::{
        FleetConfig, WhenRelayUnreachable,
        ledger::declared_cases::{
            CaseRecord, CaseStore,
            adopt::{BuildStartBinding, BuildStartCommit, BuildStartSources},
        },
        live,
    },
    program_registry::{ProgramDefinition, connect_within, fetch},
};
use provider::BuildTool;

const TIMEOUT: Duration = Duration::from_secs(3);
const UNKNOWN: &str = "build_start_evidence_required";
const CONFLICT: &str = "build_start_request_conflict";
const AMBIGUOUS: &str = "build_start_request_ambiguous";

#[derive(Debug, Args)]
pub struct StartArgs {
    #[command(flatten)]
    target: Target,
    #[arg(long)]
    ticket: String,
    #[arg(long)]
    case_id: String,
    #[arg(long)]
    class: String,
    /// Build command in the current managed checkout, after `--`.
    #[arg(last = true, required = true)]
    command: Vec<String>,
}

#[implements("FR-057-AC-29")]
pub(super) fn run(args: StartArgs) -> ExitCode {
    match start(args) {
        Ok(receipt) => {
            println!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            println!("{}", json!({"status":"REFUSED","reason":reason}));
            ExitCode::FAILURE
        }
    }
}

fn start(args: StartArgs) -> Result<Value, String> {
    let policy = declared_policy::embedded().map_err(|_| UNKNOWN)?;
    if !policy.has_managed_build_start() || !crate::work_scope::is_ticket_identifier(&args.ticket) {
        return Err(UNKNOWN.into());
    }
    let settings = crate::settings_value().map_err(|_| UNKNOWN)?;
    let (fleet, program) = FleetConfig::for_program(
        settings.as_ref(),
        None,
        Some(&args.target.program),
        WhenRelayUnreachable::Refuse,
    )
    .map_err(|_| UNKNOWN)?;
    let program = program.ok_or(UNKNOWN)?;
    let caller = live::relay_time_and_caller(TIMEOUT)
        .map_err(|_| UNKNOWN)?
        .1
        .ok_or(UNKNOWN)?;
    if caller != args.target.lane || !program.lane_addresses().contains(&caller) {
        return Err(CONFLICT.into());
    }
    let work = super::read_work_with_timeout(&args.target, None, TIMEOUT).map_err(|_| UNKNOWN)?;
    let (caller, declared) =
        crate::agents::lead_eval::lead_stop_caller(program.name(), &work.binding)
            .map_err(|_| UNKNOWN)?;
    if !declared || std::env::var("CODEX_THREAD_ID").as_deref() != Ok(work.binding.session.as_str())
    {
        return Err(CONFLICT.into());
    }
    if program.scope().protected() {
        let assignment = epochs::read_assignment_revision(&work).ok_or(UNKNOWN)?;
        let epoch = assignment
            .tickets
            .get(&args.ticket.to_ascii_uppercase())
            .and_then(|epoch| u64::try_from(*epoch).ok())
            .ok_or(UNKNOWN)?;
        let mut relay = connect_within(TIMEOUT).map_err(|_| UNKNOWN)?;
        return crate::plan::authority::change::build(
            &mut relay,
            &program,
            &args.ticket,
            &crate::plan::authority::change::Managed {
                case_id: args.case_id,
                lane: args.target.lane,
                class: args.class,
                command: args.command,
                assignment: assignment.revision,
                epoch,
            },
        )
        .map_err(|e| format!("M06 held: {e:?}"));
    }
    let sample =
        native::observe(&work, false, false, Some(Instant::now() + TIMEOUT)).ok_or(UNKNOWN)?;
    let assignment = epochs::read_assignment_revision(&work).ok_or(UNKNOWN)?;
    let mut store = CaseStore::existing_writer_for_fleet(&fleet).map_err(|_| UNKNOWN)?;
    let view = store
        .project(
            policy,
            program.name(),
            &args.target.lane,
            &work,
            &sample,
            &assignment,
            crate::work_scope::now_ms(),
        )
        .map_err(|_| UNKNOWN)?;
    let case = view
        .cases
        .iter()
        .find(|case| case.case_id == args.case_id && case.ticket == args.ticket)
        .ok_or(CONFLICT)?;
    let checkout = std::env::current_dir()
        .map_err(|_| UNKNOWN)?
        .canonicalize()
        .map_err(|_| UNKNOWN)?;
    let worktree = managed_worktree(&checkout, &program, case)?;
    let check_authority = || -> Result<(), String> {
        caller.check_current().map_err(|_| CONFLICT)?;
        let current =
            super::read_work_with_timeout(&args.target, None, TIMEOUT).map_err(|_| UNKNOWN)?;
        if current.binding != work.binding
            || current.scope != work.scope
            || epochs::read_assignment_revision(&current).as_ref() != Some(&assignment)
        {
            return Err(CONFLICT.into());
        }
        let mut relay = connect_within(TIMEOUT).map_err(|_| UNKNOWN)?;
        let current = fetch(&mut relay, program.name()).map_err(|_| UNKNOWN)?;
        if current.revision() != program.revision() {
            return Err(CONFLICT.into());
        }
        let settings = relay_core::config::load_core(Default::default()).map_err(|_| UNKNOWN)?;
        let mut directory = relay_core::Relay::connect(&settings.url.value, TIMEOUT)
            .map_err(|_| UNKNOWN)?
            .with_prefix(settings.prefix.value);
        let now = directory.relay_now_ms().map_err(|_| UNKNOWN)?;
        let registrations = directory.agents().map_err(|_| UNKNOWN)?;
        if !super::declared_execution::native_registration_matches(
            &registrations.registrations,
            &work.binding,
            now,
        ) {
            return Err(CONFLICT.into());
        }
        if managed_worktree(&checkout, &current, case)? != worktree {
            return Err(format!("{CONFLICT}: native managed worktree changed"));
        }
        Ok(())
    };
    check_authority()?;
    let tool = BuildTool::configured(settings.as_ref());
    let tool = || tool.as_ref().map_err(Clone::clone);
    let command = serde_json::to_vec(&(&worktree, &checkout, &args.class, &args.command))
        .map_err(|_| UNKNOWN)?;
    let command_sha256 = format!("{:x}", Sha256::digest(command));
    let next = store.start_managed_build(
        policy,
        case,
        command_sha256,
        BuildStartSources {
            check_authority: &check_authority,
            check_handoff: || verify_handoff(&program, case),
            read_provider: || tool()?.provider(&work.binding.machine),
            submit: || tool()?.submit(&checkout, &args),
            read_request: |request_id: &str| tool()?.request(request_id),
            read_commit: |binding: &BuildStartBinding| read_commit(case, binding),
            commit_fence: |commit: &BuildStartCommit| {
                commit_fence(&program, case, &assignment, commit, &check_authority)
            },
        },
    )?;
    let binding = next.build_start.as_ref().ok_or(UNKNOWN)?;
    Ok(
        json!({"status":"BUILDING", "case_id":next.case_id, "ticket":next.ticket,
        "previous_case_revision":next.revision.checked_sub(1).ok_or(CONFLICT)?,
        "case_revision":next.revision, "request_id":binding.request_id()}),
    )
}

#[derive(Debug, Eq, PartialEq, serde::Serialize)]
struct ManagedWorktree {
    root: PathBuf,
    repository: String,
    device: u64,
    inode: u64,
}

fn managed_worktree(
    checkout: &Path,
    program: &ProgramDefinition,
    case: &CaseRecord,
) -> Result<ManagedWorktree, String> {
    let git = |args: &[&str]| {
        let mut command = Command::new("git");
        command
            .current_dir(checkout)
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_COMMON_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_CONFIG")
            .env_remove("GIT_CONFIG_COUNT")
            .env_remove("GIT_CONFIG_PARAMETERS");
        crate::agents::run_with_output_limit(&mut command, None, TIMEOUT, 4096).map_err(|_| UNKNOWN)
    };
    let top = git(&["rev-parse", "--show-toplevel"])?;
    let root = Path::new(top.trim_end_matches('\n'))
        .canonicalize()
        .map_err(|_| UNKNOWN)?;
    let urls = git(&["config", "--local", "--get-all", "remote.origin.url"])?;
    let mut urls = urls.lines();
    let origin = urls.next().ok_or(UNKNOWN)?;
    if urls.next().is_some() {
        return Err(AMBIGUOUS.into());
    }
    let repository = [
        "https://github.com/",
        "git@github.com:",
        "ssh://git@github.com/",
    ]
    .into_iter()
    .find_map(|prefix| origin.strip_prefix(prefix))
    .ok_or(UNKNOWN)?;
    let repository = repository.strip_suffix(".git").unwrap_or(repository);
    let metadata = fs::metadata(&root).map_err(|_| UNKNOWN)?;
    let repositories = program.repositories();
    let plan_repositories = program
        .scope()
        .plan
        .change(&case.ticket)
        .map(|change| change.repositories());
    if !checkout.starts_with(&root)
        || !metadata.is_dir()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || !repositories
            .iter()
            .any(|allowed| allowed.eq_ignore_ascii_case(repository))
        || plan_repositories.is_some_and(|allowed| {
            !allowed
                .iter()
                .any(|allowed| allowed.eq_ignore_ascii_case(repository))
        })
    {
        return Err(format!(
            "{CONFLICT}: checkout is outside the registered case repository"
        ));
    }
    Ok(ManagedWorktree {
        root,
        repository: repository.to_ascii_lowercase(),
        device: metadata.dev(),
        inode: metadata.ino(),
    })
}

fn verify_handoff(program: &ProgramDefinition, case: &CaseRecord) -> Result<(), String> {
    use crate::plan::{
        handoff,
        rules::{Fsl, PackDirs, Rules},
    };
    let plan = &program.scope().plan;
    let exact_start = |operation: &handoff::Operation| {
        operation.subject.is_change()
            && operation.change == case.ticket
            && operation.operation == "start_build"
    };
    let operations = plan
        .handoffs
        .path(&case.ticket)
        .into_iter()
        .flat_map(handoff::ForwardPath::all_operations)
        .filter(|operation| exact_start(operation))
        .collect::<std::collections::BTreeSet<_>>();
    let mut operations = operations.into_iter();
    let Some(operation) = operations.next() else {
        if plan
            .handoffs
            .uses
            .iter()
            .any(|usage| exact_start(&usage.operation))
        {
            return Err(CONFLICT.into());
        }
        return Ok(());
    };
    if operations.next().is_some() || operation.from != "Assigned" || operation.to != "Building" {
        return Err(CONFLICT.into());
    }
    let dirs = PackDirs {
        change_pack: std::env::var_os("IX_BOARD_PLAN_CHANGE_PACK").map(PathBuf::from),
        batch_pack: None,
        landing_pack: None,
        fsl: PathBuf::from("fsl"),
    };
    let rules = Rules::load(&dirs, Box::new(Fsl(dirs.fsl.clone()))).map_err(|_| UNKNOWN)?;
    handoff::check(plan, &rules, operation, crate::work_scope::now_ms())
        .map_err(|hold| format!("{CONFLICT}: {hold}"))
}

fn commit_key(prefix: &str, case: &CaseRecord) -> String {
    format!(
        "{prefix}board:build-start:v1:{}:{}",
        case.case_id, case.revision
    )
}

fn read_commit(
    case: &CaseRecord,
    binding: &BuildStartBinding,
) -> Result<Option<BuildStartCommit>, String> {
    let (prefix, mut connection) = crate::halt::connect().map_err(|_| UNKNOWN)?;
    let encoded: Option<String> = redis::cmd("GET")
        .arg(commit_key(&prefix, case))
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    encoded
        .map(|encoded| {
            let commit: BuildStartCommit = serde_json::from_str(&encoded).map_err(|_| UNKNOWN)?;
            if &commit.binding != binding {
                return Err(CONFLICT.into());
            }
            Ok(commit)
        })
        .transpose()
}

fn commit_fence(
    program: &ProgramDefinition,
    case: &CaseRecord,
    assignment: &epochs::AssignmentRevision,
    commit: &BuildStartCommit,
    check_authority: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let (prefix, mut connection) = crate::halt::connect().map_err(|_| UNKNOWN)?;
    let scope_versions = epochs::scope_versions_key(&prefix);
    let program_key = format!("{prefix}program:{}", program.name());
    let key = commit_key(&prefix, case);
    redis::cmd("WATCH")
        .arg(&[
            format!("{prefix}lane:scope"),
            scope_versions.clone(),
            program_key.clone(),
            format!("{prefix}agents"),
            key.clone(),
        ])
        .exec(&mut connection)
        .map_err(|_| UNKNOWN)?;
    check_authority()?;
    let revision: Option<u64> = redis::cmd("HGET")
        .arg(&program_key)
        .arg("revision")
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    let (scope, tickets) = epochs::read_scope_version(&mut connection, &scope_versions, &case.lane)
        .map_err(|_| UNKNOWN)?;
    if revision != Some(program.revision())
        || !assignment.matches_scope_version(scope.as_deref(), tickets.as_deref())
    {
        return Err(CONFLICT.into());
    }
    let payload = serde_json::to_string(commit).map_err(|_| UNKNOWN)?;
    let prior: Option<String> = redis::cmd("GET")
        .arg(&key)
        .query(&mut connection)
        .map_err(|_| UNKNOWN)?;
    if prior.as_ref().is_some_and(|prior| prior != &payload) {
        return Err(CONFLICT.into());
    }
    // The exact case revision is locked in the caller's SQLite transaction.
    // The assignment-fenced publication is replayable if the local projection
    // has not committed yet.
    let mut transaction = redis::pipe();
    transaction.atomic();
    if prior.is_some() {
        transaction.cmd("GET").arg(&key).ignore();
    } else {
        transaction.cmd("SET").arg(&key).arg(payload).ignore();
    }
    transaction
        .query::<Option<()>>(&mut connection)
        .map_err(|_| UNKNOWN)?
        .ok_or_else(|| CONFLICT.into())
}

#[cfg(all(test, feature = "declared-lead-policy"))]
pub(crate) fn private_test_provider<'a>(
    executable: &Path,
    worktree: &'a Path,
    lane: &str,
    ticket: &str,
) -> Result<
    (
        crate::fleet::ledger::declared_cases::adopt::BuildProvider,
        impl FnOnce() -> Result<String, String> + use<'a>,
        impl Fn(&str) -> Result<crate::fleet::contract::ixbuild::RequestObservation, String> + use<>,
    ),
    String,
> {
    let settings =
        toml::toml! { [managed_build] executable = (executable.to_str().ok_or(UNKNOWN)?) };
    let tool = std::rc::Rc::new(BuildTool::configured(Some(&toml::Value::Table(settings)))?);
    let reader = tool.clone();
    let provider = tool.provider("titan")?;
    let workload = std::env::current_exe().map_err(|_| UNKNOWN)?;
    let args = StartArgs {
        target: Target {
            program: "AIDLC".into(),
            lane: lane.into(),
        },
        ticket: ticket.into(),
        case_id: String::new(),
        class: "point".into(),
        command: vec![
            workload.to_str().ok_or(UNKNOWN)?.to_owned(),
            "--exact".into(),
            "fleet::ledger::declared_cases::adopt::build_start::tests::private_provider_workload"
                .into(),
            "--ignored".into(),
        ],
    };
    Ok((
        provider,
        move || tool.submit(worktree, &args),
        move |request: &str| reader.request(request),
    ))
}
