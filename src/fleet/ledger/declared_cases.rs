// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Owner-protected per-ticket lifecycle cases adjacent to the fleet ledger.

pub(crate) mod adopt;
mod first_writer;
pub(crate) mod original;
mod protected_effect;
mod recover_reader;

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
};

use ix_trace_rs::implements;
use relay_work_wire::{Binding, ScopeRefKind, Snapshot};
use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use crate::{
    fleet::{FleetConfig, assign::AssignReport, ledger::resolve_path},
    lead::{
        declared_policy::{Facts, Policy},
        epochs::AssignmentRevision,
        native,
    },
    plan::assign::AssignmentTransition,
};

const SCHEMA: i64 = 3;
const MAX_CASE_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CaseRecord {
    schema: u8,
    pub(crate) case_id: String,
    pub(crate) program: String,
    pub(crate) ticket: String,
    pub(crate) lane: String,
    pub(crate) scope_revision: String,
    pub(crate) scope_set_at_ms: i64,
    pub(crate) assignment_epoch_ms: i64,
    pub(crate) binding: Binding,
    pub(crate) revision: u64,
    pub(crate) state: String,
    pub(crate) dependencies: Vec<String>,
    pub(crate) facts: Facts,
    pub(crate) triggers: Facts,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) verified_merge: Option<adopt::VerifiedMerge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) verified_close: Option<adopt::VerifiedClose>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) build_start: Option<adopt::BuildStartBinding>,
    pub(crate) transition: CaseTransition,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CaseTransition {
    pub(crate) operation: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) actor: String,
    pub(crate) evidence: Vec<String>,
    pub(crate) at_ms: i64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Projection {
    pub(crate) cases: Vec<CaseRecord>,
    pub(crate) missing_tickets: Vec<String>,
}

pub(crate) struct CaseStore {
    connection: Connection,
}

impl CaseStore {
    #[implements("FR-057-AC-25")]
    pub(crate) fn lane_case_absent(&self, program: &str, lane: &str) -> Result<bool, &'static str> {
        lane_case_absent(&self.connection, program, lane)
    }

    #[implements("FR-057-AC-25")]
    pub(crate) fn with_lane_case_absent<T>(
        &mut self,
        program: &str,
        lane: &str,
        commit: impl FnOnce() -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        let fence = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "protected case publication fence unavailable")?;
        if !lane_case_absent(&fence, program, lane)? {
            return Err("protected lane case appeared before Stop commit");
        }
        // The read-only transaction holds the case writer lock through the other authority's commit.
        commit()
    }

    pub(crate) fn for_fleet(config: &FleetConfig) -> Result<Self, String> {
        let path = case_path(config)?;
        Self::open(&path, true)
    }

    pub(crate) fn reader_for_fleet(config: &FleetConfig) -> Result<Option<Self>, String> {
        let path = case_path(config)?;
        if !path.exists() {
            return Ok(None);
        }
        Self::open(&path, false).map(Some)
    }

    /// Open an existing protected case source without creating a replacement ledger.
    pub(crate) fn existing_writer_for_fleet(config: &FleetConfig) -> Result<Self, String> {
        Self::open_with_write_access(&case_path(config)?, false, true)
    }

    /// Hold the assignment-bound case cut until the scoped refusal is recorded.
    #[implements("FR-057-AC-26")]
    pub(crate) fn with_stop_refusal_projection<T>(
        &mut self,
        policy: &Policy,
        program: &str,
        work: &Snapshot,
        assignment: &AssignmentRevision,
        record: impl FnOnce(Projection) -> Result<T, &'static str>,
    ) -> Result<T, &'static str> {
        let fence = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "protected case revision fence unavailable")?;
        let projection = Self::project_binding_on(
            &fence,
            policy,
            program,
            &work.binding.address,
            work,
            assignment,
            &work.binding,
        )?;
        record(projection)
    }

    fn open(path: &Path, create: bool) -> Result<Self, String> {
        Self::open_with_write_access(path, create, create)
    }

    fn open_with_write_access(path: &Path, create: bool, write: bool) -> Result<Self, String> {
        let parent = path.parent().ok_or("declared case path has no parent")?;
        if create && !parent.exists() {
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                let mut builder = fs::DirBuilder::new();
                builder.recursive(false).mode(0o700);
                builder
                    .create(parent)
                    .map_err(|_| "declared case directory could not be created")?;
            }
            #[cfg(not(unix))]
            fs::create_dir(parent).map_err(|_| "declared case directory could not be created")?;
        }
        let parent_metadata =
            fs::symlink_metadata(parent).map_err(|_| "declared case directory unavailable")?;
        if !parent_metadata.is_dir() || !owner_only_directory(&parent_metadata) {
            return Err("declared case directory is not owner-protected".into());
        }
        if create && !path.exists() {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(path) {
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => return Err("declared case database could not be created".into()),
            }
        }
        let metadata =
            fs::symlink_metadata(path).map_err(|_| "declared case database unavailable")?;
        if !metadata.is_file() || !owner_only_file(&metadata) {
            return Err("declared case database is not an owner-protected regular file".into());
        }
        let flags = if write {
            OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW
        };
        let connection = Connection::open_with_flags(path, flags)
            .map_err(|_| "declared case database could not be opened")?;
        connection
            .busy_timeout(std::time::Duration::from_millis(500))
            .map_err(|_| "declared case database timeout unavailable")?;
        let found: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|_| "declared case database version unavailable")?;
        if found == 0 && create {
            let tx = connection
                .unchecked_transaction()
                .map_err(|_| "declared case database initialization failed")?;
            tx.execute_batch(
                "CREATE TABLE declared_case_current(
                    program TEXT NOT NULL,
                    ticket TEXT NOT NULL,
                    case_id TEXT NOT NULL,
                    lane TEXT NOT NULL,
                    assignment_epoch_ms INTEGER NOT NULL,
                    revision INTEGER NOT NULL,
                    payload TEXT NOT NULL,
                    PRIMARY KEY(program,ticket));
                 CREATE TABLE declared_case_event(
                    case_id TEXT NOT NULL,
                    revision INTEGER NOT NULL,
                    payload TEXT NOT NULL,
                    PRIMARY KEY(case_id,revision));
                 CREATE TRIGGER declared_case_event_no_update
                    BEFORE UPDATE ON declared_case_event
                    BEGIN SELECT RAISE(ABORT,'declared case history is append-only'); END;
                 CREATE TRIGGER declared_case_event_no_delete
                    BEFORE DELETE ON declared_case_event
                    BEGIN SELECT RAISE(ABORT,'declared case history is append-only'); END;",
            )
            .map_err(|_| "declared case database initialization failed")?;
            original::initialize(&tx).map_err(|_| "original case schema initialization failed")?;
            protected_effect::initialize(&tx).map_err(|_| "M31 schema initialization failed")?;
            tx.pragma_update(None, "user_version", SCHEMA)
                .map_err(|_| "declared case database initialization failed")?;
            tx.commit()
                .map_err(|_| "declared case database initialization failed")?;
        } else if found == 1 && write {
            let tx = connection
                .unchecked_transaction()
                .map_err(|_| "original case migration unavailable")?;
            original::initialize(&tx).map_err(|_| "original case migration failed")?;
            protected_effect::initialize(&tx).map_err(|_| "M31 schema migration failed")?;
            tx.pragma_update(None, "user_version", SCHEMA)
                .map_err(|_| "original case migration version failed")?;
            tx.commit()
                .map_err(|_| "original case migration commit failed")?;
        } else if found == 2 && write {
            let tx = connection
                .unchecked_transaction()
                .map_err(|_| "M31 migration unavailable")?;
            protected_effect::initialize(&tx).map_err(|_| "M31 migration failed")?;
            tx.pragma_update(None, "user_version", SCHEMA)
                .map_err(|_| "M31 migration version failed")?;
            tx.commit().map_err(|_| "M31 migration commit failed")?;
        } else if found != SCHEMA && !([1, 2].contains(&found) && !write) {
            return Err("declared case database has an unsupported version".into());
        }
        Ok(Self { connection })
    }

    /// Write one case for every exact assignment transition in the committed plan receipt.
    ///
    /// All ticket rows are committed atomically. A retry of the same assignment is idempotent;
    /// a new assignment never replaces unresolved case authority.
    pub(crate) fn record_assignment(
        &mut self,
        policy: &Policy,
        program: &str,
        report: &AssignReport,
        transitions: &[AssignmentTransition],
        work: &Snapshot,
        sample: &native::Evidence,
        assignment: &AssignmentRevision,
        now_ms: i64,
        program_revision: u64,
    ) -> Result<Vec<CaseRecord>, &'static str> {
        validate_assignment(
            policy,
            program,
            report,
            transitions,
            work,
            sample,
            assignment,
            now_ms,
        )?;
        let mut records = Vec::with_capacity(transitions.len());
        for transition in transitions {
            let epoch = assignment
                .tickets
                .get(&transition.ticket.to_ascii_uppercase())
                .copied()
                .ok_or("assignment epoch omits a ticket")?;
            if policy
                .canonical_transition(&transition.from, "assign", &transition.to)
                .is_none()
            {
                return Err("plan assignment is outside the pinned canonical lifecycle");
            }
            if transition.lifecycle != policy.lifecycle_id() {
                return Err("plan assignment uses another lifecycle authority");
            }
            let case_id = case_id(
                program,
                &transition.ticket,
                &report.lane,
                epoch,
                &work.binding,
            )?;
            records.push(CaseRecord {
                schema: 1,
                case_id,
                program: program.to_owned(),
                ticket: transition.ticket.to_ascii_uppercase(),
                lane: report.lane.clone(),
                scope_revision: assignment.revision.clone(),
                scope_set_at_ms: report.scope_set_at_ms,
                assignment_epoch_ms: epoch,
                binding: work.binding.clone(),
                revision: 1,
                state: transition.to.clone(),
                dependencies: transition.dependencies.clone(),
                facts: BTreeMap::new(),
                triggers: BTreeMap::new(),
                verified_merge: None,
                verified_close: None,
                build_start: None,
                transition: CaseTransition {
                    operation: "assign".to_owned(),
                    from: transition.from.clone(),
                    to: transition.to.clone(),
                    actor: transition.actor.clone(),
                    evidence: vec![format!(
                        "plan_revision:{};relay_assignment_ms:{};scope_revision:{}",
                        transition.plan_revision, report.sent_at_ms, assignment.revision
                    )],
                    at_ms: now_ms,
                },
            });
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| "declared case transaction unavailable")?;
        if let Some(fence) = sample.case_journal_fence()? {
            let originals = first_writer::publish(&tx, &records, |prefix, conn| {
                fence.watch(conn, prefix, program_revision)
            })?;
            for original in &originals {
                first_writer::project(&tx, original)?;
            }
            tx.commit()
                .map_err(|_| "declared case transaction commit failed")?;
            return Ok(originals);
        }
        for record in &records {
            let payload =
                serde_json::to_string(record).map_err(|_| "declared case serialization failed")?;
            if payload.len() > MAX_CASE_BYTES {
                return Err("declared case exceeds its storage bound");
            }
            let existing: Option<String> = tx
                .query_row(
                    "SELECT payload FROM declared_case_current WHERE program=?1 AND ticket=?2",
                    params![record.program, record.ticket],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|_| "declared case readback failed")?;
            if let Some(existing) = existing {
                let prior: CaseRecord = serde_json::from_str(&existing)
                    .map_err(|_| "declared case row is malformed")?;
                if prior != *record {
                    return Err("an existing case authority conflicts with this assignment");
                }
                continue;
            }
            tx.execute(
                "INSERT INTO declared_case_current(program,ticket,case_id,lane,
                    assignment_epoch_ms,revision,payload) VALUES(?1,?2,?3,?4,?5,1,?6)",
                params![
                    record.program,
                    record.ticket,
                    record.case_id,
                    record.lane,
                    record.assignment_epoch_ms,
                    payload
                ],
            )
            .map_err(|_| "declared case write failed")?;
            tx.execute(
                "INSERT INTO declared_case_event(case_id,revision,payload) VALUES(?1,1,?2)",
                params![record.case_id, payload],
            )
            .map_err(|_| "declared case history write failed")?;
        }
        tx.commit()
            .map_err(|_| "declared case transaction commit failed")?;
        Ok(records)
    }

    /// Read cases only when their assignment, per-ticket epoch, lane, and native binding still
    /// exactly match the complete current source.
    pub(crate) fn project(
        &self,
        policy: &Policy,
        program: &str,
        lane: &str,
        work: &Snapshot,
        sample: &native::Evidence,
        assignment: &AssignmentRevision,
        now_ms: i64,
    ) -> Result<Projection, &'static str> {
        if !sample.matches(work, now_ms) || sample.unavailable().is_some() {
            return Err("verified native binding unavailable for declared cases");
        }
        if sample.case_journal_fence()?.is_some() {
            self.recover_first_writers(program, assignment)?;
        }
        self.project_binding(policy, program, lane, work, assignment, &work.binding)
    }

    /// Read the original case revisions for the accepted build continuation only.
    #[ix_trace_rs::implements("FR-058-AC-5")]
    pub(crate) fn project_accepted_build(
        &self,
        policy: &Policy,
        program: &str,
        work: &Snapshot,
        assignment: &AssignmentRevision,
        former: &crate::lead::codex_wake::FencedRecipient,
    ) -> Result<Projection, &'static str> {
        if crate::agents::lead_eval::child_dispatch_enabled(program, &work.binding)
            .map_err(|_| "native child role is unavailable")?
        {
            self.recover_first_writers(program, assignment)?;
        }
        self.project_binding(
            policy,
            program,
            &work.binding.address,
            work,
            assignment,
            former.binding(),
        )
    }

    fn recover_first_writers(
        &self,
        program: &str,
        assignment: &AssignmentRevision,
    ) -> Result<(), &'static str> {
        let tickets = assignment.tickets.keys().cloned().collect::<Vec<_>>();
        first_writer::repair(&self.connection, program, &tickets)
    }

    fn project_binding(
        &self,
        policy: &Policy,
        program: &str,
        lane: &str,
        work: &Snapshot,
        assignment: &AssignmentRevision,
        binding: &Binding,
    ) -> Result<Projection, &'static str> {
        Self::project_binding_on(
            &self.connection,
            policy,
            program,
            lane,
            work,
            assignment,
            binding,
        )
    }

    fn project_binding_on(
        connection: &Connection,
        policy: &Policy,
        program: &str,
        lane: &str,
        work: &Snapshot,
        assignment: &AssignmentRevision,
        binding: &Binding,
    ) -> Result<Projection, &'static str> {
        let scope = work.scope.as_ref().ok_or("missing current assignment")?;
        if !work.binding.address.eq_ignore_ascii_case(lane)
            || assignment.set_at_ms != scope.set_at_ms
            || assignment.tickets.len() != scope.refs.len()
        {
            return Err("declared case assignment does not match the current lane");
        }
        let mut projection = Projection::default();
        for reference in &scope.refs {
            if reference.kind != ScopeRefKind::Ticket {
                return Err("declared cases require explicit ticket scope");
            }
            let ticket = reference.id.to_ascii_uppercase();
            let payload: Option<String> = connection
                .query_row(
                    "SELECT payload FROM declared_case_current WHERE program=?1 AND ticket=?2",
                    params![program, ticket],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|_| "declared case read failed")?;
            let Some(payload) = payload else {
                projection.missing_tickets.push(ticket);
                continue;
            };
            if payload.len() > MAX_CASE_BYTES {
                return Err("declared case exceeds its read bound");
            }
            let record: CaseRecord =
                serde_json::from_str(&payload).map_err(|_| "declared case row is malformed")?;
            let epoch = assignment
                .tickets
                .get(&ticket)
                .copied()
                .ok_or("current assignment epoch omits a ticket")?;
            if record.schema != 1
                || !policy.case_states().any(|state| state == record.state)
                || record.program != program
                || record.ticket != ticket
                || !record.lane.eq_ignore_ascii_case(lane)
                || record.scope_set_at_ms != scope.set_at_ms
                || record.scope_revision != assignment.revision
                || record.assignment_epoch_ms != epoch
                || &record.binding != binding
                || record.revision == 0
                || record.case_id.is_empty()
                || record
                    .dependencies
                    .iter()
                    .any(|dependency| !crate::work_scope::is_ticket_identifier(dependency))
                || record.dependencies.iter().collect::<BTreeSet<_>>().len()
                    != record.dependencies.len()
            {
                return Err("declared case does not join the exact current assignment");
            }
            let event_payload: Option<String> = connection
                .query_row(
                    "SELECT payload FROM declared_case_event WHERE case_id=?1 AND revision=?2",
                    params![
                        record.case_id,
                        i64::try_from(record.revision)
                            .map_err(|_| "declared case revision exceeds its bound")?
                    ],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|_| "declared case history read failed")?;
            if event_payload.as_deref() != Some(payload.as_str()) {
                return Err("declared case history does not match its current revision");
            }
            projection.cases.push(record);
        }
        Ok(projection)
    }
}

fn lane_case_absent(
    connection: &Connection,
    program: &str,
    lane: &str,
) -> Result<bool, &'static str> {
    let exists: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM declared_case_current
            WHERE program=?1 AND lane=?2 COLLATE NOCASE)",
            params![program, lane],
            |row| row.get(0),
        )
        .map_err(|_| "protected lane case source unavailable")?;
    Ok(!exists)
}

fn case_path(config: &FleetConfig) -> Result<PathBuf, String> {
    let fleet_path = resolve_path(config).map_err(|_| "fleet ledger path unavailable")?;
    let parent = fleet_path
        .parent()
        .ok_or("fleet ledger path has no parent")?;
    Ok(parent
        .join(".ix-board-declared-cases")
        .join("cases.sqlite3"))
}

fn validate_assignment(
    policy: &Policy,
    program: &str,
    report: &AssignReport,
    transitions: &[AssignmentTransition],
    work: &Snapshot,
    sample: &native::Evidence,
    assignment: &AssignmentRevision,
    now_ms: i64,
) -> Result<(), &'static str> {
    let scope = work
        .scope
        .as_ref()
        .ok_or("missing post-commit lane assignment")?;
    let assigned: Vec<_> = report
        .tickets
        .iter()
        .map(|ticket| ticket.to_ascii_uppercase())
        .collect();
    let actual: Vec<_> = scope
        .refs
        .iter()
        .map(|reference| {
            (reference.kind == ScopeRefKind::Ticket)
                .then(|| reference.id.to_ascii_uppercase())
                .ok_or("committed assignment contains a non-ticket scope reference")
        })
        .collect::<Result<_, _>>()?;
    let transition_tickets: Vec<_> = transitions
        .iter()
        .map(|transition| transition.ticket.to_ascii_uppercase())
        .collect();
    if program.trim().is_empty()
        || !report.defects.is_empty()
        || report.scope_set_at_ms <= 0
        || report.sent_at_ms != report.scope_set_at_ms
        || scope.set_at_ms != report.scope_set_at_ms
        || assignment.set_at_ms != scope.set_at_ms
        || assigned != actual
        || transition_tickets != assigned
        || assignment.tickets.len() != assigned.len()
        || assignment.revision.is_empty()
        || assignment.revision.len() > 128
        || assignment.revision.chars().any(char::is_control)
        || work.version != relay_work_wire::SNAPSHOT_VERSION
        || !work.binding.address.eq_ignore_ascii_case(&report.lane)
        || work.binding.session.trim().is_empty()
        || work.binding.pane.trim().is_empty()
        || work.binding.process_id == 0
        || work.observed_at_ms <= 0
        || !(-250..=10_000).contains(&now_ms.saturating_sub(work.observed_at_ms))
        || !sample.matches(work, now_ms)
        || sample.unavailable().is_some()
    {
        return Err("post-commit plan, relay, scope epoch, or native binding evidence conflicts");
    }
    for transition in transitions {
        if transition.lifecycle != policy.lifecycle_id()
            || policy
                .canonical_transition(&transition.from, "assign", &transition.to)
                .is_none()
        {
            return Err("assignment plan receipt is outside the pinned canonical lifecycle");
        }
    }
    Ok(())
}

fn case_id(
    program: &str,
    ticket: &str,
    lane: &str,
    epoch_ms: i64,
    binding: &Binding,
) -> Result<String, &'static str> {
    use sha2::{Digest, Sha256};
    let identity = serde_json::to_vec(&(program, ticket, lane, epoch_ms, binding))
        .map_err(|_| "declared case identity serialization failed")?;
    let digest = Sha256::digest(identity);
    let mut encoded = String::with_capacity(digest.len() * 2);
    use std::fmt::Write;
    for byte in digest {
        let _ = write!(encoded, "{byte:02x}");
    }
    Ok(format!("case-v1-{encoded}"))
}

#[cfg(unix)]
fn owner_only_file(metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.uid() == rustix::process::geteuid().as_raw() && metadata.mode() & 0o077 == 0
}

#[cfg(not(unix))]
fn owner_only_file(_: &fs::Metadata) -> bool {
    false
}

#[cfg(unix)]
fn owner_only_directory(metadata: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    metadata.uid() == rustix::process::geteuid().as_raw() && metadata.mode() & 0o077 == 0
}

#[cfg(not(unix))]
fn owner_only_directory(_: &fs::Metadata) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    #[ix_trace_rs::trace("FR-057-AC-25")]
    fn a_case_published_after_the_absence_read_vetoes_the_empty_lane_stop() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let path = directory.path().join("cases.sqlite3");
        let mut reader = CaseStore::open(&path, true).unwrap();
        let writer = CaseStore::open(&path, true).unwrap();
        let lane = "test:workspace:lead";
        assert!(reader.lane_case_absent("TST", lane).unwrap());
        writer
            .connection
            .execute(
                "INSERT INTO declared_case_current VALUES (?1, 'TST-1', 'case', ?2, 1, 1, '{}')",
                params!["TST", lane],
            )
            .unwrap();
        let mut invoked = false;
        assert_eq!(
            reader.with_lane_case_absent("TST", lane, || {
                invoked = true;
                Ok(())
            }),
            Err("protected lane case appeared before Stop commit")
        );
        assert!(!invoked);
        assert!(
            reader
                .with_lane_case_absent("TST", "test:workspace:unrelated", || Ok(()))
                .is_ok()
        );
    }

    #[cfg(unix)]
    #[test]
    fn owner_only_case_store_initializes_an_isolated_sqlite_ledger() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap();
        let path = directory.path().join("fleet-ledger.declared-cases.sqlite3");
        let store = CaseStore::open(&path, true).unwrap();
        let version: i64 = store
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA);
        drop(store);
        let mut reopened = CaseStore::open(&path, true).unwrap();
        let tx = reopened
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        assert_eq!(
            tx.query_row("SELECT COUNT(*) FROM declared_case_current", [], |row| row
                .get::<_, i64>(
                0
            ))
            .unwrap(),
            0
        );
    }
}
