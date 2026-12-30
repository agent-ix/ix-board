// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Tracker access (tickets, comments and labels) behind a seam tests replace. Review records
//! and Block assignments use it.

mod history;

use std::collections::BTreeSet;

use chrono::{DateTime, SecondsFormat, Utc};
pub use history::{HistoryActor, HistoryError, HistoryEvent, IssueHistory};
use serde::{Deserialize, Serialize};
use serde_json::json;

use ix_trace_rs::implements;

use crate::review::record;
use crate::{LinearGraphQlSource, MarkerComment, read_bound::Deadline};

/// One tracker ticket with its comments.
#[derive(Clone, Debug, Default)]
pub struct Ticket {
    /// Native issue id.
    pub id: String,
    /// Identifier such as `TEAM-12`.
    pub identifier: String,
    /// Native team id.
    pub team_id: String,
    /// Names of the labels the ticket carries.
    pub labels: Vec<String>,
    /// Every comment, in the order the tracker returns them; readers order by creation time.
    pub comments: Vec<MarkerComment>,
}

/// The immutable Linear binding recorded by a protected review post operation.
#[derive(Debug, Clone, Copy)]
pub struct ReviewCommentBinding<'a> {
    /// Approved Linear organization.
    pub workspace_id: &'a str,
    /// Provider-assigned issue ID.
    pub issue_id: &'a str,
    /// Ticket shown on the pinned case.
    pub ticket: &'a str,
    /// Comment ID returned by the exact reserved post.
    pub comment_id: &'a str,
    /// Provider identity authorized to post the review.
    pub author_id: &'a str,
    /// Exact body submitted by the protected writer.
    pub body: &'a str,
}

/// Original comment and its independently read issue history.
#[derive(Debug, Clone)]
pub struct ReviewCommentHistory {
    /// Provider author of the original comment.
    pub author_id: String,
    /// Original comment confirmed by exact ID and by listing its issue.
    pub original: MarkerComment,
    /// Last update time reported by the provider.
    pub updated_at: String,
    /// Every comment of the issue that can be a review or lead record, for the review method
    /// parser to evaluate. The issue's other comments say nothing to that parser.
    pub comments: Vec<MarkerComment>,
}

/// Whether a label was already on the ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelChange {
    /// The ticket already carried it.
    Present,
    /// It was added now.
    Added,
}

/// The tracker operations review records and Block assignments need.
pub trait Tracker {
    /// The ticket with every comment.
    fn ticket(&self, key: &str) -> Result<Ticket, String>;
    /// Fresh ticket identity and labels, with every comment that can carry a review marker.
    /// Implementations may include unrelated comments.
    fn review_ticket(&self, key: &str) -> Result<Ticket, String> {
        self.ticket(key)
    }
    /// What [`Self::review_ticket`] would now add to an earlier read of the issue: every comment
    /// of it that can carry a review marker and was updated at `since` or later, or ever when
    /// `since` is absent. Implementations may include other comments.
    ///
    /// # Errors
    ///
    /// The tracker could not be read to the end of the list.
    fn review_changes(
        &self,
        issue_id: &str,
        _since: Option<DateTime<Utc>>,
    ) -> Result<Vec<MarkerComment>, String> {
        self.ticket(issue_id).map(|ticket| ticket.comments)
    }
    /// Post a comment and return its id.
    fn post_comment(&self, issue_id: &str, body: &str) -> Result<String, String>;
    /// Like [`Self::post_comment`], telling a comment the tracker refused, which is not on the
    /// ticket, from one without an answer, which may be. An implementation that cannot tell calls
    /// every failure unanswered.
    ///
    /// # Errors
    ///
    /// The tracker gave no comment id.
    fn try_post_comment(&self, issue_id: &str, body: &str) -> Result<String, CallFailure> {
        self.post_comment(issue_id, body)
            .map_err(CallFailure::Unanswered)
    }
    /// The body of one comment as the tracker returns it.
    fn comment_body(&self, comment_id: &str) -> Result<String, String>;
    /// Put a label on the ticket, reusing a workspace or team label of that name.
    fn ensure_label(&self, ticket: &Ticket, name: &str) -> Result<LabelChange, String>;
    /// Take a label off the ticket; a label the ticket does not carry is left alone.
    fn remove_label(&self, ticket: &Ticket, name: &str) -> Result<(), String>;
    /// The pull requests attached to the ticket, as `owner/name#number`.
    fn pull_requests(&self, key: &str) -> Result<Vec<String>, String> {
        Err(format!(
            "this tracker does not list the attachments of {key}"
        ))
    }
    /// The complete history of the issue with this id, unchanged while it was read.
    ///
    /// # Errors
    ///
    /// The history cannot be read to its end, or changed during the read.
    fn issue_history(&self, _issue_id: &str) -> Result<IssueHistory, HistoryError> {
        Err(HistoryError::Failed)
    }
}

/// Reads the `owner/name#number` of each GitHub pull request URL, in order, without repeats.
pub(crate) fn pull_request_changes<'a>(urls: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for url in urls {
        if let Some((repository, number)) = crate::retro::metrics::pull_request_ref(url) {
            let change = format!("{repository}#{number}");
            if !found.contains(&change) {
                found.push(change);
            }
        }
    }
    found
}

const ATTACHMENTS_QUERY: &str = r#"
query ReviewTicketAttachments($id: String!, $after: String) {
  issue(id: $id) {
    attachments(first: 100, after: $after) {
      nodes { url }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

#[derive(Deserialize)]
struct UrlNode {
    url: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttachmentPage {
    nodes: Vec<UrlNode>,
    page_info: PageInfo,
}
#[derive(Deserialize)]
struct AttachmentIssue {
    attachments: AttachmentPage,
}
#[derive(Deserialize)]
struct AttachmentData {
    issue: Option<AttachmentIssue>,
}

const TICKET_QUERY: &str = r#"
query ReviewTicket($id: String!, $after: String) {
  issue(id: $id) {
    id identifier team { id }
    labels(first: 100) { nodes { name } }
    comments(first: 100, after: $after) {
      nodes { id createdAt body }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const REVIEW_TICKET_QUERY: &str = r#"
query ReviewPostTicket($id: String!, $after: String, $filter: CommentFilter!) {
  issue(id: $id) {
    id identifier team { id }
    labels(first: 100) { nodes { name } }
    comments(first: 100, after: $after, filter: $filter) {
      nodes { id createdAt body }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const COMMENT_CREATE: &str = r#"
mutation ReviewComment($issueId: String!, $body: String!) {
  commentCreate(input: { issueId: $issueId, body: $body }) { success comment { id } }
}"#;

const COMMENT_READ: &str = r#"
query ReviewCommentRead($id: String!) { comment(id: $id) { id body } }"#;

const REVIEW_COMMENT_PROOF: &str = r#"
query ProtectedReviewComment($id: String!) {
  organization { id }
  comment(id: $id) {
    id body createdAt updatedAt
    issue { id identifier }
    user { id }
  }
}"#;

#[cfg(any(target_os = "linux", test))]
const REVIEW_POST_TARGET: &str = r#"
query ProtectedReviewPostTarget($id: String!) {
  organization { id }
  viewer { id }
  issue(id: $id) { id identifier }
}"#;

const LABEL_FIND: &str = r#"
query ReviewLabel($name: String!) {
  issueLabels(first: 50, filter: { name: { eq: $name } }) { nodes { id team { id } } }
}"#;

const LABEL_CREATE: &str = r#"
mutation ReviewLabelCreate($name: String!, $teamId: String!) {
  issueLabelCreate(input: { name: $name, teamId: $teamId }) { success issueLabel { id } }
}"#;

const LABEL_ADD: &str = r#"
mutation ReviewLabelAdd($id: String!, $labelId: String!) {
  issueAddLabel(id: $id, labelId: $labelId) { success }
}"#;

const LABEL_REMOVE: &str = r#"
mutation LabelRemove($id: String!, $labelId: String!) {
  issueRemoveLabel(id: $id, labelId: $labelId) { success }
}"#;

#[derive(Deserialize)]
struct IdNode {
    id: String,
}
#[derive(Deserialize)]
struct NameNode {
    name: String,
}
#[derive(Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CommentPage {
    nodes: Vec<MarkerComment>,
    page_info: PageInfo,
}
#[derive(Deserialize)]
struct RawTicket {
    id: String,
    identifier: String,
    team: IdNode,
    labels: Nodes<NameNode>,
    comments: CommentPage,
}
#[derive(Deserialize)]
struct TicketData {
    issue: Option<RawTicket>,
}
#[derive(Deserialize)]
struct Created {
    success: bool,
    comment: Option<IdNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateData {
    comment_create: Created,
}
#[derive(Deserialize)]
struct BodyNode {
    id: String,
    body: String,
}
#[derive(Deserialize)]
struct ReadData {
    comment: Option<BodyNode>,
}
#[derive(Deserialize)]
struct CommentIssue {
    id: String,
    identifier: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProtectedComment {
    id: String,
    body: String,
    created_at: String,
    updated_at: String,
    issue: Option<CommentIssue>,
    user: Option<IdNode>,
}
#[derive(Deserialize)]
struct ReviewProofData {
    organization: Option<IdNode>,
    comment: Option<ProtectedComment>,
}
#[cfg(any(target_os = "linux", test))]
#[derive(Deserialize)]
struct ReviewPostTarget {
    organization: Option<IdNode>,
    viewer: Option<IdNode>,
    issue: Option<CommentIssue>,
}
#[derive(Deserialize)]
struct LabelNode {
    id: String,
    team: Option<IdNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelData {
    issue_labels: Nodes<LabelNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelCreated {
    success: bool,
    issue_label: Option<IdNode>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelCreateData {
    issue_label_create: LabelCreated,
}
#[derive(Deserialize)]
struct Success {
    success: bool,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelAddData {
    issue_add_label: Success,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LabelRemoveData {
    issue_remove_label: Success,
}

const PAGE_LIMIT: usize = 50;

/// One GraphQL request returning the response `data`. The credential stays inside
/// the implementation; the tracker never sees or prints it.
pub trait GraphQl {
    /// Send one query with its variables.
    fn call(&self, query: &str, variables: serde_json::Value) -> Result<serde_json::Value, String>;

    /// Like [`Self::call`], with the time of the answer, and telling a request the tracker refused
    /// from one that got no answer. An implementation that knows neither gives no time and calls
    /// every failure unanswered.
    ///
    /// # Errors
    ///
    /// The request gave no data.
    fn try_call(&self, query: &str, variables: serde_json::Value) -> Result<Answer, CallFailure> {
        self.call(query, variables)
            .map(|data| Answer {
                data,
                answered_at: None,
            })
            .map_err(CallFailure::Unanswered)
    }
}

/// The answer to one request.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    /// The response `data`.
    pub data: serde_json::Value,
    /// When the tracker answered, by its own clock, in Unix seconds.
    pub answered_at: Option<i64>,
}

/// Why a request gave no data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallFailure {
    /// The tracker read the request and refused it: sent again unchanged it is refused again.
    Refused(String),
    /// A request limit, here or at the tracker, held it back: it was not carried out, and may be
    /// sent again later.
    Held(String),
    /// It is not known whether the tracker carried it out.
    Unanswered(String),
}

impl CallFailure {
    /// What went wrong.
    #[must_use]
    pub fn into_message(self) -> String {
        match self {
            Self::Refused(message) | Self::Held(message) | Self::Unanswered(message) => message,
        }
    }
}

impl GraphQl for LinearGraphQlSource {
    #[implements("FR-066-AC-7")]
    fn call(&self, query: &str, variables: serde_json::Value) -> Result<serde_json::Value, String> {
        self.request(query, variables).map_err(|e| e.to_string())
    }

    #[implements("FR-066-AC-17", "FR-071-AC-15", "FR-071-AC-17")]
    fn try_call(&self, query: &str, variables: serde_json::Value) -> Result<Answer, CallFailure> {
        self.request_dated(None, query, variables)
            .map(|(data, answered_at)| Answer { data, answered_at })
            .map_err(|error| {
                let message = error.to_string();
                match error {
                    crate::Error::GraphQl { .. } => CallFailure::Refused(message),
                    crate::Error::QuotaAdmissionRefused { .. }
                    | crate::Error::LinearRateLimited { .. } => CallFailure::Held(message),
                    _ => CallFailure::Unanswered(message),
                }
            })
    }
}

pub(crate) struct BoundedLinear<'a>(pub LinearGraphQlSource, pub &'a Deadline<'a>);

impl GraphQl for BoundedLinear<'_> {
    fn call(&self, query: &str, variables: serde_json::Value) -> Result<serde_json::Value, String> {
        self.0
            .request_within(Some(self.1), query, variables)
            .map_err(|error| error.to_string())
    }
}

/// What completing a ticket did.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Completion {
    /// The call moved the ticket to a completed state.
    Now,
    /// The ticket was already completed when it was read: nothing was changed.
    Already,
}

/// The Linear tracker through the repository's GraphQL client.
pub struct LinearTracker<G = LinearGraphQlSource>(pub G);

impl<G: GraphQl> LinearTracker<G> {
    fn completion_issue(&self, key: &str) -> Result<StatesIssue, String> {
        let data: StatesData = self.call(COMPLETE_STATES, json!({"id": key}))?;
        let issue = data
            .issue
            .ok_or_else(|| format!("ticket {key} not found"))?;
        if matches!(issue.state.kind.as_str(), "canceled" | "duplicate") {
            return Err(format!(
                "{key} was cancelled or is a duplicate, and is left as it is"
            ));
        }
        Ok(issue)
    }

    pub(crate) fn read_completion(&self, key: &str) -> Result<bool, String> {
        match self.completion_issue(key)?.state.kind.as_str() {
            "completed" => Ok(true),
            "triage" | "backlog" | "unstarted" | "started" => Ok(false),
            state => Err(format!("unknown tracker state {state:?} for {key}")),
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn exact_completion(&self, ticket: &str) -> Result<ExactCompletion, String> {
        let issue = self.completion_issue(ticket)?;
        if issue.identifier.as_deref() != Some(ticket) || !valid_linear_issue_id(&issue.id) {
            return Err("tracker readback returned a different issue identity".into());
        }
        let completed_at_ms = match issue.state.kind.as_str() {
            "completed" => Some(completion_time(issue.completed_at.as_deref())?),
            "triage" | "backlog" | "unstarted" | "started" if issue.completed_at.is_none() => None,
            _ => return Err("tracker readback returned conflicting completion evidence".into()),
        };
        Ok(ExactCompletion {
            issue_id: issue.id,
            completed_at_ms,
        })
    }

    fn call<T: serde::de::DeserializeOwned>(
        &self,
        query: &str,
        variables: serde_json::Value,
    ) -> Result<T, String> {
        serde_json::from_value(self.0.call(query, variables)?)
            .map_err(|e| format!("unexpected tracker response: {e}"))
    }

    #[cfg(any(target_os = "linux", test))]
    #[implements("FR-066-AC-12")]
    pub(crate) fn verify_review_post_target(
        &self,
        workspace_id: &str,
        issue_id: &str,
        ticket: &str,
        author_id: &str,
    ) -> Result<(), String> {
        let found: ReviewPostTarget = self.call(REVIEW_POST_TARGET, json!({"id": issue_id}))?;
        if found
            .organization
            .is_some_and(|node| node.id == workspace_id)
            && found.viewer.is_some_and(|node| node.id == author_id)
            && found
                .issue
                .is_some_and(|issue| issue.id == issue_id && issue.identifier == ticket)
        {
            Ok(())
        } else {
            Err("protected review post target or viewer differs from scope".into())
        }
    }

    /// Read a protected post's exact provider identity, then every review and lead record of its
    /// issue.
    ///
    /// The caller supplies the binding from the durable post operation and uses
    /// an independent provider client. This operation makes only read requests.
    ///
    /// # Errors
    /// Refuses an identity or body mismatch, conflicting history, or incomplete
    /// provider response.
    #[implements("FR-057-AC-18")]
    pub fn read_review_comment(
        &self,
        expected: &ReviewCommentBinding<'_>,
    ) -> Result<ReviewCommentHistory, String> {
        let data: ReviewProofData =
            self.call(REVIEW_COMMENT_PROOF, json!({"id": expected.comment_id}))?;
        let comment = data.comment.ok_or("protected review comment unavailable")?;
        let issue = comment.issue.ok_or("protected review issue unavailable")?;
        let author = comment.user.ok_or("protected review author unavailable")?;
        if data.organization.as_ref().map(|node| node.id.as_str()) != Some(expected.workspace_id)
            || issue.id != expected.issue_id
            || !issue.identifier.eq_ignore_ascii_case(expected.ticket)
            || author.id != expected.author_id
            || comment.id != expected.comment_id
            || comment.body != expected.body
            || chrono::DateTime::parse_from_rfc3339(&comment.created_at).is_err()
            || chrono::DateTime::parse_from_rfc3339(&comment.updated_at).is_err()
        {
            return Err("protected review comment does not match the recorded post".into());
        }

        let ticket = self.record_history(&issue.id)?;
        if ticket.id != issue.id || !ticket.identifier.eq_ignore_ascii_case(expected.ticket) {
            return Err("protected review issue history does not match the recorded issue".into());
        }
        let invalid_ids = {
            let mut seen = BTreeSet::new();
            ticket.comments.iter().any(|entry| {
                entry
                    .id
                    .as_deref()
                    .is_none_or(|id| id.is_empty() || !seen.insert(id))
            })
        };
        if invalid_ids {
            return Err(
                "protected review issue history has missing or duplicate comment IDs".into(),
            );
        }
        let original = ticket
            .comments
            .iter()
            .find(|entry| entry.id.as_deref() == Some(expected.comment_id))
            .filter(|entry| {
                entry.body == comment.body
                    && entry.created_at.as_deref() == Some(comment.created_at.as_str())
            })
            .ok_or("protected review comment has missing or inconsistent issue history")?
            .clone();
        Ok(ReviewCommentHistory {
            author_id: author.id,
            original,
            updated_at: comment.updated_at,
            comments: ticket.comments,
        })
    }
}

impl<G: GraphQl> LinearTracker<G> {
    /// The ticket with every comment [`record::read`] can take for a record, review or lead. That
    /// parser reads the same records from these as from all of the ticket's comments.
    #[implements("FR-066-AC-12")]
    pub(crate) fn record_history(&self, key: &str) -> Result<Ticket, String> {
        self.read_ticket(key, REVIEW_TICKET_QUERY, Some(&record::any_record_filter()))
    }

    /// `filter` is given exactly when `query` takes one.
    #[implements("FR-066-AC-14")]
    fn read_ticket(
        &self,
        key: &str,
        query: &str,
        filter: Option<&serde_json::Value>,
    ) -> Result<Ticket, String> {
        let mut ticket: Option<Ticket> = None;
        let mut after: Option<String> = None;
        let mut cursors = BTreeSet::new();
        for _ in 0..PAGE_LIMIT {
            let mut variables = json!({"id": key, "after": after});
            if let Some(filter) = filter {
                variables["filter"] = filter.clone();
            }
            let data: TicketData = self.call(query, variables)?;
            let raw = data
                .issue
                .ok_or_else(|| format!("ticket {key} not found"))?;
            if ticket
                .as_ref()
                .is_some_and(|first| first.id != raw.id || first.identifier != raw.identifier)
            {
                return Err("issue identity changed between comment pages".into());
            }
            let page = raw.comments;
            let entry = ticket.get_or_insert_with(|| Ticket {
                id: raw.id,
                identifier: raw.identifier,
                team_id: raw.team.id,
                labels: raw.labels.nodes.into_iter().map(|l| l.name).collect(),
                comments: Vec::new(),
            });
            entry.comments.extend(page.nodes);
            if !page.page_info.has_next_page {
                return ticket.ok_or_else(|| "ticket unavailable".into());
            }
            let cursor = page
                .page_info
                .end_cursor
                .ok_or("comment page has no cursor")?;
            if !cursors.insert(cursor.clone()) {
                return Err("comment pagination repeated a cursor".into());
            }
            after = Some(cursor);
        }
        Err(format!(
            "ticket {key} has more than {PAGE_LIMIT} comment pages"
        ))
    }
}

impl<G: GraphQl> Tracker for LinearTracker<G> {
    fn ticket(&self, key: &str) -> Result<Ticket, String> {
        self.read_ticket(key, TICKET_QUERY, None)
    }

    #[implements("FR-066-AC-14")]
    fn review_ticket(&self, key: &str) -> Result<Ticket, String> {
        self.read_ticket(key, REVIEW_TICKET_QUERY, Some(&record::review_filter()))
    }

    #[implements("FR-066-AC-9", "FR-066-AC-15")]
    fn review_changes(
        &self,
        issue_id: &str,
        since: Option<DateTime<Utc>>,
    ) -> Result<Vec<MarkerComment>, String> {
        // Every condition stays at the top level: Linear joins the fields of one object inside an
        // `or` list with OR.
        let mut filter = record::review_filter();
        if let Some(since) = since {
            filter["updatedAt"] = json!({"gte": since.to_rfc3339_opts(SecondsFormat::Secs, true)});
        }
        self.read_ticket(issue_id, REVIEW_TICKET_QUERY, Some(&filter))
            .map(|ticket| ticket.comments)
    }

    fn pull_requests(&self, key: &str) -> Result<Vec<String>, String> {
        let mut urls: Vec<String> = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..PAGE_LIMIT {
            let data: AttachmentData =
                self.call(ATTACHMENTS_QUERY, json!({"id": key, "after": after}))?;
            let page = data
                .issue
                .ok_or_else(|| format!("ticket {key} not found"))?
                .attachments;
            urls.extend(page.nodes.into_iter().map(|node| node.url));
            if !page.page_info.has_next_page {
                return Ok(pull_request_changes(urls.iter().map(String::as_str)));
            }
            after = Some(
                page.page_info
                    .end_cursor
                    .ok_or("attachment page has no cursor")?,
            );
        }
        Err(format!(
            "ticket {key} has more than {PAGE_LIMIT} attachment pages"
        ))
    }

    fn issue_history(&self, issue_id: &str) -> Result<IssueHistory, HistoryError> {
        self.read_issue_history(issue_id)
    }

    fn post_comment(&self, issue_id: &str, body: &str) -> Result<String, String> {
        self.try_post_comment(issue_id, body)
            .map_err(CallFailure::into_message)
    }

    #[implements("FR-066-AC-17")]
    fn try_post_comment(&self, issue_id: &str, body: &str) -> Result<String, CallFailure> {
        let answer = self
            .0
            .try_call(COMMENT_CREATE, json!({"issueId": issue_id, "body": body}))?;
        // An answer that cannot be read does not say that nothing was written.
        let data: CreateData = serde_json::from_value(answer.data).map_err(|error| {
            CallFailure::Unanswered(format!("unexpected tracker response: {error}"))
        })?;
        match data.comment_create {
            Created {
                success: true,
                comment: Some(c),
            } => Ok(c.id),
            Created { success: true, .. } => Err(CallFailure::Unanswered(
                "tracker named no comment for the post".into(),
            )),
            Created { success: false, .. } => Err(CallFailure::Refused(
                "tracker did not create the comment".into(),
            )),
        }
    }

    fn comment_body(&self, comment_id: &str) -> Result<String, String> {
        let data: ReadData = self.call(COMMENT_READ, json!({"id": comment_id}))?;
        data.comment
            .filter(|c| c.id == comment_id)
            .map(|c| c.body)
            .ok_or_else(|| format!("comment {comment_id} not found"))
    }

    #[implements("FR-066-AC-7")]
    fn ensure_label(&self, ticket: &Ticket, name: &str) -> Result<LabelChange, String> {
        if ticket.labels.iter().any(|l| l == name) {
            return Ok(LabelChange::Present);
        }
        let found: LabelData = self.call(LABEL_FIND, json!({"name": name}))?;
        let existing = found
            .issue_labels
            .nodes
            .into_iter()
            .find(|l| l.team.as_ref().is_none_or(|t| t.id == ticket.team_id));
        let label_id = match existing {
            Some(label) => label.id,
            None => {
                let created: LabelCreateData = self.call(
                    LABEL_CREATE,
                    json!({"name": name, "teamId": ticket.team_id}),
                )?;
                match created.issue_label_create {
                    LabelCreated {
                        success: true,
                        issue_label: Some(l),
                    } => l.id,
                    _ => return Err(format!("tracker did not create label {name}")),
                }
            }
        };
        let added: LabelAddData =
            self.call(LABEL_ADD, json!({"id": ticket.id, "labelId": label_id}))?;
        if added.issue_add_label.success {
            Ok(LabelChange::Added)
        } else {
            Err(format!("tracker did not add label {name}"))
        }
    }

    #[implements("FR-035-AC-20")]
    fn remove_label(&self, ticket: &Ticket, name: &str) -> Result<(), String> {
        let found: LabelData = self.call(LABEL_FIND, json!({"name": name}))?;
        let Some(label) = found
            .issue_labels
            .nodes
            .into_iter()
            .find(|l| l.team.as_ref().is_none_or(|t| t.id == ticket.team_id))
        else {
            return Ok(());
        };
        let removed: LabelRemoveData =
            self.call(LABEL_REMOVE, json!({"id": ticket.id, "labelId": label.id}))?;
        if removed.issue_remove_label.success {
            Ok(())
        } else {
            Err(format!("tracker did not remove label {name}"))
        }
    }
}

const COMPLETE_STATES: &str = r#"
query CompleteStates($id: String!) {
  issue(id: $id) { id identifier completedAt state { type } team { states(first: 50) { nodes { id name type position } } } }
}"#;

const COMPLETE_UPDATE: &str = r#"
mutation CompleteIssue($id: String!, $stateId: String!) {
  issueUpdate(id: $id, input: { stateId: $stateId }) { success issue { id identifier completedAt } }
}"#;

#[derive(Deserialize)]
struct StateNode {
    id: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    position: f64,
}
#[derive(Deserialize)]
struct StatesTeam {
    states: Nodes<StateNode>,
}
#[derive(Deserialize)]
struct StateKind {
    #[serde(rename = "type")]
    kind: String,
}
#[derive(Deserialize)]
struct StatesIssue {
    #[serde(rename = "completedAt")]
    completed_at: Option<String>,
    id: String,
    #[cfg(target_os = "linux")]
    identifier: Option<String>,
    state: StateKind,
    team: StatesTeam,
}

#[cfg(target_os = "linux")]
pub(crate) struct ExactCompletion {
    pub(crate) issue_id: String,
    pub(crate) completed_at_ms: Option<i64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExactCloseAcknowledgment {
    pub(crate) issue_id: String,
    pub(crate) ticket: String,
    pub(crate) completed_at_ms: i64,
}

pub(crate) fn valid_linear_issue_id(id: &str) -> bool {
    id.len() == 36
        && id.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
}

#[cfg(target_os = "linux")]
pub(crate) fn completion_time(value: Option<&str>) -> Result<i64, String> {
    let time = crate::factory::model::Timestamp::parse(
        value.ok_or("the tracker did not report a completion time")?,
    )
    .map_err(|_| "the tracker reported an invalid completion time")?;
    (time.millis() > 0)
        .then_some(time.millis())
        .ok_or_else(|| "the tracker reported an invalid completion time".into())
}
#[derive(Deserialize)]
struct StatesData {
    issue: Option<StatesIssue>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateData {
    issue_update: CompletedUpdate,
}

#[derive(Deserialize)]
struct CompletedUpdate {
    success: bool,
    issue: Option<CompletionDate>,
}

#[derive(Deserialize)]
struct CompletionDate {
    #[serde(rename = "completedAt")]
    at: Option<String>,
    #[cfg(target_os = "linux")]
    id: Option<String>,
    #[cfg(target_os = "linux")]
    identifier: Option<String>,
}

impl<G: GraphQl> LinearTracker<G> {
    /// Moves the ticket `key` to its team's completed state: the one named `Done`, else the first
    /// by position.
    ///
    /// # Errors
    ///
    /// The ticket or its states cannot be read, or the tracker refuses the update.
    pub fn complete(&self, key: &str) -> Result<Completion, String> {
        self.complete_with_date(key).map(|(result, _)| result)
    }

    /// The tracker's own completion date, if supplied, from the same read or mutation.
    #[implements("FR-088-AC-3")]
    pub(crate) fn complete_with_date(
        &self,
        key: &str,
    ) -> Result<(Completion, Option<String>), String> {
        let issue = self.completion_issue(key)?;
        self.complete_observed(key, issue)
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn complete_exact_with_date(
        &self,
        issue_id: &str,
        ticket: &str,
    ) -> Result<ExactCloseAcknowledgment, String> {
        let issue = self.completion_issue(issue_id)?;
        if !valid_linear_issue_id(issue_id)
            || issue.id != issue_id
            || issue.identifier.as_deref() != Some(ticket)
        {
            return Err("the tracker close action returned a different issue identity".into());
        }
        if issue.state.kind == "completed" {
            return Err("the tracker issue was already completed before this close action".into());
        }
        if !matches!(
            issue.state.kind.as_str(),
            "triage" | "backlog" | "unstarted" | "started"
        ) || issue.completed_at.is_some()
        {
            return Err("the tracker close action saw conflicting current issue state".into());
        }
        let reply = self
            .update_completion(issue_id, issue)?
            .ok_or("the tracker close action did not acknowledge the exact issue")?;
        if reply.id.as_deref() != Some(issue_id) || reply.identifier.as_deref() != Some(ticket) {
            return Err(
                "the tracker close acknowledgment returned a different issue identity".into(),
            );
        }
        Ok(ExactCloseAcknowledgment {
            issue_id: issue_id.into(),
            ticket: ticket.into(),
            completed_at_ms: completion_time(reply.at.as_deref())?,
        })
    }

    fn complete_observed(
        &self,
        key: &str,
        issue: StatesIssue,
    ) -> Result<(Completion, Option<String>), String> {
        if issue.state.kind == "completed" {
            return Ok((Completion::Already, issue.completed_at));
        }
        self.update_completion(key, issue)
            .map(|reply| (Completion::Now, reply.and_then(|issue| issue.at)))
    }

    fn update_completion(
        &self,
        key: &str,
        issue: StatesIssue,
    ) -> Result<Option<CompletionDate>, String> {
        let mut completed = issue
            .team
            .states
            .nodes
            .into_iter()
            .filter(|state| state.kind == "completed")
            .collect::<Vec<_>>();
        completed.sort_by(|a, b| a.position.total_cmp(&b.position));
        let state = completed
            .iter()
            .find(|state| state.name == "Done")
            .or_else(|| completed.first())
            .ok_or_else(|| format!("the team of {key} has no completed state"))?;
        let updated: UpdateData = self.call(
            COMPLETE_UPDATE,
            json!({"id": issue.id, "stateId": state.id}),
        )?;
        if updated.issue_update.success {
            Ok(updated.issue_update.issue)
        } else {
            Err(format!("tracker did not complete {key}"))
        }
    }
}

#[cfg(test)]
mod complete_tests {
    use std::cell::RefCell;

    use ix_trace_rs::trace;
    use serde_json::{Value, json};

    use super::{Completion, GraphQl, LinearTracker};

    /// Answers each call with the next response and keeps what was asked.
    struct Replies {
        answers: RefCell<Vec<Result<Value, String>>>,
        asked: RefCell<Vec<(String, Value)>>,
    }

    impl Replies {
        fn new(answers: Vec<Result<Value, String>>) -> Self {
            let mut answers = answers;
            answers.reverse();
            Self {
                answers: RefCell::new(answers),
                asked: RefCell::new(Vec::new()),
            }
        }
    }

    impl GraphQl for &Replies {
        fn call(&self, query: &str, variables: Value) -> Result<Value, String> {
            self.asked.borrow_mut().push((query.to_owned(), variables));
            self.answers.borrow_mut().pop().expect("an answer")
        }
    }

    fn states(kind: &str, completed: Value) -> Value {
        json!({"issue": {"id": "issue-1", "state": {"type": kind},
            "team": {"states": {"nodes": completed}}}})
    }

    fn done_states() -> Value {
        json!([
            {"id": "s-2", "name": "Shipped", "type": "completed", "position": 2.0},
            {"id": "s-1", "name": "Done", "type": "completed", "position": 3.0},
            {"id": "s-0", "name": "Todo", "type": "unstarted", "position": 0.0}
        ])
    }

    #[test]
    #[trace("FR-076-AC-17", "FR-088-AC-3")]
    fn completion_returns_the_same_tracker_date_on_mutation_and_re_read() {
        let date = "2026-01-02T14:13:01.123Z";
        let mut issue = states("completed", done_states());
        issue["issue"]["completedAt"] = json!(date);
        let replies = Replies::new(vec![
            Ok(states("started", done_states())),
            Ok(json!({"issueUpdate":{"success":true,"issue":{"completedAt":date}}})),
            Ok(issue),
        ]);
        let tracker = LinearTracker(&replies);
        assert_eq!(
            tracker.complete_with_date("EX-1").unwrap(),
            (Completion::Now, Some(date.to_owned()))
        );
        assert_eq!(
            tracker.complete_with_date("EX-1").unwrap(),
            (Completion::Already, Some(date.to_owned()))
        );
        assert_eq!(replies.asked.borrow().len(), 3);
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn complete_moves_an_open_ticket_to_the_state_named_done() {
        let replies = Replies::new(vec![
            Ok(states("started", done_states())),
            Ok(json!({"issueUpdate": {"success": true}})),
        ]);
        assert_eq!(
            LinearTracker(&replies).complete("EX-1").unwrap(),
            Completion::Now
        );
        let asked = replies.asked.borrow();
        assert_eq!(asked[1].1, json!({"id": "issue-1", "stateId": "s-1"}));
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn complete_leaves_a_done_ticket_alone_and_refuses_a_cancelled_one() {
        let replies = Replies::new(vec![Ok(states("completed", done_states()))]);
        assert_eq!(
            LinearTracker(&replies).complete("EX-1").unwrap(),
            Completion::Already
        );
        assert_eq!(replies.asked.borrow().len(), 1);
        for kind in ["canceled", "duplicate"] {
            let replies = Replies::new(vec![Ok(states(kind, done_states()))]);
            let error = LinearTracker(&replies).complete("EX-1").unwrap_err();
            assert!(error.contains("cancelled"), "{error}");
            assert_eq!(replies.asked.borrow().len(), 1);
        }
    }

    #[test]
    #[trace("FR-076-AC-17")]
    fn complete_names_a_team_without_a_completed_state_and_a_refused_update() {
        let replies = Replies::new(vec![Ok(states("started", json!([])))]);
        let error = LinearTracker(&replies).complete("EX-1").unwrap_err();
        assert!(error.contains("no completed state"), "{error}");
        let replies = Replies::new(vec![
            Ok(states("started", done_states())),
            Ok(json!({"issueUpdate": {"success": false}})),
        ]);
        let error = LinearTracker(&replies).complete("EX-1").unwrap_err();
        assert!(error.contains("did not complete"), "{error}");
    }
}
