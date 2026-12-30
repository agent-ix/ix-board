// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-build status` JSON and the build owner grammar.

use std::collections::BTreeMap;

use ix_build::wire::RequestProjection;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Rule, Violation};

mod request_evidence;
pub(crate) use request_evidence::{RequestObservation, RequestPhase};

/// A parsed ix-build owner, either `user@host:label` or a lane address.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildOwner {
    /// Account that submitted the request.
    pub user: String,
    /// Host label.
    pub host: String,
    /// Lane label; one or more `:`-separated segments.
    pub label: String,
    /// Exact `host:workspace:tab` owner form, when the producer uses a lane address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lane_address: Option<String>,
}

impl BuildOwner {
    /// Parses `user@host:label` or an exact three-part `host:workspace:tab` lane address.
    ///
    /// # Errors
    /// `ixbuild_owner_shape` with the raw owner as its sample.
    #[implements("FR-053-AC-4", "FR-034-AC-39")]
    pub fn parse(raw: &str) -> Result<Self, Violation> {
        let shape = || Violation::new(Rule::IxbuildOwnerShape, raw);
        if !raw.contains('@') {
            let parts = raw.split(':').collect::<Vec<_>>();
            if parts.len() != 3
                || parts.iter().any(|part| {
                    part.is_empty()
                        || part
                            .chars()
                            .any(|c| c.is_whitespace() || c == '@' || c == ':')
                })
            {
                return Err(shape());
            }
            return Ok(Self {
                user: String::new(),
                host: parts[0].to_owned(),
                label: format!("{}:{}", parts[1], parts[2]),
                lane_address: Some(raw.to_owned()),
            });
        }
        let (user, rest) = raw.split_once('@').ok_or_else(shape)?;
        let (host, label) = rest.split_once(':').ok_or_else(shape)?;
        let plain = |part: &str| {
            !part.is_empty()
                && !part
                    .chars()
                    .any(|c| c.is_whitespace() || c == '@' || c == ':')
        };
        let label_ok = !label.chars().any(|c| c.is_whitespace() || c == '@')
            && label.split(':').all(|segment| !segment.is_empty());
        if !plain(user) || !plain(host) || !label_ok {
            return Err(shape());
        }
        Ok(Self {
            user: user.to_owned(),
            host: host.to_owned(),
            label: label.to_owned(),
            lane_address: None,
        })
    }

    /// The label's final `:` segment.
    pub fn final_segment(&self) -> &str {
        self.label.rsplit(':').next().unwrap_or(&self.label)
    }

    /// Whether this owner belongs to `lane` (`host:workspace:tab`): same host, and the label or
    /// its final segment equals the tab, ignoring ASCII case.
    #[implements("FR-034-AC-39")]
    pub fn matches_lane(&self, lane: &str) -> bool {
        if let Some(address) = &self.lane_address {
            return address.eq_ignore_ascii_case(lane);
        }
        let mut parts = lane.split(':');
        let (Some(host), Some(tab)) = (parts.next(), lane.rsplit(':').next()) else {
            return false;
        };
        host.eq_ignore_ascii_case(&self.host)
            && (self.label.eq_ignore_ascii_case(tab)
                || self.final_segment().eq_ignore_ascii_case(tab))
    }
}

/// One request row: the producer's identity field joined to the shared ix-build projection.
#[derive(Deserialize)]
pub(crate) struct AttributedRequest {
    #[serde(default)]
    pub(crate) ticket: Option<String>,
    pub(crate) owner: String,
    #[serde(flatten)]
    pub(crate) request: RequestProjection,
    #[serde(skip)]
    pub(crate) unknown_code: Option<String>,
    #[serde(skip)]
    pub(crate) evidence: Option<RequestObservation>,
}

/// Decoded `ix-build status` rows.
pub(crate) struct Status {
    pub(crate) rows: Vec<AttributedRequest>,
    pub(crate) observed_at_ms: Option<i64>,
    /// Ignored producer fields counted by record type and field shape.
    pub(crate) ignored: BTreeMap<String, usize>,
}

impl Status {
    /// Each row's parsed owner, or its owner-shape violation.
    #[implements("FR-053-AC-4")]
    pub(crate) fn owners(&self) -> Vec<Result<BuildOwner, Violation>> {
        self.rows
            .iter()
            .map(|row| BuildOwner::parse(&row.owner))
            .collect()
    }
}

/// Decodes `ix-build status`.
///
/// # Errors
/// `ixbuild_status_decode` for undecodable JSON, a missing `requests` array or an undecodable
/// row. The sample names the decode error, not the payload.
#[implements("FR-053-AC-4", "FR-034-AC-25", "FR-062-AC-2")]
pub(crate) fn status(text: &str) -> Result<Status, Violation> {
    let fail = |detail: String| Violation::new(Rule::IxbuildStatusDecode, &detail);
    let value = serde_json::from_str(text).map_err(|e| {
        fail(format!(
            "ix-build status JSON (extra remote-shell output is not accepted): {e}"
        ))
    })?;
    let evidence = request_evidence::observations(&value);
    let prepared = crate::build_input::prepare_value(value, &["ticket"]);
    let ignored = prepared.ignored_counts();
    let observed_at_ms = prepared.value["observed_at_ms"]
        .as_i64()
        .filter(|at| *at > 0);
    let rows = prepared
        .value
        .get("requests")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| fail("missing requests".into()))?;
    let rows = rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let mut value = row.clone();
            let unknown_code = crate::build_stability::take_unknown_code(&mut value);
            let mut row: AttributedRequest = serde_json::from_value(value)
                .map_err(|e| fail(format!("invalid attributed request {index}: {e}")))?;
            row.unknown_code = unknown_code;
            row.evidence = evidence
                .as_ref()
                .and_then(|observations| observations.get(index))
                .cloned()
                .flatten();
            Ok(row)
        })
        .collect::<Result<Vec<_>, Violation>>()?;
    Ok(Status {
        rows,
        ignored,
        observed_at_ms,
    })
}

/// Contract summary of one `ix-build status` read.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusSummary {
    /// Request rows decoded.
    pub requests: usize,
    /// Rows whose owner parsed, grouped by owner.
    pub owners: BTreeMap<String, usize>,
    /// Owner-shape violations, one per malformed owner.
    pub owner_violations: Vec<Violation>,
}

/// Checks `ix-build status` against its contract.
///
/// # Errors
/// `ixbuild_status_decode` when the document does not decode.
#[implements("FR-053-AC-4")]
pub fn check(text: &str) -> Result<StatusSummary, Violation> {
    let status = status(text)?;
    let mut summary = StatusSummary {
        requests: status.rows.len(),
        ..StatusSummary::default()
    };
    for (row, owner) in status.rows.iter().zip(status.owners()) {
        match owner {
            Ok(_) => *summary.owners.entry(row.owner.clone()).or_insert(0) += 1,
            Err(violation) => summary.owner_violations.push(violation),
        }
    }
    Ok(summary)
}
