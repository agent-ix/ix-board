// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Additional evidence for the live Gantt. Existing factory-view sections retain their shape.

use super::builds::{Build, Builds};
use crate::block::single_block;
use crate::factory::event::BuildOutcome;
use crate::factory::model::Timestamp;
use crate::model::{Issue, WorkspaceSnapshot};
use crate::plan::document::{Batch, Plan, ReleaseActivityKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A milestone's stable identity and display name.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Milestone {
    /// Linear milestone identifier.
    pub id: String,
    /// Milestone name.
    pub name: String,
}

/// A recorded activity the Gantt shows as a diamond.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    /// A build of declared targets.
    TargetBuild,
    /// A full test run.
    FullTestRun,
    /// Create a tag.
    Tag,
    /// Publish a release.
    Release,
}

/// Recorded intent and its independently observed outcome.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// What this mark represents.
    pub kind: ActivityKind,
    /// Targets, build request, tag or release reference.
    pub reference: String,
    /// Scheduled time, if recorded.
    pub planned: Option<Timestamp>,
    /// Observed time, if recorded.
    pub observed: Option<Timestamp>,
    /// Build result, if applicable and recorded.
    pub outcome: Option<BuildOutcome>,
}

/// Independent grouping and activity evidence for a batch.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BatchDetails {
    /// Milestone shared by all members with unambiguous evidence.
    pub milestone: Option<Milestone>,
    /// Single Block shared by all members with complete labels.
    pub block: Option<String>,
    /// Recorded activities in plan order.
    pub activities: Vec<Activity>,
}

/// Optional metadata from the current plan and cached tracker evidence.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Details {
    /// Operation-level release order for programs with named handoffs.
    #[serde(
        default,
        skip_serializing_if = "crate::plan::handoff::Projection::is_empty"
    )]
    pub handoffs: crate::plan::handoff::Projection,
    /// When Linear metadata was read, in Unix seconds, if available.
    pub tracker_at: Option<i64>,
    /// Diagnostic when tracker metadata is unavailable.
    pub tracker_unavailable: Option<String>,
    /// Details keyed by batch ID.
    pub batches: BTreeMap<String, BatchDetails>,
    /// How many batches each lane of the program works on at once.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lanes: BTreeMap<String, u32>,
}

fn shared<'a, T: PartialEq>(
    members: &[String],
    issues: &BTreeMap<&str, &'a Issue>,
    read: impl Fn(&'a Issue) -> Option<T>,
) -> Option<T> {
    let mut values = members.iter().map(|member| {
        let issue = issues.get(member.as_str()).copied()?;
        read(issue)
    });
    let first = values.next()??;
    values
        .all(|value| value.as_ref() == Some(&first))
        .then_some(first)
}

fn build_activity(batch: &Batch, builds: Option<&Builds>) -> impl Iterator<Item = Activity> {
    batch.builds.iter().filter_map(move |planned| {
        let kind = match planned.purpose.trim().to_ascii_lowercase().as_str() {
            "target build" | "target-build" => ActivityKind::TargetBuild,
            "full test run" | "full-test-run" => ActivityKind::FullTestRun,
            _ => return None,
        };
        let observed = planned.request.as_ref().and_then(|request| {
            let mut matching = builds
                .into_iter()
                .flat_map(|data| &data.requests)
                .filter(|build| matches_request(build, request, batch));
            let found = matching.next()?;
            matching.next().is_none().then_some(found)
        });
        Some(Activity {
            kind,
            reference: if planned.targets.is_empty() {
                planned.request.clone().unwrap_or_default()
            } else {
                planned.targets.join(", ")
            },
            planned: None,
            observed: observed.and_then(|build| build.ended),
            outcome: observed.and_then(|build| build.outcome),
        })
    })
}

fn matches_request(build: &Build, request: &str, batch: &Batch) -> bool {
    let id = build.request.request_id.as_str();
    let store = build.request.store_id.as_str();
    let local = id
        .split_once(':')
        .filter(|(prefix, _)| *prefix == store)
        .map_or(id, |(_, local)| local);
    let matches_id = request
        .split_once(':')
        .map_or(request == local, |(prefix, key)| {
            prefix == store && key == local
        });
    matches_id
        && (build.batches.contains(&batch.name)
            || batch
                .members
                .iter()
                .any(|member| build.tickets.contains(member)))
}

pub(crate) fn details(
    plan: &Plan,
    factory_events: &[&super::super::event::Event],
    builds: Option<&Builds>,
    snapshot: Result<&WorkspaceSnapshot, &str>,
) -> Details {
    let activity_history = crate::plan::events::activities(factory_events.iter().copied());
    let issues = snapshot
        .into_iter()
        .flat_map(|snapshot| &snapshot.issues)
        .map(|issue| (issue.identifier.as_str(), issue))
        .collect();
    let milestones: BTreeMap<_, _> = snapshot
        .into_iter()
        .flat_map(|snapshot| &snapshot.projects)
        .flat_map(|project| &project.milestones)
        .map(|milestone| (milestone.id.as_str(), milestone))
        .collect();
    let batches = plan
        .batches
        .iter()
        .map(|batch| {
            let milestone = shared(&batch.members, &issues, |issue| {
                issue.project_milestone_id.as_deref()
            })
            .and_then(|id| milestones.get(id))
            .map(|milestone| Milestone {
                id: milestone.id.clone(),
                name: milestone.name.clone(),
            });
            let block = shared(&batch.members, &issues, |issue| {
                single_block(&issue.labels, issue.labels_complete)
            })
            .map(|slug| slug.to_string());
            let activities = build_activity(batch, builds)
                .chain(
                    plan.release_activities_from(&batch.name, &activity_history)
                        .into_iter()
                        .map(|activity| Activity {
                            kind: match activity.kind {
                                ReleaseActivityKind::Tag => ActivityKind::Tag,
                                ReleaseActivityKind::Release => ActivityKind::Release,
                            },
                            reference: activity.reference,
                            planned: activity.planned,
                            observed: activity.observed,
                            outcome: None,
                        }),
                )
                .collect();
            (
                batch.name.clone(),
                BatchDetails {
                    milestone,
                    block,
                    activities,
                },
            )
        })
        .collect();
    Details {
        handoffs: crate::plan::handoff::Projection::default(),
        tracker_at: snapshot.ok().map(|snapshot| snapshot.fetched_at),
        tracker_unavailable: snapshot.err().map(str::to_owned),
        batches,
        lanes: BTreeMap::new(),
    }
}

/// The slots of each lane that takes work of any kind.
pub(crate) fn slots(lanes: &[crate::program_review::LaneRef]) -> BTreeMap<String, u32> {
    lanes
        .iter()
        .filter(|lane| lane.binding.is_none())
        .map(|lane| (lane.address.clone(), lane.slots.unwrap_or(1)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    #[ix_trace_rs::trace("FR-090-AC-17")]
    fn each_general_lane_gives_its_slots() {
        let lanes: Vec<crate::program_review::LaneRef> = serde_json::from_value(json!([
            {"address": "h:w:one"},
            {"address": "h:w:four", "slots": 4},
            {"address": "h:w:review", "slots": 2, "binding": {"role": "reviewer", "domain": "o/r"}}
        ]))
        .unwrap();
        assert_eq!(
            slots(&lanes),
            BTreeMap::from([("h:w:four".into(), 4), ("h:w:one".into(), 1)])
        );
        let details = super::details(&Plan::default(), &[], None, Err("none"));
        assert!(!serde_json::to_string(&details).unwrap().contains("lanes"));
    }

    #[test]
    fn projects_only_recorded_activity_kinds_and_leaves_unknown_times_empty() {
        let plan: Plan = serde_json::from_value(json!({
            "batches": [{
                "name": "batch-a", "repository": "o/r", "members": ["SWM-1"],
                "status": {"lifecycle": "batch", "state": "Planned", "since_ms": 1},
                "builds": [
                    {"purpose":"target build", "targets":["api"], "request":"r1"},
                    {"purpose":"full test run", "request":"store:r2"},
                    {"purpose":"merge test", "request":"r3"}
                ]
            }],
            "history": [{
                "at_ms": 1, "by": "plan", "command": "batch release-activity", "item": "batch-a",
                "reason": json!([
                    {"kind":"tag", "reference":"o/r:v1", "planned":"2026-12-27T00:00:00Z"},
                    {"kind":"release", "reference":"o/r:v1"}
                ]).to_string()
            }]
        }))
        .expect("stored plan");
        let build: Builds = serde_json::from_value(json!({
            "requests":[
                {"request":{"store_id":"store","request_id":"store:r1"},"phase":"ended",
                 "outcome":"succeeded", "batches":["batch-a"],"groups":[],"tickets":[],
                 "ended":"2026-12-26T00:00:00Z"},
                {"request":{"store_id":"second-store","request_id":"r1"},"phase":"ended",
                 "outcome":"succeeded", "batches":["batch-a"],"groups":[],"tickets":[],
                 "ended":"2026-12-26T01:00:00Z"},
                {"request":{"store_id":"store","request_id":"store:r2"},"phase":"ended",
                 "outcome":"failed", "batches":["batch-a"],"groups":[],"tickets":[],
                 "ended":"2026-12-26T02:00:00Z"}
            ], "by_ticket":{}, "total":3, "hosts":{}
        }))
        .expect("build evidence");
        let result = details(&plan, &[], Some(&build), Err("tracker missing"));
        let batch = result.batches.get("batch-a").expect("batch metadata");
        assert!(batch.milestone.is_none() && batch.block.is_none());
        let [target, suite, tag, release] = batch.activities.as_slice() else {
            panic!("wanted the four explicit activity types");
        };
        assert_eq!(target.kind, ActivityKind::TargetBuild);
        assert_eq!(target.observed, None, "bare ID is ambiguous between stores");
        assert_eq!(suite.kind, ActivityKind::FullTestRun);
        assert_eq!(suite.outcome, Some(BuildOutcome::Failed));
        assert!(suite.observed.is_some());
        assert_eq!(tag.kind, ActivityKind::Tag);
        assert!(tag.planned.is_some() && tag.observed.is_none());
        assert_eq!(release.kind, ActivityKind::Release);
        assert!(release.planned.is_none() && release.observed.is_none());
    }
}
