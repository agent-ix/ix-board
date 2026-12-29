// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The rule pack and its recorded cases. Every rule name, title, fact list and limit ix-board
//! prints comes from here.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use chrono::{DateTime, SecondsFormat, Utc};
use ix_trace_rs::implements;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::DeserializeOwned};
use sha2::{Digest, Sha256};

use super::{FlowCode, FlowError};

const PACK_FORMAT: &str = "flow-rule-pack/2";
const CASE_FORMAT: &str = "flow-case/1";

/// The type a rule declares for a fact.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FactType {
    /// Yes or no.
    Boolean,
    /// A whole number.
    Integer,
    /// A moment; null when the event has not happened.
    Time,
}

/// An observed or recorded fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactValue {
    /// Yes or no.
    Boolean(bool),
    /// A whole number.
    Integer(i64),
    /// Unix seconds, or `None` when the event has not happened.
    Time(Option<i64>),
}

impl FactValue {
    /// The type this value has.
    #[must_use]
    pub fn fact_type(self) -> FactType {
        match self {
            Self::Boolean(_) => FactType::Boolean,
            Self::Integer(_) => FactType::Integer,
            Self::Time(_) => FactType::Time,
        }
    }

    /// The value as a case file spells it.
    fn to_json(self) -> serde_json::Value {
        match self {
            Self::Boolean(value) => value.into(),
            Self::Integer(value) => value.into(),
            Self::Time(Some(seconds)) => time_text(seconds).into(),
            Self::Time(None) => serde_json::Value::Null,
        }
    }

    /// Reads a JSON value as `kind`.
    #[implements("FR-071-AC-4")]
    pub(super) fn from_json(value: &serde_json::Value, kind: FactType) -> Result<Self, String> {
        let parsed = match kind {
            FactType::Boolean => value.as_bool().map(Self::Boolean),
            FactType::Integer => value.as_i64().map(Self::Integer),
            FactType::Time if value.is_null() => Some(Self::Time(None)),
            FactType::Time => value
                .as_str()
                .and_then(time_seconds)
                .map(|seconds| Self::Time(Some(seconds))),
        };
        parsed.ok_or_else(|| format!("{value} is not a {kind:?} fact").to_lowercase())
    }
}

/// Unix seconds of RFC 3339 text.
#[must_use]
pub fn time_seconds(text: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|time| time.timestamp())
}

/// RFC 3339 UTC text of Unix seconds.
#[must_use]
pub fn time_text(seconds: i64) -> String {
    DateTime::<Utc>::from_timestamp(seconds, 0).map_or_else(
        || seconds.to_string(),
        |time| time.to_rfc3339_opts(SecondsFormat::Secs, true),
    )
}

impl std::fmt::Display for FactValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Boolean(value) => write!(f, "{value}"),
            Self::Integer(value) => write!(f, "{value}"),
            Self::Time(Some(seconds)) => f.write_str(&time_text(*seconds)),
            Self::Time(None) => f.write_str("not happened"),
        }
    }
}

impl Serialize for FactValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for FactValue {
    /// Reads a value as [`FactValue::to_json`] spells it.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let kind = match &value {
            serde_json::Value::Bool(_) => FactType::Boolean,
            serde_json::Value::Number(_) => FactType::Integer,
            _ => FactType::Time,
        };
        Self::from_json(&value, kind).map_err(serde::de::Error::custom)
    }
}

/// One rule as `pack.json` lists it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The name of its FSL clause.
    pub clause: String,
    /// What the rule says.
    pub title: String,
    /// The FSL object type it is checked on.
    #[serde(rename = "type")]
    pub object_type: String,
    /// The FSL population holding the object.
    pub population: String,
    /// The facts it reads.
    pub facts: BTreeMap<String, FactType>,
    /// The limit it uses, by name.
    #[serde(default)]
    pub limit: Option<String>,
}

/// An event trigger of an operation: `<source>.<kind>`, matching every event of that kind, or
/// an event of that kind whose payload fields equal the values named.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum Trigger {
    /// Every event of this kind.
    Kind(String),
    /// An event of `event` whose payload matches.
    Payload(PayloadTrigger),
}

/// A trigger that names payload values.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PayloadTrigger {
    /// The event kind, `<source>.<kind>`.
    pub event: String,
    /// The payload fields that must equal a value; a list means any of its values.
    pub payload: BTreeMap<String, serde_json::Value>,
}

impl Trigger {
    /// The event kind the trigger matches.
    #[must_use]
    pub fn event(&self) -> &str {
        match self {
            Self::Kind(event) => event,
            Self::Payload(trigger) => &trigger.event,
        }
    }

    /// Whether an event of `kind` with `payload` makes this trigger fire.
    #[must_use]
    pub fn matches(&self, kind: &str, payload: &serde_json::Value) -> bool {
        match self {
            Self::Kind(event) => event == kind,
            Self::Payload(trigger) => {
                trigger.event == kind
                    && trigger.payload.iter().all(|(field, wanted)| {
                        payload.get(field).is_some_and(|actual| match wanted {
                            serde_json::Value::Array(any_of) => any_of.contains(actual),
                            value => value == actual,
                        })
                    })
            }
        }
    }

    /// What is wrong with the trigger, if anything.
    fn problem(&self) -> Option<String> {
        let event = self.event();
        let named = event
            .split_once('.')
            .is_some_and(|(source, kind)| !source.is_empty() && !kind.is_empty());
        if !named {
            return Some(format!("trigger {event:?} is not <source>.<kind>"));
        }
        match self {
            Self::Payload(trigger) if trigger.payload.is_empty() => {
                Some(format!("trigger {event} names no payload value"))
            }
            Self::Payload(trigger) => trigger.payload.iter().find_map(|(field, wanted)| {
                matches!(wanted, serde_json::Value::Array(any_of) if any_of.is_empty())
                    .then(|| format!("trigger {event} lists no value for {field}"))
            }),
            Self::Kind(_) => None,
        }
    }
}

/// A move made when a fact is seen after the state it follows: one move from any of `from` to
/// `to`, outside the proven path of the lifecycle.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LateDiscovery {
    /// The operation's name.
    pub operation: String,
    /// The states it may be made from.
    pub from: Vec<String>,
    /// The state it leads to.
    pub to: String,
    /// Derived facts that must hold for the move.
    #[serde(default)]
    pub when: BTreeMap<String, bool>,
    /// The events that show the fact.
    pub on: Vec<Trigger>,
    /// The facts the move sets or clears.
    #[serde(default)]
    pub sets: BTreeMap<String, bool>,
}

/// What a pack declares about one lifecycle operation.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    /// Whether the operation ends the item for good, so that the forecasts naming it are void.
    #[serde(default)]
    pub cancels: bool,
    /// The facts the operation sets or clears; every other fact stays as it was. Naming an
    /// operation here is also what makes its guard checked: a guard is a rule of the pack on the
    /// facts as they are after the move.
    #[serde(default)]
    pub sets: BTreeMap<String, bool>,
    /// The rules that make the operation due when any of them is broken. An operation with none
    /// needs judgement and is never made by the controller.
    #[serde(default)]
    pub when_broken: Vec<String>,
    /// Facts that must all have these values, as the sources read them, for the operation to be
    /// due. `all_members_merged` of a batch or a landing group is supplied by the plan: true when
    /// every member's pull requests are merged. An operation with neither this nor `when_broken`
    /// is never made by the controller.
    #[serde(default)]
    pub when: BTreeMap<String, bool>,
    /// Whether the operation records the head of the repository's main branch as the base of a
    /// landing group. Without that record `base_is_main` cannot be told.
    #[serde(default)]
    pub records_base: bool,
    /// Whether the operation records the head commit of every pull request of a batch. The facts
    /// it `sets` as true then hold only while those pull requests are still at that head.
    #[serde(default)]
    pub records_head: bool,
    /// The operation the members of a landing group make together with this one.
    #[serde(default)]
    pub members_make: Option<String>,
    /// The command the controller runs to ask for the test of a landing group that waits for one,
    /// as program and arguments. `{program}`, `{group}`, `{repository}`, `{base}`, `{group_head}`
    /// (the recorded main head: the one commit of the test that exists before it is asked for) and
    /// `{members}` (the batches in merge order, joined by commas) are replaced inside an argument;
    /// an argument that is exactly `{member_tickets}` becomes `--ticket <KEY>` and one that is
    /// exactly `{member_heads}` becomes `--head <KEY>=<commit>`, for each member ticket with an
    /// open pull request in the group's repository. Without one the request is only reported.
    #[serde(default)]
    pub asks: Vec<String>,
    /// The command the controller runs to read back the build `asks` submitted, as program and
    /// arguments; `{submitted}` is the id the ask printed. Its first line starts with `failed` when
    /// the build ended without passing, and the controller then reports it; anything else is not a
    /// failure. Without one a submitted build is not read back.
    #[serde(default)]
    pub reads: Vec<String>,
    /// Whether the move is made on an item when it is given to a lane, so recording an assignment
    /// carries the item through the moves the assignment implies. The moves are made one after
    /// another from the item's state, each only where the lifecycle declares it.
    #[serde(default)]
    pub on_assign: bool,
    /// Whether the move records what happened outside the plan, so that the plan reached the
    /// state after the fact: its event is marked as reached before recording, and nothing is
    /// known of when it was reached.
    #[serde(default)]
    pub observes: bool,
    /// The events that make the operation; empty means only a command or a person makes it.
    #[serde(default)]
    pub on: Vec<Trigger>,
    /// Whether the move leads to the state the item held before it was blocked.
    #[serde(default)]
    pub returns_to_previous: bool,
}

/// How the controller forms the container of an item kind from items that are not in one.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Formation {
    /// The state a member must be in, by the lifecycle of its kind.
    pub member_state: String,
    /// What a formed container is named before the name of its first member.
    pub name_prefix: String,
}

/// The review methods a pack requires of every change.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RequiredReviewsFile {
    /// Prose for the reader of the pack.
    #[serde(default, rename = "about")]
    _about: Option<String>,
    methods: Vec<String>,
}

impl RequiredReviewsFile {
    /// The methods, or what is wrong with the list. A marker's value holds no blank, so a method
    /// with one could never have a record.
    #[implements("FR-071-AC-1")]
    fn checked(self) -> Result<Vec<String>, String> {
        if self.methods.is_empty() {
            return Err("required_reviews lists no method".to_owned());
        }
        let mut seen = BTreeSet::new();
        for method in &self.methods {
            if method.is_empty() || method.contains(char::is_whitespace) {
                return Err(format!("required_reviews has the blank method {method:?}"));
            }
            if !seen.insert(method) {
                return Err(format!("required_reviews lists {method} twice"));
            }
        }
        Ok(self.methods)
    }
}

/// One risk level of a change, as the pack's risk record declares it. The record lists the levels
/// lowest first, so a level's place in the list is its rank.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RiskLevel {
    /// Its name, which a change's blast radius records.
    pub name: String,
    /// The conditions that put a change at this level, any one of them; prose for the planner.
    pub any_of: Vec<String>,
    /// Whether a change at this level needs a design check before coding.
    pub design_check: bool,
    /// The review methods a change at this level must have a record of; every method of
    /// `required_reviews` among them.
    pub review_methods: Vec<String>,
    /// The coder a change at this level is given.
    pub coder: String,
    /// The reviewer a change at this level is given.
    pub reviewer: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RiskFile {
    /// The record the levels are copied from; prose for the reader of the pack.
    #[serde(default, rename = "source")]
    _source: Option<String>,
    /// Prose for the reader of the pack.
    #[serde(default, rename = "about")]
    _about: Option<String>,
    levels: Vec<RiskLevel>,
    /// The names a change's size is recorded by.
    #[serde(default)]
    size_inputs: Vec<String>,
    /// The names of a change's yes-or-no complexity factors.
    #[serde(default)]
    complexity_factors: Vec<String>,
}

/// Refuses a blank, spaced or repeated name in a list of the risk record.
fn check_names(list: &str, names: &[String]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for name in names {
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(format!("{list} has the blank or spaced name {name:?}"));
        }
        if !seen.insert(name.as_str()) {
            return Err(format!("{list} lists {name} twice"));
        }
    }
    Ok(())
}

impl RiskFile {
    /// The record, or what is wrong with it. A level may add review methods to the ones every
    /// change needs, never leave one out.
    #[implements("FR-081-AC-1")]
    fn checked(self, floor: &[String]) -> Result<Self, String> {
        if self.levels.is_empty() {
            return Err("it declares no risk level".to_owned());
        }
        check_names("size_inputs", &self.size_inputs)?;
        check_names("complexity_factors", &self.complexity_factors)?;
        let mut names = BTreeSet::new();
        for level in &self.levels {
            if level.name.is_empty() || level.name.contains(char::is_whitespace) {
                return Err(format!(
                    "the risk level name {:?} is blank or holds a space",
                    level.name
                ));
            }
            if !names.insert(level.name.as_str()) {
                return Err(format!("risk level {} is declared twice", level.name));
            }
            let mut methods = BTreeSet::new();
            for method in &level.review_methods {
                if method.is_empty() || method.contains(char::is_whitespace) {
                    return Err(format!(
                        "risk level {} has the blank review method {method:?}",
                        level.name
                    ));
                }
                if !methods.insert(method.as_str()) {
                    return Err(format!("risk level {} lists {method} twice", level.name));
                }
            }
            if let Some(missing) = floor
                .iter()
                .find(|method| !methods.contains(method.as_str()))
            {
                return Err(format!(
                    "risk level {} leaves out {missing}, which required_reviews requires of every \
                     change",
                    level.name
                ));
            }
        }
        Ok(self)
    }
}

/// What a measure reads from the observation log.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasureKind {
    /// The median seconds a subject stayed in `state`.
    DwellMedian,
    /// The longest seconds a subject stayed in `state`.
    DwellMax,
    /// How many subjects broke `rule`.
    ViolatingItems,
}

/// One measure the pack declares. The report holds no target of its own; a missing owner, source,
/// target or reading is shown as missing.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    /// Its id.
    pub id: String,
    /// What it measures.
    pub title: String,
    /// What it reads.
    pub kind: MeasureKind,
    /// The state of a dwell measure.
    #[serde(default)]
    pub state: Option<String>,
    /// The rule's clause of a violation measure.
    #[serde(default)]
    pub rule: Option<String>,
    /// Who answers for it.
    #[serde(default)]
    pub owner: Option<String>,
    /// Where its reading comes from.
    #[serde(default)]
    pub source: Option<String>,
    /// The most it may be: seconds for a dwell, a count for violations.
    #[serde(default)]
    pub target: Option<i64>,
}

/// The part of an exported lifecycle the report reads.
#[derive(Debug, Deserialize)]
struct LifecycleFile {
    states: Vec<String>,
    moves: Vec<LifecycleMove>,
}

#[derive(Debug, Deserialize)]
struct LifecycleMove {
    from: String,
    #[serde(rename = "to")]
    _to: String,
}

impl LifecycleFile {
    /// The states no move leaves.
    fn finals(&self) -> BTreeSet<String> {
        self.states
            .iter()
            .filter(|state| !self.moves.iter().any(|step| &step.from == *state))
            .cloned()
            .collect()
    }
}

const MEASURES_FORMAT: &str = "flow-measures/1";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeasuresFile {
    format: String,
    measures: Vec<Measure>,
}

/// How a pack names the state of a subject from its facts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatesFile {
    /// Prose for the reader of the pack.
    #[serde(default, rename = "about")]
    _about: Option<String>,
    #[serde(default)]
    entered_as: Option<String>,
    first_match: Vec<StatePattern>,
}

/// One entry of a pack's state list.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatePattern {
    /// The state it names.
    pub state: String,
    /// The value each fact must have, spelled as in a case file.
    pub when: BTreeMap<String, serde_json::Value>,
    /// The times the start of the state is read from: the latest that happened.
    #[serde(default)]
    pub entered_from: Vec<String>,
}

impl StatePattern {
    /// Whether `facts` match; `None` when that depends on a fact that was not read. A fact that
    /// was read and differs settles it, whatever else is missing.
    pub(super) fn matches(&self, facts: &BTreeMap<String, FactValue>) -> Option<bool> {
        let mut unread = false;
        for (name, wanted) in &self.when {
            match facts.get(name) {
                Some(value) if value.to_json() == *wanted => {}
                Some(_) => return Some(false),
                None => unread = true,
            }
        }
        (!unread).then_some(true)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PackFile {
    format: String,
    lifecycle: String,
    #[serde(default)]
    lifecycle_file: Option<String>,
    process: String,
    domain: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    rules_file: Option<String>,
    #[serde(default)]
    limits_file: Option<String>,
    #[serde(default)]
    risk_file: Option<String>,
    #[serde(default)]
    limit_type: String,
    #[serde(default)]
    limit_population: String,
    #[serde(default)]
    limit_field: String,
    #[serde(default)]
    rules: Vec<Rule>,
    #[serde(default)]
    states: Option<StatesFile>,
    #[serde(default)]
    required_reviews: Option<RequiredReviewsFile>,
    #[serde(default)]
    measures_file: Option<String>,
    #[serde(default)]
    operations: BTreeMap<String, Operation>,
    #[serde(default)]
    formation: Option<Formation>,
    #[serde(default)]
    late_discovery: Vec<LateDiscovery>,
    #[serde(default)]
    closes_ticket: BTreeMap<String, bool>,
    /// Prose for the reader of the pack.
    #[serde(default, rename = "fact_types")]
    _fact_types: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitsFile {
    #[serde(rename = "source")]
    _source: String,
    values: BTreeMap<String, i64>,
}

/// A limit by name with its amount from the pack.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Limit {
    /// The limit's name.
    pub name: String,
    /// Its amount; seconds for a time.
    pub amount: i64,
}

/// A loaded rule pack.
#[derive(Clone, Debug)]
pub struct Pack {
    /// Content identity of the pack manifest read by this reader.
    pub(crate) fingerprint: String,
    /// Its directory, absolute.
    pub dir: PathBuf,
    /// The record that declares the lifecycle the rules are from.
    pub lifecycle: String,
    /// The exported lifecycle the pack names, absolute.
    pub lifecycle_file: Option<PathBuf>,
    /// The record that declares the limits.
    pub process: String,
    /// The FSL domain.
    pub domain: String,
    /// The FSL model file, absolute.
    pub model: PathBuf,
    /// The FSL rules file, absolute.
    pub rules_file: PathBuf,
    /// The FSL type of a limit object.
    pub limit_type: String,
    /// The FSL population of limit objects.
    pub limit_population: String,
    /// The field holding a limit's amount.
    pub limit_field: String,
    /// Amounts by limit name.
    pub limits: BTreeMap<String, i64>,
    /// The rules, in pack order.
    pub rules: Vec<Rule>,
    /// The state list, first match first; empty when the pack has none.
    pub states: Vec<StatePattern>,
    /// The fact that says when a subject entered its state.
    pub entered_as: Option<String>,
    /// The review methods every change must have a record of for its head; empty when the pack
    /// names none.
    pub required_reviews: Vec<String>,
    /// The risk levels of a change, lowest first; empty when the pack names no risk record.
    pub risk_levels: Vec<RiskLevel>,
    /// The names a change's size is recorded by, from the risk record; empty without one.
    pub size_inputs: Vec<String>,
    /// The names of a change's yes-or-no complexity factors, from the risk record; empty without
    /// one.
    pub complexity_factors: Vec<String>,
    /// The states of the lifecycle file that no move leaves; empty without a lifecycle file.
    pub final_states: BTreeSet<String>,
    /// The measures the report reads; empty when the pack declares none.
    pub measures: Vec<Measure>,
    /// What the pack declares about operations, by operation name.
    pub operations: BTreeMap<String, Operation>,
    /// How the controller forms this kind of container, when the pack says so.
    pub formation: Option<Formation>,
    /// The moves made when a fact is seen after the state it follows; empty when the pack
    /// declares none.
    pub late_discovery: Vec<LateDiscovery>,
    /// Facts that, all holding as the sources read them, make the controller close the ticket
    /// of a change in the tracker; empty when it never does.
    pub closes_ticket: BTreeMap<String, bool>,
}

fn invalid(path: &Path, reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(
        FlowCode::Pack,
        format!("rule pack {}: {reason}", path.display()),
    )
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, FlowError> {
    let text = std::fs::read_to_string(path).map_err(|error| invalid(path, error))?;
    serde_json::from_str(&text).map_err(|error| invalid(path, error))
}

impl Pack {
    /// Loads and checks the pack in `dir`.
    ///
    /// # Errors
    ///
    /// [`FlowCode::Pack`] naming the file that is missing or malformed.
    #[implements("FR-071-AC-1")]
    pub fn load(dir: &Path) -> Result<Self, FlowError> {
        let dir = dir.canonicalize().map_err(|error| invalid(dir, error))?;
        let path = dir.join("pack.json");
        let bytes = std::fs::read(&path).map_err(|error| invalid(&path, error))?;
        let file: PackFile =
            serde_json::from_slice(&bytes).map_err(|error| invalid(&path, error))?;
        if file.format != PACK_FORMAT {
            return Err(invalid(
                &path,
                format!("format {} is not {PACK_FORMAT}", file.format),
            ));
        }
        // A pack may be only a lifecycle and its triggers: the model, rules and limits are needed
        // only for the rules it lists, and the limits only for a rule that names one.
        if !file.rules.is_empty() && (file.model.is_none() || file.rules_file.is_none()) {
            return Err(invalid(
                &path,
                "it lists rules and names no model or rules file",
            ));
        }
        let limits_file = file.limits_file.as_deref().unwrap_or("limits.json");
        let limits = match &file.limits_file {
            Some(name) => read_json::<LimitsFile>(&dir.join(name))?.values,
            None => {
                if file.rules.iter().any(|rule| rule.limit.is_some()) {
                    return Err(invalid(
                        &path,
                        "a rule names a limit and the pack names no limits file",
                    ));
                }
                BTreeMap::new()
            }
        };
        if file.rules.iter().any(|rule| rule.limit.is_some())
            && (file.limit_type.is_empty()
                || file.limit_population.is_empty()
                || file.limit_field.is_empty())
        {
            return Err(invalid(
                &path,
                "a rule names a limit and the pack gives no limit_type, limit_population or limit_field",
            ));
        }
        let mut clauses = BTreeSet::new();
        let mut types = BTreeMap::new();
        for rule in &file.rules {
            for (fact, kind) in &rule.facts {
                if types
                    .insert(fact, *kind)
                    .is_some_and(|other| other != *kind)
                {
                    return Err(invalid(&path, format!("fact {fact} has two types")));
                }
            }
            if !clauses.insert(rule.clause.as_str()) {
                return Err(invalid(
                    &path,
                    format!("rule {} is listed twice", rule.clause),
                ));
            }
            if let Some(limit) = &rule.limit
                && !limits.contains_key(limit)
            {
                return Err(invalid(
                    &path,
                    format!(
                        "rule {} uses limit {limit}, which {} does not give",
                        rule.clause, limits_file
                    ),
                ));
            }
        }
        for (name, operation) in &file.operations {
            if let Some(clause) = operation
                .when_broken
                .iter()
                .find(|clause| !clauses.contains(clause.as_str()))
            {
                return Err(invalid(
                    &path,
                    format!("operation {name} is due when {clause} is broken, and no rule has it"),
                ));
            }
            if !operation.reads.is_empty() && operation.asks.is_empty() {
                return Err(invalid(
                    &path,
                    format!(
                        "operation {name} declares a command to read a build back and asks for none"
                    ),
                ));
            }
            if !operation.asks.is_empty() && !operation.records_base {
                return Err(invalid(
                    &path,
                    format!("operation {name} declares a command to ask with and records no base"),
                ));
            }
            if let Some(problem) = operation.on.iter().find_map(Trigger::problem) {
                return Err(invalid(&path, format!("operation {name}: {problem}")));
            }
        }
        let mut late = BTreeSet::new();
        for entry in &file.late_discovery {
            let name = &entry.operation;
            if !late.insert(name.as_str()) || file.operations.contains_key(name) {
                return Err(invalid(
                    &path,
                    format!("late discovery {name} repeats an operation name"),
                ));
            }
            if entry.from.is_empty() || entry.on.is_empty() {
                return Err(invalid(
                    &path,
                    format!("late discovery {name} needs from states and on events"),
                ));
            }
            if let Some(problem) = entry.on.iter().find_map(Trigger::problem) {
                return Err(invalid(&path, format!("late discovery {name}: {problem}")));
            }
        }
        let (states, entered_as) = file.states.map_or_else(
            || (Vec::new(), None),
            |states| (states.first_match, states.entered_as),
        );
        if entered_as.is_none()
            && let Some(entry) = states.iter().find(|entry| !entry.entered_from.is_empty())
        {
            return Err(invalid(
                &path,
                format!("state {} has entered_from without entered_as", entry.state),
            ));
        }
        let required_reviews = file
            .required_reviews
            .map(RequiredReviewsFile::checked)
            .transpose()
            .map_err(|reason| invalid(&path, reason))?
            .unwrap_or_default();
        let risk = match &file.risk_file {
            Some(name) => {
                let path = dir.join(name);
                read_json::<RiskFile>(&path)?
                    .checked(&required_reviews)
                    .map_err(|reason| invalid(&path, reason))?
            }
            None => RiskFile::default(),
        };
        let measures = match &file.measures_file {
            Some(name) => {
                let path = dir.join(name);
                let measures: MeasuresFile = read_json(&path)?;
                if measures.format != MEASURES_FORMAT {
                    return Err(invalid(
                        &path,
                        format!("format {} is not {MEASURES_FORMAT}", measures.format),
                    ));
                }
                let mut ids = BTreeSet::new();
                for measure in &measures.measures {
                    let known = |wanted: &Option<String>, found: bool, what: &str| match wanted {
                        Some(_) if found => Ok(()),
                        Some(name) => Err(invalid(
                            &path,
                            format!(
                                "measure {} names {what} {name}, which the pack lacks",
                                measure.id
                            ),
                        )),
                        None => Err(invalid(
                            &path,
                            format!("measure {} needs a {what}", measure.id),
                        )),
                    };
                    if !ids.insert(measure.id.as_str()) {
                        return Err(invalid(
                            &path,
                            format!("measure {} is listed twice", measure.id),
                        ));
                    }
                    match measure.kind {
                        MeasureKind::ViolatingItems => known(
                            &measure.rule,
                            file.rules
                                .iter()
                                .any(|rule| Some(&rule.clause) == measure.rule.as_ref()),
                            "rule",
                        )?,
                        MeasureKind::DwellMedian | MeasureKind::DwellMax => known(
                            &measure.state,
                            states
                                .iter()
                                .any(|entry| Some(&entry.state) == measure.state.as_ref()),
                            "state",
                        )?,
                    }
                }
                measures.measures
            }
            None => Vec::new(),
        };
        let source = |name: &str| {
            let path = dir.join(name);
            if path.is_file() {
                Ok(path)
            } else {
                Err(invalid(&path, "no such file"))
            }
        };
        let lifecycle_file = file.lifecycle_file.as_deref().map(source).transpose()?;
        let final_states = match &lifecycle_file {
            Some(path) => read_json::<LifecycleFile>(path)?.finals(),
            None => BTreeSet::new(),
        };
        Ok(Self {
            fingerprint: format!("{:x}", Sha256::digest(bytes)),
            model: file
                .model
                .as_deref()
                .map_or_else(|| Ok(PathBuf::new()), source)?,
            rules_file: file
                .rules_file
                .as_deref()
                .map_or_else(|| Ok(PathBuf::new()), source)?,
            lifecycle_file,
            final_states,
            lifecycle: file.lifecycle,
            process: file.process,
            domain: file.domain,
            limit_type: file.limit_type,
            limit_population: file.limit_population,
            limit_field: file.limit_field,
            limits,
            rules: file.rules,
            states,
            entered_as,
            required_reviews,
            risk_levels: risk.levels,
            size_inputs: risk.size_inputs,
            complexity_factors: risk.complexity_factors,
            measures,
            operations: file.operations,
            formation: file.formation,
            late_discovery: file.late_discovery,
            closes_ticket: file.closes_ticket,
            dir,
        })
    }

    /// The limit `rule` uses.
    #[must_use]
    pub fn limit(&self, rule: &Rule) -> Option<Limit> {
        let name = rule.limit.as_ref()?;
        Some(Limit {
            name: name.clone(),
            amount: *self.limits.get(name)?,
        })
    }

    /// The entry that names the state for `facts`: the first that matches. `None` when the pack
    /// has no state list, no entry matches, or a fact that was not read decides an entry before
    /// the first match.
    #[must_use]
    #[implements("FR-071-AC-12")]
    pub fn state(&self, facts: &BTreeMap<String, FactValue>) -> Option<&StatePattern> {
        for pattern in &self.states {
            if pattern.matches(facts)? {
                return Some(pattern);
            }
        }
        None
    }

    /// The risk level named `name`, with its rank: its place in the risk record, lowest first.
    #[must_use]
    #[implements("FR-081-AC-1")]
    pub fn risk_level(&self, name: &str) -> Option<(usize, &RiskLevel)> {
        self.risk_levels
            .iter()
            .enumerate()
            .find(|(_, level)| level.name == name)
    }

    /// The type the pack's rules declare for `fact`.
    pub(super) fn fact_type(&self, fact: &str) -> Option<FactType> {
        self.rules
            .iter()
            .find_map(|rule| rule.facts.get(fact).copied())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseFile {
    format: String,
    case: String,
    title: String,
    #[serde(rename = "source")]
    _source: String,
    facts: BTreeMap<String, serde_json::Value>,
    expect: BTreeMap<String, String>,
}

/// One recorded case: the facts of one subject at one moment and the results it expects.
#[derive(Clone, Debug)]
pub struct Case {
    /// Its name.
    pub name: String,
    /// What it records.
    pub title: String,
    /// The facts, without those that could not be read.
    pub facts: BTreeMap<String, FactValue>,
    /// The expected verdict per clause.
    pub expect: BTreeMap<String, super::fsl::Verdict>,
}

/// Loads every case of the pack, ordered by file name.
///
/// # Errors
///
/// [`FlowCode::Pack`] when there is no case, or a case is malformed or names a clause, fact or
/// result category the pack does not have. A pack that lists no rule has nothing to replay and
/// gives no case.
#[implements("FR-071-AC-4")]
pub fn load_cases(pack: &Pack) -> Result<Vec<Case>, FlowError> {
    if pack.rules.is_empty() {
        return Ok(Vec::new());
    }
    let dir = pack.dir.join("cases");
    let mut paths = std::fs::read_dir(&dir)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.path()))
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| invalid(&dir, error))?;
    paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "json")
    });
    paths.sort();
    if paths.is_empty() {
        return Err(invalid(&dir, "it holds no case"));
    }
    paths.iter().map(|path| load_case(pack, path)).collect()
}

#[implements("FR-071-AC-4")]
fn load_case(pack: &Pack, path: &Path) -> Result<Case, FlowError> {
    let file: CaseFile = read_json(path)?;
    if file.format != CASE_FORMAT {
        return Err(invalid(
            path,
            format!("format {} is not {CASE_FORMAT}", file.format),
        ));
    }
    let mut facts = BTreeMap::new();
    for (name, value) in &file.facts {
        let kind = pack
            .fact_type(name)
            .ok_or_else(|| invalid(path, format!("no rule reads the fact {name}")))?;
        let value = FactValue::from_json(value, kind)
            .map_err(|error| invalid(path, format!("fact {name}: {error}")))?;
        facts.insert(name.clone(), value);
    }
    if file.expect.is_empty() {
        return Err(invalid(path, "it expects no result"));
    }
    let mut expect = BTreeMap::new();
    for (clause, category) in file.expect {
        if !pack.rules.iter().any(|rule| rule.clause == clause) {
            return Err(invalid(path, format!("the pack has no rule {clause}")));
        }
        let verdict = super::fsl::Verdict::from_category(&category)
            .ok_or_else(|| invalid(path, format!("{category} is not a result category")))?;
        expect.insert(clause, verdict);
    }
    Ok(Case {
        name: file.case,
        title: file.title,
        facts,
        expect,
    })
}
