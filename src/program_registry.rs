// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The programs: one relay program document per program, shared by every host, holds its scope,
//! repositories, lanes, Linear team, roles and enforcement (FR-019, FR-055). Every tool reads a
//! program from here, and every program command writes it with a revision check.

use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;

use crate::factory::stream::EventBatch;
pub mod lifecycle;
use crate::program_review::ProgramScope;
use crate::program_store::{BrokenRecord, ProgramRecord, ProgramStore, StoreError};

/// How many times a program edit re-reads and retries after another writer changed it.
const EDIT_ATTEMPTS: u32 = 8;

/// Failures reading, selecting or writing a program.
#[derive(Debug, ThisError)]
pub enum RegistryError {
    /// The ix-board configuration file cannot be read.
    #[error("ix-board configuration: {0}")]
    Settings(String),
    /// The relay cannot be read or written.
    #[error("programs live in the relay, which cannot be used: {0}")]
    Store(String),
    /// No program of that name, compared exactly.
    #[error("{}", missing_message(program, registered, similar.as_deref()))]
    Missing {
        /// Requested program name.
        program: String,
        /// Every program.
        registered: Vec<String>,
        /// A program whose name differs from the requested one only in case.
        similar: Option<String>,
    },
    /// A refused selection or edit.
    #[error("program {program}: {message}")]
    Entry {
        /// Program name, or `*` when none is chosen.
        program: String,
        /// What is wrong.
        message: String,
    },
    /// No program lists the caller or uses its Herdr workspace.
    #[error(
        "no program lists the caller or uses Herdr workspace {workspace:?}; pass --program (programs: {})",
        listed(registered)
    )]
    NoProgram {
        /// The caller's Herdr workspace.
        workspace: String,
        /// Every program.
        registered: Vec<String>,
    },
    /// The session has no identity (not a placed lead, or a lead with no verified address), so
    /// it has no default program.
    #[error(
        "this session {reason}, so it has no default program; pass --program P (programs: {})",
        listed(registered)
    )]
    NoIdentity {
        /// Why the session has no identity.
        reason: &'static str,
        /// Every program.
        registered: Vec<String>,
    },
    /// The program document does not match the program schema.
    #[error("program {program}: {message}")]
    Invalid {
        /// Program name.
        program: String,
        /// Why the document is refused.
        message: String,
    },
    /// A tool needs a program field the program does not set.
    #[error("program {program} must set `{field}` for {tool}; set it with `ix-board program set`")]
    MissingField {
        /// Program name.
        program: String,
        /// Missing field.
        field: &'static str,
        /// The tool that needs it.
        tool: &'static str,
    },
}

fn missing_message(program: &str, registered: &[String], similar: Option<&str>) -> String {
    match similar {
        Some(similar) => format!(
            "no program {program}; did you mean {similar}? Program names are case-sensitive"
        ),
        None => format!(
            "program {program:?} does not exist (programs: {}); create it with `ix-board program \
             create`",
            listed(registered)
        ),
    }
}

impl From<StoreError> for RegistryError {
    fn from(error: StoreError) -> Self {
        Self::Store(error.to_string())
    }
}

/// One loaded program: its document, validated, and the revision it was read at.
#[derive(Clone, Debug)]
pub struct ProgramDefinition {
    revision: u64,
    scope: ProgramScope,
}

impl ProgramDefinition {
    /// Wraps an already validated program read at `revision`.
    #[must_use]
    pub fn new(revision: u64, scope: ProgramScope) -> Self {
        Self { revision, scope }
    }

    /// Program name.
    pub fn name(&self) -> &str {
        &self.scope.program
    }

    /// The document revision this definition was read at.
    #[must_use]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether the coordinator guard blocks turns and spends reminders for this program.
    pub fn enforce(&self) -> bool {
        self.scope.enforce
    }

    /// The program document.
    pub fn scope(&self) -> &ProgramScope {
        &self.scope
    }

    fn missing(&self, field: &'static str, tool: &'static str) -> RegistryError {
        RegistryError::MissingField {
            program: self.name().to_owned(),
            field,
            tool,
        }
    }

    /// The program's Linear team key; `tool` names the reader in the error.
    ///
    /// # Errors
    ///
    /// The program does not set `linear_team`.
    #[implements("FR-019-AC-7")]
    pub fn linear_team(&self, tool: &'static str) -> Result<&str, RegistryError> {
        self.scope
            .linear_team
            .as_deref()
            .ok_or_else(|| self.missing("linear_team", tool))
    }

    /// The coordinator address; `tool` names the reader in the error.
    ///
    /// # Errors
    ///
    /// The program does not set `coordinator`.
    #[implements("FR-019-AC-7")]
    pub fn coordinator(&self, tool: &'static str) -> Result<&str, RegistryError> {
        self.scope
            .coordinator
            .as_deref()
            .ok_or_else(|| self.missing("coordinator", tool))
    }

    /// The `kind:id` keys of the program scope's initiative and project references, in order.
    #[implements("FR-019-AC-7", "FR-055-AC-3")]
    pub fn scope_selectors(&self) -> Vec<String> {
        self.scope
            .work_scope()
            .refs
            .iter()
            .filter(|r| r.kind != crate::work_scope::ScopeRefKind::Ticket)
            .map(crate::work_scope::ScopeRef::key)
            .collect()
    }

    /// GitHub `owner/name` repositories, in document order.
    #[implements("FR-019-AC-7")]
    pub fn repositories(&self) -> Vec<String> {
        self.scope.repos.iter().map(|r| r.name.clone()).collect()
    }

    /// Worker lane addresses, in document order.
    #[implements("FR-019-AC-7")]
    pub fn lane_addresses(&self) -> Vec<String> {
        self.scope.lanes.iter().map(|l| l.address.clone()).collect()
    }

    /// The Herdr workspace of the program's sessions.
    #[implements("FR-019-AC-7")]
    pub fn herdr_workspace(&self) -> &str {
        self.scope.workspace()
    }

    /// The distinct role addresses (coordinator, orchestrator, planner), in that order.
    #[implements("FR-019-AC-7")]
    pub fn leads(&self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.scope
            .roles()
            .filter(|(_, address)| seen.insert(address.to_lowercase()))
            .map(|(_, address)| address.to_owned())
            .collect()
    }
}

/// Message for a configuration key that was replaced.
pub fn moved(key: &str, place: &str) -> String {
    format!("{key} was removed: {place}; see the Programs section of docs/program-review.md")
}

/// Refuses keys a configuration section may no longer carry, naming the place that replaced each.
///
/// # Errors
///
/// The first present retired key, as a [`moved`] message.
#[implements("FR-019-AC-8")]
pub fn refuse_moved<'a>(
    present: impl IntoIterator<Item = &'a str>,
    section: &str,
    retired: &[(&str, &str)],
) -> Result<(), String> {
    let present: BTreeSet<&str> = present.into_iter().collect();
    for (key, place) in retired {
        if present.contains(key) {
            return Err(moved(&format!("{section}{key}"), place));
        }
    }
    Ok(())
}

/// Refuses a configuration that still registers programs in `[programs.*]` or the older
/// `[coordinator.programs]`: programs live in the relay.
///
/// # Errors
///
/// Either table is present.
#[implements("FR-019-AC-8", "FR-054-AC-19", "FR-055-AC-10")]
pub fn refuse_program_tables(settings: Option<&toml::Value>) -> Result<(), String> {
    let coordinator = settings
        .and_then(|file| file.get("coordinator"))
        .and_then(|section| section.get("programs"))
        .is_some();
    let programs = settings.and_then(|file| file.get("programs")).is_some();
    if programs || coordinator {
        let table = if programs {
            "[programs.<P>]"
        } else {
            "[coordinator.programs.<P>]"
        };
        return Err(format!(
            "{table} was removed from the ix-board configuration: programs live in the relay now; \
             delete the table, list the programs with `ix-board program list` and recreate any \
             missing one with the program commands (docs/scope.md, \"Recreating a program\")"
        ));
    }
    Ok(())
}

/// Every program document, read once.
#[derive(Clone, Debug, Default)]
pub struct Programs {
    records: Vec<ProgramRecord>,
    broken: Vec<BrokenRecord>,
}

impl Programs {
    /// The given documents.
    #[must_use]
    pub fn new(records: Vec<ProgramRecord>) -> Self {
        Self {
            records,
            broken: Vec::new(),
        }
    }

    /// The given documents and records that do not decode.
    #[must_use]
    pub fn with_broken(records: Vec<ProgramRecord>, broken: Vec<BrokenRecord>) -> Self {
        Self { records, broken }
    }

    /// Documents for already built programs, each at revision 1.
    ///
    /// # Panics
    ///
    /// A program does not serialize.
    #[must_use]
    pub fn of(programs: impl IntoIterator<Item = ProgramScope>) -> Self {
        Self::new(
            programs
                .into_iter()
                .map(|program| ProgramRecord {
                    name: program.program.clone(),
                    revision: 1,
                    body: serde_json::to_value(&program).expect("a program serializes"),
                    updated_by: "test".to_owned(),
                    updated_at_ms: 0,
                })
                .collect(),
        )
    }

    /// Every document `store` holds.
    ///
    /// # Errors
    ///
    /// The store cannot be read.
    pub fn read(store: &mut dyn ProgramStore) -> Result<Self, RegistryError> {
        let listing = store.list()?;
        Ok(Self::with_broken(listing.records, listing.broken))
    }

    /// Every document the relay holds. A configuration that still registers programs is
    /// refused first, so no command reads programs from two places.
    ///
    /// # Errors
    ///
    /// The configuration cannot be read or registers programs, or the relay cannot be reached
    /// or read.
    pub fn load() -> Result<Self, RegistryError> {
        Self::load_within(RELAY_TIMEOUT)
    }

    /// [`Self::load`] with `timeout` bounding the relay connection and each read.
    ///
    /// # Errors
    ///
    /// As [`Self::load`].
    pub fn load_within(timeout: std::time::Duration) -> Result<Self, RegistryError> {
        Self::read(&mut connect_within(timeout)?)
    }

    /// Every program name, including records that do not decode, sorted.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .records
            .iter()
            .map(|r| r.name.clone())
            .chain(self.broken.iter().map(|b| b.name.clone()))
            .collect();
        names.sort();
        names
    }

    /// Records that do not decode.
    #[must_use]
    pub fn broken(&self) -> &[BrokenRecord] {
        &self.broken
    }

    /// A program whose name differs from `name` only in case.
    #[must_use]
    pub fn similar(&self, name: &str) -> Option<String> {
        self.names()
            .into_iter()
            .find(|other| other != name && other.eq_ignore_ascii_case(name))
    }

    /// The documents.
    #[must_use]
    pub fn records(&self) -> &[ProgramRecord] {
        &self.records
    }

    fn record(&self, name: &str) -> Option<&ProgramRecord> {
        self.records.iter().find(|record| record.name == name)
    }

    fn missing(&self, name: &str) -> RegistryError {
        RegistryError::Missing {
            program: name.to_owned(),
            registered: self.names(),
            similar: self.similar(name),
        }
    }
}

/// How long a program read may take to connect and to read.
const RELAY_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// The relay's program documents. A configuration that still registers programs is refused
/// first, so no command reads programs from two places.
///
/// # Errors
///
/// The configuration cannot be read or registers programs, or the relay cannot be reached.
pub fn connect_within(
    timeout: std::time::Duration,
) -> Result<crate::program_store::RelayStore, RegistryError> {
    crate::settings_value().map_err(|error| RegistryError::Settings(error.to_string()))?;
    Ok(crate::program_store::RelayStore::connect(timeout)?)
}

/// [`connect_within`] with the default timeout.
///
/// # Errors
///
/// As [`connect_within`].
pub fn connect() -> Result<crate::program_store::RelayStore, RegistryError> {
    connect_within(RELAY_TIMEOUT)
}

/// Validates one program document.
///
/// # Errors
///
/// The body does not match the program schema.
#[implements("FR-019-AC-1", "FR-055-AC-8")]
pub fn definition(record: &ProgramRecord) -> Result<ProgramDefinition, RegistryError> {
    ProgramScope::from_body(&record.name, &record.body)
        .map(|scope| ProgramDefinition::new(record.revision, scope))
        .map_err(|error| {
            let newer = record
                .body
                .get("version")
                .and_then(serde_json::Value::as_i64)
                .is_some_and(|version| version > crate::program_review::PROGRAM_SCHEMA_VERSION);
            let message = if newer {
                format!("{error}; program commands refused to write the stored document")
            } else {
                format!(
                    "{error}; program commands refused to write the stored document; inspect it \
                     with `ix-board program list --json` before any recovery"
                )
            };
            RegistryError::Invalid {
                program: record.name.clone(),
                message,
            }
        })
}

fn broken(record: &BrokenRecord) -> RegistryError {
    RegistryError::Invalid {
        program: record.name.clone(),
        message: format!(
            "the relay record does not decode: {}; to replace it, delete it with `ix-board \
             program delete {}` (no --revision) and recreate it with the program commands \
             (docs/scope.md, \"Recreating a program\")",
            record.error, record.name
        ),
    }
}

/// Resolves `program`, matched exactly, case included.
///
/// # Errors
///
/// No such program (naming one that differs only in case), or its document does not decode or
/// does not match the program schema.
#[implements("FR-019-AC-7", "FR-019-AC-8")]
pub fn resolve(programs: &Programs, program: &str) -> Result<ProgramDefinition, RegistryError> {
    if let Some(record) = programs.broken.iter().find(|b| b.name == program) {
        return Err(broken(record));
    }
    let record = programs
        .record(program)
        .ok_or_else(|| programs.missing(program))?;
    definition(record)
}

/// Reads one program from `store` by its exact name; no other document is read unless it is
/// missing, when the names are read to suggest one that differs only in case.
///
/// # Errors
///
/// As [`resolve`], or the store cannot be read.
#[implements("FR-019-AC-7")]
pub fn fetch(
    store: &mut dyn ProgramStore,
    program: &str,
) -> Result<ProgramDefinition, RegistryError> {
    match store.get(program) {
        Ok(Some(record)) => definition(&record),
        Ok(None) => Err(Programs::read(store)?.missing(program)),
        Err(StoreError::Broken(error)) => Err(broken(&BrokenRecord {
            name: program.to_owned(),
            error,
        })),
        Err(StoreError::InvalidName) => Err(RegistryError::Missing {
            program: program.to_owned(),
            registered: Programs::read(store)?.names(),
            similar: None,
        }),
        Err(error) => Err(error.into()),
    }
}

/// Resolves `program` from the relay.
///
/// # Errors
///
/// As [`fetch`], or the relay cannot be read.
pub fn resolve_configured(program: &str) -> Result<ProgramDefinition, RegistryError> {
    fetch(&mut connect()?, program)
}

/// A risk level a program's plan records for a change; `review merge-ready` prints the one that
/// sized the review.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RecordedRisk {
    /// The program.
    pub program: String,
    /// The change's ticket.
    pub ticket: String,
    /// The level, as the plan records it.
    pub level: String,
}

/// The risk level every program's plan records for a change whose ticket `named` accepts. A change
/// with no risk recorded, and a ticket no plan holds, give none. Every program is read: one that
/// does not decode or is not a valid program may hold the ticket, so it is an error.
///
/// # Errors
///
/// A program document does not decode or does not match the program schema.
#[implements("FR-081-AC-6")]
pub fn recorded_risks(
    programs: &Programs,
    named: impl Fn(&str) -> bool,
) -> Result<Vec<RecordedRisk>, RegistryError> {
    if let Some(record) = programs.broken.first() {
        return Err(broken(record));
    }
    let mut risks = Vec::new();
    for record in &programs.records {
        let program = definition(record)?;
        for change in &program.scope().plan.changes {
            let Some(risk) = change.radius.as_ref().and_then(|r| r.risk.as_ref()) else {
                continue;
            };
            if named(&change.ticket) {
                risks.push(RecordedRisk {
                    program: program.name().to_owned(),
                    ticket: change.ticket.clone(),
                    level: risk.level.clone(),
                });
            }
        }
    }
    Ok(risks)
}

impl From<RegistryError> for crate::Error {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::NoProgram { ref workspace, .. } => Self::NoProgram {
                workspace: workspace.clone(),
                message: error.to_string(),
            },
            // No identity means no workspace: the `no_program` JSON names an empty one.
            RegistryError::NoIdentity { .. } => Self::NoProgram {
                workspace: String::new(),
                message: error.to_string(),
            },
            other => Self::Program {
                message: other.to_string(),
            },
        }
    }
}

/// Which rule of the default-program selection picked the candidates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchRule {
    /// The program lists the caller in `lanes` or as a role.
    Role,
    /// The program's Herdr workspace is the caller's.
    Workspace,
}

/// The programs the selection rule picks for one caller.
#[derive(Clone, Debug)]
pub struct Candidates {
    /// The caller's `server:workspace:tab` address.
    pub address: String,
    /// The caller's Herdr workspace.
    pub workspace: String,
    /// The programs picked, in name order.
    pub chosen: Vec<String>,
    /// The rule that picked them; `None` when nothing matched.
    pub rule: Option<MatchRule>,
}

/// The programs the selection rule picks for the caller at `address`: those whose document
/// lists the caller in `lanes` or as `coordinator`, `orchestrator` or `planner`; when none does,
/// those whose `herdr_workspace` is the caller's workspace. Documents are read as raw JSON and
/// not validated, so another program's invalid document changes nothing.
#[must_use]
#[implements("FR-055-AC-9", "FR-055-AC-16", "FR-055-AC-20")]
pub fn candidates(programs: &Programs, address: &str) -> Candidates {
    let workspace = address.split(':').nth(1).unwrap_or_default().to_owned();
    let mut by_role = Vec::new();
    let mut by_workspace = Vec::new();
    for record in programs.records() {
        let identity = Identity::of(record);
        if identity
            .roles
            .iter()
            .any(|role| role.eq_ignore_ascii_case(address))
        {
            by_role.push(record.name.clone());
        } else if identity.workspace.eq_ignore_ascii_case(&workspace) {
            by_workspace.push(record.name.clone());
        }
    }
    let (chosen, rule) = if !by_role.is_empty() {
        (by_role, Some(MatchRule::Role))
    } else if !by_workspace.is_empty() {
        (by_workspace, Some(MatchRule::Workspace))
    } else {
        (Vec::new(), None)
    };
    Candidates {
        address: address.to_owned(),
        workspace,
        chosen,
        rule,
    }
}

/// Picks the program a command serves: `explicit` when given, else the one program
/// [`candidates`] picks for the caller at `caller_address` (FR-055).
///
/// # Errors
///
/// `explicit` does not resolve; the caller is unknown; several programs are picked (listed);
/// [`RegistryError::NoProgram`] when nothing is picked; or the chosen document is invalid.
#[implements("FR-055-AC-9", "FR-055-AC-16")]
pub fn select(
    programs: &Programs,
    explicit: Option<&str>,
    caller: Result<Caller, String>,
) -> Result<ProgramDefinition, RegistryError> {
    if let Some(program) = explicit {
        return resolve(programs, program);
    }
    let names = programs.names();
    let caller = caller.map_err(|reason| RegistryError::Entry {
        program: "*".to_owned(),
        message: format!(
            "pass --program: the caller is unknown ({reason}); programs: {}",
            listed(&names)
        ),
    })?;
    let address = match caller {
        Caller::Lead(address) => address,
        other => {
            return Err(RegistryError::NoIdentity {
                reason: other.no_identity().unwrap_or_default(),
                registered: names,
            });
        }
    };
    let found = candidates(programs, &address);
    match found.chosen.as_slice() {
        [name] => resolve(programs, name),
        [] if !programs.broken.is_empty() => Err(RegistryError::Entry {
            program: "*".to_owned(),
            message: format!(
                "no readable program lists the caller {address}, and these program records do not \
                 decode and may be the caller's: {}; pass --program, or delete each with \
                 `ix-board program delete P` (no --revision)",
                programs
                    .broken
                    .iter()
                    .map(|record| record.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }),
        [] => Err(RegistryError::NoProgram {
            workspace: found.workspace,
            registered: names,
        }),
        several => Err(RegistryError::Entry {
            program: "*".to_owned(),
            message: format!(
                "pass --program: {} programs {} the caller {address}: {}",
                several.len(),
                if found.rule == Some(MatchRule::Role) {
                    "list"
                } else {
                    "share the Herdr workspace of"
                },
                several.join(", ")
            ),
        }),
    }
}

fn listed(names: &[String]) -> String {
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join(", ")
    }
}

/// The fields of a program document the selection reads, read without validating the rest.
struct Identity {
    /// `herdr_workspace`, else `program`, else the document name.
    workspace: String,
    /// `lanes[].address` and the `coordinator`, `orchestrator` and `planner` addresses.
    roles: Vec<String>,
}

impl Identity {
    fn of(record: &ProgramRecord) -> Self {
        let field = |key: &str| {
            record
                .body
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let mut roles: Vec<String> = ["coordinator", "orchestrator", "planner"]
            .into_iter()
            .filter_map(field)
            .collect();
        roles.extend(lane_addresses(&record.body));
        Self {
            workspace: field("herdr_workspace")
                .or_else(|| field("program"))
                .unwrap_or_else(|| record.name.clone()),
            roles,
        }
    }
}

/// `lanes[].address` of a raw document body.
fn lane_addresses(body: &serde_json::Value) -> Vec<String> {
    body.get("lanes")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|lane| lane.get("address").and_then(serde_json::Value::as_str))
        .map(str::to_owned)
        .collect()
}

/// Who the calling session is, as `agent-msg whoami` reports it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Caller {
    /// A Herdr-placed lead at this `server:workspace:tab` address.
    Lead(String),
    /// A session that is not a placed lead (a cold `claude -p`, ssh or cron): no identity.
    NotALead,
    /// A lead whose address is null: it has no verified address, so no identity.
    Unverified,
}

impl Caller {
    /// Why the caller has no identity; `None` for a lead with a verified address.
    #[must_use]
    pub fn no_identity(&self) -> Option<&'static str> {
        match self {
            Self::Lead(_) => None,
            Self::NotALead => {
                Some("is not a Herdr-placed lead (`agent-msg whoami` reports {\"lead\":false})")
            }
            Self::Unverified => {
                Some("has no verified address (`agent-msg whoami` reports a null address)")
            }
        }
    }
}

/// The calling session, from `agent-msg whoami`.
///
/// # Errors
///
/// `agent-msg` fails, answers in neither documented shape, or names a lead whose address is
/// not a `server:workspace:tab` address.
#[implements("FR-055-AC-22")]
pub fn caller() -> Result<Caller, String> {
    match crate::relay_identity::current(std::time::Duration::from_secs(10))
        .map_err(|error| error.0)?
    {
        crate::relay_identity::Whoami::NotALead => Ok(Caller::NotALead),
        crate::relay_identity::Whoami::Lead(identity) => match identity.address {
            None => Ok(Caller::Unverified),
            Some(address) if crate::relay_address::is_valid(&address) => Ok(Caller::Lead(address)),
            Some(_) => Err("agent-msg whoami reports no server:workspace:tab address".to_owned()),
        },
    }
}

/// The verified `server:workspace:tab` address of the calling session.
///
/// # Errors
///
/// As [`caller`], or the session is not a placed lead.
pub fn caller_address() -> Result<String, String> {
    match caller()? {
        Caller::Lead(address) => Ok(address),
        other => Err(format!(
            "this session {}",
            other.no_identity().unwrap_or_default()
        )),
    }
}

/// [`select`] over the relay's programs and the calling session's address.
///
/// # Errors
///
/// As [`select`], or the relay cannot be read.
pub fn select_configured(explicit: Option<&str>) -> Result<ProgramDefinition, RegistryError> {
    let programs = Programs::load()?;
    let caller = if explicit.is_some() {
        Err(String::new())
    } else {
        caller()
    };
    select(&programs, explicit, caller)
}

/// The one program responsible for this lane's assignments and scope.
///
/// # Errors
///
/// Missing, ambiguous or invalid roster ownership.
#[implements("FR-055-AC-11", "FR-035-AC-17")]
pub fn assignment_program(
    programs: &Programs,
    lane: &str,
) -> Result<ProgramDefinition, RegistryError> {
    let mut matches = programs.records().iter().filter(|record| {
        lane_addresses(&record.body)
            .iter()
            .any(|address| address.eq_ignore_ascii_case(lane))
    });
    let Some(record) = matches.next() else {
        return Err(RegistryError::Entry {
            program: "*".into(),
            message: format!("lane {lane} is in no program roster"),
        });
    };
    if let Some(other) = matches.next() {
        return Err(RegistryError::Entry {
            program: record.name.clone(),
            message: format!(
                "lane {lane} also belongs to {}. Resolve the ambiguous roster before assigning",
                other.name
            ),
        });
    }
    definition(record)
}

/// Creates the program document for `scope`. An existing program is never replaced.
///
/// # Errors
///
/// The program exists, the document is invalid, or the store refuses.
#[implements("FR-055-AC-10", "FR-055-AC-8", "FR-055-AC-19")]
pub fn create(
    store: &mut dyn ProgramStore,
    scope: &ProgramScope,
    updated_by: &str,
) -> Result<ProgramDefinition, RegistryError> {
    let entry = |message: String| RegistryError::Entry {
        program: scope.program.clone(),
        message,
    };
    if scope.protected() {
        return Err(entry(
            "ordinary creation cannot import owner records".into(),
        ));
    }
    let body = scope.to_body().map_err(|error| entry(error.to_string()))?;
    let names = Programs::read(store)?.names();
    if names.contains(&scope.program) {
        return Err(entry(
            "already exists; change it with `program set`, `program lane`, `program repo` and \
             `scope set --program`, or delete it with `program delete`"
                .to_owned(),
        ));
    }
    if let Some(other) = names
        .iter()
        .find(|name| name.eq_ignore_ascii_case(&scope.program))
    {
        return Err(entry(format!(
            "program {other} exists; program names are case-sensitive and a name that differs \
             from another only in case is refused"
        )));
    }
    match store.put(&scope.program, None, &body, updated_by) {
        Ok(record) if !crate::plan::authority::program::published(scope, 0, &record) => Err(entry(
            "program creation readback differs from the validated document".into(),
        )),
        Ok(record) => Ok(ProgramDefinition::new(record.revision, scope.clone())),
        Err(StoreError::Exists) => Err(entry(
            "already exists; change it with the program commands".to_owned(),
        )),
        Err(error) => Err(entry(error.to_string())),
    }
}

/// Edits a program document: reads it, applies `change`, validates the result and writes it
/// with the read revision. When another writer changed it in between, the edit is read and
/// applied again, up to a few times. Returns the program as written.
///
/// # Errors
///
/// The program does not exist or is invalid, `change` refuses, the result is invalid, the
/// store refuses, or other writers kept changing it; nothing is then written.
#[implements("FR-055-AC-3", "FR-055-AC-17", "FR-055-AC-19")]
pub fn edit(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    mut change: impl FnMut(&mut ProgramScope) -> Result<(), String>,
) -> Result<ProgramDefinition, RegistryError> {
    edit_at(store, program, updated_by, |scope, _| change(scope))
}

/// [`edit`] for a change that needs the revision its write will reach, which is the one after the
/// revision it read.
///
/// # Errors
///
/// As [`edit`].
#[implements("FR-055-AC-3", "FR-055-AC-17", "FR-055-AC-19")]
pub fn edit_at(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    mut change: impl FnMut(&mut ProgramScope, u64) -> Result<(), String>,
) -> Result<ProgramDefinition, RegistryError> {
    edit_events(store, program, updated_by, |_, scope, revision| {
        change(scope, revision).map(|()| EventBatch::default())
    })
}

/// [`edit_at`] for a change that also gives the factory events it makes, which the relay appends
/// to the program's stream in the same atomic step as the document write. A write that meets
/// another writer is applied again to the program as it then is, and its events are made again
/// naming the revision they will reach; none of a refused attempt is kept.
///
/// # Errors
///
/// As [`edit`]; an event id the stream already holds refuses the whole step.
#[implements("FR-088-AC-20")]
pub fn edit_events(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    mut change: impl FnMut(&mut dyn ProgramStore, &mut ProgramScope, u64) -> Result<EventBatch, String>,
) -> Result<ProgramDefinition, RegistryError> {
    for attempt in 0..EDIT_ATTEMPTS {
        if attempt > 0 {
            std::thread::sleep(backoff(attempt));
        }
        if let Some(written) = try_edit(store, program, updated_by, &mut change)? {
            return Ok(written);
        }
    }
    Err(RegistryError::Entry {
        program: program.to_owned(),
        message: format!(
            "other writers changed the program {EDIT_ATTEMPTS} times while it was edited; \
             nothing was written, run the command again"
        ),
    })
}

/// One read, change and revision-checked write; `None` when another writer got in between.
fn try_edit(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    change: &mut impl FnMut(&mut dyn ProgramStore, &mut ProgramScope, u64) -> Result<EventBatch, String>,
) -> Result<Option<ProgramDefinition>, RegistryError> {
    let current = fetch(store, program)?;
    let name = current.name().to_owned();
    let entry = |message: String| RegistryError::Entry {
        program: name.clone(),
        message,
    };
    let mut scope = current.scope().clone();
    let events = change(store, &mut scope, current.revision() + 1).map_err(entry)?;
    lifecycle::ordinary_edit(store, &current, &scope).map_err(entry)?;
    let body = scope.to_body().map_err(|error| entry(error.to_string()))?;
    match store.put_with_events(&name, Some(current.revision()), &body, updated_by, &events) {
        Ok(record) => Ok(Some(ProgramDefinition::new(record.revision, scope))),
        Err(StoreError::RevisionMismatch { .. } | StoreError::StreamChanged) => Ok(None),
        Err(error @ StoreError::EventTaken { .. }) => Err(entry(format!("FE_CONFLICT: {error}"))),
        Err(error) => Err(entry(error.to_string())),
    }
}

/// How long an edit waits before its `attempt`th retry: 10 ms per attempt plus 0 to 19 ms drawn
/// at random, so writers that collided stop colliding.
#[implements("FR-055-AC-19")]
fn backoff(attempt: u32) -> std::time::Duration {
    use std::hash::{BuildHasher, Hasher};
    // A fresh `RandomState` is randomly keyed on every platform.
    let jitter = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish()
        % 20;
    std::time::Duration::from_millis(u64::from(10 * attempt) + jitter)
}

/// Deletes a program so it can be recreated. With `revision`, the document at that revision,
/// whether or not it matches the schema; without, only a record that does not decode at all,
/// which has no revision to check.
///
/// # Errors
///
/// The program does not exist (naming one that differs only in case); the document is at
/// another revision (named); a revision is given for a record that does not decode, or none
/// for one that does (each naming the right command); the record changed while it was
/// checked; or the store refuses. Nothing is then deleted.
#[implements("FR-055-AC-21")]
pub fn delete(
    store: &mut dyn ProgramStore,
    program: &str,
    revision: Option<u64>,
) -> Result<(), RegistryError> {
    let entry = |message: String| RegistryError::Entry {
        program: program.to_owned(),
        message,
    };
    // FR-055-AC-21 permits repair of a schema-invalid document by revision.
    // Inspect the pinned raw envelope so a schema error cannot mask custody.
    let result = match (store.get(program), revision) {
        (Ok(Some(record)), Some(expected)) => {
            if record.body.get("lifecycle").is_some()
                || record.body.get("originals").is_some()
                || record.body.get("owner_tip").is_some()
            {
                return Err(entry(
                    "retirement requires the original M03 custody disposition".into(),
                ));
            }
            if record.revision != expected {
                return Err(entry(format!(
                    "is at revision {}, not {expected}; nothing was deleted (read the revision with `ix-board program list`)",
                    record.revision
                )));
            }
            store.delete(program, expected)
        }
        (Ok(Some(_)), None) => Err(StoreError::Decodable),
        (Err(StoreError::Broken(_)), None) => store.delete_undecodable(program),
        (Err(StoreError::Broken(_)), Some(_)) => {
            return Err(entry(format!(
                "the relay record does not decode, so it has no revision; nothing was deleted; delete it with `ix-board program delete {program}` (no --revision)"
            )));
        }
        (Ok(None), _) => Ok(false),
        (Err(error), _) => Err(error),
    };
    match result {
        Ok(true) => Ok(()),
        Ok(false) | Err(StoreError::InvalidName) => Err(Programs::read(store)?.missing(program)),
        Err(StoreError::RevisionMismatch { current }) => match store.get(program) {
            Err(StoreError::Broken(_)) => Err(entry(format!(
                "the relay record does not decode, so it has no revision; nothing was deleted; \
                 delete it with `ix-board program delete {program}` (no --revision)"
            ))),
            _ => Err(entry(format!(
                "is at revision {current}, not {}; nothing was deleted (read the revision with \
                 `ix-board program list`)",
                revision.unwrap_or_default()
            ))),
        },
        Err(StoreError::Decodable) => {
            let current = store
                .get(program)?
                .map_or_else(|| "N".to_owned(), |record| record.revision.to_string());
            Err(entry(format!(
                "is a valid program document; nothing was deleted; a valid document is deleted \
                 only at its revision: `ix-board program delete {program} --revision {current}`"
            )))
        }
        Err(StoreError::Changed) => Err(entry(
            "the record changed while it was checked; nothing was deleted; read it again with \
             `ix-board program list`"
                .to_owned(),
        )),
        Err(error) => Err(error.into()),
    }
}

/// One roster lane and whether the relay registry holds it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RosterLane {
    /// Lane address.
    pub address: String,
    /// Tickets worked at once.
    pub slots: u32,
    /// Whether a session is registered at the address; absent when the registry is unreadable.
    pub registered: Option<bool>,
}

/// A program's lane roster compared with the relay registry (FR-019).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaneList {
    /// Program name.
    pub program: String,
    /// Herdr workspace whose registrations were compared.
    pub workspace: String,
    /// The roster in document order.
    pub lanes: Vec<RosterLane>,
    /// Registered sessions in the workspace that are neither a listed lane nor a role.
    pub unlisted: Vec<String>,
    /// Why the registry could not be compared, when it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registry_error: Option<String>,
}

/// Lists the program's lanes against the registered `server:workspace:tab` addresses, or against
/// no registry when `registered` is an error.
#[implements("FR-019-AC-9")]
pub fn lane_list(program: &ProgramDefinition, registered: Result<Vec<String>, String>) -> LaneList {
    let workspace = program.herdr_workspace().to_owned();
    let roles: BTreeSet<String> = program.leads().iter().map(|a| a.to_lowercase()).collect();
    let listed: BTreeSet<String> = program
        .lane_addresses()
        .iter()
        .map(|a| a.to_lowercase())
        .collect();
    let (registry, registry_error) = match registered {
        Ok(addresses) => (
            Some(
                addresses
                    .into_iter()
                    .map(|a| a.to_lowercase())
                    .collect::<BTreeSet<_>>(),
            ),
            None,
        ),
        Err(error) => (None, Some(error)),
    };
    let lanes = program
        .scope()
        .lanes
        .iter()
        .map(|lane| RosterLane {
            address: lane.address.clone(),
            slots: lane.slots.unwrap_or(1),
            registered: registry
                .as_ref()
                .map(|set| set.contains(&lane.address.to_lowercase())),
        })
        .collect();
    let unlisted = registry
        .iter()
        .flatten()
        .filter(|address| {
            address
                .split(':')
                .nth(1)
                .is_some_and(|found| found.eq_ignore_ascii_case(&workspace))
        })
        .filter(|address| !listed.contains(*address) && !roles.contains(*address))
        .cloned()
        .collect();
    LaneList {
        program: program.name().to_owned(),
        workspace,
        lanes,
        unlisted,
        registry_error,
    }
}

/// Reads the relay registry and lists the program's lanes against it. A registry that cannot be
/// read completely is reported in the list, not as a failure.
#[implements("FR-019-AC-9")]
pub fn registered_lane_list(program: &ProgramDefinition, timeout: std::time::Duration) -> LaneList {
    lane_list(program, registered_addresses(timeout))
}

/// Every verified `server:workspace:tab` address in the relay registry.
///
/// # Errors
///
/// The relay cannot be reached, or some registrations could not be read.
pub fn registered_addresses(timeout: std::time::Duration) -> Result<Vec<String>, String> {
    use relay_core::config::{CoreFlags, load_core};
    let settings = load_core(CoreFlags::default()).map_err(|error| error.to_string())?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, timeout)
        .map_err(|error| error.to_string())?
        .with_prefix(settings.prefix.value.clone());
    let agents = relay.agents().map_err(|error| error.to_string())?;
    if !agents.skipped.is_empty() {
        return Err(format!(
            "relay registry is incomplete: {} registrations could not be read",
            agents.skipped.len()
        ));
    }
    Ok(agents
        .registrations
        .iter()
        .filter_map(relay_core::Registration::full_address)
        .map(|address| address.to_string())
        .collect())
}

/// Adds `address` to the roster (`add` holds its slots), or removes it.
///
/// # Errors
///
/// The address is malformed, already listed (add) or not listed (remove), or the edit fails.
#[implements("FR-055-AC-10")]
pub fn edit_roster(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    address: &str,
    add: Option<Option<u32>>,
) -> Result<ProgramDefinition, RegistryError> {
    edit(store, program, updated_by, |scope| {
        let at = scope
            .lanes
            .iter()
            .position(|lane| lane.address.eq_ignore_ascii_case(address));
        match (add, at) {
            (Some(_), Some(_)) => return Err(format!("lane {address} is already listed")),
            (Some(slots), None) => scope.lanes.push(crate::program_review::LaneRef {
                address: address.to_owned(),
                binding: None,
                slots,
            }),
            (None, Some(index)) => {
                scope.lanes.remove(index);
            }
            (None, None) => return Err(format!("lane {address} is not listed")),
        }
        Ok(())
    })
}

/// Every lane any decodable program lists, lower case.
#[must_use]
#[implements("FR-035-AC-4")]
pub fn roster_lanes(programs: &Programs) -> BTreeSet<String> {
    programs
        .records()
        .iter()
        .filter_map(|record| ProgramScope::from_body(&record.name, &record.body).ok())
        .flat_map(|scope| {
            scope
                .lanes
                .into_iter()
                .map(|lane| lane.address.to_lowercase())
        })
        .collect()
}

/// Whether a program other than `program` lists `lane` on its roster, so removing the lane from
/// `program` must leave the lane's relay scope alone. A record that does not decode lists no
/// lane.
#[must_use]
#[implements("FR-055-AC-25")]
pub fn listed_elsewhere(programs: &Programs, program: &str, lane: &str) -> bool {
    programs
        .records()
        .iter()
        .filter(|record| record.name != program)
        .filter_map(|record| ProgramScope::from_body(&record.name, &record.body).ok())
        .any(|scope| {
            scope
                .lanes
                .iter()
                .any(|listed| listed.address.eq_ignore_ascii_case(lane))
        })
}

/// Role, identity and enforcement fields `program set` rewrites; `None` leaves a field as it is.
#[derive(Clone, Debug, Default)]
pub struct ProgramFields {
    /// Unbind the coordinator of an observation-only program.
    pub clear_coordinator: bool,
    /// Coordinator address server:workspace:tab.
    pub coordinator: Option<String>,
    /// Orchestrator address server:workspace:tab.
    pub orchestrator: Option<String>,
    /// Planner address server:workspace:tab.
    pub planner: Option<String>,
    /// Herdr workspace of the program's sessions.
    pub herdr_workspace: Option<String>,
    /// Linear team key of the program's tickets.
    pub linear_team: Option<String>,
    /// Linear project `problem report` files into.
    pub feedback_project: Option<String>,
    /// Whether the coordinator guard enforces.
    pub enforce: Option<bool>,
    /// How the program's lanes get work.
    pub assignment: Option<crate::program_review::AssignmentMode>,
}

/// Rewrites the given fields of a program and returns it as written.
///
/// # Errors
///
/// No field is given, an address is not `server:workspace:tab`, a value is empty, or the edit
/// fails.
#[implements("FR-055-AC-17", "FR-061-AC-6", "FR-068-AC-1", "FR-055-AC-24")]
pub fn set_fields(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    fields: ProgramFields,
) -> Result<ProgramDefinition, RegistryError> {
    let given = [
        ("coordinator", fields.coordinator, true),
        ("orchestrator", fields.orchestrator, true),
        ("planner", fields.planner, true),
        ("herdr_workspace", fields.herdr_workspace, false),
        ("linear_team", fields.linear_team, false),
        ("feedback_project", fields.feedback_project, false),
    ];
    let entry = |message: String| RegistryError::Entry {
        program: program.to_owned(),
        message,
    };
    let mut changes = Vec::new();
    for (key, value, address) in given {
        let Some(value) = value else { continue };
        if value.trim().is_empty() {
            return Err(entry(format!("{key} must not be empty")));
        }
        if address && !crate::relay_address::is_valid(&value) {
            return Err(entry(format!(
                "{key} {value:?} needs a server:workspace:tab address"
            )));
        }
        changes.push((key, value));
    }
    if changes.is_empty()
        && fields.enforce.is_none()
        && fields.assignment.is_none()
        && !fields.clear_coordinator
    {
        return Err(entry(
            "pass at least one of --coordinator, --clear-coordinator, --orchestrator, --planner, --workspace, \
             --linear-team, --feedback-project, --enforce, --assignment"
                .to_owned(),
        ));
    }
    edit(store, program, updated_by, |scope| {
        for (key, value) in &changes {
            let slot = match *key {
                "coordinator" => &mut scope.coordinator,
                "orchestrator" => &mut scope.orchestrator,
                "planner" => &mut scope.planner,
                "herdr_workspace" => &mut scope.herdr_workspace,
                "feedback_project" => &mut scope.feedback_project,
                _ => &mut scope.linear_team,
            };
            *slot = Some(value.clone());
        }
        if let Some(enforce) = fields.enforce {
            scope.enforce = enforce;
        }
        if let Some(assignment) = fields.assignment {
            scope.assignment = assignment;
        }
        if fields.clear_coordinator {
            if scope.enforce || changes.iter().any(|(key, _)| *key == "coordinator") {
                return Err(
                    "clear-coordinator requires enforcement off and no --coordinator".into(),
                );
            }
            scope.coordinator = None;
        }
        Ok(())
    })
}

/// Adds (`purpose` given) or removes (`None`) a repository of a program and returns it as
/// written.
///
/// # Errors
///
/// Adding a listed repository, removing one that is not listed, an invalid `owner/name` or
/// empty purpose, or the edit fails.
#[implements("FR-055-AC-18")]
pub fn edit_repos(
    store: &mut dyn ProgramStore,
    program: &str,
    updated_by: &str,
    name: &str,
    purpose: Option<String>,
) -> Result<ProgramDefinition, RegistryError> {
    edit(store, program, updated_by, |scope| {
        let at = scope
            .repos
            .iter()
            .position(|repo| repo.name.eq_ignore_ascii_case(name));
        match (&purpose, at) {
            (Some(_), Some(_)) => return Err(format!("repository {name} is already listed")),
            (Some(purpose), None) => scope.repos.push(crate::program_review::RepositoryRef {
                name: name.to_owned(),
                purpose: purpose.clone(),
            }),
            (None, Some(index)) => {
                scope.repos.remove(index);
            }
            (None, None) => return Err(format!("repository {name} is not listed")),
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_store::MemoryStore;
    use ix_trace_rs::trace;

    const SCOPE: &str = r#"{
  "version": 1,
  "program": "EXAMPLE",
  "enforce": true,
  "linear_team": "EX",
  "coordinator": "host-a:example:lead",
  "orchestrator": "host-a:example:orchestrator",
  "planner": "host-a:example:plan",
  "scope": {
    "set_by": "host-a:example:lead",
    "set_at_ms": 0,
    "refs": [{"kind": "project", "id": "p-1", "label": "Example project"}]
  },
  "repos": [{"name": "example-org/example-repo", "purpose": "example"}],
  "lanes": [
    {"address": "host-b:example:lane-1", "slots": 2},
    {"address": "host-c:example:lane-2"}
  ]
}"#;

    fn scope_of(text: &str) -> ProgramScope {
        serde_json::from_str(text).unwrap()
    }

    fn record(name: &str, body: serde_json::Value) -> ProgramRecord {
        ProgramRecord {
            name: name.to_owned(),
            revision: 1,
            body,
            updated_by: "test".to_owned(),
            updated_at_ms: 0,
        }
    }

    fn store() -> MemoryStore {
        let mut store = MemoryStore::default();
        create(&mut store, &scope_of(SCOPE), "host-a:example:lead").unwrap();
        store
    }

    fn reread(store: &mut MemoryStore) -> ProgramDefinition {
        resolve(&Programs::read(store).unwrap(), "EXAMPLE").unwrap()
    }

    fn example() -> ProgramDefinition {
        ProgramDefinition::new(1, scope_of(SCOPE))
    }

    #[test]
    #[trace("FR-019-AC-6", "FR-019-AC-7")]
    fn a_program_document_resolves_with_its_fields() {
        let programs = Programs::of([scope_of(SCOPE)]);
        let program = resolve(&programs, "EXAMPLE").unwrap();
        assert_eq!(program.name(), "EXAMPLE");
        assert_eq!(program.revision(), 1);
        assert!(program.enforce());
        assert_eq!(program.linear_team("retro").unwrap(), "EX");
        assert_eq!(program.coordinator("guard").unwrap(), "host-a:example:lead");
        assert_eq!(program.scope_selectors(), ["project:p-1"]);
        assert_eq!(program.repositories(), ["example-org/example-repo"]);
        assert_eq!(
            program.lane_addresses(),
            ["host-b:example:lane-1", "host-c:example:lane-2"]
        );
        assert_eq!(program.herdr_workspace(), "EXAMPLE");
        assert_eq!(
            program.leads(),
            [
                "host-a:example:lead",
                "host-a:example:orchestrator",
                "host-a:example:plan"
            ]
        );
        assert_eq!(program.scope().lanes[0].slots, Some(2));
    }

    #[test]
    #[trace("FR-019-AC-7")]
    fn a_missing_program_or_field_or_a_document_naming_another_program_is_refused() {
        let programs = Programs::of([scope_of(SCOPE)]);
        let error = resolve(&programs, "OTHER").unwrap_err();
        assert!(
            matches!(error, RegistryError::Missing { .. })
                && error.to_string().contains("EXAMPLE")
                && error.to_string().contains("program create"),
            "{error}"
        );
        let bare = Programs::of([ProgramScope::new("EXAMPLE")]);
        let error = resolve(&bare, "EXAMPLE")
            .unwrap()
            .linear_team("retro")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("linear_team")
                && error.contains("retro")
                && error.contains("program set"),
            "{error}"
        );
        let other = Programs::new(vec![record(
            "EXAMPLE",
            serde_json::json!({"version": 1, "program": "OTHER"}),
        )]);
        let error = resolve(&other, "EXAMPLE").unwrap_err();
        assert!(error.to_string().contains("names program"), "{error}");
    }

    #[test]
    #[trace("FR-019-AC-8", "FR-054-AC-19", "FR-055-AC-8")]
    fn a_configuration_with_program_tables_is_refused_with_the_relay_instruction() {
        for text in [
            "[programs.EXAMPLE]\nscope = \"/x.toml\"\n",
            "[coordinator.programs.EXAMPLE]\ncoordinator = \"host-a:example:lead\"\n",
        ] {
            let settings: toml::Value = toml::from_str(text).unwrap();
            let error = refuse_program_tables(Some(&settings)).unwrap_err();
            assert!(
                error.contains("programs live in the relay")
                    && error.contains("ix-board program list")
                    && error.contains("docs/scope.md"),
                "{error}"
            );
        }
        let fine: toml::Value = toml::from_str("[fleet]\nloop_stops = 3\n").unwrap();
        assert!(refuse_program_tables(Some(&fine)).is_ok());
        assert!(refuse_program_tables(None).is_ok());
    }

    #[test]
    #[trace("FR-019-AC-6")]
    fn program_fields_are_validated() {
        for bad in [
            r#"{"coordinator": "lead"}"#,
            r#"{"linear_team": " "}"#,
            r#"{"lanes": [{"address": "a:example:b", "slots": 0}]}"#,
            r#"{"lanes": [{"address": "a:example:b"}, {"address": "A:EXAMPLE:B"}]}"#,
            r#"{"coordinator": "a:example:b", "lanes": [{"address": "a:example:b"}]}"#,
            r#"{"minder": "a:example:b"}"#,
            r#"{"lanes": [{"address": "a:example:b", "owns": "x"}]}"#,
        ] {
            let mut body: serde_json::Value = serde_json::from_str(bad).unwrap();
            body["version"] = 1.into();
            body["program"] = "EXAMPLE".into();
            assert!(ProgramScope::from_body("EXAMPLE", &body).is_err(), "{bad}");
        }
    }

    #[test]
    #[trace("FR-054-AC-18")]
    fn guard_revision_ignores_projects_repos_and_descriptions_but_not_lanes() {
        let base = scope_of(SCOPE);
        let revision = base.guard_revision();
        let edited = SCOPE
            .replace("Example project", "Another project")
            .replace(r#""id": "p-1""#, r#""id": "p-2""#)
            .replace("example-org/example-repo", "example-org/other")
            .replace(r#""slots": 2"#, r#""slots": 3"#)
            .replace("/plans/example.md", "/plans/other.md");
        assert_eq!(scope_of(&edited).guard_revision(), revision);
        let recased = scope_of(&SCOPE.replace("host-b:example:lane-1", "HOST-B:example:lane-1"));
        assert_eq!(recased.guard_revision(), revision);
        let mut lane_added = base.clone();
        lane_added.lanes.push(crate::program_review::LaneRef {
            address: "host-c:example:lane-3".to_owned(),
            binding: None,
            slots: None,
        });
        assert_ne!(lane_added.guard_revision(), revision);
        let mut lane_removed = base.clone();
        lane_removed.lanes.pop();
        assert_ne!(lane_removed.guard_revision(), revision);
        let coordinator =
            scope_of(&SCOPE.replace("host-a:example:lead\"", "host-a:example:lead-2\""));
        assert_ne!(coordinator.guard_revision(), revision);
    }

    #[test]
    #[trace("FR-054-AC-20")]
    fn membership_revision_follows_team_projects_and_repos_only() {
        let base = scope_of(SCOPE);
        let revision = base.membership_revision();
        let edited = scope_of(
            &SCOPE
                .replace(r#""slots": 2"#, r#""slots": 3"#)
                .replace("host-a:example:plan", "host-a:example:plan-2"),
        );
        assert_eq!(edited.membership_revision(), revision);
        for (from, to) in [
            (r#""id": "p-1""#, r#""id": "p-2""#),
            ("example-org/example-repo", "example-org/other"),
            (r#""linear_team": "EX""#, r#""linear_team": "OTHER""#),
        ] {
            assert!(SCOPE.contains(from), "{from}");
            let changed = scope_of(&SCOPE.replace(from, to));
            assert_ne!(changed.membership_revision(), revision, "{from}");
            assert_eq!(changed.guard_revision(), base.guard_revision(), "{from}");
            assert_ne!(changed.report_revision(), base.report_revision(), "{from}");
        }
    }

    #[test]
    #[trace("FR-055-AC-8")]
    fn a_future_schema_is_refused_with_upgrade_advice_and_no_delete_suggestion() {
        let programs = Programs::new(vec![record(
            "EXAMPLE",
            serde_json::json!({"version": 2, "program": "EXAMPLE"}),
        )]);
        let error = resolve(&programs, "EXAMPLE").unwrap_err().to_string();
        for part in ["version 2", "upgrade ix-board", "document was not changed"] {
            assert!(error.contains(part), "{part}: {error}");
        }
        assert!(!error.contains("program delete"), "{error}");
    }

    #[test]
    #[trace("FR-055-AC-8", "FR-055-AC-19")]
    fn editing_a_future_schema_does_not_touch_the_stored_plan() {
        let mut store = MemoryStore::default();
        let body = serde_json::json!({
            "version": 2,
            "program": "EXAMPLE",
            "plan": {"batches": [{"name": "B1", "planning": {"requested_lanes": 2}}]}
        });
        store.put("EXAMPLE", None, &body, "test").unwrap();

        let error = edit(&mut store, "EXAMPLE", "test", |scope| {
            scope.enforce = true;
            Ok(())
        })
        .unwrap_err()
        .to_string();
        assert!(error.contains("upgrade ix-board"), "{error}");
        assert!(!error.contains("program delete"), "{error}");
        let stored = store.get("EXAMPLE").unwrap().unwrap();
        assert_eq!(stored.revision, 1);
        assert_eq!(stored.body, body);
    }

    #[test]
    #[trace("FR-055-AC-10", "FR-055-AC-19")]
    fn create_writes_a_new_document_and_never_replaces_one() {
        let mut store = store();
        let stored = reread(&mut store);
        assert_eq!(stored.revision(), 1);
        assert_eq!(
            stored.scope().to_body().unwrap(),
            scope_of(SCOPE).to_body().unwrap()
        );
        for name in ["EXAMPLE", "example"] {
            let error = create(&mut store, &ProgramScope::new(name), "x")
                .unwrap_err()
                .to_string();
            assert!(
                error.contains("already exists") || error.contains("program EXAMPLE exists"),
                "{error}"
            );
        }
        assert_eq!(reread(&mut store).revision(), 1, "nothing was replaced");
        let mut bad = ProgramScope::new("BAD");
        bad.coordinator = Some("not-an-address".to_owned());
        assert!(create(&mut store, &bad, "x").is_err());
        assert_eq!(Programs::read(&mut store).unwrap().names(), ["EXAMPLE"]);
    }

    #[test]
    #[trace("FR-068-AC-1")]
    fn program_set_stores_the_feedback_project_in_the_program_document() {
        let mut store = store();
        assert_eq!(reread(&mut store).scope().feedback_project, None);
        set_fields(
            &mut store,
            "EXAMPLE",
            "host-a:example:lead",
            ProgramFields {
                feedback_project: Some("Tool feedback".into()),
                ..ProgramFields::default()
            },
        )
        .unwrap();
        assert_eq!(
            reread(&mut store).scope().feedback_project.as_deref(),
            Some("Tool feedback")
        );
        let empty = ProgramFields {
            feedback_project: Some(" ".into()),
            ..ProgramFields::default()
        };
        assert!(set_fields(&mut store, "EXAMPLE", "x", empty).is_err());
    }

    #[test]
    #[trace("FR-055-AC-19")]
    fn an_edit_retries_on_a_revision_mismatch_and_gives_up_after_a_bound() {
        let mut store = store();
        store.conflicts = 2;
        let edited = set_fields(
            &mut store,
            "EXAMPLE",
            "host-a:example:lead",
            ProgramFields {
                planner: Some("host-a:example:plan-2".into()),
                ..ProgramFields::default()
            },
        )
        .unwrap();
        assert_eq!(edited.revision(), 4, "two concurrent writes, then this one");
        assert_eq!(
            reread(&mut store).scope().planner.as_deref(),
            Some("host-a:example:plan-2")
        );
        store.conflicts = 10;
        let error = edit_roster(
            &mut store,
            "EXAMPLE",
            "x",
            "host-d:example:lane-3",
            Some(None),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("other writers") && error.contains("nothing was written"),
            "{error}"
        );
        assert!(
            !reread(&mut store)
                .lane_addresses()
                .contains(&"host-d:example:lane-3".to_owned())
        );
    }

    #[test]
    #[trace("FR-019-AC-9")]
    fn lane_list_reports_registration_and_unlisted_sessions() {
        let list = lane_list(
            &example(),
            Ok(vec![
                "host-b:example:lane-1".to_owned(),
                "host-b:EXAMPLE:lane-9".to_owned(),
                "host-a:example:lead".to_owned(),
                "host-a:other:lane-1".to_owned(),
            ]),
        );
        assert_eq!(list.workspace, "EXAMPLE");
        assert_eq!(list.unlisted, ["host-b:example:lane-9"]);
        assert_eq!(list.lanes[0].registered, Some(true));
        assert_eq!(list.lanes[0].slots, 2);
        assert_eq!(list.lanes[1].registered, Some(false));
        let unread = lane_list(&example(), Err("relay down".into()));
        assert_eq!(unread.lanes.len(), 2);
        assert_eq!(unread.lanes[1].registered, None);
        assert_eq!(unread.registry_error.as_deref(), Some("relay down"));
    }

    fn with_other() -> Programs {
        let mut other = ProgramScope::new("OTHER");
        other.herdr_workspace = Some("example".to_owned());
        other.coordinator = Some("host-z:example:other-lead".to_owned());
        Programs::of([scope_of(SCOPE), other])
    }

    #[test]
    #[trace("FR-055-AC-9")]
    fn a_role_or_lane_listing_wins_over_a_shared_workspace_and_several_are_refused() {
        let mut programs = with_other();
        programs.records[0].body["herdr_workspace"] = "example".into();
        for caller in [
            "host-b:example:lane-1",
            "HOST-A:example:plan",
            "host-a:example:orchestrator",
        ] {
            let found = select(&programs, None, Ok(Caller::Lead(caller.into()))).unwrap();
            assert_eq!(found.name(), "EXAMPLE", "{caller}");
        }
        let found = select(
            &programs,
            None,
            Ok(Caller::Lead("host-z:example:other-lead".into())),
        )
        .unwrap();
        assert_eq!(found.name(), "OTHER");
        let error =
            select(&programs, None, Ok(Caller::Lead("host-q:example:x".into()))).unwrap_err();
        let text = error.to_string();
        assert!(
            text.contains("--program") && text.contains("EXAMPLE") && text.contains("OTHER"),
            "{text}"
        );
        assert!(matches!(
            crate::Error::from(error),
            crate::Error::Program { .. }
        ));
        let mine = candidates(&programs, "host-q:example:x");
        assert_eq!(mine.chosen, ["EXAMPLE", "OTHER"]);
        assert_eq!(mine.rule, Some(MatchRule::Workspace));
        let error = select(&programs, None, Err("no relay".into()))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("no relay") && error.contains("EXAMPLE"),
            "{error}"
        );
        assert!(select(&programs, Some("EXAMPLE"), Err(String::new())).is_ok());
    }

    #[test]
    #[trace("FR-055-AC-16")]
    fn only_the_chosen_program_is_validated_and_no_program_is_its_own_error() {
        let mut programs = Programs::of([scope_of(SCOPE)]);
        programs.records.push(record(
            "OLD",
            serde_json::json!({"program": "OLD", "herdr_workspace": "old", "owns": "x"}),
        ));
        let found = select(&programs, None, Ok(Caller::Lead("host-q:EXAMPLE:x".into()))).unwrap();
        assert_eq!(
            found.name(),
            "EXAMPLE",
            "another program's invalid document does not matter"
        );
        let error = select(&programs, None, Ok(Caller::Lead("host-q:old:x".into()))).unwrap_err();
        assert!(
            matches!(error, RegistryError::Invalid { ref program, .. } if program == "OLD"),
            "the chosen program's own document is validated: {error}"
        );
        assert!(matches!(
            crate::Error::from(error),
            crate::Error::Program { .. }
        ));
        let error =
            select(&programs, None, Ok(Caller::Lead("host-q:nowhere:x".into()))).unwrap_err();
        let RegistryError::NoProgram {
            ref workspace,
            ref registered,
        } = error
        else {
            panic!("{error}")
        };
        assert_eq!(workspace, "nowhere");
        assert_eq!(registered.len(), 2);
        assert!(matches!(
            crate::Error::from(error),
            crate::Error::NoProgram { ref workspace, .. } if workspace == "nowhere"
        ));
    }

    #[test]
    #[trace("FR-055-AC-11", "FR-035-AC-17")]
    fn the_orchestrator_comes_from_the_program_listing_the_lane() {
        let mut programs = with_other();
        programs.records.push(record(
            "BROKEN",
            serde_json::json!({"version": 9, "lanes": [{"address": "host-x:b:lane"}]}),
        ));
        assert_eq!(
            assignment_program(&programs, "HOST-B:example:lane-1")
                .unwrap()
                .scope()
                .orchestrator
                .as_deref(),
            Some("host-a:example:orchestrator")
        );
        assert!(assignment_program(&programs, "host-q:example:x").is_err());
        assert!(assignment_program(&programs, "host-x:b:lane").is_err());
        programs.records[1].body["lanes"] =
            serde_json::json!([{"address":"host-b:example:lane-1"}]);
        assert!(assignment_program(&programs, "HOST-B:example:lane-1").is_err());
    }

    #[test]
    #[trace("FR-055-AC-10")]
    fn roster_edits_rewrite_the_program() {
        let mut store = store();
        edit_roster(
            &mut store,
            "EXAMPLE",
            "x",
            "host-d:example:lane-3",
            Some(None),
        )
        .unwrap();
        assert_eq!(reread(&mut store).lane_addresses().len(), 3);
        assert!(
            edit_roster(
                &mut store,
                "EXAMPLE",
                "x",
                "HOST-D:example:lane-3",
                Some(None)
            )
            .is_err()
        );
        edit_roster(&mut store, "EXAMPLE", "x", "host-b:example:lane-1", None).unwrap();
        let program = reread(&mut store);
        assert_eq!(
            program.lane_addresses(),
            ["host-c:example:lane-2", "host-d:example:lane-3"]
        );
        assert_eq!(program.scope_selectors(), ["project:p-1"]);
        assert!(edit_roster(&mut store, "EXAMPLE", "x", "host-b:example:lane-1", None).is_err());
    }

    #[test]
    #[trace("FR-055-AC-17")]
    fn program_set_rewrites_only_the_given_fields() {
        let mut store = store();
        let fields = ProgramFields {
            orchestrator: Some("host-a:example:orch-2".into()),
            herdr_workspace: Some("example-2".into()),
            enforce: Some(false),
            ..ProgramFields::default()
        };
        set_fields(&mut store, "EXAMPLE", "x", fields).unwrap();
        let program = reread(&mut store);
        let scope = program.scope();
        assert_eq!(scope.orchestrator.as_deref(), Some("host-a:example:orch-2"));
        assert_eq!(program.herdr_workspace(), "example-2");
        assert!(!program.enforce());
        assert_eq!(scope.coordinator.as_deref(), Some("host-a:example:lead"));
        assert_eq!(scope.linear_team.as_deref(), Some("EX"));
        assert_eq!(program.lane_addresses().len(), 2);
        assert_eq!(program.scope_selectors(), ["project:p-1"]);
        assert!(set_fields(&mut store, "EXAMPLE", "x", ProgramFields::default()).is_err());
        let bad = ProgramFields {
            planner: Some("not-an-address".into()),
            ..ProgramFields::default()
        };
        assert!(set_fields(&mut store, "EXAMPLE", "x", bad).is_err());
        assert_eq!(
            reread(&mut store).scope().planner.as_deref(),
            Some("host-a:example:plan")
        );
        let on = ProgramFields {
            enforce: Some(true),
            ..ProgramFields::default()
        };
        assert!(
            set_fields(&mut store, "EXAMPLE", "x", on)
                .unwrap()
                .enforce()
        );
    }

    #[test]
    #[trace("FR-055-AC-25", "FR-035-AC-4")]
    fn a_lane_listed_by_another_program_keeps_its_scope_on_removal() {
        let other = serde_json::json!({
            "version": 1,
            "program": "OTHER",
            "lanes": [{"address": "HOST-B:example:lane-1"}]
        });
        let programs = Programs::new(vec![
            record("EXAMPLE", serde_json::to_value(scope_of(SCOPE)).unwrap()),
            record("OTHER", other),
            record("BROKEN", serde_json::json!({"lanes": "not a list"})),
        ]);
        assert!(listed_elsewhere(
            &programs,
            "EXAMPLE",
            "host-b:example:lane-1"
        ));
        assert!(!listed_elsewhere(
            &programs,
            "EXAMPLE",
            "host-c:example:lane-2"
        ));
        assert!(listed_elsewhere(
            &programs,
            "OTHER",
            "host-b:example:lane-1"
        ));
        assert!(!listed_elsewhere(
            &programs,
            "EXAMPLE",
            "host-d:example:none"
        ));
        assert_eq!(
            roster_lanes(&programs),
            BTreeSet::from([
                "host-b:example:lane-1".to_owned(),
                "host-c:example:lane-2".to_owned(),
            ])
        );
    }

    #[test]
    #[trace("FR-055-AC-24")]
    fn program_set_changes_the_assignment_mode_alone() {
        use crate::program_review::AssignmentMode;
        let mut store = store();
        assert_eq!(
            reread(&mut store).scope().assignment,
            AssignmentMode::ReadyQueue
        );
        let blocks = ProgramFields {
            assignment: Some(AssignmentMode::Blocks),
            ..ProgramFields::default()
        };
        let edited = set_fields(&mut store, "EXAMPLE", "x", blocks).unwrap();
        assert_eq!(edited.scope().assignment, AssignmentMode::Blocks);
        let program = reread(&mut store);
        assert_eq!(program.scope().assignment, AssignmentMode::Blocks);
        assert_eq!(program.scope().linear_team.as_deref(), Some("EX"));
        let back = ProgramFields {
            assignment: Some(AssignmentMode::ReadyQueue),
            ..ProgramFields::default()
        };
        set_fields(&mut store, "EXAMPLE", "x", back).unwrap();
        assert_eq!(
            reread(&mut store).scope().assignment,
            AssignmentMode::ReadyQueue
        );
    }

    #[test]
    #[trace("FR-055-AC-18")]
    fn repo_edits_rewrite_the_repos_list() {
        let mut store = store();
        edit_repos(
            &mut store,
            "EXAMPLE",
            "x",
            "example-org/second",
            Some("docs".into()),
        )
        .unwrap();
        let program = reread(&mut store);
        assert_eq!(
            program.repositories(),
            ["example-org/example-repo", "example-org/second"]
        );
        assert_eq!(program.scope().repos[1].purpose, "docs");
        assert!(
            edit_repos(
                &mut store,
                "EXAMPLE",
                "x",
                "EXAMPLE-ORG/second",
                Some("x".into())
            )
            .is_err()
        );
        assert!(edit_repos(&mut store, "EXAMPLE", "x", "no-slash", Some("x".into())).is_err());
        assert!(
            edit_repos(
                &mut store,
                "EXAMPLE",
                "x",
                "example-org/third",
                Some(" ".into())
            )
            .is_err()
        );
        edit_repos(&mut store, "EXAMPLE", "x", "example-org/example-repo", None).unwrap();
        assert_eq!(reread(&mut store).repositories(), ["example-org/second"]);
        assert!(edit_repos(&mut store, "EXAMPLE", "x", "example-org/example-repo", None).is_err());
    }

    #[test]
    #[trace("FR-019-AC-7", "FR-054-AC-19", "FR-055-AC-8", "FR-055-AC-10")]
    fn names_are_case_sensitive_and_a_case_variant_is_suggested_and_refused() {
        let mut store = store();
        // Two documents that differ only in case, as a race of two creates could leave them.
        let mut upper = scope_of(SCOPE);
        upper.program = "Example".to_owned();
        upper.linear_team = Some("UP".to_owned());
        store
            .put("Example", None, &upper.to_body().unwrap(), "x")
            .unwrap();
        let programs = Programs::read(&mut store).unwrap();
        assert_eq!(
            resolve(&programs, "EXAMPLE")
                .unwrap()
                .scope()
                .linear_team
                .as_deref(),
            Some("EX")
        );
        assert_eq!(
            resolve(&programs, "Example")
                .unwrap()
                .scope()
                .linear_team
                .as_deref(),
            Some("UP")
        );
        let missing = resolve(&programs, "example").unwrap_err().to_string();
        assert!(
            missing.contains("no program example; did you mean EXAMPLE?"),
            "{missing}"
        );
        let fetched = fetch(&mut store, "example").unwrap_err().to_string();
        assert!(fetched.contains("did you mean"), "{fetched}");
        // Each document stays reachable and editable by its exact name.
        set_fields(
            &mut store,
            "Example",
            "x",
            ProgramFields {
                linear_team: Some("UP2".to_owned()),
                ..ProgramFields::default()
            },
        )
        .unwrap();
        assert_eq!(
            fetch(&mut store, "EXAMPLE")
                .unwrap()
                .scope()
                .linear_team
                .as_deref(),
            Some("EX")
        );
        // A new name that differs from an existing one only in case is refused.
        let mut lower = scope_of(SCOPE);
        lower.program = "example".to_owned();
        let refused = create(&mut store, &lower, "x").unwrap_err().to_string();
        assert!(
            refused.contains("program EXAMPLE exists; program names are case-sensitive"),
            "{refused}"
        );
        assert_eq!(Programs::read(&mut store).unwrap().names().len(), 2);
    }

    #[test]
    #[trace("FR-055-AC-16", "FR-055-AC-20", "FR-055-AC-22")]
    fn a_record_that_does_not_decode_is_isolated_from_the_other_programs() {
        let mut store = store();
        store.insert_broken("ZZZ", "bad revision");
        let programs = Programs::read(&mut store).unwrap();
        assert_eq!(programs.names(), ["EXAMPLE", "ZZZ"]);
        assert!(resolve(&programs, "EXAMPLE").is_ok());
        edit_roster(
            &mut store,
            "EXAMPLE",
            "x",
            "host-d:example:lane-3",
            Some(None),
        )
        .unwrap();
        let broken = resolve(&programs, "ZZZ").unwrap_err().to_string();
        assert!(broken.contains("does not decode"), "{broken}");
        let fetched = fetch(&mut store, "ZZZ").unwrap_err().to_string();
        assert!(fetched.contains("does not decode"), "{fetched}");
        // A caller no readable program lists may own the broken record: exit 3, never "none".
        let chosen = select(
            &programs,
            None,
            Ok(Caller::Lead("host-q:other:lane".to_owned())),
        )
        .unwrap_err();
        assert!(
            matches!(&chosen, RegistryError::Entry { message, .. } if message.contains("ZZZ")),
            "{chosen}"
        );
        // A session that is not a placed lead has no default program: no_program, exit 2.
        let not_a_lead = select(&programs, None, Ok(Caller::NotALead)).unwrap_err();
        assert!(
            not_a_lead.to_string().contains("not a Herdr-placed lead")
                && not_a_lead.to_string().contains("pass --program P"),
            "{not_a_lead}"
        );
        assert!(matches!(
            crate::Error::from(not_a_lead),
            crate::Error::NoProgram { ref workspace, .. } if workspace.is_empty()
        ));
        assert!(select(&programs, Some("EXAMPLE"), Ok(Caller::NotALead)).is_ok());
        // A lead with a null address has no verified address: the same no_program, its reason.
        let unverified = select(&programs, None, Ok(Caller::Unverified)).unwrap_err();
        assert!(
            unverified.to_string().contains("has no verified address")
                && unverified.to_string().contains("pass --program P"),
            "{unverified}"
        );
        assert!(matches!(
            crate::Error::from(unverified),
            crate::Error::NoProgram { ref workspace, .. } if workspace.is_empty()
        ));
        // The caller's own program is still chosen.
        let own = select(
            &programs,
            None,
            Ok(Caller::Lead("host-b:example:lane-1".to_owned())),
        )
        .unwrap();
        assert_eq!(own.name(), "EXAMPLE");
        assert!(
            fetched.contains("`ix-board program delete ZZZ` (no --revision)"),
            "{fetched}"
        );
    }

    #[test]
    #[trace("FR-055-AC-21")]
    fn program_lookup_failure_never_dispatches_a_delete() {
        let mut db = store();
        for revision in [Some(1), None] {
            db.fail_next_get = true;
            assert!(
                delete(&mut db, "EXAMPLE", revision)
                    .unwrap_err()
                    .to_string()
                    .contains("lookup unavailable")
            );
            assert_eq!(db.delete_calls, 0);
            assert_eq!(fetch(&mut db, "EXAMPLE").unwrap().revision(), 1);
        }
        db.put(
            "EXAMPLE",
            Some(1),
            &serde_json::json!({"version":0,"lifecycle":{}}),
            "fixture",
        )
        .unwrap();
        assert!(delete(&mut db, "EXAMPLE", Some(2)).is_err());
        assert_eq!(db.delete_calls, 0);
    }

    #[test]
    #[trace("FR-055-AC-21")]
    fn delete_without_a_revision_removes_only_a_record_that_does_not_decode() {
        let mut store = store();
        store.insert_broken("ZZZ", "undecodable: field revision: bad");
        let valid = delete(&mut store, "EXAMPLE", None).unwrap_err().to_string();
        assert!(
            valid.contains("only at its revision: `ix-board program delete EXAMPLE --revision 1`"),
            "{valid}"
        );
        assert!(fetch(&mut store, "EXAMPLE").is_ok());
        delete(&mut store, "ZZZ", None).unwrap();
        assert_eq!(Programs::read(&mut store).unwrap().names(), ["EXAMPLE"]);
        let missing = delete(&mut store, "zzz", None).unwrap_err().to_string();
        assert!(missing.contains("does not exist"), "{missing}");
    }

    #[test]
    #[trace("FR-055-AC-21")]
    fn delete_removes_a_document_only_at_its_current_revision_valid_or_not() {
        let mut store = store();
        let mismatch = delete(&mut store, "EXAMPLE", Some(2))
            .unwrap_err()
            .to_string();
        assert!(
            mismatch.contains("is at revision 1, not 2; nothing was deleted"),
            "{mismatch}"
        );
        assert!(fetch(&mut store, "EXAMPLE").is_ok());
        let missing = delete(&mut store, "example", Some(1))
            .unwrap_err()
            .to_string();
        assert!(missing.contains("did you mean EXAMPLE"), "{missing}");
        delete(&mut store, "EXAMPLE", Some(1)).unwrap();
        assert!(Programs::read(&mut store).unwrap().names().is_empty());
        // A future-schema document stays intact until an explicit delete.
        store
            .put(
                "OLD",
                None,
                &serde_json::json!({"version": 2, "program": "OLD"}),
                "x",
            )
            .unwrap();
        let invalid = fetch(&mut store, "OLD").unwrap_err().to_string();
        assert!(invalid.contains("upgrade ix-board"), "{invalid}");
        assert!(!invalid.contains("program delete"), "{invalid}");
        delete(&mut store, "OLD", Some(1)).unwrap();
        create(&mut store, &ProgramScope::new("OLD"), "x").unwrap();
        assert_eq!(fetch(&mut store, "OLD").unwrap().revision(), 1);
    }

    #[test]
    #[trace("FR-055-AC-19")]
    fn retry_backoff_grows_and_varies() {
        let delays: BTreeSet<u128> = (0..50).map(|_| backoff(3).as_millis()).collect();
        assert!(
            delays.iter().all(|delay| (30..50).contains(delay)),
            "{delays:?}"
        );
        assert!(delays.len() > 1, "the jitter never varies: {delays:?}");
    }
}
