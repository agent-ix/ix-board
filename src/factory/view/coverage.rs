// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Source health at the same cut as the rows that consume it (FR-090).
use crate::factory::event::{Event, Payload, SourceGap};
use crate::factory::fold::LateRecord;
use crate::factory::model::{Source, Timestamp};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Whether this source can answer at the cut.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Freshness {
    /// Evidence in the freshness window.
    Fresh,
    /// No event within the window.
    Stale,
    /// Never seen or explicitly unreadable.
    Unavailable,
}

/// Evidence of one source's health.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SourceHealth {
    /// Latest event time.
    pub latest: Option<Timestamp>,
    /// Latest time the log heard from it.
    pub observed: Option<Timestamp>,
    /// Unclosed gaps.
    pub gaps: Vec<SourceGap>,
    /// Health at the view's reference time.
    pub freshness: Freshness,
    /// Count in the selected cut.
    pub events: usize,
    /// Count of late arrivals.
    pub late: usize,
}

/// Source coverage across all sections.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CoverageReport {
    /// Count of facts taken.
    pub events: usize,
    /// Count of late facts.
    pub late_events: usize,
    /// Maximum age of a fresh sample.
    pub fresh_for_seconds: u64,
    /// Health in source order.
    pub sources: BTreeMap<Source, SourceHealth>,
}

#[implements("FR-090-AC-13")]
pub(super) fn coverage(events: &[&Event], late: &[LateRecord], at: Timestamp) -> CoverageReport {
    let repo = crate::factory::fold::RepoHistory::read(events.iter().copied());
    let mut sources = BTreeMap::new();
    let fresh_for_seconds = crate::logjam::DEFAULT_STUCK_AFTER_SECONDS;
    for source in Source::ALL {
        let mut row = SourceHealth {
            latest: None,
            observed: None,
            gaps: Vec::new(),
            freshness: Freshness::Unavailable,
            events: 0,
            late: 0,
        };
        for e in events {
            match &e.payload {
                Payload::LogSourceGap(g) if g.source == source => row.gaps.push(g.clone()),
                Payload::LogSourceResumed(r)
                    if r.source == source
                        && (source != Source::Repo || repo.accepted.contains(&e.id)) =>
                {
                    row.gaps.clear();
                    if source == Source::Repo
                        && let Some(boundary) = &r.prospective
                    {
                        row.latest = row.latest.max(Some(boundary.through));
                        row.observed = row.observed.max(Some(e.observed_time));
                    }
                }
                _ => {}
            }
            if e.source() == source {
                row.events += 1;
                row.latest = row.latest.max(e.event_time);
                row.observed = row.observed.max(Some(e.observed_time));
                row.late += usize::from(late.iter().any(|l| l.event == e.id));
            }
        }
        if let Some(last) = row.latest.or(row.observed)
            && row.gaps.is_empty()
            && (source != Source::Repo || !repo.unresolved)
        {
            row.freshness = if at.millis().abs_diff(last.millis()) / 1000 > fresh_for_seconds {
                Freshness::Stale
            } else {
                Freshness::Fresh
            };
        }
        sources.insert(source, row);
    }
    CoverageReport {
        events: events.len(),
        late_events: late.len(),
        fresh_for_seconds,
        sources,
    }
}
