// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Concurrent source reads with a common deadline; slow sources cannot hide completed ones.

use super::*;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

enum Reading {
    Assignments(Result<AssignmentRead, Unread>),
    Busy(Result<BTreeMap<String, f64>, Unread>),
    Prs(Result<LanePrRead, Unread>),
    Ready(Result<ReadyWork, Unread>),
    Need(Result<NeedReadyTicketsRead, Unread>),
    Throttle(Vec<CapacityThrottleSample>),
    Drain(Result<Vec<DrainDoneSample>, Unread>),
    Output(Vec<HostOutputSample>),
    Overload(Vec<OverloadEventSample>),
}

fn take<T>(
    source: &str,
    result: Result<T, Unread>,
    unavailable: &mut Vec<Unavailable>,
) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            let (reason, unwired) = match error {
                Unread::Failed(error) => (error.0, false),
                Unread::Unwired(ticket) => (format!("no reader yet; owned by {ticket}"), true),
            };
            unavailable.push(Unavailable {
                source: source.into(),
                reason,
                unwired,
            });
            None
        }
    }
}

impl TickFacts {
    /// Read each independent source concurrently, preserving completed facts at the deadline.
    /// Workers only read sources; tick ledger mutation happens afterwards on the caller.
    #[implements("FR-038-AC-25")]
    pub fn read_bounded(
        sources: Arc<dyn TickSources + Send + Sync>,
        at_ms: i64,
        interval_secs: u64,
        timeout: Duration,
    ) -> Self {
        let deadline = Instant::now() + timeout;
        let (tx, rx) = mpsc::channel();
        let mut pending = BTreeSet::new();
        macro_rules! launch {
            ($name:literal, $variant:ident, $call:ident $(, $arg:expr)*) => {{
                pending.insert($name);
                let (tx, sources) = (tx.clone(), Arc::clone(&sources));
                std::thread::spawn(move || {
                    let started = Instant::now();
                    let result = sources.$call($($arg),*);
                    let _ = tx.send(($name, started.elapsed(), Reading::$variant(result)));
                });
            }};
        }
        launch!("assignments", Assignments, assignments);
        launch!("host_busy", Busy, host_busy);
        launch!("lane_prs", Prs, lane_prs);
        launch!("ready_work", Ready, ready_work);
        launch!("need_ready_tickets", Need, need_ready_tickets);
        launch!(
            "capacity_throttle_samples",
            Throttle,
            capacity_throttle_samples,
            at_ms,
            interval_secs
        );
        launch!("drain_done", Drain, drain_done);
        launch!("host_output_samples", Output, host_output_samples, at_ms);
        launch!("overload_events", Overload, overload_events, at_ms);
        drop(tx);
        let mut facts = Self::default();
        while !pending.is_empty() {
            let Ok((source, elapsed, reading)) =
                rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
            else {
                break;
            };
            pending.remove(source);
            facts.source_elapsed_ms.insert(
                source.to_owned(),
                u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
            );
            match reading {
                Reading::Assignments(value) => {
                    if let Some(read) = take(source, value, &mut facts.unavailable) {
                        facts.take_assignments(read);
                    }
                }
                Reading::Busy(value) => {
                    facts.host_busy = take(source, value, &mut facts.unavailable)
                }
                Reading::Ready(value) => facts.ready = take(source, value, &mut facts.unavailable),
                Reading::Drain(value) => {
                    facts.drain_done =
                        take(source, value, &mut facts.unavailable).unwrap_or_default()
                }
                Reading::Throttle(value) => facts.capacity_throttle_samples = value,
                Reading::Output(value) => facts.host_output_samples = value,
                Reading::Overload(value) => facts.overload_events = value,
                Reading::Prs(value) => {
                    if let Some(read) = take(source, value, &mut facts.unavailable) {
                        for gap in &read.unavailable {
                            facts.unavailable.push(Unavailable {
                                source: gap.source_basis.clone(),
                                reason: format!(
                                    "lane={:?} ticket={:?} pr={:?}: {}",
                                    gap.lane, gap.ticket, gap.pr, gap.reason
                                ),
                                unwired: false,
                            });
                        }
                        facts.prs = Some(read.items);
                        facts.pr_unavailable = read.unavailable;
                        facts.pr_available_from_ms = read.available_from_ms;
                    }
                }
                Reading::Need(value) => {
                    if let Some(read) = take(source, value, &mut facts.unavailable) {
                        facts.need_ready_tickets = Some(read.projects);
                        facts.need_ready_tickets_complete = Some(read.complete);
                        facts
                            .unavailable
                            .extend(read.unavailable.into_iter().map(|reason| Unavailable {
                                source: source.into(),
                                reason,
                                unwired: false,
                            }));
                    }
                }
            }
        }
        facts
            .unavailable
            .extend(pending.into_iter().map(|source| Unavailable {
                source: source.into(),
                reason: format!("source exceeded {}ms deadline", timeout.as_millis()),
                unwired: false,
            }));
        facts
            .unavailable
            .sort_by(|a, b| (&a.source, &a.reason).cmp(&(&b.source, &b.reason)));
        facts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::sync::{Condvar, Mutex};

    struct SlowPrs(Arc<(Mutex<bool>, Condvar)>);
    impl TickSources for SlowPrs {
        fn assignments(&self) -> Result<super::super::AssignmentRead, Unread> {
            Ok(BTreeMap::from([("host-a:team:lane".into(), vec!["DEV-1".into()])]).into())
        }
        fn host_busy(&self) -> Result<BTreeMap<String, f64>, Unread> {
            Ok(BTreeMap::from([("host-a".into(), 0.5)]))
        }
        fn ready_work(&self) -> Result<ReadyWork, Unread> {
            Ok(ReadyWork {
                unassigned: 2,
                lanes: BTreeSet::new(),
            })
        }
        fn lane_prs(&self) -> Result<LanePrRead, Unread> {
            let (lock, ready) = &*self.0;
            let mut released = lock.lock().unwrap();
            while !*released {
                released = ready.wait(released).unwrap();
            }
            Ok(LanePrRead::default())
        }
    }

    #[test]
    #[trace("FR-038-AC-25")]
    fn slow_source_times_out_without_hiding_completed_facts_or_actions() {
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        let facts = TickFacts::read_bounded(
            Arc::new(SlowPrs(Arc::clone(&gate))),
            1000,
            300,
            Duration::from_millis(100),
        );
        *gate.0.lock().unwrap() = true;
        gate.1.notify_all();
        assert_eq!(
            facts.assignments.as_ref().unwrap()["host-a:team:lane"],
            ["DEV-1"]
        );
        assert_eq!(facts.host_busy.as_ref().unwrap()["host-a"], 0.5);
        assert!(facts.source_elapsed_ms.contains_key("assignments"));
        assert!(!facts.source_elapsed_ms.contains_key("lane_prs"));
        assert_eq!(facts.ready.as_ref().unwrap().unassigned, 2);
        assert!(facts.prs.is_none());
        assert!(facts.unavailable.iter().any(|gap| gap.source == "lane_prs"
            && gap.reason == "source exceeded 100ms deadline"
            && !gap.unwired));
        assert!(
            facts
                .failed_defects(1000)
                .iter()
                .any(|defect| defect.source == "tick.lane_prs")
        );
    }
}
