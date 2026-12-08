// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The program registry: `[programs.<P>]` in the ix-board configuration names each program's
//! scope file, and every tool reads the program's projects, repositories, lanes, Linear team and
//! roles from there (FR-019).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;

use crate::program_review::ProgramScope;

/// Keys of one `[programs.<P>]` entry.
const ENTRY_KEYS: [&str; 2] = ["scope", "enforce"];

/// Failures resolving a program from the registry.
#[derive(Debug, ThisError)]
pub enum RegistryError {
    /// The ix-board configuration file cannot be read.
    #[error("ix-board configuration: {0}")]
    Settings(String),
    /// No `[programs.<P>]` entry, or more than one ignoring case.
    #[error(
        "program {program:?} is not in the program registry: add [programs.{program}] with scope = \"<absolute path to the scope file>\" to the ix-board configuration"
    )]
    Missing {
        /// Requested program name.
        program: String,
    },
    /// The entry is malformed.
    #[error("[programs.{program}]: {message}")]
    Entry {
        /// Registry key.
        program: String,
        /// What is wrong.
        message: String,
    },
    /// No registered program uses the caller's Herdr workspace.
    #[error(
        "no registered program lists the caller or uses Herdr workspace {workspace:?}; pass --program (registered: {})",
        listed(registered)
    )]
    NoProgram {
        /// The caller's Herdr workspace.
        workspace: String,
        /// Every registered program.
        registered: Vec<String>,
    },
    /// The scope file cannot be loaded.
    #[error("[programs.{program}] scope {path}: {message}")]
    Scope {
        /// Registry key.
        program: String,
        /// Scope file path.
        path: PathBuf,
        /// Loader message.
        message: String,
    },
    /// A tool needs a scope field the program does not set.
    #[error("program {program}: the scope file {path} must set `{field}` for {tool}")]
    MissingField {
        /// Registry key.
        program: String,
        /// Scope file path.
        path: PathBuf,
        /// Missing scope field.
        field: &'static str,
        /// The tool that needs it.
        tool: &'static str,
    },
}

/// One resolved program: its registry entry and its loaded scope file.
#[derive(Clone, Debug)]
pub struct ProgramDefinition {
    name: String,
    scope_path: PathBuf,
    enforce: bool,
    scope: ProgramScope,
}

impl ProgramDefinition {
    /// Builds a definition from an already loaded scope, as the registry does after loading it.
    pub fn new(scope_path: PathBuf, enforce: bool, scope: ProgramScope) -> Self {
        Self {
            name: scope.program.clone(),
            scope_path,
            enforce,
            scope,
        }
    }

    /// Program name as the scope file spells it.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Absolute path of the scope file.
    pub fn scope_path(&self) -> &Path {
        &self.scope_path
    }

    /// Whether the coordinator guard blocks turns and spends reminders for this program.
    pub fn enforce(&self) -> bool {
        self.enforce
    }

    /// The loaded scope file.
    pub fn scope(&self) -> &ProgramScope {
        &self.scope
    }

    fn missing(&self, field: &'static str, tool: &'static str) -> RegistryError {
        RegistryError::MissingField {
            program: self.name.clone(),
            path: self.scope_path.clone(),
            field,
            tool,
        }
    }

    /// The program's Linear team key; `tool` names the reader in the error.
    ///
    /// # Errors
    ///
    /// The scope file does not set `linear_team`.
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
    /// The scope file does not set `coordinator`.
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

    /// GitHub `owner/name` repositories, in scope-file order.
    #[implements("FR-019-AC-7")]
    pub fn repositories(&self) -> Vec<String> {
        self.scope.repos.iter().map(|r| r.name.clone()).collect()
    }

    /// Worker lane addresses, in scope-file order.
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

/// Message for a configuration key the registry replaced.
pub fn moved(key: &str, place: &str) -> String {
    format!(
        "{key} was removed: {place}; see the Program registry section of docs/program-review.md"
    )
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

/// Resolves `program` from the `[programs]` table of a parsed configuration file.
///
/// # Errors
///
/// A retired `[coordinator.programs]` table, a missing, ambiguous or malformed entry, or a
/// scope file that cannot be loaded or names another program.
#[implements("FR-019-AC-7", "FR-019-AC-8")]
pub fn resolve(
    settings: Option<&toml::Value>,
    program: &str,
) -> Result<ProgramDefinition, RegistryError> {
    refuse_retired_coordinator_programs(settings)?;
    let missing = || RegistryError::Missing {
        program: program.to_owned(),
    };
    let table = settings
        .and_then(|file| file.get("programs"))
        .map(|value| {
            value.as_table().ok_or_else(|| RegistryError::Entry {
                program: program.to_owned(),
                message: "[programs] must be a table of program entries".to_owned(),
            })
        })
        .transpose()?
        .ok_or_else(missing)?;
    let matches: Vec<_> = table
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case(program))
        .collect();
    let [(name, value)] = matches.as_slice() else {
        return Err(missing());
    };
    let entry_error = |message: String| RegistryError::Entry {
        program: (*name).clone(),
        message,
    };
    let entry = value
        .as_table()
        .ok_or_else(|| entry_error("must be a table".to_owned()))?;
    for key in entry.keys() {
        if !ENTRY_KEYS.contains(&key.as_str()) {
            let message = match key.as_str() {
                "coordinator" => moved(
                    &format!("programs.{name}.coordinator"),
                    "set `coordinator` in the program's scope file",
                ),
                _ => format!("unknown key {key}; an entry holds only scope and enforce"),
            };
            return Err(entry_error(message));
        }
    }
    let scope_path = entry
        .get("scope")
        .and_then(toml::Value::as_str)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| entry_error("scope must be an absolute path to the scope file".into()))?;
    let enforce = match entry.get("enforce") {
        None => false,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| entry_error("enforce must be true or false".to_owned()))?,
    };
    let scope = ProgramScope::load(&scope_path).map_err(|error| RegistryError::Scope {
        program: (*name).clone(),
        path: scope_path.clone(),
        message: error.to_string(),
    })?;
    if !scope.program.eq_ignore_ascii_case(name) {
        return Err(RegistryError::Scope {
            program: (*name).clone(),
            path: scope_path,
            message: format!("the scope file names program {:?}", scope.program),
        });
    }
    Ok(ProgramDefinition::new(scope_path, enforce, scope))
}

/// Resolves `program` from the ix-board configuration file on disk.
///
/// # Errors
///
/// As [`resolve`], or the configuration file cannot be read.
pub fn resolve_configured(program: &str) -> Result<ProgramDefinition, RegistryError> {
    let settings =
        crate::settings_value().map_err(|error| RegistryError::Settings(error.to_string()))?;
    resolve(settings.as_ref(), program)
}

impl From<RegistryError> for crate::Error {
    fn from(error: RegistryError) -> Self {
        match error {
            RegistryError::NoProgram { ref workspace, .. } => Self::NoProgram {
                workspace: workspace.clone(),
                message: error.to_string(),
            },
            other => Self::Program {
                message: other.to_string(),
            },
        }
    }
}

/// Every registered program name, in registry order.
#[must_use]
pub fn program_names(settings: Option<&toml::Value>) -> Vec<String> {
    settings
        .and_then(|file| file.get("programs"))
        .and_then(toml::Value::as_table)
        .map(|table| table.keys().cloned().collect())
        .unwrap_or_default()
}

/// How the caller's programs were found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchRule {
    /// The scope file lists the caller in `[[lanes]]` or as a role.
    Role,
    /// The scope file's Herdr workspace is the caller's.
    Workspace,
}

/// The registered programs the selection rule picks for one caller.
#[derive(Clone, Debug)]
pub struct Candidates {
    /// The caller's `server:workspace:tab` address.
    pub address: String,
    /// The caller's Herdr workspace.
    pub workspace: String,
    /// The programs picked, in registry order.
    pub chosen: Vec<String>,
    /// The rule that picked them; `None` when nothing matched.
    pub rule: Option<MatchRule>,
    /// Registered programs whose scope file could not be read or parsed as TOML.
    pub unreadable: Vec<String>,
}

/// The programs the selection rule picks for the caller at `address`: those whose scope file
/// lists the caller in `[[lanes]]` or as `coordinator`, `orchestrator` or `planner`; when none
/// does, those whose `herdr_workspace` is the caller's workspace. Scope files are read as
/// plain TOML and not validated, so a broken file of another program changes nothing.
#[must_use]
#[implements("FR-055-AC-9", "FR-055-AC-16", "FR-055-AC-20")]
pub fn candidates(settings: Option<&toml::Value>, address: &str) -> Candidates {
    let workspace = address.split(':').nth(1).unwrap_or_default().to_owned();
    let mut by_role = Vec::new();
    let mut by_workspace = Vec::new();
    let mut unreadable = Vec::new();
    for name in program_names(settings) {
        let Some(identity) = registered_identity(settings, &name) else {
            unreadable.push(name);
            continue;
        };
        if identity
            .roles
            .iter()
            .any(|role| role.eq_ignore_ascii_case(address))
        {
            by_role.push(name);
        } else if identity.workspace.eq_ignore_ascii_case(&workspace) {
            by_workspace.push(name);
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
        unreadable,
    }
}

/// Picks the program a command serves: `explicit` when given, else the one program
/// [`candidates`] picks for the caller at `caller_address` (FR-055).
///
/// # Errors
///
/// `explicit` does not resolve; the caller is unknown; several programs are picked (listed);
/// nothing is picked while a registered scope file cannot be read (it may be the caller's);
/// [`RegistryError::NoProgram`] when nothing is picked; or the chosen file cannot be loaded.
#[implements("FR-055-AC-9", "FR-055-AC-16")]
pub fn select(
    settings: Option<&toml::Value>,
    explicit: Option<&str>,
    caller_address: Result<String, String>,
) -> Result<ProgramDefinition, RegistryError> {
    if let Some(program) = explicit {
        return resolve(settings, program);
    }
    let names = program_names(settings);
    let address = caller_address.map_err(|reason| RegistryError::Entry {
        program: "*".to_owned(),
        message: format!(
            "pass --program: the caller is unknown ({reason}); registered programs: {}",
            listed(&names)
        ),
    })?;
    let found = candidates(settings, &address);
    match found.chosen.as_slice() {
        [name] => resolve(settings, name),
        [] if !found.unreadable.is_empty() => Err(RegistryError::Entry {
            program: "*".to_owned(),
            message: format!(
                "no registered program matches the caller {address}, and these scope files \
                 cannot be read, so one may be the caller's: {}; repair them or pass --program",
                found.unreadable.join(", ")
            ),
        }),
        [] => Err(RegistryError::NoProgram {
            workspace: found.workspace,
            registered: names,
        }),
        several => Err(RegistryError::Entry {
            program: "*".to_owned(),
            message: format!(
                "pass --program: {} registered programs {} the caller {address}: {}",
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

/// The keys of a registered program's scope file the selection reads, read without validating
/// the rest of the file.
struct Identity {
    /// `herdr_workspace`, else `program`, else the registry key.
    workspace: String,
    /// `[[lanes]]` addresses and the `coordinator`, `orchestrator` and `planner` addresses.
    roles: Vec<String>,
}

/// The [`Identity`] of a registered program; `None` when the entry has no scope path or the
/// file cannot be read or parsed as TOML.
fn registered_identity(settings: Option<&toml::Value>, name: &str) -> Option<Identity> {
    let path = settings?
        .get("programs")?
        .get(name)?
        .get("scope")?
        .as_str()?
        .to_owned();
    let file: toml::Value = toml::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let field = |key: &str| {
        file.get(key)
            .and_then(toml::Value::as_str)
            .map(str::to_owned)
    };
    let mut roles: Vec<String> = ["coordinator", "orchestrator", "planner"]
        .into_iter()
        .filter_map(field)
        .collect();
    roles.extend(
        file.get("lanes")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|lane| lane.get("address").and_then(toml::Value::as_str))
            .map(str::to_owned),
    );
    Some(Identity {
        workspace: field("herdr_workspace")
            .or_else(|| field("program"))
            .unwrap_or_else(|| name.to_owned()),
        roles,
    })
}

/// Whether a registered program's scope file, read as plain TOML, lists `lane` under `[[lanes]]`.
fn registered_lists_lane(settings: Option<&toml::Value>, name: &str, lane: &str) -> bool {
    let Some(path) = settings
        .and_then(|file| file.get("programs"))
        .and_then(|programs| programs.get(name))
        .and_then(|entry| entry.get("scope"))
        .and_then(toml::Value::as_str)
    else {
        return false;
    };
    let Some(file) = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| toml::from_str::<toml::Value>(&text).ok())
    else {
        return true;
    };
    file.get("lanes")
        .and_then(toml::Value::as_array)
        .is_some_and(|lanes| {
            lanes.iter().any(|entry| {
                entry
                    .get("address")
                    .and_then(toml::Value::as_str)
                    .is_some_and(|address| address.eq_ignore_ascii_case(lane))
            })
        })
}

/// The verified `server:workspace:tab` address of the calling session, from `agent-msg whoami`.
///
/// # Errors
///
/// `agent-msg` fails or reports no location address.
pub fn caller_address() -> Result<String, String> {
    let identity = crate::relay_identity::current(std::time::Duration::from_secs(10))
        .map_err(|error| error.0)?;
    identity
        .address
        .filter(|address| crate::relay_address::is_valid(address))
        .ok_or_else(|| "agent-msg whoami reports no server:workspace:tab address".to_owned())
}

/// [`select`] over the configuration file on disk and the calling session's workspace.
///
/// # Errors
///
/// As [`select`], or the configuration file cannot be read.
pub fn select_configured(explicit: Option<&str>) -> Result<ProgramDefinition, RegistryError> {
    let settings =
        crate::settings_value().map_err(|error| RegistryError::Settings(error.to_string()))?;
    let caller = if explicit.is_some() {
        Err(String::new())
    } else {
        caller_address()
    };
    select(settings.as_ref(), explicit, caller)
}

/// The orchestrator of the registered program whose roster lists `lane`; `None` when no roster
/// lists it or that program names no orchestrator.
///
/// # Errors
///
/// The configuration or a registered scope file cannot be read.
#[implements("FR-055-AC-11")]
pub fn orchestrator_of(lane: &str) -> Result<Option<String>, RegistryError> {
    let settings =
        crate::settings_value().map_err(|error| RegistryError::Settings(error.to_string()))?;
    for name in program_names(settings.as_ref()) {
        // A broken scope file only matters when it is the file that lists this lane.
        let program = match resolve(settings.as_ref(), &name) {
            Ok(program) => program,
            Err(error) if registered_lists_lane(settings.as_ref(), &name, lane) => {
                return Err(error);
            }
            Err(_) => continue,
        };
        if program
            .lane_addresses()
            .iter()
            .any(|address| address.eq_ignore_ascii_case(lane))
        {
            return Ok(program.scope().orchestrator.clone());
        }
    }
    Ok(None)
}

/// The text of a configuration file with `[programs.<program>] scope = <path>` appended, so the
/// rest of the file, comments included, is kept byte for byte.
///
/// # Errors
///
/// The program is already registered, the path is not absolute, or the result does not parse.
#[implements("FR-055-AC-10")]
pub fn registered_text(existing: &str, program: &str, scope: &Path) -> Result<String, String> {
    if !scope.is_absolute() {
        return Err(format!("scope path {} must be absolute", scope.display()));
    }
    let parsed: toml::Value = toml::from_str(existing)
        .map_err(|error| format!("configuration does not parse: {error}"))?;
    if program_names(Some(&parsed))
        .iter()
        .any(|name| name.eq_ignore_ascii_case(program))
    {
        return Err(format!("program {program} is already registered"));
    }
    let mut text = existing.to_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    let key = toml::Value::String(program.to_owned()).to_string();
    let path = toml::Value::String(scope.display().to_string()).to_string();
    text.push_str(&format!("\n[programs.{key}]\nscope = {path}\n"));
    toml::from_str::<toml::Value>(&text)
        .map_err(|error| format!("registering {program} would break the configuration: {error}"))?;
    Ok(text)
}

/// Writes a new scope file for `scope.program` at `scope_path` and registers it in the
/// configuration file, both through the file writer. A program already registered with this
/// same scope path keeps its entry, so a refused old file can be moved aside and recreated.
/// Nothing is written when either step would fail.
///
/// # Errors
///
/// The scope file exists, the program is registered with another path, or a file cannot be
/// written.
#[implements("FR-055-AC-10", "FR-055-AC-8", "FR-055-AC-19")]
pub fn create(scope: &ProgramScope, scope_path: &Path) -> Result<ProgramDefinition, RegistryError> {
    let entry = |message: String| RegistryError::Entry {
        program: scope.program.clone(),
        message,
    };
    let config = crate::settings::path().ok_or_else(|| {
        entry("no ix-board configuration path (set HOME or IX_BOARD_CONFIG_PATH)".into())
    })?;
    for directory in [scope_path.parent(), config.parent()].into_iter().flatten() {
        std::fs::create_dir_all(directory).map_err(|error| entry(error.to_string()))?;
    }
    crate::file_write::edit(&config, |existing| {
        let existing = existing.unwrap_or_default();
        let parsed: toml::Value = toml::from_str(&existing)
            .map_err(|error| format!("configuration does not parse: {error}"))?;
        let same_path = registered_scope_path(Some(&parsed), &scope.program)
            .is_some_and(|registered| registered == scope_path);
        let text = if same_path {
            existing
        } else {
            registered_text(&existing, &scope.program, scope_path)?
        };
        scope
            .create_new(scope_path)
            .map_err(|error| error.to_string())?;
        Ok((text, ()))
    })
    .map_err(|error: CreateError| entry(error.0))?;
    Ok(ProgramDefinition::new(
        scope_path.to_owned(),
        false,
        scope.clone(),
    ))
}

/// A `program create` failure message.
struct CreateError(String);

impl From<String> for CreateError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<std::io::Error> for CreateError {
    fn from(error: std::io::Error) -> Self {
        Self(error.to_string())
    }
}

/// The scope path `[programs.<program>]` registers, matched ignoring case.
#[must_use]
pub fn registered_scope_path(settings: Option<&toml::Value>, program: &str) -> Option<PathBuf> {
    settings?
        .get("programs")?
        .as_table()?
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(program))?
        .1
        .get("scope")?
        .as_str()
        .map(PathBuf::from)
}

/// Refuses the retired `[coordinator.programs]` table.
///
/// # Errors
///
/// The table is present.
#[implements("FR-019-AC-8", "FR-054-AC-19")]
pub fn refuse_retired_coordinator_programs(
    settings: Option<&toml::Value>,
) -> Result<(), RegistryError> {
    if settings
        .and_then(|file| file.get("coordinator"))
        .and_then(|section| section.get("programs"))
        .is_some()
    {
        return Err(RegistryError::Entry {
            program: "*".to_owned(),
            message: moved(
                "[coordinator.programs.<P>]",
                "move scope and enforce to [programs.<P>] and coordinator to the scope file",
            ),
        });
    }
    Ok(())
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
    /// The roster in scope-file order.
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

/// Adds `address` to the roster, or removes it; the scope file is rewritten in place.
///
/// # Errors
///
/// The address is malformed, already listed (add) or not listed (remove), or the file cannot be
/// written.
#[implements("FR-055-AC-10")]
pub fn edit_roster(
    program: &ProgramDefinition,
    address: &str,
    add: Option<Option<u32>>,
) -> Result<ProgramScope, RegistryError> {
    edit_file(program, |scope| {
        let at = scope
            .lanes
            .iter()
            .position(|lane| lane.address.eq_ignore_ascii_case(address));
        match (add, at) {
            (Some(_), Some(_)) => return Err(format!("lane {address} is already listed")),
            (Some(slots), None) => scope.lanes.push(crate::program_review::LaneRef {
                address: address.to_owned(),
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

/// Scope-file role and identity keys `program set` rewrites; `None` leaves a key as it is.
#[derive(Clone, Debug, Default)]
pub struct ProgramFields {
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
}

/// Rewrites the given role and identity keys of a registered program's scope file with the
/// scope-file writer and returns the saved file.
///
/// # Errors
///
/// No key is given, an address is not `server:workspace:tab`, a value is empty, or the file
/// cannot be written.
#[implements("FR-055-AC-17")]
pub fn set_fields(
    program: &ProgramDefinition,
    fields: ProgramFields,
) -> Result<ProgramScope, RegistryError> {
    let given = [
        ("coordinator", fields.coordinator, true),
        ("orchestrator", fields.orchestrator, true),
        ("planner", fields.planner, true),
        ("herdr_workspace", fields.herdr_workspace, false),
        ("linear_team", fields.linear_team, false),
    ];
    let entry = |message: String| RegistryError::Entry {
        program: program.name().to_owned(),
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
    if changes.is_empty() {
        return Err(entry(
            "pass at least one of --coordinator, --orchestrator, --planner, --workspace, --linear-team"
                .to_owned(),
        ));
    }
    edit_file(program, |scope| {
        for (key, value) in changes {
            let slot = match key {
                "coordinator" => &mut scope.coordinator,
                "orchestrator" => &mut scope.orchestrator,
                "planner" => &mut scope.planner,
                "herdr_workspace" => &mut scope.herdr_workspace,
                _ => &mut scope.linear_team,
            };
            *slot = Some(value);
        }
        Ok(())
    })
}

/// Adds (`purpose` given) or removes (`None`) a repository in a registered program's
/// `[[repos]]` list with the scope-file writer and returns the saved file.
///
/// # Errors
///
/// Adding a listed repository, removing one that is not listed, an invalid `owner/name` or
/// empty purpose, or the file cannot be written.
#[implements("FR-055-AC-18")]
pub fn edit_repos(
    program: &ProgramDefinition,
    name: &str,
    purpose: Option<String>,
) -> Result<ProgramScope, RegistryError> {
    edit_file(program, |scope| {
        let at = scope
            .repos
            .iter()
            .position(|repo| repo.name.eq_ignore_ascii_case(name));
        match (purpose, at) {
            (Some(_), Some(_)) => return Err(format!("repository {name} is already listed")),
            (Some(purpose), None) => scope.repos.push(crate::program_review::RepositoryRef {
                name: name.to_owned(),
                purpose,
            }),
            (None, Some(index)) => {
                scope.repos.remove(index);
            }
            (None, None) => return Err(format!("repository {name} is not listed")),
        }
        Ok(())
    })
}

/// Edits a registered program's scope file under its lock with the scope-file writer: the file
/// is read again, `change` applied, the result validated and written.
///
/// # Errors
///
/// `change` refuses, the result is invalid, or the file cannot be read or written; the file is
/// then unchanged.
pub fn edit_file(
    program: &ProgramDefinition,
    change: impl FnOnce(&mut ProgramScope) -> Result<(), String>,
) -> Result<ProgramScope, RegistryError> {
    ProgramScope::edit(program.scope_path(), |scope| {
        change(scope).map_err(crate::program_review::ProgramReviewError::InvalidScope)
    })
    .map_err(|error| RegistryError::Entry {
        program: program.name().to_owned(),
        message: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    const SCOPE: &str = r#"version = 2
program = "EXAMPLE"
linear_team = "EX"
coordinator = "host-a:example:lead"
orchestrator = "host-a:example:orchestrator"
planner = "host-a:example:plan"
plan = "/plans/example.md"

[scope]
set_by = "host-a:example:lead"
set_at_ms = 0

[[scope.refs]]
kind = "project"
id = "p-1"
label = "Example project"

[[repos]]
name = "example-org/example-repo"
purpose = "example"

[[lanes]]
address = "host-b:example:lane-1"
slots = 2

[[lanes]]
address = "host-c:example:lane-2"
"#;

    fn write_scope(dir: &Path, text: &str) -> PathBuf {
        let path = dir.join("EXAMPLE.toml");
        std::fs::write(&path, text).unwrap();
        path
    }

    fn settings(scope: &Path, extra: &str) -> toml::Value {
        toml::from_str(&format!(
            "[programs.EXAMPLE]\nscope = {:?}\nenforce = true\n{extra}",
            scope.display().to_string()
        ))
        .unwrap()
    }

    fn example() -> ProgramDefinition {
        ProgramDefinition::new(
            PathBuf::from("/EXAMPLE.toml"),
            false,
            toml::from_str(SCOPE).unwrap(),
        )
    }

    #[test]
    #[trace("FR-019-AC-6", "FR-019-AC-7")]
    fn registry_entry_resolves_the_scope_file_and_its_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let program = resolve(Some(&settings(&path, "")), "example").unwrap();
        assert_eq!(program.name(), "EXAMPLE");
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
        assert_eq!(program.scope().plan.as_deref(), Some("/plans/example.md"));
    }

    #[test]
    #[trace("FR-019-AC-7")]
    fn missing_program_entry_field_or_other_program_name_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let error = resolve(Some(&settings(&path, "")), "OTHER").unwrap_err();
        assert!(error.to_string().contains("[programs.OTHER]"), "{error}");
        assert!(matches!(
            resolve(None, "EXAMPLE"),
            Err(RegistryError::Missing { .. })
        ));
        let bare = write_scope(dir.path(), "version = 2\nprogram = \"EXAMPLE\"\n");
        let program = resolve(Some(&settings(&bare, "")), "EXAMPLE").unwrap();
        let error = program.linear_team("retro").unwrap_err().to_string();
        assert!(
            error.contains("linear_team") && error.contains("retro"),
            "{error}"
        );
        let other = write_scope(dir.path(), "version = 2\nprogram = \"OTHER\"\n");
        let error = resolve(Some(&settings(&other, "")), "EXAMPLE").unwrap_err();
        assert!(error.to_string().contains("names program"), "{error}");
        let relative: toml::Value =
            toml::from_str("[programs.EXAMPLE]\nscope = \"EXAMPLE.toml\"\n").unwrap();
        assert!(resolve(Some(&relative), "EXAMPLE").is_err());
    }

    #[test]
    #[trace("FR-019-AC-8", "FR-054-AC-19")]
    fn retired_coordinator_programs_and_entry_coordinator_are_refused_with_the_new_place() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let old = settings(
            &path,
            "[coordinator.programs.EXAMPLE]\ncoordinator = \"host-a:example:lead\"\nscope = \"/x\"\n",
        );
        let error = resolve(Some(&old), "EXAMPLE").unwrap_err().to_string();
        assert!(error.contains("[coordinator.programs.<P>]"), "{error}");
        assert!(error.contains("[programs.<P>]"), "{error}");
        let entry: toml::Value = toml::from_str(&format!(
            "[programs.EXAMPLE]\nscope = {:?}\ncoordinator = \"host-a:example:lead\"\n",
            path.display().to_string()
        ))
        .unwrap();
        let error = resolve(Some(&entry), "EXAMPLE").unwrap_err().to_string();
        assert!(error.contains("scope file"), "{error}");
    }

    #[test]
    #[trace("FR-019-AC-6")]
    fn scope_fields_are_validated() {
        for bad in [
            "program = \"EXAMPLE\"\ncoordinator = \"lead\"\n",
            "program = \"EXAMPLE\"\nlinear_team = \" \"\n",
            "program = \"EXAMPLE\"\n[[lanes]]\naddress = \"a:example:b\"\nslots = 0\n",
            "program = \"EXAMPLE\"\n[[lanes]]\naddress = \"a:example:b\"\n[[lanes]]\naddress = \"A:EXAMPLE:B\"\n",
            "program = \"EXAMPLE\"\ncoordinator = \"a:example:b\"\n[[lanes]]\naddress = \"a:example:b\"\n",
            "program = \"EXAMPLE\"\nminder = \"a:example:b\"\n",
            "program = \"EXAMPLE\"\n[[lanes]]\naddress = \"a:example:b\"\nowns = \"x\"\n",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = write_scope(dir.path(), &format!("version = 2\n{bad}"));
            assert!(ProgramScope::load(&path).is_err(), "{bad}");
        }
    }

    #[test]
    #[trace("FR-054-AC-18")]
    fn guard_revision_ignores_projects_repos_descriptions_and_comments_but_not_lanes() {
        let base: ProgramScope = toml::from_str(SCOPE).unwrap();
        let revision = base.guard_revision();
        let edited = SCOPE
            .replace("Example project", "Another project")
            .replace("id = \"p-1\"", "id = \"p-2\"")
            .replace("example-org/example-repo", "example-org/other")
            .replace("slots = 2", "slots = 3")
            .replace(
                "plan = \"/plans/example.md\"",
                "# a comment\nplan = \"/plans/other.md\"",
            );
        let edited: ProgramScope = toml::from_str(&edited).unwrap();
        assert_eq!(edited.guard_revision(), revision);
        let reordered: ProgramScope =
            toml::from_str(&SCOPE.replace("host-b:example:lane-1", "HOST-B:example:lane-1"))
                .unwrap();
        assert_eq!(reordered.guard_revision(), revision);
        let lane_added: ProgramScope = toml::from_str(&format!(
            "{SCOPE}\n[[lanes]]\naddress = \"host-c:example:lane-3\"\n"
        ))
        .unwrap();
        assert_ne!(lane_added.guard_revision(), revision);
        let lane_removed: ProgramScope =
            toml::from_str(SCOPE.split("[[lanes]]\naddress = \"host-c").next().unwrap()).unwrap();
        assert_ne!(lane_removed.guard_revision(), revision);
        let coordinator: ProgramScope =
            toml::from_str(&SCOPE.replace("host-a:example:lead", "host-a:example:lead-2")).unwrap();
        assert_ne!(coordinator.guard_revision(), revision);
    }

    #[test]
    #[trace("FR-054-AC-20")]
    fn membership_revision_follows_team_projects_and_repos_only() {
        let base: ProgramScope = toml::from_str(SCOPE).unwrap();
        let revision = base.membership_revision();
        let edited: ProgramScope = toml::from_str(
            &SCOPE
                .replace("slots = 2", "slots = 3")
                .replace("host-a:example:plan", "host-a:example:plan-2"),
        )
        .unwrap();
        assert_eq!(edited.membership_revision(), revision);
        for (from, to) in [
            ("id = \"p-1\"", "id = \"p-2\""),
            ("example-org/example-repo", "example-org/other"),
            ("linear_team = \"EX\"", "linear_team = \"OTHER\""),
        ] {
            assert!(SCOPE.contains(from), "{from}");
            let changed: ProgramScope = toml::from_str(&SCOPE.replace(from, to)).unwrap();
            assert_ne!(changed.membership_revision(), revision, "{from}");
            assert_eq!(changed.guard_revision(), base.guard_revision(), "{from}");
            assert_ne!(changed.report_revision(), base.report_revision(), "{from}");
        }
    }

    #[test]
    #[trace("FR-055-AC-8")]
    fn an_old_scope_file_is_refused_with_the_rewrite_instruction() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), "program = \"EXAMPLE\"\n");
        let error = ProgramScope::load(&path).unwrap_err().to_string();
        for step in [
            "no version",
            "move the file aside",
            "program create",
            "program set",
            "program lane add",
            "program repo add",
            "scope set --program",
            "docs/scope.md",
        ] {
            assert!(error.contains(step), "{step}: {error}");
        }
        let path = write_scope(dir.path(), "version = 1\nprogram = \"EXAMPLE\"\n");
        let error = ProgramScope::load(&path).unwrap_err().to_string();
        assert!(error.contains("version 1"), "{error}");
        let fresh = ProgramScope::new("EXAMPLE");
        let error = fresh.create_new(&path).unwrap_err().to_string();
        assert!(error.contains("already exists"), "{error}");
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("version = 1"),
            "an existing file is never overwritten"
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

    #[test]
    #[trace("FR-055-AC-9")]
    fn a_role_or_lane_listing_wins_over_a_shared_workspace_and_several_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let other = dir.path().join("OTHER.toml");
        std::fs::write(
            &other,
            "version = 2\nprogram = \"OTHER\"\nherdr_workspace = \"example\"\n\
             coordinator = \"host-z:example:other-lead\"\n",
        )
        .unwrap();
        let config = settings(
            &path,
            &format!(
                "[programs.OTHER]\nscope = {:?}\n",
                other.display().to_string()
            ),
        );
        // Both programs use workspace "example"; the one listing the caller wins.
        for caller in [
            "host-b:example:lane-1",
            "HOST-A:example:plan",
            "host-a:example:orchestrator",
        ] {
            let found = select(Some(&config), None, Ok(caller.into())).unwrap();
            assert_eq!(found.name(), "EXAMPLE", "{caller}");
        }
        let found = select(Some(&config), None, Ok("host-z:example:other-lead".into())).unwrap();
        assert_eq!(found.name(), "OTHER");
        // A caller only sharing the workspace matches both: refused, naming them.
        let error = select(Some(&config), None, Ok("host-q:example:x".into())).unwrap_err();
        let text = error.to_string();
        assert!(
            text.contains("--program") && text.contains("EXAMPLE") && text.contains("OTHER"),
            "{text}"
        );
        assert!(matches!(
            crate::Error::from(error),
            crate::Error::Program { .. }
        ));
        let mine = candidates(Some(&config), "host-q:example:x");
        assert_eq!(mine.chosen, ["EXAMPLE", "OTHER"]);
        assert_eq!(mine.rule, Some(MatchRule::Workspace));
        let error = select(Some(&config), None, Err("no relay".into()))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("no relay") && error.contains("EXAMPLE"),
            "{error}"
        );
        assert!(select(Some(&config), Some("example"), Err(String::new())).is_ok());
    }

    #[test]
    #[trace("FR-055-AC-16")]
    fn only_the_chosen_program_file_is_loaded_and_no_program_is_its_own_error() {
        let dir = tempfile::tempdir().unwrap();
        let good = write_scope(dir.path(), SCOPE);
        let old = dir.path().join("OLD.toml");
        std::fs::write(
            &old,
            "program = \"OLD\"\nherdr_workspace = \"old\"\nowns = \"x\"\n",
        )
        .unwrap();
        let config = settings(
            &good,
            &format!("[programs.OLD]\nscope = {:?}\n", old.display().to_string()),
        );
        let found = select(Some(&config), None, Ok("host-q:example:x".into())).unwrap();
        assert_eq!(
            found.name(),
            "EXAMPLE",
            "another program's invalid file does not matter"
        );
        let error = select(Some(&config), None, Ok("host-q:old:x".into())).unwrap_err();
        assert!(
            matches!(error, RegistryError::Scope { ref program, .. } if program == "OLD"),
            "the chosen program's own file is loaded in full: {error}"
        );
        let error = select(Some(&config), None, Ok("host-q:nowhere:x".into())).unwrap_err();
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
        // A file that is not TOML may be the caller's: no match is then a load failure.
        let broken = dir.path().join("BROKEN.toml");
        std::fs::write(&broken, "this is not toml [").unwrap();
        let config = settings(
            &good,
            &format!(
                "[programs.BROKEN]\nscope = {:?}\n",
                broken.display().to_string()
            ),
        );
        let error = select(Some(&config), None, Ok("host-q:broken:x".into())).unwrap_err();
        assert!(
            matches!(error, RegistryError::Entry { .. }) && error.to_string().contains("BROKEN"),
            "{error}"
        );
        assert!(matches!(
            crate::Error::from(error),
            crate::Error::Program { .. }
        ));
        assert!(select(Some(&config), None, Ok("host-q:example:x".into())).is_ok());
    }

    #[test]
    #[trace("FR-055-AC-10")]
    fn registering_appends_an_entry_and_keeps_the_file() {
        let existing = "# my settings\n[fleet]\nloop_stops = 3\n";
        let text = registered_text(existing, "NEW", Path::new("/scopes/NEW.toml")).unwrap();
        assert!(text.starts_with(existing));
        let parsed: toml::Value = toml::from_str(&text).unwrap();
        assert_eq!(
            parsed["programs"]["NEW"]["scope"].as_str(),
            Some("/scopes/NEW.toml")
        );
        assert!(registered_text(&text, "new", Path::new("/scopes/x.toml")).is_err());
        assert!(registered_text(existing, "NEW", Path::new("NEW.toml")).is_err());
    }

    #[test]
    #[trace("FR-055-AC-10")]
    fn roster_edits_rewrite_the_scope_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        edit_roster(&program, "host-d:example:lane-3", Some(None)).unwrap();
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        assert_eq!(program.lane_addresses().len(), 3);
        assert!(edit_roster(&program, "HOST-D:example:lane-3", Some(None)).is_err());
        edit_roster(&program, "host-b:example:lane-1", None).unwrap();
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        assert_eq!(
            program.lane_addresses(),
            ["host-c:example:lane-2", "host-d:example:lane-3"]
        );
        assert_eq!(program.scope_selectors(), ["project:p-1"]);
        assert!(edit_roster(&program, "host-b:example:lane-1", None).is_err());
    }

    #[test]
    #[trace("FR-055-AC-17")]
    fn program_set_rewrites_only_the_given_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        let fields = ProgramFields {
            orchestrator: Some("host-a:example:orch-2".into()),
            herdr_workspace: Some("example-2".into()),
            ..ProgramFields::default()
        };
        set_fields(&program, fields).unwrap();
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        let scope = program.scope();
        assert_eq!(scope.orchestrator.as_deref(), Some("host-a:example:orch-2"));
        assert_eq!(program.herdr_workspace(), "example-2");
        assert_eq!(scope.coordinator.as_deref(), Some("host-a:example:lead"));
        assert_eq!(scope.linear_team.as_deref(), Some("EX"));
        assert_eq!(program.lane_addresses().len(), 2);
        assert_eq!(program.scope_selectors(), ["project:p-1"]);
        assert!(set_fields(&program, ProgramFields::default()).is_err());
        let bad = ProgramFields {
            planner: Some("not-an-address".into()),
            ..ProgramFields::default()
        };
        assert!(set_fields(&program, bad).is_err());
        let unchanged = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        assert_eq!(
            unchanged.scope().planner.as_deref(),
            Some("host-a:example:plan")
        );
    }

    #[test]
    #[trace("FR-055-AC-18")]
    fn repo_edits_rewrite_the_repos_list() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_scope(dir.path(), SCOPE);
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        edit_repos(&program, "example-org/second", Some("docs".into())).unwrap();
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        assert_eq!(
            program.repositories(),
            ["example-org/example-repo", "example-org/second"]
        );
        assert_eq!(program.scope().repos[1].purpose, "docs");
        assert!(edit_repos(&program, "EXAMPLE-ORG/second", Some("x".into())).is_err());
        assert!(edit_repos(&program, "no-slash", Some("x".into())).is_err());
        assert!(edit_repos(&program, "example-org/third", Some(" ".into())).is_err());
        edit_repos(&program, "example-org/example-repo", None).unwrap();
        let program = resolve(Some(&settings(&path, "")), "EXAMPLE").unwrap();
        assert_eq!(program.repositories(), ["example-org/second"]);
        assert!(edit_repos(&program, "example-org/example-repo", None).is_err());
    }
}
