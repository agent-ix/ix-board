// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M13. Discovery is an exclusive observation lease. Its samples never
//! themselves become transferable lane slots.
use super::*;
use crate::{
    fleet::{FleetConfig, ledger::LedgerError},
    program_registry,
};
use ix_trace_rs::implements;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) enum Status {
    Unmeasured,
    Available,
    Full,
    Overloaded,
    Draining,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capacity {
    pub(super) lane: String,
    pub(super) control: u64,
    pub(super) policy: Original,
    pub(super) kind: String,
    pub(super) limit: u32,
    pub(super) allocated: BTreeSet<String>,
    pub(super) pending: BTreeSet<String>,
    pub(super) observed: i64,
    pub(super) expires: i64,
    pub(super) measurement: Original,
    pub(super) inventory: Original,
    pub(super) status: Status,
    pub(super) retired: bool,
    pub(super) complete: bool,
    pub(super) overload: Option<bool>,
    pub(super) recovered: bool,
}

impl Capacity {
    #[implements("FR-1573-AC-1", "FR-1573-AC-2")]
    pub(super) fn classify(
        &mut self,
        kind: &str,
        now: i64,
        complete: bool,
        overload: Option<bool>,
        recovered: bool,
    ) {
        if self.retired {
            self.status = Status::Unavailable;
            return;
        }
        match self.status {
            Status::Unavailable | Status::Draining => return,
            Status::Overloaded => {
                if recovered
                    && complete
                    && overload == Some(false)
                    && self.measurement.issuer == "E080"
                    && self.inventory.issuer == "E130"
                    && self.measurement.valid()
                    && self.inventory.valid()
                {
                    self.status = Status::Unmeasured;
                }
                return;
            }
            Status::Full | Status::Available if overload == Some(true) => {
                self.status = Status::Overloaded;
                return;
            }
            _ => {}
        }
        self.status = Status::Available;
        self.status = match self
            .room(kind, now)
            .filter(|_| complete && overload == Some(false))
        {
            Some(0) => Status::Full,
            Some(_) => Status::Available,
            None => Status::Unmeasured,
        };
    }

    #[implements("FR-1573-AC-1", "FR-1573-AC-2")]
    pub(super) fn room(&self, kind: &str, now: i64) -> Option<u32> {
        if self.retired
            || self.status != Status::Available
            || !self.policy.valid()
            || self.kind != kind
            || self.observed <= 0
            || now < self.observed
            || now >= self.expires
            || self.measurement.issuer != "E080"
            || self.inventory.issuer != "E130"
            || !self.inventory.valid()
            || !self.measurement.valid()
        {
            return None;
        }
        let used = u32::try_from(self.allocated.union(&self.pending).count()).ok()?;
        Some(self.limit.saturating_sub(used))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Command {
    Start {
        at: i64,
        trigger: String,
    },
    Step {
        at: i64,
        ordinal: u32,
        target: u32,
        begin: i64,
    },
    Sample {
        at: i64,
        ordinal: u32,
        begin: i64,
        complete: bool,
        evidence: String,
    },
    End {
        at: i64,
        reason: String,
    },
    Drain {
        at: i64,
        lane: String,
        deadline: i64,
        basis: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Campaign {
    id: Original,
    hosts: BTreeSet<String>,
    revision: u64,
    run: i64,
    policy: Original,
    started: i64,
    deadline: i64,
    window: Option<(u32, i64)>,
    accepted: Vec<Original>,
    complete: bool,
    ended: bool,
    event: Original,
}

impl Campaign {
    #[implements("FR-1573-AC-3", "FR-1573-AC-4")]
    pub(super) fn fence(&self, index: &mut Index) -> Result<(), Hold> {
        for host in &self.hosts {
            let k = digest(&("campaign", host))?;
            if self.revision == 1 {
                if index.claims.insert(k, self.id.clone()).is_some() {
                    return Err(Hold::Conflict);
                }
            } else if index.claims.get(&k) != Some(&self.id) {
                return Err(Hold::Stale);
            } else if self.ended {
                index.claims.remove(&k);
            }
        }
        Ok(())
    }
    #[implements("FR-1573-AC-3", "FR-1573-AC-4")]
    fn advance(&mut self, op: &Original, command: &Command, minimum: i64) -> Result<(), Hold> {
        if self.ended {
            return Err(Hold::Stale);
        }
        let event = match command {
            Command::Step {
                at,
                ordinal,
                target,
                begin,
            } if *at >= self.started
                && *target > 0
                && *ordinal > 0
                && *begin >= *at
                && begin
                    .checked_add(minimum)
                    .is_some_and(|end| end <= self.deadline)
                && self.window.is_none()
                && self.complete
                && usize::try_from(*ordinal).ok() == self.accepted.len().checked_add(1) =>
            {
                self.window = Some((*ordinal, *begin));
                "E343"
            }
            Command::Sample {
                at,
                ordinal,
                begin,
                complete,
                evidence,
            } if self.window == Some((*ordinal, *begin))
                && *at <= self.deadline
                && at.checked_sub(*begin).is_some_and(|d| d >= minimum)
                && !evidence.is_empty() =>
            {
                self.window = None;
                self.complete &= *complete;
                self.accepted.push(journal::key("E080", &(op, evidence))?);
                "E080"
            }
            Command::End { at, reason }
                if *at >= self.started
                    && !reason.is_empty()
                    && (self.window.is_none() || *at >= self.deadline) =>
            {
                self.complete &= self.window.is_none() && !self.accepted.is_empty();
                self.ended = true;
                "E083"
            }
            _ => return Err(Hold::Unverified("campaign step, window or deadline")),
        };
        self.revision = self.revision.checked_add(1).ok_or(Hold::Stale)?;
        self.event = journal::key(
            event,
            &(&self.id, self.revision, op, &self.accepted, self.complete),
        )?;
        Ok(())
    }
}

#[implements("FR-1573-AC-3", "FR-1573-AC-4")]
fn record(
    j: &mut Journal<'_>,
    host: &str,
    run: i64,
    command: &Command,
    bound: i64,
    minimum: i64,
) -> Result<(), Hold> {
    if host.is_empty()
        || run <= 0
        || minimum <= 0
        || bound < minimum
        || !j
            .program
            .scope()
            .lanes
            .iter()
            .any(|lane| lane.address.split(':').next() == Some(host))
    {
        return Err(Hold::Refused("M13 host scope or finite campaign policy"));
    }
    let id = journal::key("M13", &(activation(&j.program)?, host, run))?;
    let policy = journal::key("Board", &(bound, minimum))?;
    let op = journal::key("M13-operation", &(&id, &policy, command))?;
    if j.get(&op, "coordination.v1").is_some() {
        return Ok(());
    }
    let prior = records(&j.rows).rev().find_map(|(_, r)| match &r.movement {
        Movement::Campaign(c) if c.id == id => Some(c),
        _ => None,
    });
    let campaign = match (prior, command) {
        (None, Command::Start { at, trigger }) if *at > 0 && !trigger.is_empty() => Campaign {
            event: journal::key("E079", &op)?,
            id,
            hosts: [host.to_owned()].into(),
            revision: 1,
            run,
            policy,
            started: *at,
            deadline: at.checked_add(bound).ok_or(Hold::Stale)?,
            window: None,
            accepted: vec![],
            complete: true,
            ended: false,
        },
        (Some(c), _) if c.policy == policy => {
            let mut next = c.clone();
            next.advance(&op, command, minimum)?;
            next
        }
        _ => return Err(Hold::Stale),
    };
    commit(j, &op, Movement::Campaign(campaign))
}

/// Governed commands commit the owner result before updating the local
/// projection. Retrying the same projection resolves the original operation.
#[implements("FR-1573-AC-3", "FR-1573-AC-4")]
pub(crate) fn command(
    config: &FleetConfig,
    host: &str,
    run: i64,
    cmd: Command,
) -> Result<(), LedgerError> {
    if !config.governed {
        return Ok(());
    }
    let missing =
        || LedgerError::Capacity("missing M13 campaign policy or current controller".into());
    let name = config.program.as_deref().ok_or_else(missing)?;
    let mut store = program_registry::connect_within(config.host_timeout).map_err(|_| missing())?;
    let p = program_registry::fetch(&mut store, name).map_err(|_| missing())?;
    let actor = program_registry::caller_address().map_err(|_| missing())?;
    if p.scope().coordinator.as_deref() != Some(actor.as_str()) {
        return Err(missing());
    }
    let mut j = Journal::open(&mut store, &p).map_err(|_| missing())?;
    let applied = if let Command::Drain {
        at,
        lane,
        deadline,
        basis,
    } = &cmd
    {
        control::drain(&mut j, lane, *at, *deadline, basis)
    } else {
        let bound = i64::try_from(
            config
                .capacity_campaign_timeout
                .ok_or_else(missing)?
                .as_millis(),
        )
        .map_err(|_| missing())?;
        let minimum =
            i64::try_from(config.capacity_window_min.as_millis()).map_err(|_| missing())?;
        record(&mut j, host, run, &cmd, bound, minimum)
    };
    applied.map_err(|e| LedgerError::Capacity(format!("capacity owner held operation: {e:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-1573-AC-1", "FR-1573-AC-2", "FR-1573-AC-4")]
    fn capacity_needs_fresh_inventory_and_counts_each_pending_resource_once() {
        let key = |issuer| journal::key(issuer, &"lane").unwrap();
        let mut sample = Capacity {
            lane: "host:work:lane".into(),
            control: 1,
            policy: key("Board"),
            kind: "delivery".into(),
            limit: 2,
            allocated: ["a".into()].into(),
            pending: ["a".into()].into(),
            observed: 10,
            expires: 20,
            measurement: key("E080"),
            inventory: key("E130"),
            status: Status::Unmeasured,
            retired: false,
            complete: true,
            overload: Some(false),
            recovered: false,
        };
        sample.classify("delivery", 11, true, Some(false), false);
        assert_eq!(sample.room("delivery", 11), Some(1));
        assert_eq!(sample.room("other", 11), None);
        assert_eq!(sample.room("delivery", 20), None);
        sample.pending.insert("b".into());
        sample.classify("delivery", 12, true, Some(false), false);
        assert_eq!(sample.status, Status::Full);
        sample.classify("delivery", 13, true, Some(true), false);
        assert_eq!(sample.status, Status::Overloaded);
        sample.classify("delivery", 14, true, Some(false), true);
        assert_eq!(sample.status, Status::Unmeasured);
        sample.classify("delivery", 15, false, Some(false), false);
        assert_eq!(sample.status, Status::Unmeasured);
        sample.retired = true;
        sample.classify("delivery", 16, true, Some(false), false);
        assert_eq!(sample.status, Status::Unavailable);
    }
    #[test]
    #[trace("FR-1573-AC-3", "FR-1573-AC-4", "FR-055-AC-29")]
    fn overlapping_host_campaign_and_partial_window_cannot_advance() {
        let (mut db, p) = enrolled();
        let mut j = Journal::open(&mut db, &p).unwrap();
        let start = Command::Start {
            at: 10,
            trigger: "first".into(),
        };
        record(&mut j, "host", 1, &start, 30, 5).unwrap();
        record(&mut j, "host", 1, &start, 30, 5).unwrap();
        assert_eq!(
            record(&mut j, "host", 2, &start, 30, 5),
            Err(Hold::Conflict)
        );
        let step = Command::Step {
            at: 12,
            ordinal: 1,
            target: 2,
            begin: 15,
        };
        record(&mut j, "host", 1, &step, 30, 5).unwrap();
        let sample = Command::Sample {
            at: 19,
            ordinal: 1,
            begin: 15,
            complete: true,
            evidence: "source".into(),
        };
        assert!(record(&mut j, "host", 1, &sample, 30, 5).is_err());
        assert!(
            record(
                &mut j,
                "host",
                1,
                &Command::End {
                    at: 39,
                    reason: "deadline".into()
                },
                30,
                5
            )
            .is_err()
        );
        record(
            &mut j,
            "host",
            1,
            &Command::End {
                at: 40,
                reason: "deadline".into(),
            },
            30,
            5,
        )
        .unwrap();
        assert!(
            matches!(&records(&j.rows).next_back().unwrap().1.movement,Movement::Campaign(c) if c.ended && !c.complete && c.event.issuer=="E083")
        );
        record(
            &mut j,
            "host",
            2,
            &Command::Start {
                at: 41,
                trigger: "first".into(),
            },
            30,
            5,
        )
        .unwrap();
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Assessment {
    pub(super) revision: u64,
    pub(super) sample: Capacity,
}
#[implements("FR-1573-AC-1", "FR-1573-AC-2")]
pub(super) fn latest<'a>(rows: &'a [journal::Record], lane: &str) -> Option<&'a Capacity> {
    let mut samples = records(rows).rev().filter_map(|(_, r)| match &r.movement {
        Movement::Assessment(a) if a.sample.lane == lane => Some(&a.sample),
        _ => None,
    });
    let sample = samples.next()?;
    if samples.any(|other| !same_resource(sample, other)) {
        return None;
    }
    Some(sample)
}
fn same_resource(a: &Capacity, b: &Capacity) -> bool {
    a.lane == b.lane && a.kind == b.kind && a.policy == b.policy
}
pub(super) fn exact<'a>(rows: &'a [journal::Record], sample: &Capacity) -> Option<&'a Capacity> {
    records(rows).rev().find_map(|(_, r)| match &r.movement {
        Movement::Assessment(a) if same_resource(&a.sample, sample) => Some(&a.sample),
        _ => None,
    })
}
/// A drain names a measurement, so disambiguate resources by that
/// original and still require its latest assessment on the same policy.
pub(super) fn by_measurement<'a>(
    rows: &'a [journal::Record],
    lane: &str,
    id: &str,
) -> Option<&'a Capacity> {
    let mut matches = records(rows).filter_map(|(_, r)| match &r.movement {
        Movement::Assessment(a) if a.sample.lane == lane && a.sample.measurement.id == id => {
            Some(&a.sample)
        }
        _ => None,
    });
    let sample = matches.next()?;
    (matches.next().is_none() && exact(rows, sample) == Some(sample)).then_some(sample)
}
fn classify_history(
    s: &Capacity,
    prior: Option<Status>,
    overlay: Option<Status>,
    now: i64,
) -> Status {
    if let Some(status) = overlay {
        return status;
    }
    let mut next = s.clone();
    next.status = prior.unwrap_or(Status::Unmeasured);
    next.classify(&s.kind, now, s.complete, s.overload, s.recovered);
    next.status
}
#[implements("FR-1573-AC-1", "FR-1573-AC-2")]
pub(super) fn assess(j: &mut Journal<'_>, op: &Original, a: Assessment) -> Result<(), Hold> {
    let s = &a.sample;
    let now = crate::work_scope::now_ms();
    let old = records(&j.rows).rev().find_map(|(_, r)| match &r.movement {
        Movement::Assessment(a) if same_resource(&a.sample, s) => Some(a.clone()),
        _ => None,
    });
    if old.as_ref().map_or(0, |a| a.revision).checked_add(1) != Some(a.revision)
        || s.observed > now
        || s.observed <= 0
        || s.expires <= now
        || s.kind.trim().is_empty()
        || !s.policy.valid()
        || old.as_ref().is_some_and(|v| {
            v.sample.observed >= s.observed || v.sample.measurement == s.measurement
        })
        || *op != journal::key("E081", &a)?
    {
        return Err(Hold::Stale);
    }
    ingress::require(j, "Resource", &(op, &a))?;
    ingress::require(j, "Custody", &s)?;
    let (revision, overlay) = control::capacity_state(j, &s.lane)?;
    if s.control != revision {
        return Err(Hold::Stale);
    }
    // A control overlay suppresses admission without erasing the last
    // resource assessment. Only that resource's own clearance can lift it.
    let underlying = records(&j.rows).rev().find_map(|(_, r)| match &r.movement {
        Movement::Assessment(a)
            if same_resource(&a.sample, s)
                && matches!(a.sample.status, Status::Unavailable | Status::Draining)
                && a.sample.overload == Some(true) =>
        {
            Some(Status::Overloaded)
        }
        Movement::Assessment(a)
            if same_resource(&a.sample, s)
                && !matches!(a.sample.status, Status::Unavailable | Status::Draining) =>
        {
            Some(a.sample.status)
        }
        _ => None,
    });
    if classify_history(s, underlying, overlay, now) != s.status
        || s.retired != control::retired(j, &s.lane)?
    {
        return Err(Hold::Conflict);
    }
    j.valid_until = Some(j.valid_until.unwrap_or(i64::MAX).min(s.expires));
    commit(j, op, Movement::Assessment(Box::new(a)))
}
