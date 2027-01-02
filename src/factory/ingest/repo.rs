// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub pull request facts for `factory ingest` (FR-088).

use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::super::error::FactoryError;
use super::super::event::{
    ChecksChanged, ChecksState, DraftChanged, Empty, EventId, Payload, PullMerged, Pushed, RepoGap,
};
use super::super::model::{
    CommitId, PullRequestRef, Repository, Source, Subject, Ticket, TimeQuality, Timestamp,
};
use super::{Adapter, Facts, ReadGap, Unreadable};
use crate::factory::source_cursor::{Claim, ClaimOutcome, Facet, WorkCut, WorkRotation, WorkStore};

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// Only the controller can interpret its opaque partition, continuation and detail records.
pub(in crate::factory) trait GitHubOwner {
    fn resolve(&self, claim: &Claim) -> Option<Partition>;
    fn verified_result(&self, work: &Partition, receipt: &Readback<'_>) -> Option<VerifiedResult>;
}

/// Pinned original work, fetched by pull number without mutable list pagination.
pub(in crate::factory) struct Partition {
    pub claim: Claim,
    pub pulls: BTreeMap<u64, DetailKey>,
    pub completed: BTreeMap<String, DetailKey>,
}

/// Exact readback following the protected prefix compare. Existing duplicates
/// retain their original physical positions and observation bytes.
pub(in crate::factory) struct Readback<'a> {
    pub program: &'a str,
    pub positions: BTreeMap<usize, &'a str>,
}

pub(in crate::factory) struct VerifiedResult {
    pub claim: Claim,
    pub positions: BTreeMap<usize, String>,
    pub reference: String,
}

pub(in crate::factory) type Completion = Box<dyn FnOnce(&Readback<'_>) -> bool>;

struct Assignment {
    owner: Option<Rc<dyn GitHubOwner>>,
    observed: Rc<OnceCell<Partition>>,
    cut: WorkCut,
    outcome: std::cell::RefCell<Option<ClaimOutcome>>,
}
use crate::fleet::github::{PullRequestReads, Push};

/// An immutable controller assignment for one wake. The owner retains the
/// original cut, selects pending repositories in fair order and qualifies
/// completed detail work at this cut after journal readback.
struct RepoWork {
    request: RepoGap,
    pending: Vec<Repository>,
    completed: std::collections::BTreeSet<DetailKey>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::factory) struct DetailKey {
    pub repository_id: String,
    pub pull_id: String,
    pub head: String,
    pub base: String,
}

/// Reads pull request facts from the configured GitHub repositories.
pub struct RepoEvents {
    repositories: Vec<Repository>,
    issues: Vec<crate::Issue>,
    observation_cache: Option<std::path::PathBuf>,
    program_scope: Option<String>,
    pending_observation_scopes:
        RefCell<std::collections::BTreeMap<String, (String, i64, String, u32, bool)>>,
    unavailable: Option<String>,
    revision: Option<u64>,
    work: Option<RepoWork>,
    assignment: Option<Assignment>,
    #[cfg(test)]
    command: Option<Box<GitHubCommand<'static>>>,
}

impl RepoEvents {
    /// Reads the named owner/repository pairs with the bounded GitHub reader.
    #[must_use]
    pub fn new(repositories: Vec<Repository>, issues: Vec<crate::Issue>) -> Self {
        Self {
            repositories,
            issues,
            observation_cache: None,
            program_scope: None,
            pending_observation_scopes: RefCell::default(),
            unavailable: None,
            revision: None,
            work: None,
            assignment: None,
            #[cfg(test)]
            command: None,
        }
    }

    /// Uses Board's existing default SQLite cache as the ordinary M54 cursor owner.
    pub(crate) fn with_observation_cache(
        mut self,
        path: std::path::PathBuf,
        program: impl Into<String>,
    ) -> Self {
        self.observation_cache = Some(path);
        self.program_scope = Some(program.into());
        self
    }

    /// Releases page replay payloads after the factory log has appended the returned positives.
    pub(crate) fn settle_observation(&self) -> Result<(), Unreadable> {
        let Some(path) = &self.observation_cache else {
            return Ok(());
        };
        let mut store = crate::factory::source_cursor::ObservationCursorStore::open(path)
            .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?;
        for (scope, expected) in std::mem::take(&mut *self.pending_observation_scopes.borrow_mut())
        {
            store
                .settle(&scope, expected)
                .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?;
        }
        Ok(())
    }

    #[implements("FR-088-AC-31")]
    pub(crate) fn at_revision(mut self, revision: u64) -> Self {
        self.revision = Some(revision);
        self
    }

    #[implements("FR-088-AC-29")]
    pub(in crate::factory) fn assign<S: WorkStore>(
        &mut self,
        rotation: &mut WorkRotation<S>,
        cut: WorkCut,
        operation: &str,
        permits: &mut usize,
    ) -> bool {
        self.assignment = None;
        if self.unavailable.is_some() {
            return false;
        }
        if self.revision != Some(cut.request.scope_revision)
            || self.repositories != cut.request.repositories
            || cut.program_instance.trim().is_empty()
            || cut.original_cut.trim().is_empty()
            || cut.stream.trim().is_empty()
            || cut.model_revision.trim().is_empty()
            || cut.account.trim().is_empty()
            || cut.credential_namespace.trim().is_empty()
            || cut
                .request
                .since
                .is_some_and(|start| start > cut.request.through)
            || cut.generation == 0
        {
            self.unavailable = Some("stale controller cut".into());
            return false;
        }
        match rotation.claim(&cut, operation, permits) {
            Ok(outcome) => {
                self.assignment = Some(Assignment {
                    cut,
                    owner: None,
                    observed: Rc::default(),
                    outcome: std::cell::RefCell::new(Some(outcome)),
                })
            }
            Err(hold) => self.unavailable = Some(hold.to_string()),
        }
        self.assignment.is_some()
    }

    #[implements("FR-088-AC-29", "FR-088-AC-30")]
    pub(in crate::factory) fn completion<S: WorkStore + 'static>(
        &mut self,
        mut rotation: WorkRotation<S>,
        owner: Rc<dyn GitHubOwner>,
    ) -> Option<Completion> {
        let assignment = self.assignment.as_mut()?;
        assignment.owner = Some(owner.clone());
        let observed = assignment.observed.clone();
        Some(Box::new(move |receipt| {
            let Some(work) = observed.get() else {
                return true;
            };
            if work.claim.cut.request.program.as_str() != receipt.program {
                return false;
            }
            let Some(result) = owner.verified_result(work, receipt) else {
                return false;
            };
            if !result.matches(&work.claim, receipt) {
                return false;
            }
            rotation.record(&work.claim, &result.reference).is_ok()
        }))
    }

    #[cfg(test)]
    pub(in crate::factory) fn with_fixture(
        mut self,
        command: impl Fn(&[String], Instant) -> Result<Vec<u8>, String> + 'static,
    ) -> Self {
        self.command = Some(Box::new(command));
        self
    }

    /// Records a ticket-scope lookup failure as an unread repo source during ingestion.
    #[must_use]
    pub fn with_unavailable(mut self, reason: String) -> Self {
        self.unavailable = Some(reason);
        self
    }
}

use crate::fleet::github::selected::Selection;
mod projection;
#[cfg(test)]
type GitHubCommand<'a> = dyn Fn(&[String], Instant) -> Result<Vec<u8>, String> + 'a;
type PushRead<'a> = dyn Fn(&str, &str) -> Result<Vec<Push>, String> + 'a;

enum SourceRead<'a> {
    Live(&'a PullRequestReads),
    #[cfg(test)]
    Fixture(&'a GitHubCommand<'a>),
}
struct Scan<'a> {
    command: SourceRead<'a>,
    pushes: &'a PushRead<'a>,
    deadline: Instant,
}

impl Scan<'_> {
    #[implements("FR-088-AC-28")]
    fn run(&self, repository: &Repository, selected: Selection<'_>) -> Result<Vec<u8>, String> {
        match self.command {
            SourceRead::Live(reads) => projection::decode(
                selected,
                reads.selected(repository.as_str(), selected, self.deadline)?,
            ),
            #[cfg(test)]
            SourceRead::Fixture(f) => {
                let endpoint = match selected {
                    Selection::Checks(head) => format!("repos/{repository}/commits/{head}/status"),
                    _ => selected.endpoint(repository.as_str(), 1)?,
                };
                f(&[format!("{selected:?}"), endpoint], self.deadline)
            }
        }
    }

    fn repo_page(
        &self,
        repository: &Repository,
        continuation: Option<&str>,
    ) -> Result<crate::fleet::github::selected::RepoPage, String> {
        match self.command {
            SourceRead::Live(reads) => {
                reads.repo_page(repository.as_str(), continuation, self.deadline)
            }
            #[cfg(test)]
            SourceRead::Fixture(_) => Err("fixture has no provider continuation".into()),
        }
    }

    fn repo_namespace(&self) -> Result<String, String> {
        match self.command {
            SourceRead::Live(reads) => reads.repo_cursor_namespace(),
            #[cfg(test)]
            SourceRead::Fixture(_) => Err("fixture has no provider namespace".into()),
        }
    }
}

impl Adapter for RepoEvents {
    fn source(&self) -> Source {
        Source::Repo
    }

    #[implements("FR-088-AC-29", "FR-088-AC-31")]
    fn repo_request(&self, since: Option<Timestamp>, through: Timestamp) -> Option<RepoGap> {
        if let Some(assignment) = &self.assignment {
            let request = &assignment.cut.request;
            return Some(RepoGap {
                revision: request.scope_revision,
                repositories: request.repositories.clone(),
                since: request.since,
                through: request.through,
            });
        }
        if let Some(work) = &self.work {
            return Some(work.request.clone());
        }
        Some(RepoGap {
            revision: self.revision?,
            repositories: self.repositories.clone(),
            since,
            through,
        })
    }

    #[implements("FR-088-AC-11", "FR-088-AC-28", "FR-088-AC-29")]
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        if let Some(reason) = &self.unavailable {
            return Err(Unreadable(reason.clone()));
        }
        if let Some(assignment) = &self.assignment {
            let outcome = assignment
                .outcome
                .borrow_mut()
                .take()
                .unwrap_or(ClaimOutcome::NoWork);
            return run_assigned(outcome, &assignment.cut, |claim| {
                let work = assignment
                    .owner
                    .as_ref()
                    .and_then(|owner| owner.resolve(claim))
                    .filter(|work| work.matches(claim))
                    .ok_or_else(|| Unreadable("unqualified GitHub work partition".into()))?;
                let facts = self.scan(claim.cut.request.since, Some(&work))?;
                if facts.refused.is_empty()
                    && (!facts.facts.is_empty() || matches!(facts.gap, Some(ReadGap::Snapshot(_))))
                {
                    assignment
                        .observed
                        .set(work)
                        .map_err(|_| Unreadable("duplicate permit use".into()))?;
                }
                Ok(facts)
            });
        }
        if self.repositories.is_empty() {
            return Ok(Facts::default());
        }
        if let Some(work) = &self.work
            && (Some(work.request.revision) != self.revision
                || self.repositories != work.request.repositories
                || work
                    .pending
                    .iter()
                    .any(|repo| !self.repositories.contains(repo)))
        {
            return Err(Unreadable("stale GitHub controller assignment".into()));
        }
        let since = self.work.as_ref().map_or(since, |work| work.request.since);
        self.scan(since, None)
    }
}

#[implements("FR-088-AC-29")]
fn run_assigned(
    outcome: ClaimOutcome,
    cut: &WorkCut,
    read: impl FnOnce(&Claim) -> Result<Facts, Unreadable>,
) -> Result<Facts, Unreadable> {
    match outcome {
        ClaimOutcome::Admitted(permit) => permit.run(|claim| {
            if &claim.cut != cut
                || !cut.request.repositories.contains(&claim.item.repository)
                || claim.item.immutable_repository.trim().is_empty()
                || claim.item.partition.trim().is_empty()
            {
                return Err(Unreadable(
                    "unsupported or stale GitHub work partition".into(),
                ));
            }
            read(claim)
        }),
        ClaimOutcome::Recorded(_) | ClaimOutcome::NoWork => Ok(Facts {
            gap: Some(ReadGap::Snapshot("no fresh GitHub work permit".into())),
            ..Facts::default()
        }),
    }
}

impl RepoEvents {
    #[implements("FR-088-AC-28", "FR-088-AC-29")]
    fn scan(
        &self,
        since: Option<Timestamp>,
        work: Option<&Partition>,
    ) -> Result<Facts, Unreadable> {
        #[cfg(test)]
        if let Some(command) = &self.command {
            return Ok(self.observe_partition(
                since,
                &Scan {
                    command: SourceRead::Fixture(command.as_ref()),
                    deadline: Instant::now() + Duration::from_secs(10),
                    pushes: &|_, _| panic!("fixture has no head repository"),
                },
                work,
            ));
        }
        let github = PullRequestReads::live(Duration::from_secs(10));
        Ok(self.observe_partition(
            since,
            &Scan {
                deadline: github.deadline(),
                command: SourceRead::Live(&github),
                pushes: &|repo, branch| github.pushes(repo, branch),
            },
            work,
        ))
    }
}

impl RepoEvents {
    #[cfg(test)]
    fn observe(&self, since: Option<Timestamp>, scan: &Scan<'_>) -> Facts {
        self.observe_partition(since, scan, None)
    }

    #[implements("FR-088-AC-28", "FR-088-AC-29")]
    fn observe_partition(
        &self,
        since: Option<Timestamp>,
        scan: &Scan<'_>,
        work: Option<&Partition>,
    ) -> Facts {
        let mut facts = Facts::default();
        let pending = self
            .work
            .as_ref()
            .map_or(&self.repositories, |work| &work.pending);
        let claim = work.map(|p| &p.claim);
        let permitted = |facet: Facet| claim.is_none_or(|c| c.item.facet == facet);
        let mut interruptions = Vec::new();
        let facet_evidence = RefCell::new(BTreeMap::<Facet, BTreeSet<String>>::new());
        let mut facet_gaps = BTreeSet::new();
        for repository in pending {
            if claim.is_some_and(|c| &c.item.repository != repository) {
                continue;
            }
            let mut visit = |pull: GitHubPull, scope: PullScope| {
                let receipt_key = pull.detail_key().map_or_else(
                    || format!("{}#{}:unstable", repository, pull.number),
                    |key| {
                        format!(
                            "{}:{}#{}:{}:{}:{}",
                            key.repository_id,
                            key.pull_id,
                            key.head,
                            key.base,
                            pull.state,
                            pull.updated_at
                        )
                    },
                );
                facet_evidence
                    .borrow_mut()
                    .entry(Facet::Membership)
                    .or_default()
                    .insert(receipt_key.clone());
                if let Some(claim) = claim {
                    let key = pull.detail_key().ok_or_else(|| {
                        Unreadable("unknown immutable GitHub pull identity".into())
                    })?;
                    if key.repository_id != claim.item.immutable_repository {
                        return Err(Unreadable("GitHub repository identity changed".into()));
                    }
                    if let Some(pin) = &claim.item.pull {
                        if pin.provider_id != key.pull_id {
                            return Ok(());
                        }
                        if pin.revisions.as_ref().is_none_or(|(head, base)| {
                            head.as_str() != key.head || base.as_str() != key.base
                        }) {
                            return Err(Unreadable("GitHub pull revision changed".into()));
                        }
                    }
                }
                if let Some(work) = &self.work
                    && let Some(key) = pull.detail_key()
                    && work.completed.contains(&key)
                {
                    return Ok(());
                }
                let pushes = if permitted(Facet::Push)
                    && let Some(repo) = &pull.head.repo
                {
                    let records =
                        (scan.pushes)(&repo.full_name, &pull.head.r#ref).map_err(|error| {
                            Unreadable(format!(
                                "GitHub pushes for {} pull {}: {error}",
                                repo.full_name, pull.number
                            ))
                        })?;
                    facet_evidence
                        .borrow_mut()
                        .entry(Facet::Push)
                        .or_default()
                        .insert(receipt_key.clone());
                    facet_gaps.insert(format!(
                        "push:{}#{} provider activity may omit earlier moves",
                        repository, pull.number
                    ));
                    records
                } else {
                    if permitted(Facet::Push) {
                        facet_gaps.insert(format!(
                            "push:{}#{} has no current head repository",
                            repository, pull.number
                        ));
                    }
                    Vec::new()
                };
                let events = if permitted(Facet::Timeline) && scope == PullScope::History {
                    let events = read_pull_events(scan, repository, pull.number)?;
                    facet_evidence
                        .borrow_mut()
                        .entry(Facet::Timeline)
                        .or_default()
                        .insert(receipt_key.clone());
                    events
                } else {
                    Vec::new()
                };
                let head = CommitId::new(pull.head.sha.clone())
                    .map_err(|error| Unreadable(error.to_string()))?;
                let checks = if permitted(Facet::Status) {
                    let checks = read_checks(scan, repository, pull.number, &head)?;
                    if checks.is_some() {
                        facet_evidence
                            .borrow_mut()
                            .entry(Facet::Status)
                            .or_default()
                            .insert(receipt_key.clone());
                        facet_gaps.insert(format!(
                            "status:{}#{} is a current pinned-head status, not transition history",
                            repository, pull.number
                        ));
                    } else {
                        facet_gaps.insert(format!(
                            "status:{}#{} is unknown for pinned head",
                            repository, pull.number
                        ));
                    }
                    checks
                } else {
                    None
                };
                let mergeability = if permitted(Facet::Mergeability) {
                    let observed = read_mergeability(scan, repository, pull.number)?;
                    if observed.as_ref().is_some_and(|(_, base, head)| {
                        pull.base_sha.as_deref() != Some(base.as_str())
                            || pull.head.sha != head.as_str()
                    }) {
                        return Err(Unreadable(format!(
                            "GitHub {repository} pull {} mergeability pins changed",
                            pull.number
                        )));
                    }
                    if observed.is_some() {
                        facet_evidence
                            .borrow_mut()
                            .entry(Facet::Mergeability)
                            .or_default()
                            .insert(receipt_key.clone());
                    } else {
                        facet_gaps.insert(format!(
                            "mergeability:{}#{} is unknown",
                            repository, pull.number
                        ));
                    }
                    observed
                } else {
                    None
                };
                let observed_at = Timestamp::from_millis(crate::work_scope::now_ms())
                    .map_err(|error| Unreadable(error.to_string()))?;
                facts.facts.extend(
                    pull.into_events(
                        repository,
                        &self.issues,
                        pushes,
                        events,
                        PullEventContext {
                            checks,
                            mergeability,
                            since,
                            observed_at,
                        },
                    )
                    .map_err(|error| Unreadable(error.to_string()))?
                    .into_iter()
                    .filter(|fact| {
                        claim.is_none_or(|c| match &fact.payload {
                            Payload::RepoPullOpened(_)
                            | Payload::RepoPullMerged(_)
                            | Payload::RepoPullClosed(_) => c.item.facet == Facet::Membership,
                            _ => true,
                        })
                    }),
                );
                Ok(())
            };
            let result = if let Some(partition) = work {
                partition.visit(scan, &mut visit)
            } else if matches!(scan.command, SourceRead::Live(_)) {
                visit_provider_pulls(
                    repository,
                    since,
                    scan,
                    self.revision,
                    self.observation_cache.as_deref(),
                    self.program_scope.as_deref(),
                    &self.pending_observation_scopes,
                    &facet_evidence,
                    visit,
                )
            } else {
                visit_recent_pulls(
                    repository,
                    since,
                    |repo, endpoint| read_pull_page(scan, repo, endpoint),
                    visit,
                )
            };
            if let Err(error) = result {
                interruptions.push(format!("{repository} since {since:?}: {}", error.0));
            }
        }
        if !interruptions.is_empty() {
            facts.gap = Some(ReadGap::Interrupted(interruptions.join("; ")));
        } else if !self.repositories.is_empty() {
            facts.gap = Some(ReadGap::Snapshot(format!(
                "GitHub since {since:?}: incomplete facets: {}; RepoPullPage absence/deletion coverage is not reported",
                if facet_gaps.is_empty() {
                    "none".into()
                } else {
                    facet_gaps.into_iter().collect::<Vec<_>>().join("; ")
                }
            )));
        }
        facts
    }
}

/// Reads RepoPullPage through its validated Link continuation at one fixed bound. The page set is
/// update ordered, so the prior committed interval is covered with overlap and stable pull IDs are
/// deduplicated before detail facets are observed.
fn visit_provider_pulls(
    repository: &Repository,
    since: Option<Timestamp>,
    scan: &Scan<'_>,
    revision: Option<u64>,
    cache_path: Option<&std::path::Path>,
    program_scope: Option<&str>,
    pending_scopes: &RefCell<std::collections::BTreeMap<String, (String, i64, String, u32, bool)>>,
    facet_evidence: &RefCell<BTreeMap<Facet, BTreeSet<String>>>,
    mut visit: impl FnMut(GitHubPull, PullScope) -> Result<(), Unreadable>,
) -> Result<(), Unreadable> {
    let provider_namespace = scan
        .repo_namespace()
        .map_err(|error| Unreadable(format!("GitHub provider namespace: {error}")))?;
    let prefix = format!(
        "program:{}:repo:{}:provider:{}:revision:{}:since:{}:",
        program_scope.unwrap_or("unknown-program"),
        repository.as_str(),
        provider_namespace,
        revision.unwrap_or_default(),
        since.map_or_else(|| "bootstrap".into(), |at| at.millis().to_string())
    );
    let mut store = cache_path
        .map(crate::factory::source_cursor::ObservationCursorStore::open)
        .transpose()
        .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?;
    let existing = store
        .as_ref()
        .map(|store| store.load(&prefix))
        .transpose()
        .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?
        .flatten();
    let committed_watermark = store
        .as_ref()
        .map(|store| store.committed_watermark(&prefix))
        .transpose()
        .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?
        .flatten()
        .or_else(|| {
            existing
                .as_ref()
                .and_then(|cursor| cursor.committed_watermark)
        });
    let start_new_cut = existing.as_ref().is_some_and(|cursor| {
        cursor.complete
            && cursor.committed_watermark.is_some()
            && store
                .as_ref()
                .and_then(|store| store.verified_pages(&cursor.scope).ok())
                .is_some_and(|pages| pages.is_empty())
    });
    let generation = existing
        .as_ref()
        .filter(|_| !start_new_cut)
        .map(|cursor| cursor.generation.clone())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let bound = existing
        .as_ref()
        .filter(|_| !start_new_cut)
        .map_or_else(
            || Timestamp::from_millis(crate::work_scope::now_ms()),
            |cursor| Ok(cursor.observation_bound),
        )
        .map_err(|error| Unreadable(error.to_string()))?;
    let cutoff = committed_watermark.or(since).map(|watermark| {
        Timestamp::from_millis(watermark.millis().saturating_sub(REPO_OVERLAP_MS))
            .unwrap_or(Timestamp::EPOCH)
    });
    let mut continuation = existing
        .as_ref()
        .filter(|cursor| !cursor.complete && !start_new_cut)
        .and_then(|cursor| cursor.continuation.clone());
    let mut pages = if start_new_cut {
        0
    } else {
        existing.as_ref().map_or(0, |cursor| cursor.pages)
    };
    let mut expected_cursor = existing.clone();
    let mut seen_links = std::collections::BTreeSet::new();
    let mut seen_pulls = std::collections::BTreeMap::new();
    let mut restart_after_invalidation = existing
        .as_ref()
        .filter(|_| !start_new_cut)
        .is_some_and(|cursor| cursor.restart_mode);
    let mut restart_keys = existing
        .as_ref()
        .filter(|_| !start_new_cut)
        .map_or_else(BTreeSet::new, |cursor| cursor.restart_keys.clone());
    // A restart starts again at provider page one. Continuations, including across a wake,
    // retain the last timestamp from that fresh traversal for cross-page ordering checks.
    let mut previous_updated = existing
        .as_ref()
        .filter(|cursor| !start_new_cut && cursor.continuation.is_some())
        .and_then(|cursor| cursor.last_updated);
    let mut cached_previous_updated = None;
    if let Some(cursor) = &existing {
        let Some(store) = &mut store else {
            return Err(Unreadable("GitHub cursor has no SQLite owner".into()));
        };
        for (page_number, body) in store
            .verified_page_records(&cursor.scope)
            .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?
        {
            let pulls: Vec<GitHubPull> = serde_json::from_slice(&body)
                .map_err(|error| Unreadable(format!("GitHub observation page cache: {error}")))?;
            let mut verified_prefix: Vec<GitHubPull> = Vec::new();
            for pull in pulls {
                let updated = pull.updated()?;
                if !restart_after_invalidation
                    && cached_previous_updated.is_some_and(|previous| updated.millis() > previous)
                {
                    return Err(Unreadable(format!(
                        "GitHub {repository} cached Repo pages changed update order"
                    )));
                }
                if !restart_after_invalidation {
                    cached_previous_updated = Some(updated.millis());
                }
                if updated <= bound && !cutoff.is_some_and(|cutoff| updated < cutoff) {
                    if pull.detail_key().is_none() {
                        return Err(Unreadable(format!(
                            "GitHub {repository} pull {} omitted stable source identity",
                            pull.number
                        )));
                    }
                    let stale_number = pull.number;
                    let detail = match verified_detail(scan, repository, pull) {
                        Ok(detail) => detail,
                        Err(error) => {
                            let verified_prefix_body = serde_json::to_vec(&verified_prefix)
                                .map_err(|encode| Unreadable(encode.to_string()))?;
                            let mut retained: BTreeSet<String> = seen_pulls
                                .values()
                                .map(|pull: &GitHubPull| pull.number.to_string())
                                .collect();
                            retained
                                .extend(verified_prefix.iter().map(|pull| pull.number.to_string()));
                            retained.insert(stale_number.to_string());
                            store
                                .restart_after_stale_detail(
                                    cursor,
                                    page_number,
                                    verified_prefix_body,
                                    retained,
                                )
                                .map_err(|restart| {
                                    Unreadable(format!("GitHub observation cache: {restart}"))
                                })?;
                            return Err(error);
                        }
                    };
                    let key = (
                        detail.number,
                        detail.head.sha.clone(),
                        detail.base_sha.clone(),
                    );
                    if seen_pulls.insert(key, detail.clone()).is_some() {
                        return Err(Unreadable(format!(
                            "GitHub {repository} cached Repo pages repeat pull {}",
                            detail.number
                        )));
                    }
                    verified_prefix.push(detail.clone());
                    visit(detail, PullScope::History)?;
                }
            }
        }
        for (facet, evidence) in &cursor.facet_evidence {
            facet_evidence
                .borrow_mut()
                .entry(*facet)
                .or_default()
                .extend(evidence.iter().cloned());
        }
        if cursor.complete && !start_new_cut {
            pending_scopes.borrow_mut().insert(
                cursor.scope.clone(),
                (
                    cursor.generation.clone(),
                    cursor.observation_bound.millis(),
                    cursor.version_cut.clone(),
                    cursor.pages,
                    cursor.complete,
                ),
            );
            return Ok(());
        }
    }
    let mut fresh_pulls = std::collections::BTreeSet::new();
    for _ in 0..REPO_PAGE_LIMIT {
        let page = scan
            .repo_page(repository, continuation.as_deref())
            .map_err(|error| Unreadable(format!("GitHub Repo page for {repository}: {error}")))?;
        let decoded = projection::decode(
            Selection::Recent {
                page: 1,
                ordered: true,
            },
            serde_json::Value::Array(page.rows),
        )
        .map_err(|error| Unreadable(format!("GitHub Repo page for {repository}: {error}")))?;
        let pulls = String::from_utf8(decoded)
            .map_err(|error| Unreadable(format!("GitHub Repo page for {repository}: {error}")))?
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                serde_json::from_str::<GitHubPull>(line).map_err(|error| {
                    Unreadable(format!("GitHub Repo page for {repository}: {error}"))
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut reached_overlap = false;
        for pull in &pulls {
            let updated = pull.updated()?;
            if previous_updated.is_some_and(|previous| updated.millis() > previous) {
                return Err(Unreadable(format!(
                    "GitHub {repository} Repo pages changed update order"
                )));
            }
            previous_updated = Some(updated.millis());
            if pull.detail_key().is_none() {
                return Err(Unreadable(format!(
                    "GitHub {repository} pull {} omitted stable source identity",
                    pull.number
                )));
            }
            reached_overlap |= updated <= bound && cutoff.is_some_and(|cutoff| updated < cutoff);
        }
        let next = page.continuation.clone();
        let checkpoint_continuation = if reached_overlap { None } else { next.clone() };
        let page_number = pages.saturating_add(1);
        let scope = existing
            .as_ref()
            .map_or_else(|| prefix.clone(), |cursor| cursor.scope.clone());
        let mut verified_page: Vec<GitHubPull> = Vec::new();
        for pull in pulls {
            let updated = pull.updated()?;
            if updated > bound {
                // This occurrence moved beyond the immutable cut while its detail
                // was being revalidated. Keep the prior verified positive and let
                // the next overlapping cut observe the newer version.
                if restart_after_invalidation {
                    restart_keys.remove(&pull.number.to_string());
                }
                continue;
            }
            if cutoff.is_some_and(|cutoff| updated < cutoff) {
                continue;
            }
            let key = (pull.number, pull.head.sha.clone(), pull.base_sha.clone());
            if !fresh_pulls.insert(key.clone()) {
                return Err(Unreadable(format!(
                    "GitHub {repository} repeated pull {} within provider pages",
                    pull.number
                )));
            }
            let duplicate_cached = seen_pulls
                .get(&key)
                .is_some_and(|previous| restart_after_invalidation && previous.same_version(&pull));
            if seen_pulls.contains_key(&key) && !restart_after_invalidation {
                return Err(Unreadable(format!(
                    "GitHub {repository} repeated pull {} across provider pages",
                    pull.number
                )));
            }
            let detail = match verified_detail(scan, repository, pull.clone()) {
                Ok(detail) => detail,
                Err(error) => {
                    if let (Some(store), Some(expected)) = (&mut store, expected_cursor.as_ref()) {
                        let verified_page_body = serde_json::to_vec(&verified_page)
                            .map_err(|encode| Unreadable(encode.to_string()))?;
                        let mut retained = restart_keys.clone();
                        retained.extend(
                            seen_pulls
                                .values()
                                .map(|pull: &GitHubPull| pull.number.to_string()),
                        );
                        retained.extend(verified_page.iter().map(|pull| pull.number.to_string()));
                        retained.insert(pull.number.to_string());
                        store
                            .restart_after_stale_detail(
                                expected,
                                page_number,
                                verified_page_body,
                                retained,
                            )
                            .map_err(|restart| {
                                Unreadable(format!("GitHub observation cache: {restart}"))
                            })?;
                    }
                    return Err(error);
                }
            };
            restart_keys.remove(&detail.number.to_string());
            if duplicate_cached
                && seen_pulls
                    .get(&key)
                    .is_some_and(|previous| previous.same_version(&detail))
            {
                continue;
            }
            seen_pulls.insert(key, detail.clone());
            verified_page.push(detail.clone());
            visit(detail, PullScope::History)?;
        }
        let raw_page = serde_json::to_vec(&verified_page)
            .map_err(|error| Unreadable(format!("GitHub observation page encode: {error}")))?;
        pages = page_number;
        let scan_complete = checkpoint_continuation.is_none() && restart_keys.is_empty();
        if let Some(store) = &mut store {
            let cursor = crate::factory::source_cursor::ObservationCursor {
                scope: scope.clone(),
                generation: generation.clone(),
                repository: repository.clone(),
                scope_revision: revision.unwrap_or_default(),
                since,
                observation_bound: bound,
                continuation: checkpoint_continuation.clone(),
                version_cut: format!("repo-updated-desc:{}", bound.millis()),
                pages,
                complete: scan_complete,
                restart_keys: restart_keys.clone(),
                // Keep the marker until downstream settlement, including a completed
                // cut that may be replayed after a crash before its append.
                restart_mode: restart_after_invalidation,
                last_updated: previous_updated,
                committed_watermark: existing
                    .as_ref()
                    .and_then(|cursor| cursor.committed_watermark),
                facet_evidence: facet_evidence.borrow().clone(),
                verified_page: raw_page,
            };
            store
                .checkpoint(&cursor, expected_cursor.as_ref())
                .map_err(|error| Unreadable(format!("GitHub observation cache: {error}")))?;
            expected_cursor = Some(cursor);
        }
        if reached_overlap {
            if !restart_keys.is_empty() {
                return Err(Unreadable(format!(
                    "GitHub {repository} restarted Repo scan did not reconcile retained pulls"
                )));
            }
            if store.is_some() {
                if let Some(cursor) = expected_cursor.as_ref() {
                    pending_scopes.borrow_mut().insert(
                        cursor.scope.clone(),
                        (
                            cursor.generation.clone(),
                            cursor.observation_bound.millis(),
                            cursor.version_cut.clone(),
                            cursor.pages,
                            cursor.complete,
                        ),
                    );
                }
            }
            return Ok(());
        }
        let Some(next) = checkpoint_continuation else {
            if !restart_keys.is_empty() {
                return Err(Unreadable(format!(
                    "GitHub {repository} restarted Repo scan ended before retained pulls reappeared"
                )));
            }
            if store.is_some() {
                if let Some(cursor) = expected_cursor.as_ref() {
                    pending_scopes.borrow_mut().insert(
                        cursor.scope.clone(),
                        (
                            cursor.generation.clone(),
                            cursor.observation_bound.millis(),
                            cursor.version_cut.clone(),
                            cursor.pages,
                            cursor.complete,
                        ),
                    );
                }
            }
            return Ok(());
        };
        if !seen_links.insert(next.clone()) {
            return Err(Unreadable(format!(
                "GitHub {repository} repeated provider continuation"
            )));
        }
        continuation = Some(next);
    }
    Err(Unreadable(format!(
        "GitHub {repository} Repo page bound exhausted"
    )))
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct GitHubPull {
    repository_id: Option<String>,
    pull_id: Option<String>,
    base_sha: Option<String>,
    number: u64,
    state: String,
    draft: bool,
    created_at: String,
    updated_at: String,
    closed_at: Option<String>,
    merged_at: Option<String>,
    merge_commit_sha: Option<String>,
    head: GitHubHead,
    title: String,
}

const PULL_PAGE_SIZE: usize = 100;
const REPO_PAGE_LIMIT: usize = 100;
const REPO_OVERLAP_MS: i64 = 60_000;

impl VerifiedResult {
    fn matches(&self, claim: &Claim, receipt: &Readback<'_>) -> bool {
        self.claim == *claim
            && !self.reference.trim().is_empty()
            && self
                .positions
                .iter()
                .map(|(pos, line)| (*pos, line.as_str()))
                .eq(receipt.positions.iter().map(|(pos, line)| (*pos, *line)))
    }
}

impl Partition {
    fn matches(&self, claim: &Claim) -> bool {
        self.claim == *claim
            && self.completed.keys().eq(claim.details.iter())
            && !self.pulls.is_empty()
            && self.pulls.len() <= PULL_PAGE_SIZE
            && self.pulls.keys().all(|n| *n != 0)
            && self.pulls.values().collect::<BTreeSet<_>>().len() == self.pulls.len()
            && self
                .pulls
                .values()
                .chain(self.completed.values())
                .all(|key| {
                    key.repository_id == claim.item.immutable_repository
                        && !key.pull_id.trim().is_empty()
                        && !key.head.trim().is_empty()
                        && !key.base.trim().is_empty()
                })
            && claim.item.pull.as_ref().is_none_or(|pin| {
                self.pulls.values().all(|p| {
                    p.pull_id == pin.provider_id
                        && pin
                            .revisions
                            .as_ref()
                            .is_some_and(|(h, b)| h.as_str() == p.head && b.as_str() == p.base)
                })
            })
    }

    fn visit(
        &self,
        scan: &Scan<'_>,
        visit: &mut impl FnMut(GitHubPull, PullScope) -> Result<(), Unreadable>,
    ) -> Result<(), Unreadable> {
        let repository = &self.claim.item.repository;
        let done: BTreeSet<_> = self.completed.values().collect();
        for (number, pin) in &self.pulls {
            if done.contains(pin) {
                continue;
            }
            let mut rows = read_pulls(scan, repository, Selection::Pull(*number))?;
            let pull = rows
                .pop()
                .filter(|p| {
                    rows.is_empty() && p.number == *number && p.detail_key().as_ref() == Some(pin)
                })
                .ok_or_else(|| Unreadable("changed GitHub pull partition identity".into()))?;
            visit(pull, PullScope::History)?;
        }
        Ok(())
    }
}

#[implements("FR-088-AC-28")]
fn read_pull_page(
    scan: &Scan<'_>,
    repository: &Repository,
    endpoint: &str,
) -> Result<Vec<GitHubPull>, Unreadable> {
    let page = endpoint
        .rsplit_once("&page=")
        .and_then(|(_, p)| p.parse().ok())
        .unwrap_or(1);
    let selected = [
        Selection::Oldest,
        Selection::Probe,
        Selection::Recent {
            page,
            ordered: true,
        },
        Selection::Recent {
            page,
            ordered: false,
        },
    ]
    .into_iter()
    .find(|s| s.endpoint(repository.as_str(), 1).as_deref() == Ok(endpoint))
    .ok_or_else(|| Unreadable("undeclared Repo page or exhausted budget".into()))?;
    read_pulls(scan, repository, selected)
}

fn read_pulls(
    scan: &Scan<'_>,
    repository: &Repository,
    selection: Selection<'_>,
) -> Result<Vec<GitHubPull>, Unreadable> {
    let output = scan
        .run(repository, selection)
        .map_err(|error| Unreadable(format!("gh pull requests for {repository}: {error}")))?;
    let text = String::from_utf8(output)
        .map_err(|error| Unreadable(format!("gh pull requests for {repository}: {error}")))?;

    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|error| {
                Unreadable(format!(
                    "gh pull request line {} for {repository}: {error}",
                    index + 1
                ))
            })
        })
        .collect()
}

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
enum PullScope {
    History,
    CurrentHead,
}

/// A commit status or base push can change an open head without touching the PR.
/// Read a single page of the oldest open heads and stop when it overlaps the
/// updated window. Refuse incomplete coverage instead of walking all open pages.
#[implements("FR-088-AC-6", "FR-088-AC-11")]
fn older_open_heads(
    repository: &Repository,
    cutoff: Timestamp,
    mut fetch: impl FnMut(&Repository, &str) -> Result<Vec<GitHubPull>, Unreadable>,
    mut visit: impl FnMut(GitHubPull, PullScope) -> Result<(), Unreadable>,
) -> Result<(), Unreadable> {
    let endpoint = format!(
        "repos/{repository}/pulls?state=open&per_page={PULL_PAGE_SIZE}&sort=updated&direction=asc"
    );
    let pulls = fetch(repository, &endpoint)?;
    if pulls.len() == PULL_PAGE_SIZE {
        // Probe the first omitted head before spending any detail requests.
        let next = format!(
            "repos/{repository}/pulls?state=open&per_page=1&sort=updated&direction=asc&page={}",
            PULL_PAGE_SIZE + 1
        );
        if let Some(pr) = fetch(repository, &next)?.first()
            && pr.updated()? < cutoff
        {
            return Err(Unreadable(format!(
                "{repository} has more than {PULL_PAGE_SIZE} older open heads to check"
            )));
        }
    }
    for pull in pulls {
        if pull.updated()? >= cutoff {
            break;
        }
        visit(pull, PullScope::CurrentHead)?;
    }
    Ok(())
}

/// Read pull history in descending update order up to and including the cutoff.
#[implements("FR-088-AC-11", "FR-088-AC-29")]
fn visit_recent_pulls(
    repository: &Repository,
    since: Option<Timestamp>,
    mut fetch: impl FnMut(&Repository, &str) -> Result<Vec<GitHubPull>, Unreadable>,
    mut visit: impl FnMut(GitHubPull, PullScope) -> Result<(), Unreadable>,
) -> Result<(), Unreadable> {
    let order = if since.is_some() {
        "&sort=updated&direction=desc"
    } else {
        ""
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut page = 1_u64;
    loop {
        let endpoint = format!(
            "repos/{repository}/pulls?state=all&per_page={PULL_PAGE_SIZE}{order}&page={page}"
        );
        let pulls = fetch(repository, &endpoint)?;
        let last_page = pulls.len() < PULL_PAGE_SIZE;
        for pull in pulls {
            if let Some(cutoff) = since
                && pull.updated()? < cutoff
            {
                return older_open_heads(repository, cutoff, fetch, visit);
            }
            if !seen.insert(pull.number) {
                return Err(Unreadable(format!(
                    "GitHub {repository} repeated pull {} across moving pages",
                    pull.number
                )));
            }
            visit(pull, PullScope::History)?;
        }
        if last_page {
            return Ok(());
        }
        page += 1;
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct GitHubHead {
    sha: String,
    r#ref: String,
    repo: Option<GitHubHeadRepository>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct GitHubHeadRepository {
    full_name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubStatus {
    state: String,
    statuses: Vec<GitHubStatusItem>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubStatusItem {
    updated_at: String,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubPullEvent {
    event: String,
    created_at: Option<String>,
}

struct PullEventContext {
    checks: Option<(ChecksState, Timestamp, &'static str)>,
    mergeability: Option<(bool, CommitId, CommitId)>,
    since: Option<Timestamp>,
    observed_at: Timestamp,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubMergeability {
    base: Option<GitHubSha>,
    head: Option<GitHubSha>,
    mergeable: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GitHubSha {
    sha: String,
}

#[implements("FR-088-AC-28")]
fn read_mergeability(
    scan: &Scan<'_>,
    repository: &Repository,
    number: u64,
) -> Result<Option<(bool, CommitId, CommitId)>, Unreadable> {
    let output = scan
        .run(repository, Selection::Mergeability(number))
        .map_err(|error| {
            Unreadable(format!(
                "gh mergeability for {repository} pull {number}: {error}"
            ))
        })?;
    decode_mergeability(&output).map_err(|error| {
        Unreadable(format!(
            "gh mergeability for {repository} pull {number}: {error}"
        ))
    })
}

fn decode_mergeability(bytes: &[u8]) -> Result<Option<(bool, CommitId, CommitId)>, String> {
    let result =
        serde_json::from_slice::<GitHubMergeability>(bytes).map_err(|error| error.to_string())?;
    let (Some(mergeable), Some(base), Some(head)) = (result.mergeable, result.base, result.head)
    else {
        return Ok(None);
    };
    let base = CommitId::new(base.sha).map_err(|error| error.to_string())?;
    let head = CommitId::new(head.sha).map_err(|error| error.to_string())?;
    Ok(Some((mergeable, base, head)))
}

#[implements("FR-088-AC-28")]
fn read_pull_events(
    scan: &Scan<'_>,
    repository: &Repository,
    number: u64,
) -> Result<Vec<GitHubPullEvent>, Unreadable> {
    let output = scan
        .run(repository, Selection::Events(number))
        .map_err(|error| {
            Unreadable(format!("gh events for {repository} pull {number}: {error}"))
        })?;
    String::from_utf8(output)
        .map_err(|error| Unreadable(error.to_string()))?
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).map_err(|error| Unreadable(error.to_string())))
        .collect()
}

#[implements("FR-088-AC-28")]
fn read_checks(
    scan: &Scan<'_>,
    repository: &Repository,
    number: u64,
    head: &CommitId,
) -> Result<Option<(ChecksState, Timestamp, &'static str)>, Unreadable> {
    let output = scan
        .run(repository, Selection::Checks(head.as_str()))
        .map_err(|error| {
            Unreadable(format!("gh checks for {repository} pull {number}: {error}"))
        })?;
    let status = serde_json::from_slice::<GitHubStatus>(&output).map_err(|error| {
        Unreadable(format!("gh checks for {repository} pull {number}: {error}"))
    })?;
    let state = match status.state.as_str() {
        "pending" => (ChecksState::Pending, "pending"),
        "success" => (ChecksState::Passing, "success"),
        "failure" | "error" => (ChecksState::Failing, "failure"),
        _ => return Ok(None),
    };
    let Some(at) = status
        .statuses
        .iter()
        .filter_map(|item| Timestamp::parse(&item.updated_at).ok())
        .max()
    else {
        return Ok(None);
    };
    Ok(Some((state.0, at, state.1)))
}

impl GitHubPull {
    #[implements("FR-088-AC-29")]
    fn detail_key(&self) -> Option<DetailKey> {
        let nonempty = |value: &String| !value.trim().is_empty();
        let key = DetailKey {
            repository_id: self.repository_id.clone().filter(nonempty)?,
            pull_id: self.pull_id.clone().filter(nonempty)?,
            head: self.head.sha.clone(),
            base: self.base_sha.clone().filter(nonempty)?,
        };
        nonempty(&key.head).then_some(key)
    }

    fn updated(&self) -> Result<Timestamp, Unreadable> {
        Timestamp::parse(&self.updated_at)
            .map_err(|error| Unreadable(format!("invalid pull updated_at: {error}")))
    }

    fn into_events(
        self,
        repository: &Repository,
        issues: &[crate::Issue],
        pushes: Vec<Push>,
        mut source_events: Vec<GitHubPullEvent>,
        context: PullEventContext,
    ) -> Result<Vec<super::super::event::NewEvent>, FactoryError> {
        let pull_request = PullRequestRef {
            repository: repository.clone(),
            number: self.number,
        };
        let head = CommitId::new(self.head.sha)?;
        let url = format!(
            "https://github.com/{}/pull/{}",
            repository.as_str(),
            self.number
        );
        let issue_refs = issues.iter().collect::<Vec<_>>();
        let (matched, _) = crate::fleet::pr_identity::matched_tickets(
            &url,
            &self.title,
            &self.head.r#ref,
            &issue_refs,
        );
        let related_tickets = matched
            .into_iter()
            .map(|issue| Ticket::new(issue.identifier.clone()))
            .collect::<Result<Vec<_>, _>>()?;
        let ticket = related_tickets.first().cloned();
        let mut events = Vec::new();
        let created = Timestamp::parse(&self.created_at)?;
        let ended = self
            .merged_at
            .as_deref()
            .or(self.closed_at.as_deref())
            .map(Timestamp::parse)
            .transpose()?;
        let creation_second = created.millis().div_euclid(1000);
        let initial_head = pushes
            .iter()
            .filter(|push| push.at <= creation_second)
            .max_by_key(|push| push.at)
            .map(|push| CommitId::new(push.head.clone()))
            .transpose()?;
        source_events.sort_by_key(|event| {
            event
                .created_at
                .as_deref()
                .and_then(|value| Timestamp::parse(value).ok())
        });
        let initial_draft = source_events
            .iter()
            .find_map(|event| match event.event.as_str() {
                "ready_for_review" => Some(true),
                "converted_to_draft" | "convert_to_draft" => Some(false),
                _ => None,
            })
            .unwrap_or(self.draft);
        if let Some(initial_head) = initial_head
            && context.since.is_none_or(|cut| created >= cut)
        {
            events.push(super::super::event::NewEvent::exact(
                &format!("{}#{}:pull_opened", repository.as_str(), self.number),
                created,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoPullOpened(super::super::event::PullOpened {
                    ticket: ticket.clone(),
                    head: initial_head,
                    draft: initial_draft,
                }),
            )?);
        }
        for push in pushes {
            if push.at <= creation_second {
                continue;
            }
            let millis = push
                .at
                .checked_mul(1000)
                .ok_or_else(|| FactoryError::store("GitHub push timestamp overflow"))?;
            let at = Timestamp::from_millis(millis)?;
            if ended.is_some_and(|end| at > end) {
                continue;
            }
            if context.since.is_some_and(|cut| at < cut) {
                continue;
            }
            let pushed = CommitId::new(push.head)?;
            let id = EventId::pushed(&pull_request, &pushed)?;
            events.push(super::super::event::NewEvent::exact(
                raw_event_id(&id)?,
                at,
                Subject::PullRequest(pull_request.clone()),
                Payload::RepoPushed(Pushed { head: pushed }),
            )?);
        }
        for event in source_events {
            let Some(native_at) = event.created_at.as_deref() else {
                continue;
            };
            let at = Timestamp::parse(native_at)?;
            if context.since.is_some_and(|cut| at < cut) {
                continue;
            }
            match event.event.as_str() {
                "ready_for_review" | "converted_to_draft" | "convert_to_draft" => {
                    let draft = event.event != "ready_for_review";
                    let id = EventId::draft_changed(&pull_request, draft, at)?;
                    events.push(super::super::event::NewEvent::exact(
                        raw_event_id(&id)?,
                        at,
                        Subject::PullRequest(pull_request.clone()),
                        Payload::RepoDraftChanged(DraftChanged { draft }),
                    )?);
                }
                _ => {}
            }
        }
        if let Some((mergeable, base, conflict_head)) = context.mergeability
            && let Some(event) = conflict_observation(
                &pull_request,
                &base,
                &conflict_head,
                !mergeable,
                context.observed_at,
                context.since,
            )?
        {
            events.push(event);
        }
        if let Some(merged_at) = self.merged_at {
            let at = Timestamp::parse(&merged_at)?;
            if context.since.is_none_or(|cut| at >= cut)
                && let Some(merge_commit) = self.merge_commit_sha
            {
                let merge_commit = CommitId::new(merge_commit)?;
                let id = super::super::event::EventId::pull_merged(&pull_request, &merge_commit)?;
                events.push(super::super::event::NewEvent::exact(
                    raw_event_id(&id)?,
                    at,
                    Subject::PullRequest(pull_request.clone()),
                    Payload::RepoPullMerged(PullMerged {
                        merge_commit,
                        head: head.clone(),
                    }),
                )?);
            }
        } else if self.state.eq_ignore_ascii_case("closed")
            && let Some(closed_at) = self.closed_at
        {
            let at = Timestamp::parse(&closed_at)?;
            if context.since.is_none_or(|cut| at >= cut) {
                events.push(super::super::event::NewEvent::exact(
                    &format!("{}#{}:pull_closed:{at}", repository.as_str(), self.number),
                    at,
                    Subject::PullRequest(pull_request.clone()),
                    Payload::RepoPullClosed(Empty {}),
                )?);
            }
        }
        if let Some((state, completed_at, state_name)) = context.checks
            && context.since.is_none_or(|cut| completed_at >= cut)
        {
            let id = EventId::checks_changed(&pull_request, &head, state_name, completed_at)?;
            events.push(super::super::event::NewEvent::exact(
                raw_event_id(&id)?,
                completed_at,
                Subject::PullRequest(pull_request),
                Payload::RepoChecksChanged(ChecksChanged {
                    head,
                    state,
                    completed_at: Some(completed_at),
                }),
            )?);
        }
        for ticket in related_tickets {
            for event in &mut events {
                event.related.push(Subject::Change(ticket.clone()));
            }
        }
        Ok(events)
    }

    fn same_version(&self, detail: &Self) -> bool {
        self.detail_key().is_some()
            && self.detail_key() == detail.detail_key()
            && self.state == detail.state
            && self.draft == detail.draft
            && self.created_at == detail.created_at
            && self.updated_at == detail.updated_at
            && self.closed_at == detail.closed_at
            && self.merged_at == detail.merged_at
            && self.merge_commit_sha == detail.merge_commit_sha
            && self.head.r#ref == detail.head.r#ref
            && self.head.repo.as_ref().map(|repo| &repo.full_name)
                == detail.head.repo.as_ref().map(|repo| &repo.full_name)
    }
}

fn verified_detail(
    scan: &Scan<'_>,
    repository: &Repository,
    page: GitHubPull,
) -> Result<GitHubPull, Unreadable> {
    let mut details = read_pulls(scan, repository, Selection::Pull(page.number))?;
    if details.len() != 1 || !page.same_version(&details[0]) {
        return Err(Unreadable(format!(
            "GitHub {repository} pull {} changed after its provider page",
            page.number
        )));
    }
    Ok(details.pop().expect("one verified pull detail"))
}

fn conflict_observation(
    pull_request: &PullRequestRef,
    base: &CommitId,
    head: &CommitId,
    conflicting: bool,
    observed_at: Timestamp,
    since: Option<Timestamp>,
) -> Result<Option<super::super::event::NewEvent>, FactoryError> {
    if since.is_some_and(|cut| observed_at < cut) {
        return Ok(None);
    }
    let id = EventId::new(
        Source::Repo,
        &format!(
            "{}:conflict_changed:{}:{}:{}:{conflicting}",
            pull_request.repository.as_str(),
            pull_request.number,
            base.as_str(),
            head.as_str()
        ),
    )?;
    Ok(Some(super::super::event::NewEvent {
        id,
        host: None,
        subject: Subject::PullRequest(pull_request.clone()),
        related: Vec::new(),
        event_time: Some(observed_at),
        time_quality: TimeQuality::ObservedAfter,
        payload: Payload::RepoConflictChanged(super::super::event::ConflictChanged { conflicting }),
    }))
}

fn raw_event_id(id: &EventId) -> Result<&str, FactoryError> {
    id.as_str().strip_prefix("repo:").ok_or_else(|| {
        FactoryError::new(
            super::super::error::FactoryErrorCode::Payload,
            "repo event id has the wrong source",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-088-AC-29")]
    fn recorded_or_unenrolled_work_never_launches_a_provider_read() {
        use crate::factory::source_cursor::{RepoRequest, WorkItem};
        let repository = Repository::new("owner/repo").unwrap();
        let cut = WorkCut {
            request: RepoRequest {
                program: crate::factory::model::ProgramId::new("p").unwrap(),
                scope_revision: 1,
                repositories: vec![repository.clone()],
                since: None,
                through: Timestamp::from_millis(2).unwrap(),
            },
            program_instance: "instance".into(),
            stream: "stream".into(),
            generation: 1,
            account: "account".into(),
            credential_namespace: "namespace".into(),
            model_revision: "model".into(),
            original_cut: "cut".into(),
        };
        let mut repo = RepoEvents::new(vec![repository.clone()], vec![]).at_revision(1);
        repo.command = Some(Box::new(|_, _| panic!("no fresh permit")));
        let claim = Claim {
            operation: "original".into(),
            cut: cut.clone(),
            item: WorkItem {
                repository,
                immutable_repository: "id".into(),
                facet: Facet::Timeline,
                partition: "partition".into(),
                pull: None,
            },
            revision: 1,
            details: Default::default(),
            continuation: None,
        };
        repo.assignment = Some(Assignment {
            cut: cut.clone(),
            observed: Rc::default(),
            owner: None,
            outcome: std::cell::RefCell::new(Some(ClaimOutcome::Recorded(claim))),
        });
        assert_eq!(
            repo.repo_request(None, Timestamp::from_millis(99).unwrap())
                .unwrap()
                .through,
            cut.request.through
        );
        for _ in 0..2 {
            let read = repo.read(None).unwrap();
            assert!(read.facts.is_empty() && read.gap.is_some());
        }
        let mut permits = 1;
        assert!(!repo.assign(&mut WorkRotation::default(), cut, "next", &mut permits));
        assert!(repo.read(None).is_err());
        assert_eq!(permits, 1);
    }

    #[test]
    #[trace("FR-088-AC-29", "FR-088-AC-30")]
    fn qualified_partition_visits_only_unfinished_pins_and_rejects_stale_readback() {
        use crate::factory::source_cursor::{RepoRequest, WorkItem};
        let repository = Repository::new("o/r").unwrap();
        let claim = Claim {
            operation: "op".into(),
            revision: 3,
            details: BTreeSet::from(["opaque-detail".into()]),
            continuation: Some("opaque-continuation".into()),
            cut: WorkCut {
                request: RepoRequest {
                    program: crate::factory::model::ProgramId::new("p").unwrap(),
                    scope_revision: 1,
                    repositories: vec![repository.clone()],
                    since: None,
                    through: Timestamp::from_millis(200).unwrap(),
                },
                program_instance: "instance".into(),
                stream: "stream".into(),
                generation: 1,
                account: "account".into(),
                credential_namespace: "namespace".into(),
                model_revision: "model".into(),
                original_cut: "cut".into(),
            },
            item: WorkItem {
                repository: repository.clone(),
                immutable_repository: "node".into(),
                facet: Facet::Membership,
                partition: "opaque-partition".into(),
                pull: None,
            },
        };
        let pin = |number| DetailKey {
            repository_id: "node".into(),
            pull_id: format!("pull-{number}"),
            head: "head".into(),
            base: "base".into(),
        };
        let mut partition = Partition {
            claim: claim.clone(),
            pulls: BTreeMap::from([(7, pin(7)), (237, pin(237))]),
            completed: BTreeMap::from([("opaque-detail".into(), pin(7))]),
        };
        assert!(partition.matches(&claim));
        let mut other = claim.clone();
        other.continuation = None;
        assert!(!partition.matches(&other));
        let source = RepoEvents::new(vec![repository], vec![]);
        let scan = Scan {
            deadline: Instant::now() + Duration::from_secs(10),
            pushes: &|_, _| panic!("wrong facet"),
            command: SourceRead::Fixture(&|args, _| {
                assert_eq!(args.last().unwrap(), "repos/o/r/pulls/237");
                assert_eq!(args[0], "Pull(237)");
                Ok(br#"{"repository_id":"node","pull_id":"pull-237","base_sha":"base","number":237,"state":"closed","draft":false,"created_at":"2025-12-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z","closed_at":"2026-01-01T00:00:00Z","title":"work","head":{"sha":"head","ref":"branch","repo":null}}"#.to_vec())
            }),
        };
        let read = source.observe_partition(None, &scan, Some(&partition));
        assert!(
            read.facts
                .iter()
                .any(|f| matches!(f.payload, Payload::RepoPullClosed(_)))
        );
        partition.pulls.get_mut(&237).unwrap().head.push('x');
        assert!(matches!(
            source.observe_partition(None, &scan, Some(&partition)).gap,
            Some(ReadGap::Interrupted(_))
        ));
        let receipt = Readback {
            program: "p",
            positions: BTreeMap::from([(12, "line")]),
        };
        let mut result = VerifiedResult {
            claim: claim.clone(),
            positions: BTreeMap::from([(12, "line".into())]),
            reference: "fixture".into(),
        };
        assert!(result.matches(&claim, &receipt));
        assert!(!result.matches(&other, &receipt));
        result.positions.insert(12, "changed".into());
        assert!(!result.matches(&claim, &receipt));
        result.positions = BTreeMap::from([(11, "line".into())]);
        assert!(!result.matches(&claim, &receipt));
    }

    struct Observed(Facts);

    impl Adapter for Observed {
        fn source(&self) -> Source {
            Source::Repo
        }
        fn read(&self, _: Option<Timestamp>) -> Result<Facts, Unreadable> {
            Ok(self.0.clone())
        }
    }

    #[trace("FR-088-AC-28", "FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-11")]
    #[test]
    fn repo_deadline_retains_verified_facts_and_one_gap_on_retry() {
        use crate::factory::ingest::{FactoryLog, ProgramId, ingest};
        let deadline = Instant::now() + Duration::from_secs(10);
        let source = RepoEvents::new(
            vec![
                Repository::new("agent-ix/first").unwrap(),
                Repository::new("agent-ix/second").unwrap(),
                Repository::new("agent-ix/third").unwrap(),
            ],
            vec![],
        );
        let calls = std::cell::Cell::new(0);
        let scan = Scan {
            deadline,
            command: SourceRead::Fixture(&|args, end| {
                assert_eq!(end, deadline);
                calls.set(calls.get() + 1);
                let url = args.last().unwrap();
                if url.contains("/second/") {
                    return Err("source deadline exceeded".into());
                }
                if url.contains("pulls?") {
                    let head = if url.contains("/third/") {
                        "agent-ix/third"
                    } else {
                        "agent-ix/first"
                    };
                    return Ok(format!(r#"{{"number":7,"state":"open","draft":false,"created_at":"2026-01-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z","title":"work","head":{{"sha":"head","ref":"branch","repo":{{"full_name":"{head}"}}}}}}"#).into_bytes());
                }
                if url.contains("/issues/") {
                    return Ok(vec![]);
                }
                if url.ends_with("/status") {
                    return Ok(br#"{"state":"pending","statuses":[]}"#.to_vec());
                }
                assert!(url.ends_with("/pulls/7"));
                Ok(br#"{"mergeable":null}"#.to_vec())
            }),
            pushes: &|repo, branch| {
                assert!(matches!(repo, "agent-ix/first" | "agent-ix/third"));
                assert_eq!(branch, "branch");
                Ok(vec![Push {
                    at: 1,
                    head: "head".into(),
                }])
            },
        };
        let read = source.observe(None, &scan);
        assert_eq!(calls.get(), 9);
        assert!(read.facts.iter().any(|fact| {
            fact.subject
                == Subject::PullRequest(crate::factory::model::PullRequestRef {
                    repository: Repository::new("agent-ix/third").unwrap(),
                    number: 7,
                })
        }));
        let Some(ReadGap::Interrupted(reason)) = &read.gap else {
            panic!("interruption expected")
        };
        assert!(reason.contains("second") && reason.contains("deadline"));
        let program = ProgramId::new("p").unwrap();
        let mut store = crate::program_store::MemoryStore::default();
        let mut log = FactoryLog::new(&mut store, &program);
        let now = Timestamp::parse("2026-01-02T00:00:00Z").unwrap();
        let adapter = Observed(read);
        for expected in [2, 0] {
            let result = ingest(&mut log, &program, &[&adapter], None, now).unwrap();
            assert_eq!(result.unread, [Source::Repo]);
            assert_eq!(result.appended, expected);
        }
        let events = log.read().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].id.as_str(), "repo:agent-ix/first#7:pull_opened");
        assert_eq!(
            events[0].event_time,
            Some(Timestamp::parse("2026-01-01T00:00:00Z").unwrap())
        );
        assert_eq!(events[0].time_quality, TimeQuality::Exact);
        assert!(matches!(events[1].payload, Payload::LogSourceGap(_)));
    }

    #[trace("FR-088-AC-29")]
    #[test]
    fn moving_pages_do_not_repeat_detail_work_or_prove_membership() {
        let repo = Repository::new("agent-ix/board").unwrap();
        let mut visited = Vec::new();
        let result = visit_recent_pulls(
            &repo,
            None,
            |_, url| {
                if url.ends_with("page=1") {
                    return Ok((1..=100).map(|n| pull(n, "2026-02-01T00:00:00Z")).collect());
                }
                Ok(vec![pull(100, "2026-02-01T00:00:00Z")])
            },
            |pr, _| {
                visited.push(pr.number);
                Ok(())
            },
        );
        assert!(result.unwrap_err().0.contains("moving pages"));
        assert_eq!(visited.len(), 100);
    }

    #[trace("FR-088-AC-29")]
    #[test]
    fn unchanged_old_pull_still_yields_late_push_and_status_with_unknown_history() {
        let source = RepoEvents::new(vec![Repository::new("o/r").unwrap()], vec![]);
        let scan = Scan {
            deadline: Instant::now() + Duration::from_secs(10),
            command: SourceRead::Fixture(&|args, _| {
                let url = args.last().unwrap();
                if url.contains("pulls?") {
                    return Ok(br#"{"number":7,"state":"open","draft":false,"created_at":"2020-01-01T00:00:00Z","updated_at":"2020-01-01T00:00:00Z","title":"work","head":{"sha":"head","ref":"branch","repo":{"full_name":"o/r"}}}"#.to_vec());
                }
                if url.ends_with("/status") {
                    return Ok(br#"{"state":"success","statuses":[{"updated_at":"2026-01-01T00:00:00Z"}]}"#.to_vec());
                }
                assert!(url.ends_with("/pulls/7"));
                Ok(br#"{"mergeable":null}"#.to_vec())
            }),
            pushes: &|_, _| {
                Ok(vec![Push {
                    at: 1_767_225_600,
                    head: "head".into(),
                }])
            },
        };
        let read = source.observe(
            Some(Timestamp::parse("2025-01-01T00:00:00Z").unwrap()),
            &scan,
        );
        assert!(
            matches!(read.gap, Some(ReadGap::Snapshot(message)) if message.contains("history"))
        );
        assert!(
            read.facts
                .iter()
                .any(|f| matches!(f.payload, Payload::RepoPushed(_)))
        );
        assert!(
            read.facts
                .iter()
                .any(|f| matches!(f.payload, Payload::RepoChecksChanged(_)))
        );
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn repo_restart_keeps_original_requests_open_across_scope_changes() {
        use crate::factory::ingest::{FactoryLog, ProgramId, ingest};
        let mut store = crate::program_store::MemoryStore::default();
        let program = ProgramId::new("p").unwrap();
        for revision in [1, 2, 2] {
            let source = RepoEvents::new(
                vec![Repository::new(format!("o/r{revision}")).unwrap()],
                vec![],
            )
            .at_revision(revision)
            .with_unavailable("scope unknown".into());
            let now = Timestamp::from_millis(i64::try_from(revision * 1000).unwrap()).unwrap();
            let mut log = FactoryLog::new(&mut store, &program);
            let report = ingest(&mut log, &program, &[&source], None, now).unwrap();
            assert_eq!(report.unread, [Source::Repo]);
        }
        let mut log = FactoryLog::new(&mut store, &program);
        let now = Timestamp::from_millis(3000).unwrap();
        let report = ingest(
            &mut log,
            &program,
            &[&Observed(Facts::default())],
            Some(now),
            now,
        )
        .unwrap();
        assert_eq!(report.unread, [Source::Repo]);
        let events = log.read().unwrap();
        assert_eq!(events.len(), 2);
        for (event, rev) in events.iter().zip([1, 2]) {
            let Payload::LogSourceGap(gap) = &event.payload else {
                panic!("expected gap")
            };
            let request = gap.repo.as_ref().unwrap();
            assert_eq!(request.revision, rev);
            assert_eq!(request.repositories[0].as_str(), format!("o/r{rev}"));
            assert_eq!(request.through, gap.since);
        }
    }

    #[trace("FR-088-AC-28", "FR-088-AC-29", "FR-088-AC-31")]
    #[test]
    fn owner_reorders_unfinished_repos_across_real_adapter_wakes_at_a_fixed_cut() {
        use crate::factory::ingest::{FactoryLog, ProgramId, ingest};
        use std::cell::RefCell;
        use std::rc::Rc;

        let program = ProgramId::new("p").unwrap();
        let mut store = crate::program_store::MemoryStore::default();
        let at = Timestamp::parse("2026-01-02T00:00:00Z").unwrap();
        let later = Timestamp::parse("2026-01-03T00:00:00Z").unwrap();
        let repos = vec![
            Repository::new("o/a").unwrap(),
            Repository::new("o/b").unwrap(),
        ];
        let request = RepoGap {
            revision: 1,
            repositories: repos.clone(),
            since: None,
            through: at,
        };
        let commands = Rc::new(RefCell::new(Vec::new()));
        let wake = |store: &mut crate::program_store::MemoryStore, work: RepoWork, now| {
            let mut adapter = RepoEvents::new(repos.clone(), vec![]).at_revision(1);
            adapter.work = Some(work);
            let calls = Rc::clone(&commands);
            adapter.command = Some(Box::new(move |args, _| {
                let path = args.last().unwrap();
                calls.borrow_mut().push(path.clone());
                if path.contains("pulls?") {
                    let row = |n| {
                        serde_json::json!({
                            "repository_id": if path.contains("o/a/") { "A" } else { "B" },
                            "pull_id": format!("P{n}"), "number": n, "base_sha": "base",
                            "head": {"sha":"head","ref":"branch","repo":null},
                            "state":"closed","draft":false,"title":"closed unmerged",
                            "created_at":"2025-12-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z",
                            "closed_at":"2026-01-01T00:00:00Z"
                        })
                        .to_string()
                    };
                    return Ok(if path.contains("o/a/") {
                        [row(1), row(2)].join("\n")
                    } else {
                        row(3)
                    }
                    .into_bytes());
                }
                if path.contains("/issues/2/") {
                    return Err("source deadline exceeded".into());
                }
                if path.contains("/issues/") {
                    return Ok(vec![]);
                }
                if path.ends_with("/status") {
                    return Ok(br#"{"state":"pending","statuses":[]}"#.to_vec());
                }
                Ok(br#"{"mergeable":null}"#.to_vec())
            }));
            let mut log = FactoryLog::new(store, &program);
            let report = ingest(&mut log, &program, &[&adapter], None, now).unwrap();
            assert_eq!(report.unread, [Source::Repo]);
            log.read().unwrap()
        };
        let first = wake(
            &mut store,
            RepoWork {
                request: request.clone(),
                pending: repos.clone(),
                completed: Default::default(),
            },
            at,
        );
        assert_eq!(first.len(), 2);
        assert!(matches!(first[0].payload, Payload::RepoPullClosed(_)));
        let Payload::LogSourceGap(gap) = &first[1].payload else {
            panic!("missing original cut")
        };
        // The fixture owner supplies a new work assignment only after readback.
        // No page number, updated time or adapter-local state survives this wake.
        let second = wake(
            &mut store,
            RepoWork {
                request: gap.repo.clone().unwrap(),
                pending: vec![repos[1].clone(), repos[0].clone()],
                completed: [DetailKey {
                    repository_id: "A".into(),
                    pull_id: "P1".into(),
                    head: "head".into(),
                    base: "base".into(),
                }]
                .into(),
            },
            later,
        );
        assert_eq!(second.len(), 3);
        assert_eq!(second[..2], first);
        assert!(second[2].id.as_str().starts_with("repo:o/b#3:pull_closed:"));
        assert_eq!(
            commands
                .borrow()
                .iter()
                .filter(|path| path.contains("/issues/1/"))
                .count(),
            1
        );
    }

    fn pull(number: u64, updated_at: &str) -> GitHubPull {
        GitHubPull {
            repository_id: None,
            pull_id: None,
            base_sha: None,
            number,
            state: "open".to_owned(),
            draft: false,
            created_at: "2020-01-01T00:00:00Z".to_owned(),
            updated_at: updated_at.to_owned(),
            closed_at: None,
            merged_at: None,
            merge_commit_sha: None,
            head: GitHubHead {
                sha: "head".to_owned(),
                r#ref: "feature".to_owned(),
                repo: None,
            },
            title: "old pull with a new update".to_owned(),
        }
    }

    #[trace("FR-088-AC-11")]
    #[test]
    fn since_scan_stops_before_enriching_first_older_pull() {
        let repo = Repository::new("agent-ix/ix-board").unwrap();
        let cutoff = "2026-12-01T00:00:00Z";
        let mut pages = Vec::new();
        let mut details = Vec::new();
        visit_recent_pulls(
            &repo,
            Some(Timestamp::parse(cutoff).unwrap()),
            |_, endpoint| {
                pages.push(endpoint.to_owned());
                match pages.len() {
                    1 => Ok((1..=100).map(|n| pull(n, "2026-12-02T00:00:00Z")).collect()),
                    2 => Ok(std::iter::once(pull(101, cutoff))
                        .chain((102..=200).map(|n| pull(n, "2026-11-30T23:59:59Z")))
                        .collect()),
                    3 => Ok(vec![]),
                    _ => panic!("requested history beyond the cutoff"),
                }
            },
            |pr, scope| {
                assert_eq!(scope, PullScope::History);
                details.push(pr.number);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(details, (1..=101).collect::<Vec<_>>());
        assert_eq!(
            pages,
            [
                "repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=1",
                "repos/agent-ix/ix-board/pulls?state=all&per_page=100&sort=updated&direction=desc&page=2",
                "repos/agent-ix/ix-board/pulls?state=open&per_page=100&sort=updated&direction=asc",
            ]
        );
    }

    #[trace("FR-088-AC-11")]
    #[test]
    fn an_older_open_head_can_have_recent_checks_and_a_new_conflict() {
        let repo = Repository::new("owner/repo").unwrap();
        let since = Some(Timestamp::parse("2026-12-01T00:00:00Z").unwrap());
        let check_at = Timestamp::parse("2026-12-02T00:00:00Z").unwrap();
        let observed = Timestamp::parse("2026-12-03T00:00:00Z").unwrap();
        let mut facts = Vec::new();
        visit_recent_pulls(
            &repo,
            since,
            |_, endpoint| {
                let mut pulls = vec![pull(7, "2026-11-01T00:00:00Z")];
                if endpoint.contains("state=open") {
                    pulls.push(pull(8, "2026-12-01T00:00:00Z"));
                }
                Ok(pulls)
            },
            |pr, scope| {
                assert_eq!(pr.number, 7);
                assert_eq!(scope, PullScope::CurrentHead);
                facts.extend(
                    pr.into_events(
                        &repo,
                        &[],
                        vec![],
                        vec![],
                        PullEventContext {
                            checks: Some((ChecksState::Passing, check_at, "success")),
                            mergeability: Some((
                                false,
                                CommitId::new("new-base").unwrap(),
                                CommitId::new("head").unwrap(),
                            )),
                            since,
                            observed_at: observed,
                        },
                    )
                    .unwrap(),
                );
                Ok(())
            },
        )
        .unwrap();
        assert!(facts.iter().any(
            |event| matches!(&event.payload, Payload::RepoChecksChanged(checks)
            if checks.completed_at == Some(check_at))
        ));
        assert!(facts.iter().any(
            |event| matches!(&event.payload, Payload::RepoConflictChanged(conflict)
            if conflict.conflicting && event.event_time == Some(observed))
        ));
    }

    #[trace("FR-088-AC-11")]
    #[test]
    fn without_a_cutoff_the_reader_keeps_the_original_order_and_full_history() {
        let repo = Repository::new("owner/repo").unwrap();
        let mut reads = 0;
        let mut details = Vec::new();
        visit_recent_pulls(
            &repo,
            None,
            |_, endpoint| {
                reads += 1;
                assert_eq!(
                    endpoint,
                    format!("repos/owner/repo/pulls?state=all&per_page=100&page={reads}")
                );
                match reads {
                    1 => Ok((1..=100).map(|n| pull(n, "2026-12-02T00:00:00Z")).collect()),
                    2 => Ok(vec![pull(101, "2020-01-01T00:00:00Z")]),
                    _ => panic!("requested a page after the last short page"),
                }
            },
            |pr, scope| {
                assert_eq!(scope, PullScope::History);
                details.push(pr.number);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(details, (1..=101).collect::<Vec<_>>());
    }

    #[trace("FR-088-AC-6", "FR-088-AC-11")]
    #[test]
    fn an_unreadable_page_or_invalid_cutoff_key_stops_the_scan() {
        let repo = Repository::new("owner/repo").unwrap();
        let since = Some(Timestamp::parse("2026-12-01T00:00:00Z").unwrap());
        for page in [
            Err(Unreadable("rate limited".into())),
            Ok(vec![pull(7, "bad")]),
        ] {
            let mut response = Some(page);
            let result = visit_recent_pulls(
                &repo,
                since,
                |_, _| response.take().unwrap(),
                |_, _| panic!("unexpected details"),
            );
            assert!(result.is_err());
        }
    }

    #[trace("FR-088-AC-6", "FR-088-AC-11")]
    #[test]
    fn a_truncated_open_snapshot_reports_a_gap_before_reading_details() {
        let repo = Repository::new("owner/repo").unwrap();
        let cutoff = Timestamp::parse("2026-12-01T00:00:00Z").unwrap();
        let mut calls = 0;
        let result = older_open_heads(
            &repo,
            cutoff,
            |_, endpoint| {
                calls += 1;
                assert!(endpoint.contains("state=open"));
                match calls {
                    1 => Ok((1..=100).map(|n| pull(n, "2026-10-01T00:00:00Z")).collect()),
                    2 => {
                        assert!(endpoint.ends_with("page=101"));
                        Ok(vec![pull(101, "2026-11-01T00:00:00Z")])
                    }
                    _ => panic!("open head snapshot exceeded its budget"),
                }
            },
            |_, _| panic!("incomplete snapshot"),
        );
        assert!(result.is_err());
        assert_eq!(calls, 2);
    }

    fn attached_issue(identifier: &str, url: &str) -> crate::Issue {
        crate::Issue {
            id: crate::IssueId("issue-id".to_owned()),
            identifier: identifier.to_owned(),
            title: "factory change".to_owned(),
            description: None,
            state: "Started".to_owned(),
            state_name: "Started".to_owned(),
            state_type: crate::WorkflowStateType::Started,
            parent_id: None,
            team_key: crate::TeamKey("SWM".to_owned()),
            assignee_id: None,
            assignee_name: None,
            project_id: None,
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: vec![url.to_owned()],
            attachments_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: vec![crate::PullRequestFact {
                url: url.to_owned(),
                repo: "ix-board".to_owned(),
                number: 7,
                status: crate::PullRequestStatus::Merged,
                draft: false,
                created_at: None,
                merged_at: None,
                updated_at: None,
            }],
            labels: Vec::new(),
            labels_complete: true,
        }
    }

    #[test]
    fn mergeability_reader_decodes_true_false_and_unknown() {
        let passing = decode_mergeability(
            br#"{"mergeable":true,"base":{"sha":"base"},"head":{"sha":"head"}}"#,
        )
        .unwrap()
        .unwrap();
        let conflicting = decode_mergeability(
            br#"{"mergeable":false,"base":{"sha":"base"},"head":{"sha":"head"}}"#,
        )
        .unwrap()
        .unwrap();
        let unknown = decode_mergeability(
            br#"{"mergeable":null,"base":{"sha":"base"},"head":{"sha":"head"}}"#,
        )
        .unwrap();
        assert!(passing.0);
        assert!(!conflicting.0);
        assert!(unknown.is_none());
    }

    #[test]
    fn conflict_observation_identity_tracks_revision_and_inclusive_cutoff() {
        let pull = PullRequestRef {
            repository: Repository::new("agent-ix/ix-board").unwrap(),
            number: 7,
        };
        let base = CommitId::new("base-1").unwrap();
        let head = CommitId::new("head-1").unwrap();
        let observed = Timestamp::parse("2026-01-03T00:00:01Z").unwrap();
        let first = conflict_observation(&pull, &base, &head, true, observed, Some(observed))
            .unwrap()
            .unwrap();
        let later_observation = conflict_observation(
            &pull,
            &base,
            &head,
            true,
            Timestamp::parse("2026-01-03T00:00:02Z").unwrap(),
            None,
        )
        .unwrap()
        .unwrap();
        let changed_base = conflict_observation(
            &pull,
            &CommitId::new("base-2").unwrap(),
            &head,
            true,
            observed,
            None,
        )
        .unwrap()
        .unwrap();
        let too_recent = conflict_observation(
            &pull,
            &base,
            &head,
            true,
            observed,
            Some(Timestamp::parse("2026-01-03T00:00:02Z").unwrap()),
        )
        .unwrap();
        assert_eq!(first.id, later_observation.id);
        assert_ne!(first.id, changed_base.id);
        assert!(too_recent.is_none());
    }

    /// Trace: FR-088-AC-2, FR-088-AC-11.
    #[test]
    fn pull_request_facts_have_stable_ids_and_source_times() {
        let repo = Repository::new("agent-ix/ix-board").unwrap();
        let pull = GitHubPull {
            repository_id: None,
            pull_id: None,
            base_sha: None,
            number: 7,
            state: "closed".to_owned(),
            draft: false,
            created_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-03T00:00:00Z".to_owned(),
            closed_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merged_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merge_commit_sha: Some("merge".to_owned()),
            head: GitHubHead {
                sha: "head".to_owned(),
                r#ref: "feature".to_owned(),
                repo: None,
            },
            title: "add factory".to_owned(),
        };
        let issues = vec![attached_issue(
            "SWM-7",
            "https://github.com/agent-ix/ix-board/pull/7",
        )];
        let source_events = vec![GitHubPullEvent {
            event: "ready_for_review".to_owned(),
            created_at: Some("2026-01-01T00:05:00Z".to_owned()),
        }];
        let pushes = vec![
            Push {
                at: Timestamp::parse("2025-12-31T23:55:00Z").unwrap().millis() / 1000,
                head: "initial-head".to_owned(),
            },
            Push {
                at: Timestamp::parse("2026-01-01T00:10:00Z").unwrap().millis() / 1000,
                head: "new-head".to_owned(),
            },
            Push {
                at: Timestamp::parse("2026-01-04T00:00:00Z").unwrap().millis() / 1000,
                head: "after-close".to_owned(),
            },
        ];
        let first = pull
            .into_events(
                &repo,
                &issues,
                pushes.clone(),
                source_events.clone(),
                PullEventContext {
                    checks: None,
                    mergeability: Some((
                        false,
                        CommitId::new("base").unwrap(),
                        CommitId::new("head").unwrap(),
                    )),
                    since: None,
                    observed_at: Timestamp::parse("2026-01-03T00:00:01Z").unwrap(),
                },
            )
            .unwrap();
        assert!(
            first
                .iter()
                .any(|event| event.kind().as_str() == "pull_merged")
        );
        let opened = first
            .iter()
            .find(|event| event.kind().as_str() == "pull_opened")
            .unwrap();
        assert!(
            matches!(&opened.payload, Payload::RepoPullOpened(super::super::super::event::PullOpened { head, draft: true, .. }) if head.as_str() == "initial-head")
        );
        assert!(first.iter().all(|event| event.event_time.is_some()));
        assert!(first.iter().any(|event| {
            event.kind().as_str() == "conflict_changed"
                && event.time_quality == TimeQuality::ObservedAfter
        }));
        assert!(
            first
                .iter()
                .all(|event| !event.id.as_str().starts_with("repo:repo:"))
        );
        assert!(
            first
                .iter()
                .all(|event| event.related == vec![Subject::Change(Ticket::new("SWM-7").unwrap())])
        );
        let pushed = first
            .iter()
            .find(|event| event.kind().as_str() == "pushed")
            .unwrap();
        assert_eq!(
            pushed.event_time,
            Some(Timestamp::parse("2026-01-01T00:10:00Z").unwrap())
        );
        assert!(
            matches!(&pushed.payload, Payload::RepoPushed(Pushed { head }) if head.as_str() == "new-head")
        );
        assert!(!first.iter().any(|event| {
            matches!(&event.payload, Payload::RepoPushed(Pushed { head }) if head.as_str() == "after-close")
        }));
        assert!(first.iter().any(|event| {
            event.kind().as_str() == "draft_changed"
                && matches!(
                    &event.payload,
                    Payload::RepoDraftChanged(DraftChanged { draft: false })
                )
                && event.event_time == Some(Timestamp::parse("2026-01-01T00:05:00Z").unwrap())
        }));
        let again = GitHubPull {
            repository_id: None,
            pull_id: None,
            base_sha: None,
            number: 7,
            state: "closed".to_owned(),
            draft: false,
            created_at: "2026-01-01T00:00:00Z".to_owned(),
            updated_at: "2026-01-03T00:00:00Z".to_owned(),
            closed_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merged_at: Some("2026-01-03T00:00:00Z".to_owned()),
            merge_commit_sha: Some("merge".to_owned()),
            head: GitHubHead {
                sha: "head".to_owned(),
                r#ref: "feature".to_owned(),
                repo: None,
            },
            title: "add factory".to_owned(),
        }
        .into_events(
            &repo,
            &issues,
            pushes,
            source_events,
            PullEventContext {
                checks: None,
                mergeability: Some((
                    false,
                    CommitId::new("base").unwrap(),
                    CommitId::new("head").unwrap(),
                )),
                since: None,
                observed_at: Timestamp::parse("2026-01-03T00:00:01Z").unwrap(),
            },
        )
        .unwrap();
        assert_eq!(first, again);
    }
}
