// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Later evidence from a lane's current session settles an older order whose consumption the
//! relay never confirmed (FR-054-AC-14).
//!
//! Some harnesses (Codex) have no transcript the relay can read, so their orders never record
//! `Acted`. A structured status reply, or a hook event on the order's expected ticket, from the
//! same session after the order was enqueued shows the lane has moved past that order. Evidence
//! from another session, or from before the order, settles nothing.

use ix_trace_rs::implements;

use super::focus::FocusEvent;
use super::report::ReceiptRead;

/// The current verified session of one lane and the evidence it produced.
#[derive(Clone, Copy, Debug)]
pub struct LaneSession<'a> {
    /// Lane address `server:workspace:tab`.
    pub lane: &'a str,
    /// Session-scoped relay agent name of the current verified registration.
    pub agent: &'a relay_core::AgentName,
    /// Native harness session ID of the current verified registration.
    pub session_id: &'a str,
    /// Structured status replies read from the relay, from any agent, with their requests.
    pub replies: &'a [RequestReply],
    /// The lane's hook events, from any session.
    pub events: &'a [FocusEvent],
    /// Configured team keys used to read a ticket from an event's worktree.
    pub team_keys: &'a [String],
}

/// One status reply together with the time its request was created.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestReply {
    /// Relay-assigned creation time of the answered request, Unix milliseconds.
    pub request_created_at_ms: u64,
    /// The reply.
    pub reply: relay_core::StatusReply,
}

/// The evidence that settled one order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    /// The session submitted a structured status reply after the order.
    StatusReply {
        /// The status request the reply answered.
        request_id: String,
        /// Relay-assigned submission time, Unix milliseconds.
        submitted_at_ms: u64,
    },
    /// The session worked in a worktree of the order's expected ticket after the order.
    ExpectedWork {
        /// The expected ticket.
        ticket: String,
        /// Relay time of the first such hook event, Unix milliseconds.
        at_ms: i64,
    },
}

/// One order settled by later same-session evidence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settled {
    /// Recipient lane address.
    pub lane: String,
    /// The order's original message identity.
    pub order_id: String,
    /// The evidence that settled it.
    pub disposition: Disposition,
}

impl Settled {
    /// Relay time of the settling evidence, Unix milliseconds.
    #[must_use]
    #[implements("FR-054-AC-14")]
    pub fn at_ms(&self) -> i64 {
        match &self.disposition {
            Disposition::StatusReply {
                submitted_at_ms, ..
            } => i64::try_from(*submitted_at_ms).unwrap_or(i64::MAX),
            Disposition::ExpectedWork { at_ms, .. } => *at_ms,
        }
    }

    /// One line naming the order and the evidence, for reports.
    #[must_use]
    #[implements("FR-054-AC-14")]
    pub fn reason(&self) -> String {
        match &self.disposition {
            Disposition::StatusReply {
                request_id,
                submitted_at_ms,
            } => format!(
                "order {} superseded by status reply {request_id} at {submitted_at_ms}",
                self.order_id
            ),
            Disposition::ExpectedWork { ticket, at_ms } => format!(
                "order {} superseded by work on {ticket} at {at_ms}",
                self.order_id
            ),
        }
    }
}

/// The evidence from `session` that settles an order enqueued at `enqueued_at_ms`, if any.
#[must_use]
#[implements("FR-054-AC-14")]
pub fn disposition(
    enqueued_at_ms: i64,
    expect_ticket: Option<&str>,
    session: &LaneSession<'_>,
) -> Option<Disposition> {
    let reply = session
        .replies
        .iter()
        .filter(|answered| {
            let after = |at: u64| i64::try_from(at).is_ok_and(|at| at > enqueued_at_ms);
            answered.reply.agent == *session.agent
                && after(answered.request_created_at_ms)
                && after(answered.reply.submitted_at_ms)
        })
        .map(|answered| &answered.reply)
        .min_by_key(|reply| reply.submitted_at_ms);
    if let Some(reply) = reply {
        return Some(Disposition::StatusReply {
            request_id: reply.request_id.as_str().to_owned(),
            submitted_at_ms: reply.submitted_at_ms,
        });
    }
    let ticket = expect_ticket.filter(|ticket| !ticket.is_empty())?;
    if session.session_id.is_empty() {
        return None;
    }
    let keys = super::assign::focus_keys(session.team_keys, &[ticket.to_owned()]);
    session
        .events
        .iter()
        .filter(|event| {
            event.session == session.session_id
                && event.server_ms > enqueued_at_ms
                && super::focus::event_ticket(event, &keys)
                    .is_some_and(|found| found.eq_ignore_ascii_case(ticket))
        })
        .map(|event| event.server_ms)
        .min()
        .map(|at_ms| Disposition::ExpectedWork {
            ticket: ticket.to_uppercase(),
            at_ms,
        })
}

/// Removes every unread and expired order that later evidence of its recipient's current session
/// settles, and returns them. A settled order is treated as acted: it adds no `unread_order`
/// entry and no stale-order flag. Retained orders, and so expected-ticket reservations, are kept.
#[implements("FR-054-AC-14")]
pub fn settle(read: &mut ReceiptRead, sessions: &[LaneSession<'_>]) -> Vec<Settled> {
    let session_of = |recipient: &str| {
        sessions
            .iter()
            .find(|session| session.lane.eq_ignore_ascii_case(recipient))
    };
    let mut settled: Vec<Settled> = Vec::new();
    let mut record = |lane: &str, order_id: &str, disposition: Disposition| {
        if !settled.iter().any(|done| done.order_id == order_id) {
            settled.push(Settled {
                lane: lane.to_owned(),
                order_id: order_id.to_owned(),
                disposition,
            });
        }
    };
    read.unread_orders.retain(|order| {
        let found = session_of(&order.recipient).and_then(|session| {
            disposition(
                order.enqueued_at_ms,
                order.expect_ticket.as_deref(),
                session,
            )
            .map(|disposition| (session.lane, disposition))
        });
        match found {
            Some((lane, disposition)) => {
                record(lane, &order.order_id, disposition);
                false
            }
            None => true,
        }
    });
    read.orders.retain(|order| {
        let found = session_of(&order.addr).and_then(|session| {
            disposition(
                order.enqueued_at_ms,
                order.expect_ticket.as_deref(),
                session,
            )
            .map(|disposition| (session.lane, disposition))
        });
        match found {
            Some((lane, disposition)) => {
                record(lane, &order.order_id, disposition);
                false
            }
            None => true,
        }
    });
    settled
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;
    use crate::fleet::ExpiredOrder;

    const LANE: &str = "luna:QSL:luna-codex-1";

    fn agent(session: &str) -> relay_core::AgentName {
        relay_core::AgentName::for_session(
            &"luna".parse().expect("machine"),
            &session.parse().expect("session"),
        )
    }

    fn reply(agent: &relay_core::AgentName, requested_ms: u64, at_ms: u64) -> RequestReply {
        RequestReply {
            request_created_at_ms: requested_ms,
            reply: relay_core::StatusReply {
                request_id: "status-1-1".parse().expect("request id"),
                agent: agent.clone(),
                tickets: Vec::new(),
                pull_requests: Vec::new(),
                blocker_ticket_ids: Vec::new(),
                lane_state: relay_core::LaneState::Active,
                spare_coder_slots: 0,
                owner_decisions: Vec::new(),
                submitted_at_ms: at_ms,
            },
        }
    }

    fn event(session: &str, at_ms: i64, branch: &str) -> FocusEvent {
        FocusEvent {
            server_ms: at_ms,
            cwd: format!("/work/{branch}"),
            branch: branch.to_owned(),
            session: session.to_owned(),
        }
    }

    fn unread(order_id: &str, enqueued_at_ms: i64, ticket: Option<&str>) -> ReceiptRead {
        ReceiptRead {
            unread_orders: vec![relay_core::receipts::OrderState {
                receipt_state: Some("transport_acknowledged".into()),
                order_id: order_id.into(),
                sender: "draco:QSL:arch".into(),
                recipient: LANE.into(),
                receipt_target: LANE.into(),
                expect_ticket: ticket.map(str::to_owned),
                ack_ms: 60_000,
                deadline_at: enqueued_at_ms + 60_000,
                enqueued_at_ms,
                delivered_at_ms: Some(enqueued_at_ms + 10),
                acted_at_ms: None,
                state: "delivered".into(),
                expired: true,
            }],
            orders: vec![ExpiredOrder {
                addr: LANE.into(),
                delivered: true,
                order_id: order_id.into(),
                enqueued_at_ms,
                expect_ticket: ticket.map(str::to_owned),
            }],
            ..ReceiptRead::default()
        }
    }

    fn session<'a>(
        agent: &'a relay_core::AgentName,
        session_id: &'a str,
        replies: &'a [RequestReply],
        events: &'a [FocusEvent],
    ) -> LaneSession<'a> {
        LaneSession {
            lane: LANE,
            agent,
            session_id,
            replies,
            events,
            team_keys: &[],
        }
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn status_reply_from_the_current_session_after_the_order_settles_it() {
        let current = agent("codex-a");
        let replies = [reply(&current, 1_500, 2_000)];
        let mut read = unread("m-1", 1_000, None);

        let settled = settle(&mut read, &[session(&current, "codex-a", &replies, &[])]);

        assert_eq!(settled.len(), 1);
        assert_eq!(
            settled[0].reason(),
            "order m-1 superseded by status reply status-1-1 at 2000"
        );
        assert!(read.unread_orders.is_empty());
        assert!(read.orders.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn status_reply_before_the_order_settles_nothing() {
        let current = agent("codex-a");
        let replies = [reply(&current, 500, 999), reply(&current, 500, 1_000)];
        let mut read = unread("m-1", 1_000, None);

        let settled = settle(&mut read, &[session(&current, "codex-a", &replies, &[])]);

        assert!(settled.is_empty());
        assert_eq!(read.unread_orders.len(), 1);
        assert_eq!(read.orders.len(), 1);
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn a_late_reply_to_a_request_created_before_the_order_settles_nothing() {
        let current = agent("codex-a");
        let replies = [reply(&current, 900, 2_000), reply(&current, 1_000, 2_500)];
        let mut read = unread("m-1", 1_000, None);

        let settled = settle(&mut read, &[session(&current, "codex-a", &replies, &[])]);

        assert!(settled.is_empty());
        assert_eq!(read.unread_orders.len(), 1);
        assert_eq!(read.orders.len(), 1);
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn evidence_from_another_session_settles_nothing() {
        let current = agent("codex-b");
        let previous = agent("codex-a");
        let replies = [reply(&previous, 1_500, 2_000)];
        let events = [event("codex-a", 2_000, "swm-762-codex-receipts")];
        let mut read = unread("m-1", 1_000, Some("SWM-762"));

        let settled = settle(
            &mut read,
            &[session(&current, "codex-b", &replies, &events)],
        );

        assert!(settled.is_empty());
        assert_eq!(read.unread_orders.len(), 1);
        assert_eq!(read.orders.len(), 1);
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn expected_ticket_work_after_the_order_settles_it() {
        let current = agent("codex-a");
        let events = [
            event("codex-a", 900, "swm-762-codex-receipts"),
            event("codex-a", 1_500, "swm-700-other"),
            event("codex-a", 2_500, "swm-762-codex-receipts"),
        ];
        let mut read = unread("m-1", 1_000, Some("SWM-762"));

        let settled = settle(&mut read, &[session(&current, "codex-a", &[], &events)]);

        assert_eq!(settled.len(), 1);
        assert_eq!(
            settled[0].disposition,
            Disposition::ExpectedWork {
                ticket: "SWM-762".into(),
                at_ms: 2_500
            }
        );
        assert_eq!(
            settled[0].reason(),
            "order m-1 superseded by work on SWM-762 at 2500"
        );
        assert!(read.unread_orders.is_empty());
        assert!(read.orders.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn without_later_evidence_the_order_stays_unread() {
        let current = agent("codex-a");
        let events = [
            event("codex-a", 900, "swm-762-codex-receipts"),
            event("codex-a", 2_000, "swm-700-other"),
        ];
        let mut read = unread("m-1", 1_000, Some("SWM-762"));

        let settled = settle(&mut read, &[session(&current, "codex-a", &[], &events)]);

        assert!(settled.is_empty());
        assert_eq!(read.unread_orders.len(), 1);
        assert_eq!(read.orders.len(), 1);
    }

    #[test]
    #[trace("FR-054-AC-14")]
    fn an_order_for_a_lane_without_a_session_stays_unread() {
        let mut read = unread("m-1", 1_000, Some("SWM-762"));

        let settled = settle(&mut read, &[]);

        assert!(settled.is_empty());
        assert_eq!(read.unread_orders.len(), 1);
        assert_eq!(read.orders.len(), 1);
    }
}
