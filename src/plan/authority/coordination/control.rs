// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M09. A pause can hide a drain, but never consumes its original identity.
use super::*;
use ix_trace_rs::implements;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Deadline {
    clock: String,
    at: i64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Drain {
    original: Original,
    retire: bool,
    deadline: Deadline,
    reported: bool,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum State {
    Enabled,
    Paused {
        expiry: Option<Deadline>,
        pending: Option<Drain>,
    },
    Draining(Drain),
    Retiring(Drain),
    Retired,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Action {
    Create,
    Pause(Option<Deadline>),
    Resume,
    Expire(Deadline),
    Drain {
        retire: bool,
        deadline: Deadline,
    },
    Cancel(Original),
    Due(Deadline),
    Complete {
        original: Original,
        empty: Original,
    },
    Retire {
        original: Original,
        refreshed: Original,
        no_custody: Original,
    },
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Move {
    lane: String,
    revision: u64,
    state: State,
    action: Action,
    authority: Original,
    now: i64,
    event: Option<String>,
}

#[implements("FR-041-AC-28")]
fn transition(
    old: &State,
    action: &Action,
    source: &Original,
    now: i64,
) -> Result<(State, Option<&'static str>), Hold> {
    use State::*;
    let operator = source.issuer == "Operator";
    let valid = |d: &Deadline| d.clock == "Relay" && d.at > now;
    let resume =
        |pending: &Option<Drain>| (pending.clone().map_or(Enabled, Draining), Some("E061"));
    if !source.valid() || now <= 0 {
        return Err(Hold::Stale);
    }
    Ok(match (old, action) {
        (Enabled | Draining(_), Action::Pause(expiry))
            if operator && expiry.as_ref().is_none_or(valid) =>
        {
            let pending = match old {
                Draining(d) => Some(d.clone()),
                _ => None,
            };
            (
                Paused {
                    expiry: expiry.clone(),
                    pending,
                },
                Some("E060"),
            )
        }
        (Paused { pending, .. }, Action::Resume) if operator => resume(pending),
        (
            Paused {
                expiry: Some(expiry),
                pending,
            },
            Action::Expire(d),
        ) if source.issuer == "Relay" && expiry == d && now >= d.at => resume(pending),
        (Enabled, Action::Drain { retire, deadline })
            if valid(deadline) && (operator || (!retire && source.issuer == "M13")) =>
        {
            (
                Draining(Drain {
                    original: source.clone(),
                    retire: *retire,
                    deadline: deadline.clone(),
                    reported: false,
                }),
                Some("E062"),
            )
        }
        (
            Paused {
                expiry,
                pending: None,
            },
            Action::Drain {
                retire: true,
                deadline,
            },
        ) if operator && valid(deadline) => (
            Paused {
                expiry: expiry.clone(),
                pending: Some(Drain {
                    original: source.clone(),
                    retire: true,
                    deadline: deadline.clone(),
                    reported: false,
                }),
            },
            Some("E062"),
        ),
        (Draining(d) | Retiring(d), Action::Cancel(id)) if operator && id == &d.original => {
            (Enabled, Some("E061"))
        }
        (Draining(d), Action::Due(t))
            if source.issuer == "Relay" && &d.deadline == t && now >= t.at && !d.reported =>
        {
            (
                Draining(Drain {
                    reported: true,
                    ..d.clone()
                }),
                None,
            )
        }
        (Draining(d), Action::Complete { original, empty })
            if original == &d.original
                && source.issuer == "Board"
                && empty.valid()
                && empty.issuer == "M49" =>
        {
            (
                if d.retire {
                    Retiring(d.clone())
                } else {
                    Paused {
                        expiry: None,
                        pending: None,
                    }
                },
                Some("E063"),
            )
        }
        (
            Retiring(d),
            Action::Retire {
                original,
                refreshed,
                no_custody,
            },
        ) if operator
            && original == &d.original
            && refreshed.valid()
            && refreshed.issuer == "M49"
            && no_custody.valid()
            && no_custody.issuer == "M49"
            && refreshed != no_custody =>
        {
            (Retired, Some("E064"))
        }
        _ => {
            return Err(Hold::Unverified(
                "M09 current control, operator, timer or custody",
            ));
        }
    })
}

#[implements("FR-041-AC-28")]
fn current<'a>(j: &'a Journal<'_>, lane: &str) -> Result<Option<&'a Move>, Hold> {
    if j.program
        .scope()
        .lanes
        .iter()
        .filter(|l| l.address == lane)
        .count()
        != 1
    {
        return Err(Hold::Refused("lane is outside active M03 roster"));
    }
    let mut prior: Option<&Move> = None;
    for (_, record) in records(&j.rows) {
        let Movement::Control(m) = &record.movement else {
            continue;
        };
        if m.lane != lane {
            continue;
        }
        if record.activation != activation(&j.program)? {
            return Err(Hold::Stale);
        }
        if let Some(old) = prior {
            let (next, event) = transition(&old.state, &m.action, &m.authority, m.now)?;
            if old.revision.checked_add(1) != Some(m.revision)
                || m.state != next
                || m.event.as_deref() != event
                || m.now < old.now
            {
                return Err(Hold::Conflict);
            }
        } else if m.revision != 1
            || m.state != State::Enabled
            || m.action != Action::Create
            || m.authority != journal::key("M03", &(record.activation.as_str(), lane))?
            || m.event.is_some()
        {
            return Err(Hold::Conflict);
        }
        prior = Some(m);
    }
    Ok(prior)
}

/// Only the activation verified by Journal::open can bootstrap a lane.
#[implements("FR-041-AC-28")]
pub(super) fn enabled(j: &mut Journal<'_>, lane: &str) -> Result<u64, Hold> {
    if j.phase != "Active" {
        return Err(Hold::Refused("M03 intake closed"));
    }
    if let Some(m) = current(j, lane)? {
        return if m.state == State::Enabled {
            Ok(m.revision)
        } else {
            Err(Hold::Refused("lane control restricts placement"))
        };
    }
    let op = journal::key("M03", &(activation(&j.program)?, lane))?;
    let m = Move {
        lane: lane.into(),
        revision: 1,
        state: State::Enabled,
        action: Action::Create,
        authority: op.clone(),
        now: 0,
        event: None,
    };
    commit(j, &op, Movement::Control(m))?;
    Ok(1)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Request {
    lane: String,
    revision: u64,
    action: Action,
    at: i64,
}

#[implements("FR-041-AC-28")]
pub(super) fn accept(j: &mut Journal<'_>, op: &Original, request: Request) -> Result<(), Hold> {
    let source = match request.action {
        Action::Expire(_) | Action::Due(_) => "Relay",
        Action::Complete { .. } => "Custody",
        Action::Create => {
            return enabled(j, &request.lane).map(drop);
        }
        _ => "Operator",
    };
    ingress::require(j, source, &(op, &request))?;
    if matches!(request.action, Action::Complete { .. })
        && !assignment::lane_free(&j.rows, &request.lane)
    {
        return Err(Hold::Unverified("M12 active member"));
    }
    if matches!(request.action, Action::Retire { .. }) {
        ingress::require(j, "Custody", &(op, &request))?;
        if !assignment::lane_free(&j.rows, &request.lane) {
            return Err(Hold::Unverified("M12 live assignment"));
        }
    }
    let prior = current(j, &request.lane)?.ok_or(Hold::Unverified("M09 published roster"))?;
    if prior.revision != request.revision
        || request.at < prior.now
        || request.at > crate::work_scope::now_ms()
    {
        return Err(Hold::Stale);
    }
    let (state, event) = transition(&prior.state, &request.action, op, request.at)?;
    let movement = Move {
        lane: request.lane,
        revision: prior.revision.checked_add(1).ok_or(Hold::Stale)?,
        state,
        action: request.action,
        authority: op.clone(),
        now: request.at,
        event: event.map(String::from),
    };
    commit(j, op, Movement::Control(movement))
}

#[implements("FR-041-AC-28")]
pub(super) fn drain(
    j: &mut Journal<'_>,
    lane: &str,
    at: i64,
    deadline: i64,
    basis: &str,
) -> Result<(), Hold> {
    if basis.trim().is_empty() {
        return Err(Hold::Unverified("capacity basis"));
    }
    let op = journal::key("M13", &(activation(&j.program)?, lane, at, deadline, basis))?;
    if j.get(&op, "coordination.v1").is_some() {
        return Ok(());
    }
    let sample = capacity::by_measurement(&j.rows, lane, basis)
        .ok_or(Hold::Unverified("M13 E081"))?
        .clone();
    let now = crate::work_scope::now_ms();
    if sample.status != capacity::Status::Overloaded
        || sample.measurement.id != basis
        || sample.expires <= now
        || sample.observed > at
        || at > now
        || deadline <= now
        || sample.control != enabled(j, lane)?
    {
        return Err(Hold::Stale);
    }
    ingress::require(j, "Resource", &(&op, &sample, at, deadline, basis))?;
    ingress::require(j, "Seat", &(&op, &sample))?;
    j.valid_until = Some(
        j.valid_until
            .unwrap_or(i64::MAX)
            .min(sample.expires)
            .min(deadline),
    );
    let revision = sample.control.checked_add(1).ok_or(Hold::Stale)?;
    let action = Action::Drain {
        retire: false,
        deadline: Deadline {
            clock: "Relay".into(),
            at: deadline,
        },
    };
    let (state, event) = transition(&State::Enabled, &action, &op, at)?;
    let m = Move {
        lane: lane.into(),
        revision,
        state,
        action,
        authority: op.clone(),
        now: at,
        event: event.map(String::from),
    };
    commit(j, &op, Movement::Control(m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-041-AC-28", "FR-1572-AC-3")]
    fn live_member_blocks_drain_completion_and_retirement_until_exact_disposition() {
        use super::super::assignment::tests::{issued_fixture, release_fixture};
        let (mut db, cut) = issued_fixture();
        let name = &cut.program.subject.issued_id;
        let lane = cut.holder.issued_id.clone();
        let drain = journal::key("Operator", &1).unwrap();
        let run = |db: &mut crate::program_store::MemoryStore, op: &Original, revision, action| {
            let p = crate::program_registry::fetch(db, name).unwrap();
            let request = Request {
                lane: lane.clone(),
                revision,
                action,
                at: revision as i64,
            };
            ingress::witness(db, name, &["Operator", "Custody"], &(op, &request));
            ingress::stage(db, op, ingress::Command::Control(request));
            ingress::apply(&mut Journal::open(db, &p).unwrap(), &op.id)
        };
        run(
            &mut db,
            &drain,
            1,
            Action::Drain {
                retire: true,
                deadline: Deadline {
                    clock: "Relay".into(),
                    at: i64::MAX,
                },
            },
        )
        .unwrap();
        let finish = Action::Complete {
            original: drain.clone(),
            empty: journal::key("M49", &1).unwrap(),
        };
        let op = journal::key("Board", &1).unwrap();
        assert!(run(&mut db, &op, 2, finish.clone()).is_err());
        release_fixture(&mut db, &cut);
        run(&mut db, &op, 2, finish).unwrap();
        run(
            &mut db,
            &journal::key("Operator", &3).unwrap(),
            3,
            Action::Retire {
                original: drain,
                refreshed: journal::key("M49", &2).unwrap(),
                no_custody: journal::key("M49", &3).unwrap(),
            },
        )
        .unwrap();
        let p = crate::program_registry::fetch(&mut db, name).unwrap();
        assert_eq!(
            current(&Journal::open(&mut db, &p).unwrap(), &lane)
                .unwrap()
                .unwrap()
                .event
                .as_deref(),
            Some("E064")
        );
    }
    #[test]
    #[trace("FR-041-AC-28")]
    fn only_published_roster_creates_and_original_timer_survives_pause() {
        let (mut db, p) = enrolled();
        let mut j = Journal::open(&mut db, &p).unwrap();
        assert!(matches!(
            enabled(&mut j, "host:work:other"),
            Err(Hold::Refused(_))
        ));
        assert_eq!(enabled(&mut j, "host:work:lane"), Ok(1));
        assert_eq!(enabled(&mut j, "host:work:lane"), Ok(1));
        assert_eq!(records(&j.rows).count(), 1);
        let operator = journal::key("Operator", &1).unwrap();
        let timer = journal::key("Relay", &2).unwrap();
        let deadline = Deadline {
            clock: "Relay".into(),
            at: 40,
        };
        let expiry = Deadline {
            clock: "Relay".into(),
            at: 30,
        };
        let (drain, emit) = transition(
            &State::Enabled,
            &Action::Drain {
                retire: true,
                deadline: deadline.clone(),
            },
            &operator,
            1,
        )
        .unwrap();
        assert_eq!(emit, Some("E062"));
        let (paused, emit) =
            transition(&drain, &Action::Pause(Some(expiry.clone())), &operator, 2).unwrap();
        assert_eq!(emit, Some("E060"));
        assert!(transition(&paused, &Action::Expire(expiry.clone()), &timer, 29).is_err());
        assert_eq!(
            transition(&paused, &Action::Expire(expiry), &timer, 30),
            Ok((drain.clone(), Some("E061")))
        );
        let due = Action::Due(deadline);
        let (reported, event) = transition(&drain, &due, &timer, 40).unwrap();
        assert_eq!(event, None);
        assert!(transition(&reported, &due, &timer, 41).is_err());
        let board = journal::key("Board", &3).unwrap();
        let (retiring, emit) = transition(
            &reported,
            &Action::Complete {
                original: operator.clone(),
                empty: journal::key("M49", &3).unwrap(),
            },
            &board,
            42,
        )
        .unwrap();
        assert_eq!(emit, Some("E063"));
        let (retired, emit) = transition(
            &retiring,
            &Action::Retire {
                original: operator.clone(),
                refreshed: journal::key("M49", &4).unwrap(),
                no_custody: journal::key("M49", &5).unwrap(),
            },
            &operator,
            43,
        )
        .unwrap();
        assert_eq!((retired.clone(), emit), (State::Retired, Some("E064")));
        assert!(transition(&retired, &Action::Resume, &operator, 44).is_err());
    }
}

pub(super) fn capacity_state(
    j: &Journal<'_>,
    lane: &str,
) -> Result<(u64, Option<capacity::Status>), Hold> {
    let m = current(j, lane)?.ok_or(Hold::Stale)?;
    let status = match m.state {
        State::Enabled => None,
        State::Draining(_)
        | State::Retiring(_)
        | State::Paused {
            pending: Some(_), ..
        } => Some(capacity::Status::Draining),
        State::Retired | State::Paused { .. } => Some(capacity::Status::Unavailable),
    };
    Ok((m.revision, status))
}

pub(super) fn retired(j: &Journal<'_>, lane: &str) -> Result<bool, Hold> {
    Ok(current(j, lane)?.is_some_and(|m| m.state == State::Retired))
}

#[cfg(test)]
pub(super) fn pause_fixture(
    db: &mut crate::program_store::MemoryStore,
    name: &str,
    lane: &str,
    revision: u64,
    pause: bool,
) {
    let request = Request {
        lane: lane.into(),
        revision,
        action: if pause {
            Action::Pause(None)
        } else {
            Action::Resume
        },
        at: crate::work_scope::now_ms(),
    };
    let op = journal::key("Operator", &request).unwrap();
    ingress::stage(db, &op, ingress::Command::Control(request.clone()));
    ingress::witness(db, name, &["Operator"], &(&op, &request));
    let p = crate::program_registry::fetch(db, name).unwrap();
    ingress::apply(&mut Journal::recover(db, &p).unwrap(), &op.id).unwrap();
}
