// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Non-consuming live reads for a configured program, reusing fleet facts and ready ordering.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use ix_trace_rs::implements;
use relay_core::Relay;
use relay_core::config::{CoreFlags, load_core};

use crate::fleet::{ClassKind, FleetConfig, Sources, live};
use crate::program_review::ProgramScope;
use crate::{LinearGraphQlSource, ReadPolicy, ReadService, WorkflowStateType};

use super::{Binding, GuardError, Inventory, LaneObservation, Observation, Program};

#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-8")]
pub(super) fn collect(
    program: &str,
    entry: &Program,
    timeout: Duration,
) -> Result<Observation, GuardError> {
    let scope = ProgramScope::load(&entry.scope)
        .map_err(|error| GuardError::Configuration(error.to_string()))?;
    if !scope.program.eq_ignore_ascii_case(program)
        || scope.projects.is_empty()
        || scope.lanes.is_empty()
    {
        return Err(GuardError::Configuration(
            "scope must match the program and explicitly list projects and worker lanes".into(),
        ));
    }
    let lane_names: BTreeSet<String> = scope
        .lanes
        .iter()
        .map(|lane| lane.address.to_lowercase())
        .collect();
    if lane_names.len() != scope.lanes.len()
        || lane_names
            .iter()
            .any(|lane| !crate::relay_address::is_valid(lane) || lane == &entry.coordinator)
    {
        return Err(GuardError::Configuration(
            "worker lanes must be unique full addresses and exclude the coordinator".into(),
        ));
    }
    let settings =
        crate::settings_value().map_err(|error| GuardError::Configuration(error.to_string()))?;
    let mut config =
        FleetConfig::from_toml(settings.as_ref(), std::env::var("IX_PROMETHEUS_URL").ok())
            .map_err(|error| GuardError::Configuration(error.to_string()))?;
    config.host_timeout = config.host_timeout.min(timeout);
    let (relay_snapshot, receipts) = live::read_relay(config.host_timeout);
    let relay_now = relay_snapshot
        .as_ref()
        .map_err(|error| GuardError::Source(error.to_string()))?
        .now_ms;
    let local_now = super::now_ms();
    if local_now.abs_diff(relay_now) > 120_000 {
        return Err(GuardError::Source(
            "relay/local clock skew exceeds two minutes".into(),
        ));
    }
    let series: Option<Arc<dyn crate::fleet::SeriesSource>> =
        config.prometheus_url.as_ref().map(|url| {
            match live::PromHttp::new(url, config.host_timeout) {
                Ok(query) => Arc::new(live::PrometheusSeries { query })
                    as Arc<dyn crate::fleet::SeriesSource>,
                Err(error) => Arc::new(live::UnavailablePrometheus(error.to_string())),
            }
        });
    let sources = Sources {
        relay: relay_snapshot,
        series,
        receipts: &receipts,
    };
    // Unlike the public fleet command, this library entry point neither records a fleet
    // run nor completes pending assignment outcomes. Activity's shared evidence cache is reused.
    let mut report = crate::fleet::build_report(&config, &sources, local_now);
    report
        .rows
        .retain(|row| lane_names.contains(&row.lane.to_lowercase()));
    let observations = crate::fleet::activity::collect(&config, &report);
    crate::fleet::activity::enrich(&mut report, &config, observations);
    let mut faults = BTreeMap::new();
    let scoped_hosts: BTreeSet<_> = lane_names
        .iter()
        .filter_map(|lane| lane.split(':').next())
        .collect();
    for defect in &report.defects {
        let relevant = match (&defect.lane, &defect.host) {
            (Some(lane), _) => lane_names.contains(&lane.to_lowercase()),
            (None, Some(host)) => scoped_hosts.contains(host.to_lowercase().as_str()),
            (None, None) => true,
        };
        if relevant {
            let key = format!(
                "{}:{}",
                defect.source,
                defect
                    .lane
                    .as_deref()
                    .or(defect.host.as_deref())
                    .unwrap_or("program")
            )
            .to_lowercase();
            faults.insert(key, bounded(&defect.reason, 1000));
        }
    }
    let mut relay = connect(config.host_timeout)?;
    let agents = relay
        .agents()
        .map_err(|error| GuardError::Source(format!("coordinator binding: {error}")))?;
    let bindings: Vec<_> = agents
        .registrations
        .iter()
        .filter(|registration| {
            registration
                .full_address()
                .is_some_and(|address| address.to_string().eq_ignore_ascii_case(&entry.coordinator))
        })
        .filter_map(|registration| {
            let ids = registration.verified_place()?.herdr_ids.as_ref()?;
            let session = registration.session_id.as_ref()?;
            if ids.is_stale(relay_now) || ids.session_id != *session {
                return None;
            }
            Some(Binding {
                session_id: session.as_str().to_owned(),
                pane: ids.pane.as_str().to_owned(),
                verified_at_ms: ids.verified_at_ms,
            })
        })
        .collect();
    let binding = match bindings.as_slice() {
        [binding] => Some(binding.clone()),
        _ => {
            faults.insert(
                "coordinator_binding".into(),
                "coordinator requires exactly one fresh session-verified live registration".into(),
            );
            None
        }
    };
    let assignments = match relay.assignments() {
        Ok(lists) => Some(
            lists
                .into_iter()
                .map(|list| {
                    (
                        list.lane.to_lowercase(),
                        list.tickets
                            .into_iter()
                            .map(|ticket| ticket.reference.to_uppercase())
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<BTreeMap<_, _>>(),
        ),
        Err(error) => {
            faults.insert("assignments".into(), bounded(&error.to_string(), 1000));
            None
        }
    };
    let lanes = lane_names
        .iter()
        .map(|name| {
            let row = report
                .rows
                .iter()
                .find(|row| row.lane.eq_ignore_ascii_case(name));
            let unavailable = match row {
                None => Some("configured worker lane absent from fleet evidence".into()),
                Some(row)
                    if matches!(
                        row.class,
                        ClassKind::Unknown
                            | ClassKind::Unreachable
                            | ClassKind::Dead
                            | ClassKind::Blocked
                    ) =>
                {
                    Some(
                        row.reason
                            .clone()
                            .unwrap_or_else(|| "lane evidence undetermined or blocked".into()),
                    )
                }
                _ => None,
            };
            if let Some(reason) = &unavailable {
                faults.insert(format!("lane:{name}"), reason.clone());
            }
            LaneObservation {
                lane: name.clone(),
                class: row.map_or(ClassKind::Unknown, |row| row.class),
                focus: row.and_then(|row| row.focus.clone()),
                assignments: assignments
                    .as_ref()
                    .map(|lists| lists.get(name).cloned().unwrap_or_default()),
                unavailable,
                stale_order: row.is_some_and(|row| row.stale_order),
            }
        })
        .collect::<Vec<_>>();
    let inventory = match inventory(&scope, assignments.as_ref(), timeout, local_now) {
        Ok(inventory) => inventory,
        Err(error) => Inventory {
            observed_ms: local_now,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            complete: false,
            unavailable: vec![bounded(&error.to_string(), 1000)],
        },
    };
    for reason in &inventory.unavailable {
        faults.insert("scope_inventory".into(), reason.clone());
    }
    Ok(Observation {
        observed_ms: super::now_ms(),
        scope_revision: super::digest(&scope)?,
        binding,
        lanes,
        inventory,
        faults,
    })
}

fn connect(timeout: Duration) -> Result<Relay, GuardError> {
    let settings =
        load_core(CoreFlags::default()).map_err(|error| GuardError::Source(error.to_string()))?;
    Relay::connect(&settings.url.value, timeout)
        .map(|relay| relay.with_prefix(settings.prefix.value.clone()))
        .map_err(|error| GuardError::Source(error.to_string()))
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn inventory(
    scope: &ProgramScope,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    timeout: Duration,
    now: i64,
) -> Result<Inventory, GuardError> {
    let source =
        LinearGraphQlSource::from_env().map_err(|error| GuardError::Source(error.to_string()))?;
    let mut service =
        ReadService::open_default(source).map_err(|error| GuardError::Source(error.to_string()))?;
    let snapshot = service
        .workspace_snapshot_bounded(&ReadPolicy {
            max_age: Duration::from_secs(120),
            deadline: timeout,
        })
        .map_err(|error| GuardError::Source(error.to_string()))?;
    let github = crate::reconcile::collect_open_github_evidence(
        scope.repos.iter().map(|repo| repo.name.clone()),
    )
    .map_err(|error| error.to_string());
    evaluate_inventory(
        scope,
        &snapshot,
        assignments,
        github.as_ref().map_err(String::as_str),
        now,
    )
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn evaluate_inventory(
    scope: &ProgramScope,
    snapshot: &crate::WorkspaceSnapshot,
    assignments: Option<&BTreeMap<String, Vec<String>>>,
    github: Result<&crate::reconcile::ReconcileEvidence, &str>,
    now: i64,
) -> Result<Inventory, GuardError> {
    let observed_ms = snapshot.fetched_at.saturating_mul(1000);
    if observed_ms > now || now.saturating_sub(observed_ms) > 120_000 {
        return Err(GuardError::Source(
            "workspace inventory is stale or future dated".into(),
        ));
    }
    let project_ids = scope
        .projects
        .iter()
        .map(|placement| {
            crate::reconcile::resolve_project(&snapshot, &placement.name)
                .map(|project| project.id.clone())
                .map_err(|error| GuardError::Source(error.to_string()))
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    let scoped = snapshot
        .issues
        .iter()
        .filter(|issue| {
            issue
                .project_id
                .as_ref()
                .is_some_and(|id| project_ids.contains(id))
        })
        .collect::<Vec<_>>();
    let mut unavailable = Vec::new();
    if assignments.is_none() {
        unavailable.push("complete fleet assignment ownership unavailable".into());
    }
    if scope.repos.is_empty() {
        unavailable
            .push("scope repositories absent: PR/branch ownership cannot be established".into());
    }
    if scoped.iter().any(|issue| !issue.attachments_complete) {
        unavailable.push("scoped ticket attachments incomplete".into());
    }
    let member_ids = scoped.iter().map(|issue| issue.id.clone()).collect();
    unavailable.extend(
        crate::reference_warnings::focus_warnings(
            snapshot,
            &member_ids,
            crate::read_bound::Budget::unbounded(),
        )
        .map_err(|error| GuardError::Source(error.to_string()))?
        .into_iter()
        .map(|warning| warning.to_string()),
    );
    // The queue excludes unresolved prerequisites; the shared warning pass above preserves
    // that uncertainty so exclusion cannot be mistaken for scope exhaustion.
    let teams = scoped
        .iter()
        .map(|issue| issue.team_key.0.as_str())
        .collect::<BTreeSet<_>>();
    let mut queue = Vec::new();
    for team in teams {
        queue.extend(
            crate::ready_from_snapshot(&snapshot, team)
                .map_err(|error| GuardError::Source(error.to_string()))?,
        );
    }
    let github = match github {
        Ok(evidence) => Some(evidence),
        Err(error) => {
            unavailable.push(bounded(error, 1000));
            None
        }
    };
    let owned: BTreeSet<_> = assignments
        .into_iter()
        .flat_map(|lists| lists.values())
        .flatten()
        .map(|ticket| ticket.to_uppercase())
        .collect();
    let mut ready = Vec::new();
    for candidate in queue {
        let Some(issue) = scoped
            .iter()
            .find(|issue| issue.identifier == candidate.identifier)
        else {
            continue;
        };
        let open_pr = github.as_ref().is_some_and(|evidence| {
            evidence.pull_requests.values().flatten().any(|pr| {
                contains_ticket(&pr.head_ref_name, &issue.identifier)
                    || contains_ticket(&pr.title, &issue.identifier)
            })
        }) || issue.pull_requests.iter().any(|pr| {
            matches!(
                pr.status,
                crate::PullRequestStatus::Open | crate::PullRequestStatus::Draft
            )
        });
        let branch = github.as_ref().is_some_and(|evidence| {
            evidence
                .branches
                .values()
                .flatten()
                .any(|branch| contains_ticket(branch, &issue.identifier))
        });
        if owned.contains(&issue.identifier.to_uppercase())
            || issue.state_type == WorkflowStateType::Started
            || open_pr
        {
            continue;
        }
        if branch
            || issue
                .pull_requests
                .iter()
                .any(|pr| pr.status == crate::PullRequestStatus::Unknown)
        {
            unavailable.push(format!("{} has unresolved branch/PR ownership; a branch alone does not prove a live worker", issue.identifier));
            continue;
        }
        // A shared human assignee is not proof of ownership by a live worker.
        ready.push(issue.identifier.clone());
    }
    let open_tickets = scoped
        .iter()
        .filter(|issue| {
            !matches!(
                issue.state_type,
                WorkflowStateType::Completed | WorkflowStateType::Canceled
            )
        })
        .map(|issue| (issue.identifier.clone(), issue.state_name.clone()))
        .collect();
    Ok(Inventory {
        observed_ms,
        ready,
        open_tickets,
        complete: unavailable.is_empty(),
        unavailable,
    })
}

fn contains_ticket(text: &str, ticket: &str) -> bool {
    let text = text.to_uppercase();
    let ticket = ticket.to_uppercase();
    text.match_indices(&ticket).any(|(index, _)| {
        let before = text[..index].chars().next_back();
        let after = text[index.saturating_add(ticket.len())..].chars().next();
        before.is_none_or(|ch| !ch.is_ascii_alphanumeric())
            && after.is_none_or(|ch| !ch.is_ascii_alphanumeric())
    })
}

fn bounded(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_review::{ProjectPlacement, RepositoryRef};
    use crate::reconcile::ReconcileEvidence;
    use crate::{Issue, Project, ProjectId, TeamKey, WorkspaceSnapshot};
    use ix_trace_rs::trace;

    fn fixture() -> (
        ProgramScope,
        WorkspaceSnapshot,
        BTreeMap<String, Vec<String>>,
    ) {
        let mut issues: Vec<Issue> = serde_json::from_str(include_str!(
            "../../tests/fixtures/reconcile/linear-project-issues.json"
        ))
        .expect("recorded complete issue fixture");
        issues.truncate(1);
        let issue = &mut issues[0];
        issue.state = "Specced".into();
        issue.state_name = "Specced".into();
        issue.state_type = WorkflowStateType::Unstarted;
        issue.assignee_id = Some("shared-human-peter".into());
        issue.pull_requests.clear();
        issue.attachment_urls.clear();
        let project = Project {
            id: ProjectId("project-reconcile".into()),
            identifier: Some("SWM".into()),
            name: "Program Review".into(),
            updated_at: None,
            description: String::new(),
            content: None,
            status: "Started".into(),
            status_name: None,
            status_category: Default::default(),
            priority: 0,
            sort_order: 0.0,
            target_date: None,
            team_keys: vec![TeamKey("SWM".into())],
            milestones: Vec::new(),
            initiatives: Vec::new(),
        };
        let scope = ProgramScope {
            program: "qsl".into(),
            initiatives: Vec::new(),
            projects: vec![ProjectPlacement {
                name: project.name.clone(),
                primary_initiative: "scope".into(),
                also_in: Vec::new(),
            }],
            repos: vec![RepositoryRef {
                name: "agent-ix/reconcile-demo".into(),
                purpose: "ownership".into(),
            }],
            lanes: Vec::new(),
            out_of_scope: Vec::new(),
        };
        (
            scope,
            WorkspaceSnapshot {
                projects: vec![project],
                issues,
                fetched_at: 1_000,
            },
            BTreeMap::new(),
        )
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn shared_human_assignee_does_not_hide_unowned_ready_work() {
        let (scope, snapshot, assignments) = fixture();
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("complete inventory");
        assert!(inventory.complete);
        assert_eq!(inventory.ready, ["SWM-101"]);
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn missing_blocker_reference_is_unknown_instead_of_false_exhaustion() {
        let (scope, mut snapshot, assignments) = fixture();
        snapshot.issues[0]
            .blocked_by
            .push(crate::IssueId("missing-blocker".into()));
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            Ok(&ReconcileEvidence::default()),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(!inventory.complete);
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("missing-blocker"))
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn abandoned_branch_is_ambiguous_ownership_not_no_work() {
        let (scope, snapshot, assignments) = fixture();
        let mut github = ReconcileEvidence::default();
        github.branches.insert(
            "agent-ix/reconcile-demo".into(),
            vec!["old/swm-101-abandoned".into()],
        );
        let inventory = evaluate_inventory(
            &scope,
            &snapshot,
            Some(&assignments),
            Ok(&github),
            1_000_000,
        )
        .expect("partial inventory");
        assert!(inventory.ready.is_empty());
        assert!(!inventory.complete);
        assert!(
            inventory
                .unavailable
                .iter()
                .any(|reason| reason.contains("unresolved branch/PR ownership"))
        );
    }
}
