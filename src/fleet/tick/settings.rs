// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `[fleet_tick]` table: owners, thresholds and per-host targets of `fleet tick` (FR-038).

use crate::fleet::FleetError;
use ix_trace_rs::implements;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

const KNOWN: [&str; 6] = [
    "stale_pr_after_secs",
    "drain_build_window_secs",
    "drain_cap_secs",
    "standing_orders_path",
    "default_busy_target",
    "busy_targets",
];

/// `[fleet_tick]` keys replaced by the program registry, with the place that replaced each.
const MOVED: [(&str, &str); 5] = [
    (
        "lane_capacity",
        "set lane_capacity under [fleet.capacity_limits.<host>]; fleet tick and saturation read that one setting",
    ),
    (
        "orchestrator",
        "set [fleet].program; the address is the program's orchestrator",
    ),
    (
        "minder",
        "set [fleet].program; the address is the program's coordinator",
    ),
    (
        "leads",
        "set [fleet].program; every lane of the program is led by its coordinator",
    ),
    (
        "planners",
        "set [fleet].program; every scope project is planned by the program's planner",
    ),
];

/// Settings of `fleet tick` beyond the shared `[fleet]` table.
#[derive(Clone, Debug, PartialEq)]
pub struct TickSettings {
    /// Protected program whose original intervention authorizations govern the tick.
    pub governed_program: Option<String>,
    /// A lane-owned pull request without activity this long is stale (default 3h).
    pub stale_pr_after: Duration,
    /// Build quiet window required before a drain can complete.
    pub drain_build_window: Duration,
    /// A lane draining this long gets `escalate_drain` (default 4h).
    pub drain_cap: Duration,
    /// Address of the orchestrator session; owner of `fix_source` and rung 3.
    pub orchestrator: Option<String>,
    /// Address of the minder session, to attribute a tick to its role.
    pub minder: Option<String>,
    /// The SWM-226 standing-order file.
    pub standing_orders_path: Option<PathBuf>,
    /// Busy ratio a host must reach before it is left alone (default 0.85).
    pub default_busy_target: f64,
    /// Lane address (lower case) to the address of its lead.
    pub leads: BTreeMap<String, String>,
    /// Host (lower case) to its busy-ratio target.
    pub busy_targets: BTreeMap<String, f64>,
    /// Host (lower case) to its lane capacity, the bound of a free lane slot, from
    /// `[fleet.capacity_limits.<host>].lane_capacity`.
    pub lane_capacity: BTreeMap<String, u32>,
    /// The planner session of every project of the program scope.
    pub planner: Option<String>,
    /// The selected program's roster (lower case); `None` for a run without a program. No
    /// action, rung or condition targets a lane outside it.
    pub roster: Option<BTreeSet<String>>,
}

impl Default for TickSettings {
    fn default() -> Self {
        Self {
            governed_program: None,
            stale_pr_after: Duration::from_secs(3 * 3600),
            drain_build_window: Duration::from_secs(300),
            drain_cap: Duration::from_secs(4 * 3600),
            orchestrator: None,
            minder: None,
            standing_orders_path: None,
            default_busy_target: 0.85,
            leads: BTreeMap::new(),
            busy_targets: BTreeMap::new(),
            lane_capacity: BTreeMap::new(),
            planner: None,
            roster: None,
        }
    }
}

fn bad(key: &str, what: &str) -> FleetError {
    FleetError::Config(format!("fleet_tick.{key} must be {what}"))
}

fn secs(table: &toml::Table, key: &str, into: &mut Duration) -> Result<(), FleetError> {
    if let Some(value) = table.get(key) {
        let n = value
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or_else(|| bad(key, "a positive whole number"))?;
        *into = Duration::from_secs(n);
    }
    Ok(())
}

fn text(table: &toml::Table, key: &str) -> Result<Option<String>, FleetError> {
    table
        .get(key)
        .map(|v| {
            v.as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_owned)
                .ok_or_else(|| bad(key, "a non-empty string"))
        })
        .transpose()
}

fn ratio(value: &toml::Value, key: &str) -> Result<f64, FleetError> {
    value
        .as_float()
        .or_else(|| value.as_integer().map(|n| n as f64))
        .filter(|r| r.is_finite() && *r > 0.0 && *r <= 1.0)
        .ok_or_else(|| bad(key, "a ratio in (0, 1]"))
}

fn sub<'a>(table: &'a toml::Table, key: &str) -> Result<Option<&'a toml::Table>, FleetError> {
    table
        .get(key)
        .map(|v| v.as_table().ok_or_else(|| bad(key, "a table")))
        .transpose()
}

/// `lane_capacity` of each `[fleet.capacity_limits.<host>]`, the one lane-capacity setting.
#[implements("FR-038-AC-29")]
fn lane_capacities(file: Option<&toml::Value>) -> Result<BTreeMap<String, u32>, FleetError> {
    let mut out = BTreeMap::new();
    let Some(limits) = file
        .and_then(|f| f.get("fleet"))
        .and_then(|fleet| fleet.get("capacity_limits"))
        .and_then(toml::Value::as_table)
    else {
        return Ok(out);
    };
    for (host, entry) in limits {
        if let Some(value) = entry.get("lane_capacity") {
            let n = value
                .as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    FleetError::Config(format!(
                        "fleet.capacity_limits.{host}.lane_capacity must be a positive whole number"
                    ))
                })?;
            out.insert(host.to_lowercase(), n);
        }
    }
    Ok(out)
}

impl TickSettings {
    /// Governed lanes wait for the assignment and capacity owners to publish their disposition.
    #[implements("FR-1692-AC-3")]
    pub(super) fn legacy_idle_dispatch(&self) -> bool {
        self.governed_program.is_none()
    }

    /// Reads the `[fleet_tick]` table of a parsed configuration file; absent means defaults.
    /// The orchestrator, minder, lane leads and planner come from the program the command
    /// serves, set with [`TickSettings::apply_program`].
    ///
    /// # Errors
    ///
    /// Refuses an unknown key, a key the program registry replaced, and a malformed value.
    #[implements("FR-038-AC-5")]
    #[implements("FR-038-AC-15")]
    #[implements("FR-038-AC-27")]
    pub fn from_toml(file: Option<&toml::Value>) -> Result<Self, FleetError> {
        let mut out = Self {
            lane_capacity: lane_capacities(file)?,
            ..Self::default()
        };
        let Some(table) = file
            .and_then(|f| f.get("fleet_tick"))
            .and_then(toml::Value::as_table)
        else {
            return Ok(out);
        };
        if let Some(key) = table.keys().find(|k| !KNOWN.contains(&k.as_str())) {
            crate::program_registry::refuse_moved([key.as_str()], "fleet_tick.", &MOVED)
                .map_err(FleetError::Config)?;
            return Err(FleetError::Config(format!("unknown key fleet_tick.{key}")));
        }
        secs(table, "stale_pr_after_secs", &mut out.stale_pr_after)?;
        secs(
            table,
            "drain_build_window_secs",
            &mut out.drain_build_window,
        )?;
        secs(table, "drain_cap_secs", &mut out.drain_cap)?;
        out.standing_orders_path = text(table, "standing_orders_path")?.map(PathBuf::from);
        if let Some(value) = table.get("default_busy_target") {
            out.default_busy_target = ratio(value, "default_busy_target")?;
        }
        if let Some(targets) = sub(table, "busy_targets")? {
            for (host, value) in targets {
                out.busy_targets
                    .insert(host.to_lowercase(), ratio(value, "busy_targets")?);
            }
        }
        Ok(out)
    }

    /// Fills the roles, leads and planner from the program.
    #[implements("FR-1574-AC-1", "FR-038-AC-27", "FR-055-AC-9", "FR-038-AC-35")]
    pub fn apply_program(&mut self, program: &crate::program_registry::ProgramDefinition) {
        let scope = program.scope();
        self.governed_program = scope.protected().then(|| program.name().to_owned());
        self.orchestrator.clone_from(&scope.orchestrator);
        self.minder.clone_from(&scope.coordinator);
        self.leads.clear();
        if let Some(coordinator) = &scope.coordinator {
            for lane in &scope.lanes {
                self.leads
                    .insert(lane.address.to_lowercase(), coordinator.clone());
            }
        }
        self.planner.clone_from(&scope.planner);
        self.roster = Some(
            scope
                .lanes
                .iter()
                .map(|lane| lane.address.to_lowercase())
                .collect(),
        );
    }

    /// The role configured for a session address.
    pub fn role_of(&self, addr: &str) -> &'static str {
        let is = |c: &Option<String>| c.as_deref().is_some_and(|a| a.eq_ignore_ascii_case(addr));
        if is(&self.orchestrator) {
            "orchestrator"
        } else if is(&self.minder) {
            "minder"
        } else {
            "other"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-038-AC-27", "FR-019-AC-8")]
    fn roles_leads_and_planner_come_from_the_program_and_old_keys_are_refused() {
        let programs = crate::program_registry::Programs::of([toml::from_str(
            "version = 1\nprogram = \"QSL\"\ncoordinator = \"host-a:QSL:arch\"\n\
             orchestrator = \"host-a:QSL:orch\"\nplanner = \"host-a:QSL:plan\"\n\
             [[lanes]]\naddress = \"host-b:QSL:Lane-1\"\n",
        )
        .unwrap()]);
        let registry = String::new();
        let settings: toml::Value =
            toml::from_str(&format!("{registry}[fleet_tick]\ndrain_cap_secs = 60\n")).unwrap();
        let mut tick = TickSettings::from_toml(Some(&settings)).unwrap();
        tick.apply_program(&crate::program_registry::resolve(&programs, "QSL").unwrap());
        assert_eq!(tick.orchestrator.as_deref(), Some("host-a:QSL:orch"));
        assert_eq!(tick.minder.as_deref(), Some("host-a:QSL:arch"));
        assert_eq!(tick.role_of("HOST-A:qsl:arch"), "minder");
        assert_eq!(tick.leads["host-b:qsl:lane-1"], "host-a:QSL:arch");
        assert_eq!(tick.planner.as_deref(), Some("host-a:QSL:plan"));
        assert_eq!(tick.drain_cap, Duration::from_secs(60));
        for key in ["orchestrator", "minder", "leads", "planners"] {
            let value = if matches!(key, "leads" | "planners") {
                "{ a = \"b:c:d\" }"
            } else {
                "\"b:c:d\""
            };
            let settings: toml::Value =
                toml::from_str(&format!("{registry}[fleet_tick]\n{key} = {value}\n")).unwrap();
            let Err(FleetError::Config(message)) = TickSettings::from_toml(Some(&settings)) else {
                panic!("{key} must be refused");
            };
            assert!(
                message.contains(&format!("fleet_tick.{key} was removed")),
                "{message}"
            );
        }
        assert_eq!(
            TickSettings::from_toml(None).unwrap(),
            TickSettings::default()
        );
    }

    #[test]
    #[trace("FR-038-AC-29")]
    fn lane_capacity_comes_from_capacity_limits_and_the_tick_key_is_refused() {
        let settings: toml::Value = toml::from_str(
            "[fleet.capacity_limits.Host-A]\nlane_capacity = 3\nbuild_slots = 2\n[fleet.capacity_limits.host-b]\nbuild_slots = 1\n",
        )
        .unwrap();
        let tick = TickSettings::from_toml(Some(&settings)).unwrap();
        assert_eq!(
            tick.lane_capacity,
            BTreeMap::from([("host-a".to_owned(), 3)])
        );
        let old: toml::Value = toml::from_str("[fleet_tick.lane_capacity]\nhost-a = 3\n").unwrap();
        let Err(FleetError::Config(message)) = TickSettings::from_toml(Some(&old)) else {
            panic!("the [fleet_tick] lane_capacity key must be refused");
        };
        assert!(
            message.contains("fleet_tick.lane_capacity was removed")
                && message.contains("capacity_limits"),
            "{message}"
        );
    }
}
