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

    /// Linear project names, in scope-file order.
    #[implements("FR-019-AC-7")]
    pub fn project_names(&self) -> Vec<String> {
        self.scope.projects.iter().map(|p| p.name.clone()).collect()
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

/// Two-way difference between a program's `[[lanes]]` and the relay registry (FR-019).
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaneDrift {
    /// Program name.
    pub program: String,
    /// Herdr workspace whose registrations were compared.
    pub workspace: String,
    /// Registered sessions in the workspace that are neither a listed lane nor a role.
    pub unlisted: Vec<String>,
    /// Listed lanes with no registration.
    pub unregistered: Vec<String>,
}

impl LaneDrift {
    /// True when both lists are empty.
    pub fn is_clean(&self) -> bool {
        self.unlisted.is_empty() && self.unregistered.is_empty()
    }
}

/// Compares the program's lanes with the registered `server:workspace:tab` addresses.
#[implements("FR-019-AC-9")]
pub fn lane_drift(
    program: &ProgramDefinition,
    registered: impl IntoIterator<Item = String>,
) -> LaneDrift {
    let workspace = program.herdr_workspace().to_owned();
    let registered: BTreeSet<String> = registered
        .into_iter()
        .map(|address| address.to_lowercase())
        .collect();
    let listed: BTreeSet<String> = program
        .lane_addresses()
        .iter()
        .map(|address| address.to_lowercase())
        .collect();
    let roles: BTreeSet<String> = program
        .leads()
        .iter()
        .map(|address| address.to_lowercase())
        .collect();
    let unlisted = registered
        .iter()
        .filter(|address| {
            address
                .split(':')
                .nth(1)
                .is_some_and(|found| found.eq_ignore_ascii_case(&workspace))
        })
        .filter(|address| !listed.contains(*address) && !roles.contains(*address))
        .cloned()
        .collect();
    let unregistered = listed.difference(&registered).cloned().collect();
    LaneDrift {
        program: program.name().to_owned(),
        workspace,
        unlisted,
        unregistered,
    }
}

/// Reads the relay registry and compares it with the program's lanes.
///
/// # Errors
///
/// The relay cannot be reached or reports registrations it could not read; a partial registry
/// never yields a drift report.
#[implements("FR-019-AC-9")]
pub fn registered_lane_drift(
    program: &ProgramDefinition,
    timeout: std::time::Duration,
) -> Result<LaneDrift, String> {
    use relay_core::config::{CoreFlags, load_core};
    let settings = load_core(CoreFlags::default()).map_err(|error| error.to_string())?;
    let mut relay = relay_core::Relay::connect(&settings.url.value, timeout)
        .map_err(|error| error.to_string())?
        .with_prefix(settings.prefix.value.clone());
    let agents = relay.agents().map_err(|error| error.to_string())?;
    registry_drift(
        program,
        agents
            .registrations
            .iter()
            .filter_map(relay_core::Registration::full_address)
            .map(|address| address.to_string()),
        agents.skipped.len(),
    )
}

/// Compares the program's lanes with a registry listing that skipped `skipped` registrations it
/// could not read.
///
/// # Errors
///
/// Any registration was skipped: a partial registry never yields a drift report.
#[implements("FR-019-AC-9")]
pub fn registry_drift(
    program: &ProgramDefinition,
    registered: impl IntoIterator<Item = String>,
    skipped: usize,
) -> Result<LaneDrift, String> {
    if skipped > 0 {
        return Err(format!(
            "relay registry is incomplete: {skipped} registrations could not be read"
        ));
    }
    Ok(lane_drift(program, registered))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    const SCOPE: &str = r#"program = "EXAMPLE"
linear_team = "EX"
coordinator = "host-a:example:lead"
orchestrator = "host-a:example:orchestrator"
planner = "host-a:example:plan"
plan = "/plans/example.md"

[[projects]]
name = "Example project"
primary_initiative = "Example initiative"

[[repos]]
name = "example-org/example-repo"
purpose = "example"

[[lanes]]
address = "host-b:example:lane-1"
owns = "worker"
slots = 2

[[lanes]]
address = "host-c:example:lane-2"
owns = "worker"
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
        assert_eq!(program.project_names(), ["Example project"]);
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
        let bare = write_scope(dir.path(), "program = \"EXAMPLE\"\n");
        let program = resolve(Some(&settings(&bare, "")), "EXAMPLE").unwrap();
        let error = program.linear_team("retro").unwrap_err().to_string();
        assert!(
            error.contains("linear_team") && error.contains("retro"),
            "{error}"
        );
        let other = write_scope(dir.path(), "program = \"OTHER\"\n");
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
            "program = \"EXAMPLE\"\n[[lanes]]\naddress = \"a:example:b\"\nowns = \"x\"\nslots = 0\n",
            "program = \"EXAMPLE\"\n[[lanes]]\naddress = \"a:example:b\"\nowns = \"x\"\n[[lanes]]\naddress = \"A:EXAMPLE:B\"\nowns = \"y\"\n",
            "program = \"EXAMPLE\"\ncoordinator = \"a:example:b\"\n[[lanes]]\naddress = \"a:example:b\"\nowns = \"x\"\n",
            "program = \"EXAMPLE\"\nminder = \"a:example:b\"\n",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let path = write_scope(dir.path(), bad);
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
            .replace("example-org/example-repo", "example-org/other")
            .replace("owns = \"worker\"", "owns = \"something else\"")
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
            "{SCOPE}\n[[lanes]]\naddress = \"host-c:example:lane-3\"\nowns = \"worker\"\n"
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
                .replace("owns = \"worker\"", "owns = \"something else\"")
                .replace("slots = 2", "slots = 3")
                .replace("host-a:example:plan", "host-a:example:plan-2"),
        )
        .unwrap();
        assert_eq!(edited.membership_revision(), revision);
        for (from, to) in [
            ("Example project", "Another project"),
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
    #[trace("FR-019-AC-9")]
    fn lane_drift_lists_unlisted_registrations_and_unregistered_lanes() {
        let drift = registry_drift(
            &example(),
            [
                "host-b:example:lane-1".to_owned(),
                "host-b:EXAMPLE:lane-9".to_owned(),
                "host-a:example:lead".to_owned(),
                "host-a:other:lane-1".to_owned(),
            ],
            0,
        )
        .unwrap();
        assert_eq!(drift.workspace, "EXAMPLE");
        assert_eq!(drift.unlisted, ["host-b:example:lane-9"]);
        assert_eq!(drift.unregistered, ["host-c:example:lane-2"]);
        assert!(!drift.is_clean());
        let clean = registry_drift(
            &example(),
            [
                "host-b:example:lane-1".to_owned(),
                "host-c:example:lane-2".to_owned(),
            ],
            0,
        )
        .unwrap();
        assert!(clean.is_clean());
    }

    #[test]
    #[trace("FR-019-AC-9")]
    fn an_incomplete_registry_is_an_error_and_not_a_drift_report() {
        let error = registry_drift(
            &example(),
            [
                "host-b:example:lane-1".to_owned(),
                "host-c:example:lane-2".to_owned(),
            ],
            2,
        )
        .unwrap_err();
        assert!(
            error.contains("incomplete") && error.contains('2'),
            "{error}"
        );
    }
}
