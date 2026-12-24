// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow watch`: appends a reading to the observation log when a change moves (FR-074).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use clap::Args;
use ix_trace_rs::implements;
use serde::Serialize;

use super::evaluate::evaluate;
use super::fsl::Evaluator;
use super::log::{self, Observation, Reading};
use super::observe::{Evidence, observe};
use super::pack::{FactValue, Pack, time_text};
use super::{FlowCode, FlowError, PackArgs, Unavailable, sources};
use crate::fleet::HookKind;
use crate::fleet::contract::relay;
use crate::fleet::github::{ChangePullRequest, PullRequestReads};
use crate::fleet::lane_scope;
use crate::review::ready;

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  stopped by a signal   --once: every source was read
  1                        --once: a source was not read
  3  the pack, the program or the fsl binary is missing or invalid
  4  the log could not be read or written
                           --once: also an fsl run failed or no repository could be read";

/// Newest relay activity events read in one pass.
const LANE_EVENTS: usize = 2_000;

/// `flow watch` inputs.
#[derive(Args, Debug)]
pub struct WatchArgs {
    /// The program whose changes are watched.
    #[arg(long)]
    pub program: String,
    /// The log to append to. It is created when missing.
    #[arg(long, value_name = "FILE")]
    pub log: PathBuf,
    /// The wait between two passes, such as 60s.
    #[arg(long, value_name = "DURATION", default_value = "60s", value_parser = crate::agents::parse_duration)]
    pub interval: u64,
    /// Make one pass and exit.
    #[arg(long)]
    pub once: bool,
    /// Also watch changes merged within this time, such as 24h.
    #[arg(long, value_name = "DURATION", default_value = "24h", value_parser = crate::agents::parse_duration)]
    pub merged_within: u64,
    /// The pack and the evaluator.
    #[command(flatten)]
    pub pack: PackArgs,
}

/// Where a pass reads from.
pub(super) trait Source {
    /// The open pull requests and those merged since, with the time each was read. A repository
    /// that cannot be read is listed in `unavailable`.
    fn list(
        &mut self,
        merged_since: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Result<Vec<(i64, ChangePullRequest)>, FlowError>;

    /// When a lane's turn last ended on each branch, in Unix seconds.
    fn turns_ended(&mut self) -> Result<BTreeMap<String, i64>, String>;

    /// Everything `flow check` reads of the listed changes. A source that fails is listed in
    /// `unavailable`.
    fn read(
        &mut self,
        listed: Vec<(i64, ChangePullRequest)>,
        checked_at: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Evidence;
}

struct Live {
    github: PullRequestReads,
    repositories: Vec<String>,
}

impl Source for Live {
    fn list(
        &mut self,
        merged_since: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Result<Vec<(i64, ChangePullRequest)>, FlowError> {
        sources::listed(&self.github, &self.repositories, merged_since, unavailable)
    }

    fn turns_ended(&mut self) -> Result<BTreeMap<String, i64>, String> {
        lane_scope::connect(sources::RELAY_TIMEOUT)?
            .activity_events(LANE_EVENTS)
            .map(|events| turns_ended(&events))
            .map_err(|error| format!("relay activity stream: {error}"))
    }

    fn read(
        &mut self,
        listed: Vec<(i64, ChangePullRequest)>,
        checked_at: i64,
        unavailable: &mut Vec<Unavailable>,
    ) -> Evidence {
        let pushes = sources::pushes(&self.github, &listed);
        let pull_requests = sources::with_last_push(listed, &pushes);
        let reviews = sources::of_tickets(&pull_requests, sources::review_records);
        sources::of_changes(pull_requests, reviews, checked_at, unavailable)
    }
}

/// When a turn last ended on each branch the events name. An event that does not decode is no
/// trigger.
#[implements("FR-074-AC-5")]
pub(super) fn turns_ended(events: &[String]) -> BTreeMap<String, i64> {
    let mut ended = BTreeMap::<String, i64>::new();
    for (position, json) in events.iter().enumerate() {
        let turn = relay::event(json, position)
            .is_ok_and(|event| matches!(event.event.kind, HookKind::Stop | HookKind::Question));
        if turn
            && let Ok(Some((_, event))) = relay::observed_event(json, position)
            && !event.branch.is_empty()
        {
            let at = ended.entry(event.branch).or_insert(i64::MIN);
            *at = (*at).max(event.server_ms.div_euclid(1000));
        }
    }
    ended
}

/// One appended reading.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(super) struct Appended {
    /// The change.
    pub item: String,
    /// The state of its last reading.
    pub from: Option<String>,
    /// Its state now.
    pub to: Option<String>,
    /// Why it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// What one pass did.
#[derive(Clone, Debug, Serialize)]
pub(super) struct Pass {
    /// `flow-watch/1`.
    pub format: &'static str,
    /// The time of the pass.
    pub at: String,
    /// The changes listed.
    pub listed: usize,
    /// The changes read in full.
    pub read: usize,
    /// The readings appended.
    pub appended: Vec<Appended>,
    /// Sources that were not read.
    pub unavailable: Vec<Unavailable>,
}

impl Pass {
    fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "{}: {} changes listed, {} read, {} readings appended",
            self.at,
            self.listed,
            self.read,
            self.appended.len()
        )];
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        for reading in &self.appended {
            let named = |state: &Option<String>| state.as_deref().unwrap_or("not known").to_owned();
            lines.push(format!(
                "  {}: {} -> {}{}",
                reading.item,
                named(&reading.from),
                named(&reading.to),
                reading
                    .reason
                    .as_ref()
                    .map(|reason| format!(" ({reason})"))
                    .unwrap_or_default()
            ));
        }
        lines.join("\n")
    }
}

/// What the last full read of a change by this process had.
struct Seen {
    pr: ChangePullRequest,
    at: i64,
    /// Whether every source of that read answered.
    whole: bool,
}

impl Seen {
    /// Whether the change must be read again now that the list gives `pr`.
    #[implements("FR-074-AC-1", "FR-074-AC-4")]
    fn moved(&self, pr: &ChangePullRequest) -> bool {
        let mut pr = pr.clone();
        // GitHub computes this anew after each push to the base.
        pr.conflicting = pr.conflicting.or(self.pr.conflicting);
        !self.whole || pr != self.pr
    }
}

/// The line that ends the stay of a change the list no longer has, or `None` when its last
/// reading stands: it has no state, is merged, is in a final state, or its repository was not
/// read in this pass.
#[implements("FR-074-AC-8")]
fn ending(
    pack: &Pack,
    reading: &Reading,
    unavailable: &[Unavailable],
    now: i64,
) -> Option<Observation> {
    let logged = &reading.observation;
    let state = logged.state.as_deref()?;
    let repository = logged
        .item
        .rsplit_once('#')
        .map_or("", |(repository, _)| repository);
    let merged = matches!(logged.facts.get("merged"), Some(FactValue::Boolean(true)));
    let unread = unavailable
        .iter()
        .any(|source| source.source == format!("GitHub pull requests of {repository}"));
    (!merged && !unread && !pack.final_states.contains(state)).then(|| Observation {
        at: time_text(now),
        state: None,
        state_reason: Some(
            "the pull request is neither open nor merged within the watched window".to_owned(),
        ),
        findings: Vec::new(),
        ..logged.clone()
    })
}

/// Whether a change this process has not read moved since its last reading in the log.
#[implements("FR-074-AC-1", "FR-074-AC-2")]
fn moved_since(reading: &Reading, pr: &ChangePullRequest) -> bool {
    let logged = &reading.observation;
    let conflicting = match logged.facts.get("conflicting") {
        Some(FactValue::Boolean(conflicting)) => Some(*conflicting),
        _ => None,
    };
    logged.state.is_none()
        || pr.updated_at >= reading.at
        || (pr.merged_at.is_none() && pr.conflicting.is_some() && pr.conflicting != conflicting)
}

/// The passes of one process.
pub(super) struct Watch<'a, S> {
    source: S,
    pack: &'a Pack,
    evaluator: &'a Evaluator,
    log: &'a Path,
    merged_within: i64,
    seen: BTreeMap<String, Seen>,
}

impl<'a, S: Source> Watch<'a, S> {
    pub(super) fn new(
        source: S,
        pack: &'a Pack,
        evaluator: &'a Evaluator,
        log: &'a Path,
        merged_within: i64,
    ) -> Self {
        Self {
            source,
            pack,
            evaluator,
            log,
            merged_within,
            seen: BTreeMap::new(),
        }
    }

    /// One pass at `now` (Unix seconds).
    #[implements(
        "FR-074-AC-1",
        "FR-074-AC-2",
        "FR-074-AC-3",
        "FR-074-AC-4",
        "FR-074-AC-5"
    )]
    pub(super) fn pass(&mut self, now: i64) -> Result<Pass, FlowError> {
        let last = log::last_readings(self.log, &self.pack.lifecycle)?;
        let mut unavailable = Vec::new();
        let listed = self
            .source
            .list(now.saturating_sub(self.merged_within), &mut unavailable)?;
        let ended = self.source.turns_ended().unwrap_or_else(|reason| {
            unavailable.push(Unavailable {
                source: "relay activity events".to_owned(),
                reason,
            });
            BTreeMap::new()
        });
        // A change the list no longer has ends where its last reading left it.
        let listed_items = listed
            .iter()
            .map(|(_, pr)| item(pr))
            .collect::<BTreeSet<_>>();
        let ends = last
            .iter()
            .filter(|(item, _)| !listed_items.contains(*item))
            .filter_map(|(_, reading)| ending(self.pack, reading, &unavailable, now))
            .collect::<Vec<_>>();
        log::append(self.log, &ends)?;
        let closed = ends
            .into_iter()
            .map(|line| {
                self.seen.remove(&line.item);
                Appended {
                    from: last
                        .get(&line.item)
                        .and_then(|last| last.observation.state.clone()),
                    item: line.item,
                    to: None,
                    reason: line.state_reason,
                }
            })
            .collect::<Vec<_>>();
        let count = listed.len();
        let moved = listed
            .into_iter()
            .filter(|(_, pr)| {
                let item = item(pr);
                let (moved, read_at) = match (self.seen.get(&item), last.get(&item)) {
                    (Some(seen), _) => (seen.moved(pr), seen.at),
                    (None, Some(reading)) => (moved_since(reading, pr), reading.at),
                    (None, None) => return true,
                };
                moved || ended.get(&pr.head_ref).is_some_and(|at| *at >= read_at)
            })
            .collect::<Vec<_>>();
        let mut pass = Pass {
            format: "flow-watch/1",
            at: time_text(now),
            listed: count,
            read: moved.len(),
            appended: closed,
            unavailable,
        };
        if moved.is_empty() {
            return Ok(pass);
        }
        let read = moved.iter().map(|(_, pr)| pr.clone()).collect::<Vec<_>>();
        let mut failed = Vec::new();
        let evidence = self.source.read(moved, now, &mut failed);
        let required = ready::declared(self.pack);
        let assessment = evaluate(self.pack, self.evaluator, observe(&evidence, &required))?;
        let lines = log::observations(self.pack, &assessment, now)
            .into_iter()
            .filter(|line| {
                last.get(&line.item).is_none_or(|last| {
                    (&last.observation.state, &last.observation.findings)
                        != (&line.state, &line.findings)
                })
            })
            .collect::<Vec<_>>();
        log::append(self.log, &lines)?;
        for pr in read {
            // The push record is read per change and is not one of the listed sources.
            let whole = failed.is_empty()
                && evidence.pull_requests.iter().any(|read| {
                    (&read.pr.repository, read.pr.number) == (&pr.repository, pr.number)
                        && read.last_push.value.is_ok()
                });
            self.seen.insert(item(&pr), Seen { pr, at: now, whole });
        }
        let appended: Vec<Appended> = lines
            .into_iter()
            .map(|line: Observation| Appended {
                from: last
                    .get(&line.item)
                    .and_then(|last| last.observation.state.clone()),
                item: line.item,
                to: line.state,
                reason: line.state_reason,
            })
            .collect();
        pass.appended.extend(appended);
        pass.unavailable.append(&mut failed);
        Ok(pass)
    }
}

fn item(pr: &ChangePullRequest) -> String {
    format!("{}#{}", pr.repository, pr.number)
}

/// Calls `pass` until `stop` has a message, `interval` apart. A pass in progress is finished.
///
/// # Errors
///
/// The log could not be read or written. Any other failure of a pass is reported and the next
/// one is tried.
#[implements("FR-074-AC-7")]
pub(super) fn repeat(
    stop: &Receiver<()>,
    interval: Duration,
    mut pass: impl FnMut() -> Result<(), FlowError>,
) -> Result<(), FlowError> {
    loop {
        match pass() {
            Err(error) if error.code == FlowCode::Log => return Err(error),
            Err(error) => eprintln!("{error}"),
            Ok(()) => {}
        }
        match stop.recv_timeout(interval) {
            Err(RecvTimeoutError::Timeout) => {}
            Ok(()) | Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

/// A receiver that gets a message on each SIGTERM and SIGINT, which then no longer end the
/// process.
#[implements("FR-074-AC-7")]
pub(super) fn stop_signals() -> std::io::Result<Receiver<()>> {
    use signal_hook::consts::{SIGINT, SIGTERM};
    let mut signals = signal_hook::iterator::Signals::new([SIGTERM, SIGINT])?;
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for _ in signals.forever() {
            if sender.send(()).is_err() {
                break;
            }
        }
    });
    Ok(receiver)
}

/// Watches until a signal or, with `--once`, makes one pass; false when that pass could not read
/// a source.
#[implements("FR-074-AC-7")]
pub(super) fn run(args: &WatchArgs, json: bool) -> Result<bool, FlowError> {
    let (pack, evaluator) = args.pack.open()?;
    let program = super::resolve_program(&args.program)?;
    let source = Live {
        github: sources::github(),
        repositories: program.repositories(),
    };
    let window = i64::try_from(args.merged_within).unwrap_or(i64::MAX);
    let mut watch = Watch::new(source, &pack, &evaluator, &args.log, window);
    let mut pass = || {
        let pass = watch.pass(sources::now())?;
        if json {
            println!("{}", serde_json::to_string(&pass).unwrap_or_default());
        } else {
            println!("{}", pass.render_text());
        }
        Ok(pass.unavailable.is_empty())
    };
    if args.once {
        return pass();
    }
    let stop = stop_signals()
        .map_err(|error| FlowError::new(FlowCode::Run, format!("signal handler: {error}")))?;
    repeat(&stop, Duration::from_secs(args.interval), || {
        pass().map(|_| ())
    })?;
    Ok(true)
}
