// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What a program document stores of its plan. The commands write it and every reader, the
//! schedule view included, reads these types.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

/// The three kinds of item.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Batches that land together. First, because work nearest to landing goes first.
    LandingGroup,
    /// Changes worked as one unit.
    Batch,
    /// One ticket with its pull request.
    Change,
}

impl Kind {
    /// The words messages use.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LandingGroup => "landing group",
            Self::Batch => "batch",
            Self::Change => "change",
        }
    }
}

/// Why an item waits and where it goes when the wait ends.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Wait {
    /// Why.
    pub reason: String,
    /// The person, ticket or item waited on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// Unix milliseconds the wait began.
    pub since_ms: i64,
    /// Who recorded it.
    pub by: String,
    /// The state the item left and returns to.
    pub resumes_to: String,
}

/// Where an item is in its lifecycle, and who has it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    /// The record that declares its lifecycle.
    pub lifecycle: String,
    /// Its state.
    pub state: String,
    /// Unix milliseconds it entered the state.
    pub since_ms: i64,
    /// The lane that holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    /// Its wait, while it waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
    /// Whether its state is one no move leaves, so a reader need not know the lifecycle.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ended: bool,
}

/// The risk level of a change and why it was chosen.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Risk {
    /// A level the change pack's risk record declares.
    pub level: String,
    /// Why the change is at that level.
    pub reason: String,
}

/// What a change reaches, what it waits for and how risky it is, as its lead recorded it before
/// coding. A field that was never given is left out of the document.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Radius {
    /// The tickets that must be finished first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depends_on: Vec<String>,
    /// The repositories it changes, `owner/name`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
    /// The files it changes, by their paths in those repositories.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    /// Its risk level, with the reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk: Option<Risk>,
    /// How many builds it is expected to take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_builds: Option<u32>,
    /// Its size, by the inputs the change pack's risk record declares, such as files.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub size: BTreeMap<String, u64>,
    /// Its yes-or-no complexity factors, by the names the risk record declares.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub complexity: BTreeMap<String, bool>,
    /// What breaks, and for whom, if it goes wrong.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// The time and tokens it is estimated to take; absent while there is no basis for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate: Option<Estimate>,
    /// The time and tokens it took, recorded when its ticket closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actuals: Option<Actuals>,
}

/// The time and tokens a change is estimated to take: the likely amount and a high one. A part
/// that was never given is left out.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Estimate {
    /// Likely seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_likely_s: Option<u64>,
    /// High seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_high_s: Option<u64>,
    /// Likely tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_likely: Option<u64>,
    /// High tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_high: Option<u64>,
}

/// The time and tokens a change took. A part that was never given is left out.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Actuals {
    /// Seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_s: Option<u64>,
    /// Tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u64>,
    /// The files it changed, by their paths in the repositories.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
}

/// One ticket and its pull request in one repository.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    /// The ticket, which is its id.
    pub ticket: String,
    /// `owner/name`.
    pub repository: String,
    /// Its blast radius, once one is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<Radius>,
    /// Its place in its lifecycle.
    pub status: Status,
}

impl Change {
    /// The repositories it changes: its own, then those its radius names.
    #[must_use]
    pub fn repositories(&self) -> Vec<&str> {
        let mut all = vec![self.repository.as_str()];
        for other in self.radius.iter().flat_map(|radius| &radius.repositories) {
            if !all.contains(&other.as_str()) {
                all.push(other);
            }
        }
        all
    }
}

/// Tickets worked as one unit, of one repository or of several.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Batch {
    /// Its id.
    pub name: String,
    /// `owner/name`: the repository of the change it was made with.
    pub repository: String,
    /// The repositories of its other changes, `owner/name`, when they are not `repository`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_repositories: Vec<String>,
    /// Its tickets, in order.
    pub members: Vec<String>,
    /// The yes-or-no facts its operations set, by the pack's declaration.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub facts: BTreeMap<String, bool>,
    /// The head commit of each pull request of its tickets when an operation that records heads
    /// was made, such as its test passing.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub heads: BTreeMap<String, String>,
    /// Its place in its lifecycle.
    pub status: Status,
}

/// A batch in a landing group.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Landing {
    /// The batch.
    pub batch: String,
    /// Unix milliseconds it joined.
    pub joined_ms: i64,
}

/// Batches of one repository that land together.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LandingGroup {
    /// Its id.
    pub name: String,
    /// `owner/name`.
    pub repository: String,
    /// Its batches, in merge order.
    pub members: Vec<Landing>,
    /// The yes-or-no facts its operations set, by the pack's declaration.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub facts: BTreeMap<String, bool>,
    /// The head of the repository's main branch that its test was asked for: recorded when the
    /// group is closed and when it is rebuilt on a main that moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    /// The base its test was last submitted for, so a submitted test is not submitted again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<String>,
    /// The id of the build submitted for `requested`, so it can be read back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submitted: Option<String>,
    /// What that build read back as when it ended without passing, kept because ix-build prunes
    /// finished requests: the failure is reported until the group moves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
    /// Its place in its lifecycle.
    pub status: Status,
}

/// What one command did to one item.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    /// Unix milliseconds.
    pub at_ms: i64,
    /// Who ran the command.
    pub by: String,
    /// The command, such as `batch split`.
    pub command: String,
    /// The item.
    pub item: String,
    /// The operation made, when the command made one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    /// The state before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The state after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// The members the command put in or took out, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub members: Vec<String>,
    /// The other item of the command, or the lane it named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
    /// The reason given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The guard the move names, which was not checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guard_not_checked: Option<String>,
}

impl Event {
    /// Whether the event concerns `item`.
    #[must_use]
    pub fn names(&self, item: &str) -> bool {
        self.item == item
            || self.other.as_deref() == Some(item)
            || self.members.iter().any(|member| member == item)
    }
}

/// A program's plan. The order of each list is the plan order.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// The changes.
    #[serde(default)]
    pub changes: Vec<Change>,
    /// The batches.
    #[serde(default)]
    pub batches: Vec<Batch>,
    /// The landing groups, in landing order.
    #[serde(default)]
    pub landing_groups: Vec<LandingGroup>,
    /// What every command did, oldest first.
    #[serde(default)]
    pub history: Vec<Event>,
}

impl Plan {
    /// Whether nothing was ever planned; the program document then leaves the plan out.
    #[must_use]
    #[implements("FR-075-AC-1")]
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
            && self.batches.is_empty()
            && self.landing_groups.is_empty()
            && self.history.is_empty()
    }

    /// The change of `ticket`.
    #[must_use]
    pub fn change(&self, ticket: &str) -> Option<&Change> {
        self.changes.iter().find(|change| change.ticket == ticket)
    }

    /// The batch named `name`.
    #[must_use]
    pub fn batch(&self, name: &str) -> Option<&Batch> {
        self.batches.iter().find(|batch| batch.name == name)
    }

    /// The landing group named `name`.
    #[must_use]
    pub fn landing_group(&self, name: &str) -> Option<&LandingGroup> {
        self.landing_groups.iter().find(|group| group.name == name)
    }

    /// The kind of the item with this id.
    #[must_use]
    pub fn kind(&self, id: &str) -> Option<Kind> {
        if self.change(id).is_some() {
            Some(Kind::Change)
        } else if self.batch(id).is_some() {
            Some(Kind::Batch)
        } else {
            self.landing_group(id).map(|_| Kind::LandingGroup)
        }
    }

    /// The status of the item with this id.
    #[must_use]
    pub fn status(&self, id: &str) -> Option<&Status> {
        self.change(id)
            .map(|change| &change.status)
            .or_else(|| self.batch(id).map(|batch| &batch.status))
            .or_else(|| self.landing_group(id).map(|group| &group.status))
    }

    /// The status of the item with this id, to change it.
    pub(super) fn status_mut(&mut self, id: &str) -> Option<&mut Status> {
        if let Some(change) = self.changes.iter_mut().find(|change| change.ticket == id) {
            return Some(&mut change.status);
        }
        if let Some(batch) = self.batches.iter_mut().find(|batch| batch.name == id) {
            return Some(&mut batch.status);
        }
        self.landing_groups
            .iter_mut()
            .find(|group| group.name == id)
            .map(|group| &mut group.status)
    }

    /// The ids of `kind`, in plan order.
    #[must_use]
    pub fn ids(&self, kind: Kind) -> Vec<&str> {
        match kind {
            Kind::Change => self.changes.iter().map(|c| c.ticket.as_str()).collect(),
            Kind::Batch => self.batches.iter().map(|b| b.name.as_str()).collect(),
            Kind::LandingGroup => self
                .landing_groups
                .iter()
                .map(|g| g.name.as_str())
                .collect(),
        }
    }
}
