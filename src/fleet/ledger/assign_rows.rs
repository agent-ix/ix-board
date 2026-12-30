// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `assignment_history` rows `fleet assign` writes (FR-035, FR-039): one row per sent
//! assignment. Also the `action_send` record (FR-039-AC-13), which matches the minder's and the
//! orchestrator's relay sends to the tick actions they answer.

use super::{Ledger, LedgerError, resolve_path};
use crate::fleet::FleetConfig;
use crate::fleet::assign::{AssignBus, AssignLedger, AssignReport, RegistryView};
use crate::fleet::live::recording_gap_bounds;
use crate::fleet::tick::TickSettings;
use ix_trace_rs::implements;
use rusqlite::{OptionalExtension, params};
use std::path::PathBuf;

// Existing version-14 ledgers have no claim table. Install it with the first
// assignment, leaving historical rows intact. A trigger follows the normal
// history retention policy even for connections without foreign_keys enabled.
const CLAIMS: &str = "
CREATE TABLE IF NOT EXISTS assignment_claim(
  assignment_id INTEGER PRIMARY KEY REFERENCES assignment_history(id) ON DELETE CASCADE,
  claim BLOB NOT NULL, assigned_at INTEGER NOT NULL, UNIQUE(claim,assigned_at));
CREATE TRIGGER IF NOT EXISTS prune_assignment_claim AFTER DELETE ON assignment_history
BEGIN
  DELETE FROM assignment_claim WHERE assignment_id=OLD.id;
END;";

impl Ledger {
    /// Inserts the row of one sent assignment and marks the lane's earlier rows replaced.
    /// Returns the row id.
    ///
    /// # Errors
    ///
    /// A database failure; nothing is changed.
    #[implements("FR-035-AC-7")]
    #[implements("FR-039-AC-8")]
    pub fn record_assignment(&mut self, report: &AssignReport) -> Result<i64, LedgerError> {
        let tx = self.connection.transaction()?;
        tx.execute_batch(CLAIMS)?;
        // A retry returns the original relay timestamp, including after a lost reply.
        // Recover the prior row without marking a newer assignment replaced.
        if let Some(id) = tx
            .query_row(
                "SELECT assignment_id FROM assignment_claim WHERE claim=?1 AND assigned_at=?2",
                params![report.delivery_claim, report.sent_at_ms],
                |row| row.get(0),
            )
            .optional()?
        {
            return Ok(id);
        }
        tx.execute(
            "INSERT INTO assignment_history(lane, ticket, assigned_at, sender_role, sender_addr)
             VALUES(?1,?2,?3,?4,?5)",
            params![
                report.lane,
                report.tickets.join(","),
                report.sent_at_ms,
                report.sender_role,
                report.sender_addr
            ],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO assignment_claim(assignment_id,claim,assigned_at) VALUES(?1,?2,?3)",
            params![id, report.delivery_claim, report.sent_at_ms],
        )?;
        tx.execute(
            "UPDATE assignment_history SET replaced_at=?1
             WHERE lane=?2 AND id<>?3 AND replaced_at IS NULL",
            params![report.sent_at_ms, report.lane, id],
        )?;
        tx.commit()?;
        Ok(id)
    }
}

impl Ledger {
    /// Whether `lane` has an assignment row assigned at `assigned_at_ms`.
    ///
    /// # Errors
    ///
    /// A database failure.
    #[implements("FR-035-AC-21")]
    pub fn has_assignment(&self, lane: &str, assigned_at_ms: i64) -> Result<bool, LedgerError> {
        Ok(self
            .connection
            .query_row(
                "SELECT 1 FROM assignment_history WHERE lower(lane)=lower(?1) AND assigned_at=?2",
                params![lane, assigned_at_ms],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }
}

/// The `fleet assign` writer: it opens the ledger as the writer for the one write.
pub struct AssignSink {
    path: PathBuf,
    config: FleetConfig,
}

impl AssignSink {
    /// A sink writing to the ledger the configuration resolves.
    ///
    /// # Errors
    ///
    /// The ledger path cannot be resolved.
    pub fn resolve(config: &FleetConfig) -> Result<Self, LedgerError> {
        Ok(Self::at(resolve_path(config)?, config))
    }

    /// A sink writing to `path`.
    #[must_use]
    pub fn at(path: PathBuf, config: &FleetConfig) -> Self {
        Self {
            path,
            config: config.clone(),
        }
    }
}

impl AssignLedger for AssignSink {
    fn record(&mut self, report: &AssignReport) -> Result<(), String> {
        let mut ledger = Ledger::open(&self.path, &self.config).map_err(|e| e.to_string())?;
        ledger
            .record_assignment(report)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    fn recorded(&mut self, lane: &str, assigned_at_ms: i64) -> Result<bool, String> {
        if !self.path.exists() {
            return Ok(false);
        }
        let ledger = Ledger::open(&self.path, &self.config).map_err(|e| e.to_string())?;
        ledger
            .has_assignment(lane, assigned_at_ms)
            .map_err(|e| e.to_string())
    }
}

/// Records the relay sends that answer open tick actions (FR-039-AC-13): reads the transport
/// receipts since the oldest unanswered action and writes one `action_send` row per matched
/// send. A ledger that does not exist yet has no actions. Returns the number of rows written.
///
/// # Errors
///
/// A ledger or relay read failure, a coverage gap that hides the whole history (see
/// [`unrecoverable_gaps`]), or a recording gap that may hide the send of an action still unsent
/// after the other receipts were recorded.
#[implements("FR-039-AC-13")]
pub fn record_action_sends(
    config: &FleetConfig,
    settings: &TickSettings,
    bus: &mut impl AssignBus,
) -> Result<usize, String> {
    let path = resolve_path(config).map_err(|e| e.to_string())?;
    if !path.exists() {
        return Ok(0);
    }
    let ledger = Ledger::open(&path, config).map_err(|e| e.to_string())?;
    let Some(since) = oldest_unsent_action(&ledger).map_err(|e| e.to_string())? else {
        return Ok(0);
    };
    drop(ledger);
    let registry = bus.registry()?;
    let (receipts, gaps) = bus.receipt_history(since.saturating_sub(1_000))?;
    let mut recording = Vec::new();
    let mut fatal = Vec::new();
    for gap in unrecoverable_gaps(&gaps) {
        match recording_gap_bounds(gap) {
            Some(bounds) => recording.push(bounds),
            None => fatal.push(gap),
        }
    }
    if !fatal.is_empty() {
        return Err(format!("receipt history is partial: {}", fatal.join("; ")));
    }
    let ledger = Ledger::open(&path, config).map_err(|e| e.to_string())?;
    let recorded = write_action_sends(
        &ledger.connection,
        settings,
        &registry,
        &receipts,
        &recording,
    )
    .map_err(|e| e.to_string())?;
    // A recording gap hides only the sends inside it. The sends outside it are recorded above;
    // the read is lost only for an action that is still unsent and old enough to be inside.
    let Some(&(start, end)) = recording.iter().max_by_key(|(_, end)| *end) else {
        return Ok(recorded);
    };
    match oldest_unsent_action(&ledger).map_err(|e| e.to_string())? {
        Some(oldest) if oldest <= end => Err(format!(
            "relay recorded no complete receipts between relay ms {start} and {end}; {recorded} \
             send(s) from the other receipts were recorded; an open action emitted before the \
             gap ended may have been sent without a record"
        )),
        _ => Ok(recorded),
    }
}

/// The coverage gaps that fail the read. A retention gap does not: it says the relay holds no
/// receipts older than its boundary, and the retained interval was read. An action older than
/// the boundary is still matched with the next retained send to its target, if there is one;
/// failing on it would fail every later tick too.
#[implements("FR-039-AC-13")]
fn unrecoverable_gaps(gaps: &[String]) -> Vec<&str> {
    gaps.iter()
        .map(String::as_str)
        .filter(|gap| {
            !crate::fleet::live::is_retention_gap(gap)
                && !crate::fleet::live::is_unsettled_or_unrecorded_gap(gap)
        })
        .collect()
}

#[implements("FR-039-AC-13")]
fn oldest_unsent_action(ledger: &Ledger) -> Result<Option<i64>, LedgerError> {
    Ok(ledger.connection.query_row(
        "SELECT MIN(a.emitted_at) FROM action a WHERE a.target_addr IS NOT NULL
           AND a.resolved_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM action_send s WHERE s.action_id = a.id)",
        [],
        |row| row.get(0),
    )?)
}

/// Matches each retained minder or orchestrator send to at most one action row in emission
/// order. A send recorded after a recording gap is not matched to an action emitted before the
/// gap ended: that action's own send may be the one the gap lost.
#[implements("FR-039-AC-13")]
fn write_action_sends(
    connection: &rusqlite::Connection,
    settings: &TickSettings,
    registry: &RegistryView,
    receipts: &[relay_core::receipts::ReceiptEvent],
    recording_gaps: &[(i64, i64)],
) -> Result<usize, LedgerError> {
    let mut recorded = 0;
    for receipt in receipts
        .iter()
        .filter(|event| event.outcome == relay_core::receipts::ReceiptOutcome::Queued)
    {
        let sent_at = receipt.observed_at_ms;
        let Some(sender_addr) = queue_addr(registry, &receipt.sender) else {
            continue;
        };
        let Some(recipient_addr) = queue_addr(registry, &receipt.target) else {
            continue;
        };
        let sender_role = if settings
            .orchestrator
            .as_deref()
            .is_some_and(|orchestrator| sender_addr.eq_ignore_ascii_case(orchestrator))
        {
            "orchestrator"
        } else if settings
            .minder
            .as_deref()
            .is_some_and(|minder| sender_addr.eq_ignore_ascii_case(minder))
        {
            "minder"
        } else {
            continue;
        };
        let after_gap = recording_gaps
            .iter()
            .map(|&(_, end)| end)
            .filter(|&end| end < sent_at)
            .max()
            .unwrap_or(i64::MIN);
        let action: Option<i64> = connection
            .query_row(
                "SELECT a.id FROM action a WHERE a.target_addr=?1 AND a.emitted_at <= ?2
                   AND a.emitted_at > ?4
                   AND a.resolved_at IS NULL
                   AND NOT EXISTS (SELECT 1 FROM action_send s WHERE s.action_id = a.id)
                   AND NOT EXISTS (SELECT 1 FROM action_send s WHERE s.receipt_id = ?3)
                 ORDER BY COALESCE(a.rung,0), a.emitted_at, a.id LIMIT 1",
                params![recipient_addr, sent_at, receipt.original_id, after_gap],
                |row| row.get(0),
            )
            .optional()?;
        let Some(action_id) = action else {
            continue;
        };
        recorded += connection.execute(
            "INSERT INTO action_send(action_id,sent_at,sender_addr,recipient_addr,receipt_id,sender_role)
             VALUES(?1,?2,?3,?4,?5,?6) ON CONFLICT(action_id,receipt_id) DO NOTHING",
            params![
                action_id,
                sent_at,
                sender_addr,
                recipient_addr,
                receipt.original_id,
                sender_role
            ],
        )?;
    }
    Ok(recorded)
}

/// The lane address of a relay queue name: a registered session's verified address, or the
/// name itself when it is an address.
fn queue_addr(registry: &RegistryView, queue: &str) -> Option<String> {
    registry
        .registrations
        .iter()
        .find(|(name, _)| name.as_str().eq_ignore_ascii_case(queue))
        .map(|(_, address)| address.clone())
        .or_else(|| {
            queue
                .parse::<relay_core::Address>()
                .ok()
                .map(|address| address.to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::observed::ObservedEvent;
    use crate::work_scope::Scope;
    use ix_trace_rs::trace;
    use relay_core::AgentName;
    use relay_core::receipts::{ReceiptEvent, ReceiptOutcome};
    use std::collections::BTreeMap;

    /// A bus whose registry names the planner session and whose receipt history is one queued
    /// send of the orchestrator to it, with the coverage gaps the test chooses.
    struct GapBus {
        gaps: Vec<String>,
        sent_at: i64,
    }

    const SENDER: &str = "test-server:test-workspace:test-orchestrator";
    const QUEUE: &str = "session/706c616e6e6572/706c616e6e6572";

    impl AssignBus for GapBus {
        fn registry(&mut self) -> Result<RegistryView, String> {
            Ok(RegistryView {
                now_ms: 4,
                lanes: Vec::new(),
                registrations: vec![(
                    AgentName::try_from(QUEUE.to_owned()).unwrap(),
                    "planner:one".to_owned(),
                )],
            })
        }
        fn lane_scopes(&mut self) -> Result<BTreeMap<String, Scope>, String> {
            Ok(BTreeMap::new())
        }
        fn receipt_history(&mut self, _: i64) -> Result<(Vec<ReceiptEvent>, Vec<String>), String> {
            let receipt = ReceiptEvent {
                event_id: "event-1".to_owned(),
                original_id: "message-1".to_owned(),
                attempt_id: None,
                outcome: ReceiptOutcome::Queued,
                sender: SENDER.to_owned(),
                target: QUEUE.to_owned(),
                event_time_ms: Some(self.sent_at),
                observed_at_ms: self.sent_at,
                evidence: None,
                reason: None,
                handoff: None,
            };
            Ok((vec![receipt], self.gaps.clone()))
        }
        fn lane_events(&mut self, _: &str) -> Result<Vec<ObservedEvent>, String> {
            Ok(Vec::new())
        }
    }

    fn sends_after_reading_with(gaps: Vec<String>) -> (Result<usize, String>, i64) {
        sends_after_reading(1, gaps)
    }

    fn sends_after_reading(actions: usize, gaps: Vec<String>) -> (Result<usize, String>, i64) {
        let (result, sent) = sent_actions(&vec![2; actions], 3, gaps);
        (result, i64::try_from(sent.len()).unwrap())
    }

    /// Reads one send at `sent_at` over one action per emission time; returns the emission
    /// times of the actions that got a send.
    fn sent_actions(
        emitted: &[i64],
        sent_at: i64,
        gaps: Vec<String>,
    ) -> (Result<usize, String>, Vec<i64>) {
        let (_directory, path) = test_ledger();
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute_batch("INSERT INTO tick(started_at,committed_at) VALUES(0,0);")
            .unwrap();
        for at in emitted {
            connection
                .execute(
                    "INSERT INTO action(tick_id,kind,lane,emitted_at,target_role,target_addr)
                       VALUES(1,'need_ready_tickets',NULL,?1,'planner','planner:one')",
                    [at],
                )
                .unwrap();
        }
        let config = FleetConfig {
            ledger_path: Some(path.clone()),
            ..FleetConfig::default()
        };
        let settings = TickSettings {
            orchestrator: Some(SENDER.to_owned()),
            ..TickSettings::default()
        };
        let result = record_action_sends(&config, &settings, &mut GapBus { gaps, sent_at });
        let connection = rusqlite::Connection::open(&path).unwrap();
        let sent = connection
            .prepare(
                "SELECT a.emitted_at FROM action_send s JOIN action a ON a.id=s.action_id
                 ORDER BY a.emitted_at",
            )
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        (result, sent)
    }

    #[test]
    #[trace("FR-039-AC-13")]
    fn a_retention_gap_still_records_the_retained_sends() {
        // The text the producer, `collect_receipts`, gives a retention gap.
        let retention = crate::fleet::live::retention_gap_text(1, 2);
        assert!(crate::fleet::live::is_retention_gap(&retention));
        assert_eq!(sends_after_reading_with(vec![retention]), (Ok(1), 1));
    }

    #[test]
    #[trace("FR-039-AC-13")]
    fn a_pending_observation_still_records_the_settled_sends() {
        let pending = "observation_pending: pending_observations=1; inspect unsettled delivery attempts and watcher recovery".to_owned();
        assert_eq!(sends_after_reading_with(vec![pending]), (Ok(1), 1));
        let before = "before_instrumentation: requested_since_ms=1, instrumentation_start_ms=Some(2); request an instrumented interval".to_owned();
        assert_eq!(sends_after_reading_with(vec![before]), (Ok(1), 1));
    }

    #[test]
    #[trace("FR-039-AC-13")]
    fn a_relay_with_no_instrumentation_start_fails_the_read() {
        let none = "no_instrumentation_start: requested_since_ms=1; the relay has not recorded receipts, so no send can be matched".to_owned();
        let (result, rows) = sends_after_reading_with(vec![none]);
        assert!(result.is_err());
        assert_eq!(rows, 0);
    }

    /// The gap text `collect_receipts` gives the relay's merged recording-gap interval.
    fn recording_gap(start: i64, end: i64) -> String {
        format!(
            "recording_gap: start_ms=Some({start}), end_ms=Some({end}); inspect interrupted receipt writes; do not mark missing observations complete"
        )
    }

    /// One interrupted delivery leaves a recording gap in the relay for as long as the
    /// receipts around it are retained; the sends recorded outside it still answer actions.
    #[test]
    #[trace("FR-039-AC-13")]
    fn a_recording_gap_still_records_the_sends_outside_it() {
        assert_eq!(
            sends_after_reading_with(vec![recording_gap(0, 1)]),
            (Ok(1), 1)
        );
    }

    #[test]
    #[trace("FR-039-AC-13")]
    fn a_recording_gap_over_a_still_unsent_action_is_named_after_recording() {
        // Two actions to one recipient and one send recorded before the gap ended: the second
        // stays unsent and is old enough for its send to be inside the gap.
        let (result, rows) = sends_after_reading(2, vec![recording_gap(3, 4)]);
        let error = result.expect_err("the unsent action depends on the gap");
        assert!(error.contains("between relay ms 3 and 4"), "{error}");
        assert_eq!(rows, 1, "the readable send is recorded all the same");
    }

    /// A send lost in the gap does not take the next send to the same recipient.
    #[test]
    #[trace("FR-039-AC-13")]
    fn a_send_after_the_gap_answers_the_action_emitted_after_it() {
        let (result, sent) = sent_actions(&[2, 5], 6, vec![recording_gap(3, 4)]);
        assert_eq!(sent, [5], "{result:?}");
        let error = result.expect_err("the older action's send may be in the gap");
        assert!(error.contains("between relay ms 3 and 4"), "{error}");
    }

    #[test]
    #[trace("FR-039-AC-13")]
    fn a_gap_that_hides_the_whole_history_fails_the_read_and_records_nothing() {
        let (result, rows) = sends_after_reading_with(vec![
            recording_gap(1, 2),
            "no_instrumentation_start: requested_since_ms=1".to_owned(),
        ]);
        let error = result.expect_err("no instrumentation fails the read");
        assert!(error.contains("no_instrumentation_start"), "{error}");
        assert_eq!(rows, 0);
    }

    fn test_ledger() -> (tempfile::TempDir, std::path::PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fleet.sqlite3");
        drop(Ledger::open(&path, &FleetConfig::default()).unwrap());
        (directory, path)
    }

    #[trace("FR-039-AC-13")]
    #[test]
    fn one_queued_executor_receipt_skips_resolved_actions_and_satisfies_only_one_open_action() {
        let (_directory, path) = test_ledger();
        let connection = rusqlite::Connection::open(path).unwrap();
        connection
            .execute_batch(
                "INSERT INTO tick(started_at,committed_at) VALUES(0,0);
                 INSERT INTO action(tick_id,kind,lane,emitted_at,resolved_at,target_role,target_addr)
                   VALUES(1,'need_ready_tickets',NULL,1,2,'planner','planner:one');
                 INSERT INTO action(tick_id,kind,lane,emitted_at,target_role,target_addr)
                   VALUES(1,'need_ready_tickets',NULL,2,'planner','planner:one');",
            )
            .unwrap();
        let settings = TickSettings {
            orchestrator: Some("test-server:test-workspace:test-orchestrator".to_owned()),
            ..TickSettings::default()
        };
        let receipt = ReceiptEvent {
            event_id: "event-1".to_owned(),
            original_id: "message-1".to_owned(),
            attempt_id: None,
            outcome: ReceiptOutcome::Queued,
            sender: "test-server:test-workspace:test-orchestrator".to_owned(),
            target: "session/706c616e6e6572/706c616e6e6572".to_owned(),
            event_time_ms: Some(3),
            observed_at_ms: 3,
            evidence: None,
            reason: None,
            handoff: None,
        };
        let registry = RegistryView {
            now_ms: 4,
            lanes: Vec::new(),
            registrations: vec![(
                AgentName::try_from("session/706c616e6e6572/706c616e6e6572".to_owned()).unwrap(),
                "planner:one".to_owned(),
            )],
        };
        let write = || {
            write_action_sends(
                &connection,
                &settings,
                &registry,
                std::slice::from_ref(&receipt),
                &[],
            )
            .unwrap()
        };
        assert_eq!(write(), 1);
        assert_eq!(write(), 0, "one receipt answers at most one action");
        let sends = connection
            .prepare("SELECT action_id, sent_at FROM action_send ORDER BY action_id")
            .unwrap()
            .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(sends, vec![(2, 3)], "the resolved action is skipped");
    }

    #[trace("FR-035-AC-7")]
    #[trace("FR-039-AC-8")]
    #[test]
    fn a_later_assignment_replaces_the_lane_row_and_both_are_kept() {
        let (_directory, path) = test_ledger();
        let ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        // Version 14 before the first claim write: legacy rows have no fingerprint.
        ledger
            .connection
            .execute_batch(
                "INSERT INTO assignment_history(lane, ticket, assigned_at, replaced_at)
             VALUES ('host-a:team:lane', 'legacy', 1, 5)",
            )
            .unwrap();
        drop(ledger);
        let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        let mut report = AssignReport {
            sender_role: "orchestrator".to_owned(),
            sender_addr: "host-a:team:orchestrator".to_owned(),
            lane: "host-a:team:lane".to_owned(),
            tickets: vec!["SWM-1".to_owned(), "SWM-2".to_owned()],
            scope: crate::work_scope::Scope::default(),
            sent_at_ms: 10,
            scope_set_at_ms: 10,
            delivery_claim: [1; 32],
            previous_tickets: Vec::new(),
            defects: Vec::new(),
            block: None,
            resumed: false,
            labels_added: Vec::new(),
        };
        let id = ledger.record_assignment(&report).unwrap();
        drop(ledger);
        let mut ledger = Ledger::open(&path, &FleetConfig::default()).unwrap();
        assert_eq!(ledger.record_assignment(&report).unwrap(), id);
        report.tickets = vec!["SWM-3".to_owned()];
        report.sent_at_ms = 20;
        report.delivery_claim = [2; 32];
        ledger.record_assignment(&report).unwrap();
        let rows = ledger
            .connection
            .prepare("SELECT ticket, assigned_at, replaced_at FROM assignment_history ORDER BY id")
            .unwrap()
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            rows,
            vec![
                ("legacy".to_owned(), 1, Some(5)),
                ("SWM-1,SWM-2".to_owned(), 10, Some(20)),
                ("SWM-3".to_owned(), 20, None)
            ]
        );
        let tx = ledger.connection.transaction().unwrap();
        super::super::prune(&tx, 21).unwrap();
        tx.commit().unwrap();
        let claims: (i64, i64) = ledger
            .connection
            .query_row(
                "SELECT COUNT(*), MIN(assigned_at) FROM assignment_claim",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(claims, (1, 20));
    }
}
