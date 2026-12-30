// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the log measured of builds and workers.

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Basis, resources::targets_of};
use crate::{
    factory::{
        event::{BuildOutcome, Event, Payload},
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
    subjects: BTreeSet<String>,
    queued: Option<i64>,
    admitted: Option<i64>,
    started: Option<i64>,
    ended: Option<i64>,
    ran: bool,
}

impl Build {
    /// From the moment that it has its machine until it ends.
    fn run(&self) -> Option<(i64, i64)> {
        let from = self.admitted.or(self.started)?;
        self.ended
            .filter(|end| self.ran && from <= *end)
            .map(|end| (from, end))
    }

    fn wait(&self) -> Option<(i64, i64)> {
        let until = self.admitted.or(self.started).or(self.ended)?;
        self.queued
            .filter(|from| *from <= until)
            .map(|from| (from, until))
    }
}

/// The time of a stay in which builds ran, and in which they only waited.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Split {
    pub runs: Vec<i64>,
    pub waited: i64,
}

/// The builds that the log shows.
pub(super) struct Builds {
    builds: Vec<Build>,
    /// The run times for a set of targets, in the order of the requests.
    runs: BTreeMap<BTreeSet<String>, Vec<i64>>,
    waits: BTreeMap<BTreeSet<String>, Vec<i64>>,
    minimum: usize,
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
fn gaps(events: &[Event]) -> Vec<(i64, i64)> {
    let mut gaps = Vec::<(i64, i64)>::new();
    for event in events {
        let at = event.event_time.unwrap_or(event.observed_time).millis();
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
        let mut builds = BTreeMap::<_, Build>::new();
        for event in events {
            let Subject::Build(request) = &event.subject else {
                continue;
            };
            let build = builds
                .entry((request.request_id.as_str(), request.store_id.as_str()))
                .or_default();
            let subjects = event.payload.build_subjects().unwrap_or_default();
            build
                .subjects
                .extend(subjects.iter().map(|subject| subject.id.to_string()));
            let at = event
                .event_time
                .filter(|_| event.time_quality == TimeQuality::Exact)
                .map(crate::factory::model::Timestamp::millis);
            match &event.payload {
                Payload::BuildQueued(_) => build.queued = at,
                Payload::BuildAdmitted(_) => build.admitted = at,
                Payload::BuildStarted(_) => build.started = at,
                Payload::BuildEnded(ended) => {
                    build.ended = at;
                    build.ran = ended.ran && ended.outcome != BuildOutcome::Cancelled;
                }
                _ => {}
            }
        }
        let gaps = gaps(events);
        let whole = |span: &(i64, i64)| !gaps.iter().any(|gap| gap.0 < span.1 && span.0 < gap.1);
        let mut targets = BTreeMap::<&str, BTreeSet<String>>::new();
        let (mut runs, mut waits) = (BTreeMap::new(), BTreeMap::new());
        for batch in &plan.batches {
            for build in &batch.builds {
                if let Some(request) = &build.request
                    && !build.targets.is_empty()
                {
                    targets.insert(request, build.targets.iter().cloned().collect());
                }
            }
        }
        for ((request, _), build) in &mut builds {
            // The plan knows the batch of a request that names no more than a ticket.
            for batch in &plan.batches {
                if batch
                    .builds
                    .iter()
                    .any(|b| b.request.as_deref() == Some(*request))
                {
                    build.subjects.insert(batch.name.clone());
                }
            }
            if let Some(set) = targets.get(request)
                && let Some(run) = build.run().filter(whole)
            {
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
    pub(super) fn split(&self, item: &str, from: i64, until: i64) -> Split {
        let of = || self.builds.iter().filter(|b| b.subjects.contains(item));
        let runs = joined(of().filter_map(Build::run), from, until);
        let both = of().flat_map(|build| [build.run(), build.wait()]).flatten();
        Split {
            waited: length(&joined(both, from, until)) - length(&runs),
            runs: runs.into_iter().map(|(a, b)| b - a).collect(),
        }
    }

    /// The run times for the targets of a batch, where there are enough.
    pub(super) fn runs(&self, batch: Option<&Batch>) -> Arc<[i64]> {
        batch
            .and_then(|batch| self.runs.get(&targets_of(batch).cloned().collect()))
            .filter(|runs| runs.len() >= self.minimum)
            .map_or_else(Arc::default, |runs| runs.as_slice().into())
    }

    /// What is known for the targets of the open batches.
    #[implements("FR-102-AC-4")]
    pub(super) fn told(&self, plan: &Plan) -> Vec<BuildTime> {
        let open = plan.batches.iter().filter(|batch| !batch.status.ended);
        let sets: BTreeSet<BTreeSet<String>> = open
            .map(|batch| targets_of(batch).cloned().collect())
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
        .filter(|event| {
            let at = event.event_time.unwrap_or(event.observed_time).millis();
            at.saturating_add(THERE_MS) >= as_of
        })
        .filter_map(|event| match &event.subject {
            Subject::Lane(lane) => Some(lane.as_str()),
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
        .collect();
    let server = |lane: &str| lane.split(':').next().unwrap_or_default().to_owned();
    let general: Vec<_> = lanes
        .iter()
        .filter(|lane| lane.binding.is_none())
        .map(|lane| lane.address.as_str())
        .collect();
    let servers: BTreeSet<_> = lanes
        .iter()
        .map(|lane| lane.address.as_str())
        .filter(|lane| seen.contains(lane))
        .map(server)
        .collect();
    let there: BTreeSet<_> = general
        .iter()
        .filter(|lane| seen.contains(*lane))
        .map(ToString::to_string)
        .collect();
    let left_out = general
        .iter()
        .filter(|lane| {
            !seen.contains(*lane)
                && servers.contains(&server(lane))
                && !assigned.contains(*lane)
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
            Admitted, Empty, Ended, NewEvent, Queued, SourceGap, SourceResumed, build_subject,
        },
        forecast::{
            Constraint,
            durations::Stage,
            resources::{Choices, Demand},
            schedule::steps,
        },
        model::{LaneName, ProgramId, Timestamp},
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
                    memory_bytes: 0,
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

    fn need(kind: Constraint) -> Choices {
        vec![vec![Demand {
            index: 0,
            amount: 1,
            capacity: 1,
            kind,
            name: "one".into(),
        }]]
    }

    fn stage(name: &str, minutes: i64, runs: &[i64], waited: i64) -> Stage {
        let builds = Split {
            runs: runs.iter().map(|run| run * MINUTE).collect(),
            waited: waited * MINUTE,
        };
        Stage::of(name, minutes * MINUTE, builds)
    }

    #[test]
    #[trace("FR-102-AC-1", "FR-102-AC-2", "FR-102-AC-3")]
    fn a_sample_leaves_out_the_waits_that_the_schedule_places() {
        let lengths = |path, runs: &[i64]| -> Vec<_> {
            let steps = steps(path, &runs.into());
            steps
                .iter()
                .map(|step| {
                    let machine = step.choices[0].iter().any(|d| d.kind == Constraint::Host);
                    (step.ms / MINUTE, machine, step.runs.len())
                })
                .collect()
        };
        let work = |lane: Choices| {
            vec![
                (stage("Ready", 60, &[], 0), vec![vec![]]),
                (stage("Building", 30, &[], 5), lane),
            ]
        };
        assert_eq!(
            lengths(work(need(Constraint::Lane)), &[]),
            [(0, false, 0), (30, false, 0)]
        );
        assert_eq!(
            lengths(work(vec![vec![]]), &[]),
            [(60, false, 0), (30, false, 0)]
        );
        let test = |machine: Choices| vec![(stage("Testing", 60, &[10], 20), machine)];
        let machine = || need(Constraint::Host);
        assert_eq!(
            lengths(test(machine()), &[]),
            [(10, true, 0), (30, false, 0)]
        );
        assert_eq!(lengths(test(vec![vec![]]), &[]), [(60, false, 0)]);
        // Two runs take two draws, and a stay without a build in the log keeps the machine.
        let twice = vec![(stage("Testing", 60, &[10, 15], 0), machine())];
        assert_eq!(
            lengths(twice, &[1, 2, 3]),
            [(10, true, 3), (15, true, 3), (35, false, 0)]
        );
        let unseen = vec![(stage("Testing", 60, &[], 0), machine())];
        assert_eq!(lengths(unseen, &[1, 2, 3]), [(60, true, 0)]);
    }

    #[test]
    #[trace("FR-102-AC-2")]
    fn a_stay_is_parted_by_the_builds_of_its_item() {
        let mut events = build("r1", [10, 20, 30], true);
        events.extend(build("r2", [25, 40, 50], true));
        events.extend(build("other", [0, 0, 90], true));
        let mut plan = plan(&["r1", "other"]);
        let again = plan.batches[1].builds[0].clone();
        plan.batches[0].builds.push(again);
        plan.batches[0].builds[1].request = Some("r2".into());
        plan.batches[0].builds[1].purpose = "again".into();
        let builds = Builds::new(&plan, &events, 3);
        let split = |from: i64, until: i64| {
            let split = builds.split("of-r1", from * MINUTE, until * MINUTE);
            let runs: Vec<_> = split.runs.iter().map(|run| run / MINUTE).collect();
            (runs, split.waited / MINUTE)
        };
        // The second build waits from 25 to 40, of which the first still runs until 30.
        assert_eq!(split(0, 60), (vec![10, 10], 20));
        assert_eq!(split(15, 25), (vec![5], 5));
        assert_eq!(split(60, 90), (vec![], 0));
    }

    #[test]
    #[trace("FR-102-AC-3", "FR-102-AC-4")]
    fn only_builds_that_ran_between_exact_times_are_run_times() {
        let requests = ["r1", "r2", "r3", "stored", "vague", "gap"];
        let plan = plan(&requests);
        let mut events = Vec::new();
        for (request, minutes) in [("r1", 4), ("r2", 6), ("r3", 11), ("vague", 50)] {
            events.extend(build(request, [0, 2, 2 + minutes], true));
        }
        events.extend(build("stored", [0, 2, 3], false));
        events.extend(build("gap", [100, 100, 180], true));
        let program = || Subject::Program(ProgramId::new("p").unwrap());
        let gap = SourceGap {
            source: Source::Build,
            since: at(120),
            code: crate::factory::error::FactoryErrorCode::Store,
        };
        events.push(fact("gap", 130, program(), Payload::LogSourceGap(gap)));
        let back = SourceResumed {
            source: Source::Build,
        };
        events.push(fact(
            "back",
            140,
            program(),
            Payload::LogSourceResumed(back),
        ));
        for event in &mut events {
            if event.id.to_string().contains("vague:a") {
                event.fact.time_quality = TimeQuality::ObservedAfter;
            }
        }
        let open = plan.batches.last();
        let builds = Builds::new(&plan, &events, 3);
        let mut runs = builds.runs(open).to_vec();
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
        assert_eq!(few.runs(open), Arc::default());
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
        plan.batches[0].status.lane = Some("a:w:3".into());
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
        // Nobody gave a sign, so the log says nothing.
        assert!(seen(30).workers.left_out.is_empty());
    }
}
