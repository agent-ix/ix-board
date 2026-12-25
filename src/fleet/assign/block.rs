// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet assign --block` and `scope set --lane --block`: a Block assignment puts the
//! `block/<slug>` label on its tickets before the relay commit and removes exactly the labels it
//! added when the commit is refused, so a lane never holds a Block token without its labels.

use ix_trace_rs::implements;

use super::{
    AssignCaller, AssignDefect, AssignError, AssignLedger, AssignReport, AssignRequest,
    AssignWriter, Prepared, final_description, prepare, record, same_lane, validate_tickets,
};
use crate::block::{BlockSlug, slugs_of_labels};
use crate::program_review::AssignmentMode;
use crate::tracker::{LabelChange, Ticket, Tracker};
use crate::work_scope::{Scope, ScopeRef};
use crate::{Issue, IssueBatch};

/// The comment marker of a Block assignment; the lane is written in lower case so every
/// spelling of it finds the same marker.
#[must_use]
#[implements("FR-035-AC-22")]
pub fn comment_marker(lane: &str, slug: &BlockSlug, scope_set_at_ms: i64) -> String {
    format!(
        "<!-- ix-board assignment lane={} block={} scope_set_at_ms={scope_set_at_ms} -->",
        lane.to_lowercase(),
        slug.as_str()
    )
}

/// The Block of a request, refused unless the program assigns Blocks.
#[implements("FR-035-AC-25", "FR-055-AC-26")]
fn block_of(request: &AssignRequest) -> Result<&BlockSlug, AssignError> {
    let slug = request
        .block
        .as_ref()
        .ok_or_else(|| AssignError::Refused("no Block given".into()))?;
    if request.assignment != AssignmentMode::Blocks {
        return Err(AssignError::Refused(format!(
            "--block needs a program in blocks mode; this program assigns by {}",
            request.assignment.as_str()
        )));
    }
    Ok(slug)
}

/// Refuses a ticket whose label list is incomplete or that carries another Block's label.
#[implements("FR-035-AC-24", "FR-055-AC-26")]
fn check_labels(issues: &[&Issue], slug: &BlockSlug) -> Result<(), AssignError> {
    for issue in issues {
        if !issue.labels_complete {
            return Err(AssignError::Refused(format!(
                "{} has more labels than were read; its Block cannot be verified",
                issue.identifier
            )));
        }
        if let Some(other) = slugs_of_labels(issue.labels.iter().map(String::as_str))
            .into_iter()
            .find(|other| other != slug)
        {
            return Err(AssignError::Refused(format!(
                "{} carries {}, another Block",
                issue.identifier,
                other.label()
            )));
        }
    }
    Ok(())
}

fn same_refs(a: &[ScopeRef], b: &[ScopeRef]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.key() == b.key())
}

/// Whether `held` is this run's assignment: the same ordered references, the same final
/// description and the same writer.
fn is_this_run(held: &Scope, refs: &[ScopeRef], description: Option<&str>, set_by: &str) -> bool {
    same_refs(&held.refs, refs)
        && held.description.as_deref() == description
        && held.set_by == set_by
}

/// Labels the run added, so a refused commit can take exactly those off again.
struct Labels<'a> {
    tracker: &'a dyn Tracker,
    label: String,
    added: Vec<Ticket>,
}

impl<'a> Labels<'a> {
    fn new(tracker: &'a dyn Tracker, slug: &BlockSlug) -> Self {
        Self {
            tracker,
            label: slug.label(),
            added: Vec::new(),
        }
    }

    /// Puts the label on every ticket. A failure part-way takes the added labels off again.
    fn ensure(&mut self, tickets: &[String]) -> Result<(), AssignError> {
        for id in tickets {
            let result = self
                .tracker
                .ticket(id)
                .and_then(|ticket| Ok((self.tracker.ensure_label(&ticket, &self.label)?, ticket)));
            match result {
                Ok((LabelChange::Added, ticket)) => self.added.push(ticket),
                Ok((LabelChange::Present, _)) => {}
                Err(error) => {
                    let left = self.undo();
                    return Err(AssignError::Labels(format!(
                        "{id}: {error}{}",
                        left_behind(&left)
                    )));
                }
            }
        }
        Ok(())
    }

    /// Takes the added labels off; returns the tickets whose label could not be removed.
    fn undo(&mut self) -> Vec<String> {
        let mut left = Vec::new();
        for ticket in self.added.drain(..) {
            if self.tracker.remove_label(&ticket, &self.label).is_err() {
                left.push(ticket.identifier);
            }
        }
        left
    }

    fn added_ids(&self) -> Vec<String> {
        self.added
            .iter()
            .map(|ticket| ticket.identifier.clone())
            .collect()
    }
}

fn left_behind(left: &[String]) -> String {
    if left.is_empty() {
        String::new()
    } else {
        format!("; labels left on {}", left.join(", "))
    }
}

/// Posts the assignment comment on the first ticket unless one with its marker exists. A
/// failure is reported as `assignment_comment_unposted`; a rerun posts it.
#[implements("FR-035-AC-22")]
fn ensure_comment(tracker: &dyn Tracker, report: &mut AssignReport, slug: &BlockSlug, body: &str) {
    let Some(first) = report.tickets.first().cloned() else {
        return;
    };
    let marker = comment_marker(&report.lane, slug, report.scope_set_at_ms);
    let posted = tracker.ticket(&first).and_then(|ticket| {
        if ticket.comments.iter().any(|c| c.body.contains(&marker)) {
            return Ok(());
        }
        tracker
            .post_comment(&ticket.id, &format!("{body}\n\n{marker}"))
            .map(|_| ())
    });
    if let Err(error) = posted {
        report.defects.push(AssignDefect {
            kind: "assignment_comment_unposted".to_owned(),
            detail: format!("{first}: {error}; rerun the same command to post it"),
        });
    }
}

/// The report of a run that found its own committed scope: nothing is sent and no scope is
/// written; missing labels, the ledger row and the comment are completed.
#[implements("FR-035-AC-21")]
fn resume(
    ledger: &mut impl AssignLedger,
    tracker: &dyn Tracker,
    writer: &AssignCaller,
    lane: &str,
    held: Scope,
    slug: &BlockSlug,
    body: &str,
) -> Result<AssignReport, AssignError> {
    let tickets = held.tickets();
    let mut labels = Labels::new(tracker, slug);
    labels.ensure(&tickets)?;
    let set_at_ms = held.set_at_ms;
    let mut report = AssignReport {
        sender_role: "orchestrator".to_owned(),
        sender_addr: writer
            .lane
            .as_ref()
            .map_or_else(|| "ix-board".to_owned(), ToString::to_string),
        lane: lane.to_owned(),
        tickets,
        scope: held,
        sent_at_ms: set_at_ms,
        scope_set_at_ms: set_at_ms,
        delivery_claim: [0; 32],
        previous_tickets: Vec::new(),
        defects: Vec::new(),
        block: Some(slug.label()),
        resumed: true,
        labels_added: labels.added_ids(),
    };
    match ledger.recorded(lane, set_at_ms) {
        Ok(true) => {}
        Ok(false) => {
            if let Err(error) = ledger.record(&report) {
                report.defects.push(AssignDefect {
                    kind: "ledger_unwritable".to_owned(),
                    detail: error,
                });
            }
        }
        Err(error) => report.defects.push(AssignDefect {
            kind: "ledger_unwritable".to_owned(),
            detail: error,
        }),
    }
    ensure_comment(tracker, &mut report, slug, body);
    Ok(report)
}

/// `fleet assign --block`: resume check, prepare (no write), labels, relay commit, ledger row,
/// comment. A relay refusal after the labels removes exactly the labels this run added; a lost
/// reply is resolved by reading the held scope again.
///
/// # Errors
///
/// A refusal before any write, a tracker failure on the labels, or a relay commit that did not
/// happen, as [`AssignError`].
#[implements(
    "FR-035-AC-19",
    "FR-035-AC-20",
    "FR-035-AC-21",
    "FR-035-AC-24",
    "FR-035-AC-25"
)]
pub fn assign_block(
    bus: &mut impl AssignWriter,
    ledger: &mut impl AssignLedger,
    tracker: &dyn Tracker,
    request: &AssignRequest,
    batch: &IssueBatch,
    writer: &AssignCaller,
) -> Result<AssignReport, AssignError> {
    let slug = block_of(request)?;
    // The resume check comes first: a ticket that changed state since the committed run must
    // not refuse its completion.
    let held = bus.lane_scopes().map_err(AssignError::Relay)?;
    let held_entry = held
        .iter()
        .find(|(holder, _)| same_lane(holder, &request.lane));
    if let Some((holder, scope)) = held_entry {
        let description = final_description(request, Some(scope));
        if is_this_run(
            scope,
            &request.scope.refs,
            description.as_deref(),
            &writer.name,
        ) {
            let known = scope
                .tickets()
                .iter()
                .filter_map(|id| {
                    batch.issues.iter().find(|issue| {
                        issue.identifier.eq_ignore_ascii_case(id)
                            || issue.id.0.eq_ignore_ascii_case(id)
                    })
                })
                .collect::<Vec<_>>();
            let body =
                super::assignment_text(holder, scope, &known, Some(slug)).unwrap_or_default();
            return resume(ledger, tracker, writer, holder, scope.clone(), slug, &body);
        }
        let held_slug = scope
            .description
            .as_deref()
            .and_then(BlockSlug::from_description);
        if held_slug.as_ref() == Some(slug) && scope.set_by != writer.name {
            return Err(AssignError::Refused(format!(
                "lane {holder} already holds {} set by {}",
                slug.label(),
                scope.set_by
            )));
        }
    }
    let issues = validate_tickets(request, batch)?;
    check_labels(&issues, slug)?;
    let prepared = prepare(bus, request, batch, writer)?;
    let mut labels = Labels::new(tracker, slug);
    labels.ensure(&prepared.ids)?;
    let set_at_ms = commit(bus, &prepared, &mut labels)?;
    let body = prepared.message.text.clone();
    let mut report = record(ledger, prepared, set_at_ms);
    report.block = Some(slug.label());
    report.labels_added = labels.added_ids();
    ensure_comment(tracker, &mut report, slug, &body);
    Ok(report)
}

/// The relay commit of a prepared Block assignment.
#[implements("FR-035-AC-20")]
fn commit(
    bus: &mut impl AssignWriter,
    prepared: &Prepared,
    labels: &mut Labels<'_>,
) -> Result<i64, AssignError> {
    match bus.assign(
        &prepared.lane,
        &prepared.scope,
        &prepared.message,
        prepared.revision,
    ) {
        Ok(set_at_ms) => Ok(set_at_ms),
        Err(error) if error.is_refused() => {
            let left = labels.undo();
            Err(AssignError::NotCommitted(format!(
                "{error}{}",
                left_behind(&left)
            )))
        }
        Err(error) => {
            // The reply may be lost after a commit: the held scope decides. When it cannot be
            // read the outcome is unknown, and the labels stay: labels without a lane are a
            // reported state, a token without its labels is not.
            let held = match bus.lane_scopes() {
                Ok(held) => held,
                Err(read_error) => {
                    return Err(AssignError::Send(format!(
                        "{error}; outcome unknown: the held scope could not be read ({read_error}); \
                         labels kept; rerun the same command to resume or assign"
                    )));
                }
            };
            let committed = {
                held.into_iter()
                    .find(|(holder, _)| same_lane(holder, &prepared.lane))
                    .map(|(_, scope)| scope)
                    .filter(|scope| {
                        is_this_run(
                            scope,
                            &prepared.scope.refs,
                            prepared.scope.description.as_deref(),
                            &prepared.scope.set_by,
                        )
                    })
            };
            match committed {
                Some(scope) => Ok(scope.set_at_ms),
                None => {
                    let left = labels.undo();
                    Err(AssignError::NotCommitted(format!(
                        "{error}{}",
                        left_behind(&left)
                    )))
                }
            }
        }
    }
}

/// The scope write of `scope set --lane --block`: the Block checks of `fleet assign --block`,
/// then the labels, then the lane scope, with no message, ledger row or comment.
///
/// # Errors
///
/// A refusal before any write, a tracker failure on the labels, or a refused scope write.
#[implements("FR-055-AC-26")]
pub fn seed_block(
    bus: &mut impl AssignWriter,
    tracker: &dyn Tracker,
    request: &AssignRequest,
    batch: &IssueBatch,
    writer: &AssignCaller,
) -> Result<Scope, AssignError> {
    let slug = block_of(request)?;
    if !request
        .orchestrator
        .as_deref()
        .zip(writer.lane.as_ref())
        .is_some_and(|(orchestrator, caller)| same_lane(orchestrator, &caller.to_string()))
    {
        return Err(AssignError::NotOrchestrator(
            "only the program assigner (orchestrator, else coordinator) seeds a Block".into(),
        ));
    }
    let issues = validate_tickets(request, batch)?;
    check_labels(&issues, slug)?;
    let ids = issues
        .iter()
        .map(|issue| issue.identifier.clone())
        .collect::<Vec<_>>();
    let revision = bus
        .lane_revision(&request.lane)
        .map_err(AssignError::Relay)?;
    let held = bus.lane_scopes().map_err(AssignError::Relay)?;
    if let Some((ticket, holder)) = super::reserved_elsewhere(&held, &request.lane, &ids) {
        return Err(AssignError::AssignedElsewhere {
            ticket,
            off_roster: request
                .roster_lanes
                .as_ref()
                .is_some_and(|lanes| !lanes.contains(&holder.to_lowercase())),
            lane: holder,
        });
    }
    let held_scope = held
        .iter()
        .find(|(holder, _)| same_lane(holder, &request.lane))
        .map(|(_, scope)| scope);
    let mut scope = request.scope.clone();
    scope.set_by.clone_from(&writer.name);
    scope.description = final_description(request, held_scope);
    relay_core::scope::validate_lane_scope(&(&scope).into())
        .map_err(|error| AssignError::Refused(error.to_string()))?;
    let mut labels = Labels::new(tracker, slug);
    labels.ensure(&ids)?;
    match bus.write_scope(&request.lane, &scope, revision) {
        Ok(stored) => Ok(stored),
        Err(error) => {
            let left = labels.undo();
            Err(AssignError::Send(format!("{error}{}", left_behind(&left))))
        }
    }
}
