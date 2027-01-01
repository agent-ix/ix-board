// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the log measured of builds and workers.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::Basis;
use crate::{
    factory::{
        event::{BuildOutcome, BuildSubjectKind, Event, Payload},
        fold::{FoldKind, sort_key},
        model::{Source, Subject, TimeQuality},
    },
    plan::document::{Batch, Plan},
    program_review::LaneRef,
};

/// How long a lane that gives no sign still counts as there.
const THERE_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// The run time of builds of one set of targets.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildTime {
    /// The set of targets.
    pub targets: Vec<String>,
    /// Measured with enough builds, else unknown.
    pub basis: Basis,
    /// Finished builds of exactly these targets.
    pub found: usize,
    /// How many a forecast needs.
    pub needed: usize,
    /// The median run time of those found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_run_ms: Option<i64>,
    /// The median wait for a machine, of those whose queue time is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_wait_ms: Option<i64>,
}

/// The general lanes of the roster, and those that the log shows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workers {
    /// How many the roster has.
    pub roster: usize,
    /// How many gave a sign in the days before the cut.
    pub seen: usize,
    /// Those that the schedule leaves out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
}

#[derive(Default)]
struct Build {
    /// The tickets and batches that it served.
    subjects: BTreeSet<(FoldKind, String)>,
    /// The landing groups that it tested.
    groups: BTreeSet<String>,
    /// What the batch built for, and its targets.
    purpose: Option<String>,
    targets: BTreeSet<String>,
    queued: Option<i64>,
    /// Without an exact time it is known and has none.
    admitted: Option<Option<i64>>,
    started: Option<i64>,
    ended: Option<i64>,
    ran: bool,
}

impl Build {
    /// When it got its machine.
    fn from(&self) -> Option<i64> {
        self.admitted.unwrap_or(self.started)
    }

    /// From the moment that it has its machine until it ends.
    fn held(&self) -> Option<(i64, i64)> {
        let from = self.from()?;
        self.ended.filter(|end| from <= *end).map(|end| (from, end))
    }

    fn wait(&self) -> Option<(i64, i64)> {
        // A build that ran had a machine, though the log may not say since when.
        let never = self.ended.filter(|_| !self.ran);
        let until = self.from().or(never)?;
        self.queued
            .filter(|from| *from <= until)
            .map(|from| (from, until))
    }
}

/// The time of a stay in which builds ran, and in which they only waited.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Split {
    pub runs: Vec<Ran>,
    pub waited: i64,
}

/// A time in which builds had a machine.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Ran {
    pub ms: i64,
    /// What it was for, when it is one whole build of a batch.
    pub purpose: Option<String>,
}

/// The builds that the log shows.
pub(super) struct Builds {
    builds: Vec<Build>,
    /// The run times for a set of targets, in the order of the requests.
    runs: BTreeMap<BTreeSet<String>, Vec<i64>>,
    waits: BTreeMap<BTreeSet<String>, Vec<i64>>,
    minimum: usize,
}

/// The measured run times that stand in for the runs of a sample.
#[derive(Clone, Debug, Default)]
pub(super) struct Measures {
    /// For each purpose that the plan of the batch names.
    known: BTreeMap<String, Option<Arc<[i64]>>>,
    /// For any other purpose: the targets of its checks.
    other: Option<Arc<[i64]>>,
}

impl Measures {
    pub(super) fn of(&self, run: &Ran) -> Arc<[i64]> {
        let purpose = run.purpose.as_ref();
        purpose
            .and_then(|purpose| self.known.get(purpose).unwrap_or(&self.other).clone())
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(super) fn all(runs: &[i64]) -> Self {
        Self {
            known: BTreeMap::new(),
            other: Some(runs.into()),
        }
    }
}

fn time(event: &Event) -> i64 {
    event.event_time.unwrap_or(event.observed_time).millis()
}

/// The batches of each landing group over time. A batch can leave a group, or join it after a test.
struct Groups<'a> {
    plan: &'a Plan,
    orders: BTreeMap<&'a str, Vec<(i64, Vec<String>)>>,
}

impl<'a> Groups<'a> {
    fn new(plan: &'a Plan, events: &[&'a Event]) -> Self {
        let mut orders = BTreeMap::<_, Vec<_>>::new();
        for event in events {
            if let Payload::PlanOrderSet(set) = &event.payload {
                let batches = set.order.iter().map(ToString::to_string).collect();
                let of = orders.entry(set.item.as_str()).or_default();
                of.push((time(event), batches));
            }
        }
        Self { plan, orders }
    }

    fn batches(&self, group: &str, at: i64) -> Vec<String> {
        let orders = self.orders.get(group).into_iter().flatten().rev();
        if let Some((_, batches)) = { orders }.find(|(since, _)| *since <= at) {
            return batches.clone();
        }
        let group = self.plan.landing_groups.iter().find(|g| g.name == group);
        let members = group.into_iter().flat_map(|group| &group.members);
        members
            .filter(|member| member.joined_ms <= at)
            .map(|member| member.batch.clone())
            .collect()
    }
}

/// The parts of the spans within the bounds, joined where they touch.
fn joined(spans: impl Iterator<Item = (i64, i64)>, from: i64, until: i64) -> Vec<(i64, i64)> {
    let mut spans: Vec<_> = spans
        .map(|(a, b)| (a.max(from), b.min(until)))
        .filter(|(a, b)| a < b)
        .collect();
    spans.sort_unstable();
    let mut joined = Vec::<(i64, i64)>::new();
    for (a, b) in spans {
        match joined.last_mut().filter(|last| a <= last.1) {
            Some(last) => last.1 = last.1.max(b),
            None => joined.push((a, b)),
        }
    }
    joined
}

fn length(spans: &[(i64, i64)]) -> i64 {
    spans.iter().map(|(a, b)| b - a).sum()
}

fn median(mut all: Vec<i64>) -> Option<i64> {
    all.sort_unstable();
    all.get(all.len().checked_sub(1)? / 2).copied()
}

/// When the build source gave nothing.
fn gaps(events: &[&Event]) -> Vec<(i64, i64)> {
    let mut gaps = Vec::<(i64, i64)>::new();
    for event in events {
        let at = time(event);
        let open = gaps.last_mut().filter(|gap| gap.1 == i64::MAX);
        match &event.payload {
            Payload::LogSourceGap(gap) if gap.source == Source::Build && open.is_none() => {
                gaps.push((gap.since.millis(), i64::MAX));
            }
            Payload::LogSourceResumed(back) if back.source == Source::Build => {
                if let Some(gap) = open {
                    gap.1 = at;
                }
            }
            _ => {}
        }
    }
    gaps
}

impl Builds {
    #[implements("FR-102-AC-3")]
    pub(super) fn new(plan: &Plan, events: &[Event], minimum: usize) -> Self {
        // A slower host can add an event that happened before the last one.
        let mut events: Vec<_> = events.iter().collect();
        events.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
        let groups = Groups::new(plan, &events);
        let mut builds = BTreeMap::<_, Build>::new();
        for event in &events {
            let Subject::Build(request) = &event.subject else {
                continue;
            };
            let build = builds
                .entry((request.request_id.as_str(), request.store_id.as_str()))
                .or_default();
            for subject in event.payload.build_subjects().unwrap_or_default() {
                let id = subject.id.to_string();
                match subject.kind {
                    BuildSubjectKind::Ticket => {
                        build.subjects.insert((FoldKind::Change, id));
                    }
                    BuildSubjectKind::Batch => {
                        build.subjects.insert((FoldKind::Batch, id));
                    }
                    BuildSubjectKind::LandingGroup => {
                        build.groups.insert(id);
                    }
                }
            }
            let at = event
                .event_time
                .filter(|_| event.time_quality == TimeQuality::Exact)
                .map(crate::factory::model::Timestamp::millis);
            match &event.payload {
                Payload::BuildQueued(_) => build.queued = at,
                Payload::BuildAdmitted(_) => build.admitted = Some(at),
                Payload::BuildStarted(_) => build.started = at,
                Payload::BuildEnded(ended) => {
                    build.ended = at;
                    build.ran = ended.ran && ended.outcome != BuildOutcome::Cancelled;
                }
                _ => {}
            }
        }
        let gaps = gaps(&events);
        let whole = |span: &(i64, i64)| !gaps.iter().any(|gap| gap.0 < span.1 && span.0 < gap.1);
        let (mut runs, mut waits) = (BTreeMap::new(), BTreeMap::new());
        for ((request, _), build) in &mut builds {
            // The plan knows the batch of a request that names no more than a ticket.
            for batch in &plan.batches {
                let mut asked = batch.builds.iter();
                if let Some(of) = asked.find(|b| b.request.as_deref() == Some(*request)) {
                    build.subjects.insert((FoldKind::Batch, batch.name.clone()));
                    build.purpose = Some(of.purpose.clone());
                    build.targets = of.targets.iter().cloned().collect();
                }
            }
            for group in &plan.landing_groups {
                if group.submitted.as_deref() == Some(*request) {
                    build.groups.insert(group.name.clone());
                }
            }
            let known = [build.queued, build.from(), build.ended];
            if let Some(at) = known.into_iter().flatten().next() {
                let batches = build
                    .groups
                    .iter()
                    .flat_map(|name| groups.batches(name, at));
                let batches: Vec<_> = batches.map(|name| (FoldKind::Batch, name)).collect();
                build.subjects.extend(batches);
            }
            if !build.targets.is_empty()
                && build.ran
                && let Some(run) = build.held().filter(whole)
            {
                let set = &build.targets;
                let of = runs.entry(set.clone()).or_insert_with(Vec::new);
                of.push(run.1 - run.0);
                if let Some(wait) = build.wait().filter(whole) {
                    let of = waits.entry(set.clone()).or_insert_with(Vec::new);
                    of.push(wait.1 - wait.0);
                }
            }
        }
        Self {
            builds: builds.into_values().collect(),
            runs,
            waits,
            minimum,
        }
    }

    /// Part the stay of an item.
    #[implements("FR-102-AC-2")]
    pub(super) fn split(&self, kind: FoldKind, item: &str, from: i64, until: i64) -> Split {
        let item = (kind, item.to_owned());
        let of: Vec<_> = self
            .builds
            .iter()
            .filter(|build| build.subjects.contains(&item))
            .collect();
        let runs = joined(of.iter().filter_map(|build| build.held()), from, until);
        let both = of.iter().flat_map(|build| [build.held(), build.wait()]);
        Split {
            waited: length(&joined(both.flatten(), from, until)) - length(&runs),
            runs: runs
                .into_iter()
                .map(|(a, b)| {
                    let mut within = of
                        .iter()
                        .filter(|build| build.held().is_some_and(|held| held.0 < b && a < held.1));
                    let one = within.next().filter(|_| within.next().is_none());
                    let whole = one.filter(|build| build.ran && build.held() == Some((a, b)));
                    Ran {
                        ms: b - a,
                        purpose: whole.and_then(|build| build.purpose.clone()),
                    }
                })
                .collect(),
        }
    }

    /// The run times of what a batch builds, by purpose, where there are enough.
    pub(super) fn measures(&self, batch: Option<&Batch>) -> Measures {
        let enough = |targets: &[String]| -> Option<Arc<[i64]>> {
            let runs = self.runs.get(&targets.iter().cloned().collect())?;
            (runs.len() >= self.minimum).then(|| runs.as_slice().into())
        };
        let Some(batch) = batch else {
            return Measures::default();
        };
        let checks = batch.verification.as_ref();
        Measures {
            known: batch
                .builds
                .iter()
                .filter(|build| !build.targets.is_empty())
                .map(|build| (build.purpose.clone(), enough(&build.targets)))
                .collect(),
            other: checks.and_then(|checks| enough(&checks.targets)),
        }
    }

    /// What is known for the targets of the open batches.
    #[implements("FR-102-AC-4")]
    pub(super) fn told(&self, plan: &Plan) -> Vec<BuildTime> {
        let open = plan.batches.iter().filter(|batch| !batch.status.ended);
        let sets: BTreeSet<BTreeSet<String>> = open
            .flat_map(|batch| {
                let checks = batch.verification.iter().map(|checks| &checks.targets);
                checks.chain(batch.builds.iter().map(|build| &build.targets))
            })
            .map(|targets| targets.iter().cloned().collect())
            .filter(|set: &BTreeSet<String>| !set.is_empty())
            .collect();
        let known = |of: &BTreeMap<BTreeSet<String>, Vec<i64>>, set: &BTreeSet<String>| {
            of.get(set).cloned().unwrap_or_default()
        };
        sets.into_iter()
            .map(|set| {
                let runs = known(&self.runs, &set);
                BuildTime {
                    basis: if runs.len() >= self.minimum {
                        Basis::Measured
                    } else {
                        Basis::Unknown
                    },
                    found: runs.len(),
                    needed: self.minimum,
                    median_run_ms: median(runs),
                    median_wait_ms: median(known(&self.waits, &set)),
                    targets: set.into_iter().collect(),
                }
            })
            .collect()
    }
}

/// Which general lanes the log shows, and which it shows to be gone.
pub(super) struct Seen {
    pub lanes: BTreeSet<String>,
    pub workers: Workers,
}

#[implements("FR-102-AC-5")]
pub(super) fn workers(
    plan: &Plan,
    lanes: &[LaneRef],
    events: &[Event],
    named: &BTreeMap<String, u32>,
    as_of: i64,
) -> Seen {
    let seen: BTreeSet<_> = events
        .iter()
        .filter(|event| time(event).saturating_add(THERE_MS) >= as_of)
        .filter_map(|event| match &event.subject {
            Subject::Lane(lane) => Some(lane.as_str().to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    let open = plan.changes.iter().map(|change| &change.status);
    let assigned: BTreeSet<_> = open
        .chain(plan.batches.iter().map(|batch| &batch.status))
        .filter(|status| !status.ended)
        .filter_map(|status| status.lane.as_deref())
        .chain(
            plan.batches
                .iter()
                .filter(|batch| !batch.status.ended)
                .filter_map(|batch| Some(batch.dispatch.as_ref()?.lane.as_str())),
        )
        .map(str::to_ascii_lowercase)
        .collect();
    let server = |lane: &str| {
        let server = lane.split(':').next().unwrap_or_default();
        server.to_ascii_lowercase()
    };
    let is_seen = |lane: &str| seen.contains(&lane.to_ascii_lowercase());
    let general: Vec<_> = lanes
        .iter()
        .filter(|lane| lane.binding.is_none())
        .map(|lane| lane.address.as_str())
        .collect();
    let servers: BTreeSet<_> = general
        .iter()
        .filter(|lane| is_seen(lane))
        .map(|lane| server(lane))
        .collect();
    let there: BTreeSet<_> = general
        .iter()
        .filter(|lane| is_seen(lane))
        .map(ToString::to_string)
        .collect();
    let left_out = general
        .iter()
        .filter(|lane| {
            !is_seen(lane)
                && servers.contains(&server(lane))
                && !assigned.contains(&lane.to_ascii_lowercase())
                && !named.contains_key(**lane)
        })
        .map(ToString::to_string)
        .collect();
    Seen {
        workers: Workers {
            roster: general.len(),
            seen: there.len(),
            left_out,
        },
        lanes: there,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ix_trace_rs::trace;
    use serde_json::json;

    use super::*;
    use crate::factory::{
        event::{
            Admitted, Empty, Ended, NewEvent, OrderSet, Queued, SourceGap, SourceResumed, Started,
            build_subject,
        },
        forecast::{
            Constraint, Finish,
            durations::Stage,
            resources::{Choices, Demand},
            schedule::{Job, simulate, steps},
        },
        model::{ItemId, LaneName, ProgramId, Timestamp},
    };

    const MINUTE: i64 = 60_000;

    fn at(minutes: i64) -> Timestamp {
        Timestamp::from_millis(minutes * MINUTE).unwrap()
    }

    fn fact(id: &str, minutes: i64, subject: Subject, payload: Payload) -> Event {
        Event {
            fact: NewEvent::exact(id, at(minutes), subject, payload).unwrap(),
            observed_time: at(minutes),
        }
    }

    /// A build that waited, got its machine and ended at these minutes.
    fn build(request: &str, [queued, admitted, ended]: [i64; 3], ran: bool) -> Vec<Event> {
        let subject = || build_subject("s", request).unwrap();
        let subjects = Vec::new;
        vec![
            fact(
                &format!("{request}:q"),
                queued,
                subject(),
                Payload::BuildQueued(Queued {
                    subjects: subjects(),
                    class: None,
                    units: 1,
                    memory_bytes: Some(0),
                    queue_position: 0,
                }),
            ),
            fact(
                &format!("{request}:a"),
                admitted,
                subject(),
                Payload::BuildAdmitted(Admitted {
                    subjects: subjects(),
                    wait_cause: None,
                }),
            ),
            fact(
                &format!("{request}:e"),
                ended,
                subject(),
                Payload::BuildEnded(Ended {
                    subjects: subjects(),
                    outcome: BuildOutcome::Failed,
                    ran,
                    failure_code: None,
                }),
            ),
        ]
    }

    /// A finished batch for each request, and one open batch with the same target.
    fn plan(requests: &[&str]) -> Plan {
        let batch = |name: &str, ended: bool, request: Option<&str>| {
            json!({"name":name, "repository":"o/r", "members":[],
                "status":{"lifecycle":"T", "state":"Testing", "since_ms":0, "ended":ended},
                "builds":[{"purpose":"test", "targets":["test"], "request":request}]})
        };
        let mut batches: Vec<_> = requests
            .iter()
            .map(|request| batch(&format!("of-{request}"), true, Some(request)))
            .collect();
        batches.push(batch("open", false, None));
        serde_json::from_value(json!({"batches":batches})).unwrap()
    }

    fn need(index: usize, kind: Constraint) -> Demand {
        Demand {
            index,
            amount: 1,
            capacity: 1,
            kind,
            name: format!("{kind:?}"),
        }
    }

    /// The runs of builds for `test` in it, and how long its builds only waited, in minutes.
    fn stage(name: &str, minutes: i64, runs: &[i64], waited: i64) -> Stage {
        let run = |run: &i64| Ran {
            ms: run * MINUTE,
            purpose: Some("test".into()),
        };
        let builds = Split {
            runs: runs.iter().map(run).collect(),
            waited: waited * MINUTE,
        };
        Stage::of(name, minutes * MINUTE, builds)
    }

    /// A job that takes one journey through these stages.
    fn job(name: &str, path: Vec<(Stage, Choices)>, measures: &Measures) -> Job {
        let path = path
            .into_iter()
            .map(|(stage, choices)| (stage, Arc::new(choices)));
        Job {
            id: ItemId::new(name).unwrap(),
            after: Vec::new(),
            landing_after: None,
            paths: Ok(vec![steps(path.collect(), measures); 3]),
            members: Vec::new(),
            running: false,
            window: None,
        }
    }

    /// The median finishes in minutes.
    fn finishes(jobs: &[Job]) -> Vec<i64> {
        let (items, _) = simulate(jobs, 0, 7, 100);
        let minutes = jobs.iter().map(|job| match &items[&job.id] {
            Finish::Range { range, .. } => range.median_ms / MINUTE,
            other @ Finish::NoEstimate { .. } => panic!("{other:?}"),
        });
        minutes.collect()
    }

    #[test]
    #[trace("FR-102-AC-1")]
    fn a_queue_stay_goes_where_the_schedule_knows_the_worker() {
        let work = |worker: Choices| {
            let path = vec![
                (stage("Ready", 60, &[], 0), vec![vec![]]),
                (stage("Building", 30, &[], 5), worker),
            ];
            job("a", path, &Measures::default())
        };
        assert_eq!(
            finishes(&[work(vec![vec![need(0, Constraint::Lane)]])]),
            [30]
        );
        assert_eq!(finishes(&[work(vec![vec![]])]), [90]);

        // The wait of a build in a queue is the wait for a machine too.
        let path = vec![
            (stage("Queued", 60, &[], 45), vec![vec![]]),
            (
                stage("Testing", 30, &[], 0),
                vec![vec![need(0, Constraint::Host)]],
            ),
        ];
        assert_eq!(finishes(&[job("a", path, &Measures::default())]), [45]);
    }

    #[test]
    #[trace("FR-102-AC-2")]
    fn a_machine_is_held_while_builds_run_and_a_worker_for_the_whole_work() {
        let measures = Measures::default();
        let two = |name: &str, needs: &[Demand], runs: &[i64]| {
            let one = |id| {
                let path = vec![(stage(name, 60, runs, 20), vec![needs.to_vec()])];
                job(id, path, &measures)
            };
            finishes(&[one("a"), one("b")])
        };
        let machine = need(0, Constraint::Host);
        assert_eq!(
            two("Testing", std::slice::from_ref(&machine), &[10]),
            [40, 50]
        );
        // Without a build in the log the machine is held for the whole stay.
        assert_eq!(
            two("Testing", std::slice::from_ref(&machine), &[]),
            [40, 80]
        );
        assert_eq!(two("Testing", &[], &[10]), [60, 60]);
        // Neither one worker nor one landing test lets another one in between.
        let worker = need(1, Constraint::Lane);
        assert_eq!(
            two("Building", &[worker.clone(), machine.clone()], &[10]),
            [40, 80]
        );
        assert_eq!(two("Building", &[worker, machine.clone()], &[]), [40, 80]);
        // The same work when nobody knows the workers.
        assert_eq!(
            two("Building", std::slice::from_ref(&machine), &[]),
            [40, 40]
        );
        let slot = need(1, Constraint::MergeSlot);
        assert_eq!(two("Landing", &[machine.clone(), slot], &[10]), [40, 80]);
    }

    #[test]
    #[trace("FR-102-AC-3")]
    fn a_measured_run_time_stands_in_for_each_run_of_the_same_purpose() {
        let ends = |runs: &[i64], measured: &[i64]| {
            let measured: Vec<_> = measured.iter().map(|run| run * MINUTE).collect();
            let machine = vec![vec![need(0, Constraint::Host)]];
            let path = vec![(stage("Testing", 60, runs, 0), machine)];
            finishes(&[job("a", path, &Measures::all(&measured))])
        };
        assert_eq!(ends(&[10], &[30, 30, 30]), [80]);
        assert_eq!(ends(&[10, 15], &[30, 30, 30]), [95]);
        assert_eq!(ends(&[10, 15], &[]), [60]);

        // Another purpose of the batch has its own targets, and too few builds of them.
        let measures = Measures {
            known: BTreeMap::from([("lint".to_owned(), None)]),
            other: Some([1].into()),
        };
        let run = |purpose: Option<&str>| {
            let purpose = purpose.map(str::to_owned);
            measures.of(&Ran { ms: 1, purpose }).len()
        };
        assert_eq!((run(Some("test")), run(Some("lint")), run(None)), (1, 0, 0));
    }

    #[test]
    #[trace("FR-102-AC-2")]
    fn a_stay_is_parted_by_the_builds_of_its_item() {
        let mut events = build("r1", [10, 20, 30], true);
        events.extend(build("r2", [25, 40, 50], true));
        events.extend(build("other", [0, 0, 90], true));
        // Cancelled on its machine, and one that ran on a machine that the log does not name.
        events.extend(build("r3", [100, 110, 120], false));
        events.extend(build("r4", [130, 140, 150], true));
        events.retain(|event| !event.id.to_string().contains("r4:a"));
        events.extend(build("group", [200, 210, 220], true));
        let mut plan = plan(&["r1", "other"]);
        for request in ["r2", "r3", "r4"] {
            let mut again = plan.batches[1].builds[0].clone();
            again.request = Some(request.into());
            again.purpose = request.into();
            plan.batches[0].builds.push(again);
        }
        plan.landing_groups = serde_json::from_value(json!([{
            "name":"g", "repository":"o/r", "members":[{"batch":"of-r1", "joined_ms":0}], "submitted":"group",
            "status":{"lifecycle":"T", "state":"Testing", "since_ms":0}
        }]))
        .unwrap();
        let builds = Builds::new(&plan, &events, 3);
        let split = |from: i64, until: i64| {
            let (from, until) = (from * MINUTE, until * MINUTE);
            let split = builds.split(FoldKind::Batch, "of-r1", from, until);
            let runs = split.runs.into_iter();
            let runs: Vec<_> = runs.map(|r| (r.ms / MINUTE, r.purpose.is_some())).collect();
            (runs, split.waited / MINUTE)
        };
        // The second build waits from 25 to 40, of which the first still runs until 30.
        assert_eq!(split(0, 60), (vec![(10, true), (10, true)], 20));
        assert_eq!(split(15, 25), (vec![(5, false)], 5));
        assert_eq!(split(60, 90), (vec![], 0));
        assert_eq!(split(100, 125), (vec![(10, false)], 10));
        assert_eq!(split(125, 160), (vec![], 0));
        assert_eq!(split(190, 230), (vec![(10, false)], 10));

        // The builds of a group are those of the batches that it had when they were asked for.
        let of_group = |plan: &Plan, events: &[Event]| {
            let builds = Builds::new(plan, events, 3);
            let split = builds.split(FoldKind::Batch, "of-r1", 190 * MINUTE, 230 * MINUTE);
            split.runs.len()
        };
        let mut later = plan.clone();
        later.landing_groups[0].members[0].joined_ms = 205 * MINUTE;
        assert_eq!(of_group(&later, &events), 0);
        for (minutes, order) in [(195, vec!["of-r1"]), (240, vec![])] {
            let order = OrderSet {
                revision: 1,
                item: ItemId::new("g").unwrap(),
                order: order
                    .into_iter()
                    .map(|id| ItemId::new(id).unwrap())
                    .collect(),
            };
            let program = Subject::Program(ProgramId::new("p").unwrap());
            let id = format!("order:{minutes}");
            events.push(fact(&id, minutes, program, Payload::PlanOrderSet(order)));
        }
        later.landing_groups[0].members.clear();
        assert_eq!(of_group(&later, &events), 1);
        let other = builds.split(FoldKind::Change, "of-r1", 0, 60 * MINUTE);
        assert_eq!(other, Split::default());
    }

    #[test]
    #[trace("FR-102-AC-3", "FR-102-AC-4")]
    fn only_builds_that_ran_between_exact_times_are_run_times() {
        let requests = ["r1", "r2", "r3", "stored", "vague", "gap", "late"];
        let plan = plan(&requests);
        let mut events = Vec::new();
        for (request, minutes) in [("r1", 4), ("r2", 6), ("r3", 11), ("vague", 50)] {
            events.extend(build(request, [0, 2, 2 + minutes], true));
        }
        events.extend(build("stored", [0, 2, 3], false));
        events.extend(build("gap", [100, 100, 180], true));
        let program = || Subject::Program(ProgramId::new("p").unwrap());
        let gap = SourceGap {
            repo: None,
            source: Source::Build,
            since: at(120),
            code: crate::factory::error::FactoryErrorCode::Store,
        };
        events.push(fact("gap", 130, program(), Payload::LogSourceGap(gap)));
        let back = SourceResumed {
            prospective: None,
            receipts: Vec::new(),
            source: Source::Build,
        };
        events.push(fact(
            "back",
            140,
            program(),
            Payload::LogSourceResumed(back),
        ));
        // The next gap opens while an older resume is still on its way to the log.
        events.extend(build("late", [310, 310, 350], true));
        for (id, minutes, back) in [("gap2", 300, false), ("back2", 290, true)] {
            let source = Source::Build;
            let payload = if back {
                Payload::LogSourceResumed(SourceResumed {
                    prospective: None,
                    source,
                    receipts: Vec::new(),
                })
            } else {
                Payload::LogSourceGap(SourceGap {
                    repo: None,
                    source,
                    since: at(minutes),
                    code: crate::factory::error::FactoryErrorCode::Store,
                })
            };
            events.push(fact(id, minutes, program(), payload));
        }
        let started = Payload::BuildStarted(Started {
            subjects: Vec::new(),
        });
        events.push(fact(
            "vague:s",
            3,
            build_subject("s", "vague").unwrap(),
            started,
        ));
        for event in &mut events {
            if event.id.to_string().contains("vague:a") {
                event.fact.time_quality = TimeQuality::ObservedAfter;
            }
        }
        let open = plan.batches.last();
        let builds = Builds::new(&plan, &events, 3);
        let mut runs = builds.measures(open).known["test"]
            .as_deref()
            .unwrap()
            .to_vec();
        runs.sort_unstable();
        assert_eq!(runs, [4 * MINUTE, 6 * MINUTE, 11 * MINUTE]);
        let told = builds.told(&plan);
        let [time] = told.as_slice() else {
            panic!("{told:?}");
        };
        assert_eq!(
            (time.basis, time.found, time.needed),
            (Basis::Measured, 3, 3)
        );
        assert_eq!(time.median_run_ms, Some(6 * MINUTE));
        assert_eq!(time.median_wait_ms, Some(2 * MINUTE));

        let few = Builds::new(&plan, &events, 4);
        assert!(few.measures(open).known["test"].is_none());
        let time = &few.told(&plan)[0];
        assert_eq!(
            (time.basis, time.found, time.needed),
            (Basis::Unknown, 3, 4)
        );
    }

    #[test]
    #[trace("FR-102-AC-5")]
    fn a_lane_without_a_sign_is_left_out_beside_one_that_gave_one() {
        let lanes: Vec<LaneRef> = serde_json::from_value(json!([
            {"address":"a:w:1"}, {"address":"a:w:2"}, {"address":"a:w:3"}, {"address":"a:w:4"},
            {"address":"b:w:1"},
            {"address":"a:w:r", "binding":{"domain":"o/r", "role":"reviewer"}}
        ]))
        .unwrap();
        let mut plan = plan(&[]);
        plan.batches[0].status.lane = Some("A:w:3".into());
        let day = 24 * 60;
        let sign = |lane: &str, day_of: i64| {
            let lane_name = Subject::Lane(LaneName::new(lane).unwrap());
            fact(
                lane,
                day_of * day,
                lane_name,
                Payload::LaneWentQuiet(Empty {}),
            )
        };
        let events = [sign("a:w:1", 10), sign("a:w:2", 2)];
        let named = BTreeMap::from([("a:w:4".to_owned(), 1)]);
        let seen = |today: i64| workers(&plan, &lanes, &events, &named, today * day * MINUTE);
        let now = seen(12);
        assert_eq!((now.workers.roster, now.workers.seen), (5, 1));
        assert_eq!(now.workers.left_out, ["a:w:2"]);
        assert_eq!(now.lanes, BTreeSet::from(["a:w:1".to_owned()]));
        // Nobody gave a sign, so the log says nothing. The sign of a reviewer is no sign of workers.
        assert!(seen(30).workers.left_out.is_empty());
        let events = [sign("a:w:r", 29)];
        let of_reviewer = workers(&plan, &lanes, &events, &named, 30 * day * MINUTE);
        assert!(of_reviewer.workers.left_out.is_empty());
    }
}
