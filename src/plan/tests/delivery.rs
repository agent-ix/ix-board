// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use serde_json::{Value, json};

use super::*;
use crate::{
    factory::{
        fold::{Cut, FoldRules},
        view::{Evidence, Hold as Gate, why_not_moving::explain},
    },
    plan::delivery::{Cause, Command as Deliver, Level, Progress, about, report},
};

const START: i64 = 1_767_225_600_000;

fn why(piece: &str, level: Level, note: &str) -> Value {
    let (deliverable, part) = piece
        .split_once('/')
        .map_or((piece, None), |(item, part)| (item, Some(part)));
    json!({"kind":"deliverable","kind_revision":1,"subject":{"deliverable":deliverable,"part":part,"level":level},"note":note})
}

/// Runs `plan delivery` commands and settles as the command line does.
impl Desk {
    fn settled(
        &mut self,
        change: impl FnOnce(&mut Editor<'_>) -> Result<(), PlanError>,
    ) -> Result<Vec<Event>, PlanError> {
        let earlier = self.plan.clone();
        self.try_as("delivery", |e| {
            change(e)?;
            crate::plan::delivery::settle(&earlier, e)
        })
    }

    fn give(&mut self, document: &Value) -> Result<Vec<Event>, PlanError> {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("delivery.json");
        std::fs::write(&file, document.to_string()).unwrap();
        self.settled(|e| {
            Deliver::Apply {
                allow_incompatible_readers: true,
                file,
            }
            .apply(e)
        })
    }

    fn mark(&mut self, piece: &str, level: Level) -> Result<Vec<Event>, PlanError> {
        self.settled(|e| {
            Deliver::Mark {
                piece: piece.into(),
                level,
                evidence: Some("minutes of the meeting".into()),
                withdraw: false,
            }
            .apply(e)
        })
    }

    fn need(&mut self, ticket: &str, piece: &str, level: Level) -> Result<Vec<Event>, PlanError> {
        self.settled(|e| {
            Deliver::Need {
                allow_incompatible_readers: true,
                ticket: ticket.into(),
                piece: piece.into(),
                level,
                because: Some(why(piece, level, "it reads the file").to_string()),
                remove: false,
            }
            .apply(e)
        })
    }

    fn end(&mut self, ticket: &str) {
        self.now_ms += 1000;
        let status = self.plan.status_mut(ticket).unwrap();
        status.state = "Done".into();
        status.ended = true;
        status.since_ms = self.now_ms;
    }

    fn gates(&self) -> std::collections::BTreeMap<String, Vec<Gate>> {
        explain(
            &self.plan,
            &Default::default(),
            &FoldRules::new().with(
                crate::factory::fold::FoldKind::Change,
                self.rules.of(Kind::Change).unwrap().clone(),
            ),
        )
    }

    fn report(&self) -> crate::plan::delivery::Report {
        report(&self.plan, self.rules.of(Kind::Change).ok(), None)
    }

    fn progress(&self, ticket: &str) -> Progress {
        let rules = self.rules.of(Kind::Change).ok();
        let report = about(&self.plan, rules, None, Some(ticket)).unwrap();
        let row = report.tickets.into_iter().find(|row| row.ticket == ticket);
        row.unwrap().progress
    }

    fn reached(&self, name: &str) -> Option<Level> {
        let (deliverable, part) = name.split_once('/').unwrap_or((name, ""));
        let report = self.report();
        let row = report
            .deliverables
            .iter()
            .find(|row| row.name == deliverable)
            .unwrap();
        if part.is_empty() {
            return row.reached;
        }
        row.parts
            .iter()
            .find(|row| row.name == part)
            .unwrap()
            .reached
    }
}

/// Six cleared jobs. EX-1 makes the reader and EX-2 the writer of `import`; EX-3 makes `guide`.
fn planned() -> Desk {
    let mut desk = Desk::with_jobs(6);
    desk.rules = cancelling();
    for ticket in tickets(1..=6) {
        desk.moves(&ticket, &["clear"]);
    }
    desk.give(&json!({
        "deliverables": [
            {"name":"import", "title":"Import service", "done_when":"a file is read and written back"},
            {"name":"guide", "title":"User guide", "done_when":"a new user finishes the first task"}
        ],
        "delivers": [
            {"ticket":"EX-1", "deliverable":"import", "part":"reader"},
            {"ticket":"EX-2", "deliverable":"import", "part":"writer"},
            {"ticket":"EX-3", "deliverable":"guide"}
        ]
    }))
    .unwrap();
    desk
}

/// The fixture packs, with `drop` declared as the operation that cancels a job.
fn cancelling() -> Rules {
    let dir = tempfile::tempdir().unwrap();
    for name in ["change", "batch", "landing"] {
        let target = dir.path().join(name);
        std::fs::create_dir_all(&target).unwrap();
        for file in std::fs::read_dir(packs().join(name)).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), target.join(file.file_name())).unwrap();
        }
    }
    let pack_file = dir.path().join("change/pack.json");
    let mut pack: Value =
        serde_json::from_str(&std::fs::read_to_string(&pack_file).unwrap()).unwrap();
    pack["operations"]["drop"] = json!({"cancels": true});
    std::fs::write(&pack_file, pack.to_string()).unwrap();
    Rules::load(&dirs(dir.path()), Box::new(Always(Verdict::Holds)))
        .unwrap()
        .with_observations(Box::new(Sources::at("aaa")))
}

fn milestone(opens: Value) -> Value {
    json!({"milestones": [{
        "name":"first", "title":"First wave closed",
        "contents":[{"deliverable":"import"}, {"deliverable":"guide"}],
        "opens": opens
    }]})
}

#[test]
#[trace("FR-097-AC-1")]
fn apply_adds_replaces_and_removes_in_one_step_or_does_nothing() {
    let mut desk = planned();
    let events = desk
        .give(&json!({
            "deliverables": [
                {"name":"guide", "title":"Handbook", "done_when":"a new user finishes the first task"},
                {"name":"price", "title":"Price list", "done_when":"sales has signed it", "level":"agreed"}
            ],
            "needs": [{"ticket":"EX-4", "deliverable":"import", "part":"reader", "why":why("import/reader",Level::InPlace,"it reads the file")}],
            "milestones": [{"name":"first", "title":"First", "contents":[{"deliverable":"import"}]}],
            "targets": [{"name":"fair", "title":"Trade fair", "on":{"milestone":"first"}, "by":"2027-03-01T17:00:00Z"}],
            "remove": {"delivers": [{"ticket":"EX-3", "deliverable":"guide"}]}
        }))
        .unwrap();
    // Two deliverables, one ticket's deliveries, one ticket's needs, a milestone and a target.
    assert_eq!(events.len(), 6);
    assert!(events.iter().all(|e| e.from.is_some() && e.to.is_some()));
    let delivery = &desk.plan.delivery;
    assert_eq!(delivery.deliverable("guide").unwrap().title, "Handbook");
    assert_eq!(delivery.deliverables.len(), 3);
    assert_eq!(delivery.delivers.len(), 2);

    let before = desk.plan.clone();
    let error = desk
        .give(&json!({
            "deliverables": [{"name":"extra", "title":"Extra", "done_when":"it is there"}],
            "needs": [{"ticket":"EX-5", "deliverable":"nothing", "why":why("nothing",Level::InPlace,"it needs it")}]
        }))
        .unwrap_err();
    assert!(error.message.contains("nothing"), "{error}");
    assert_eq!(desk.plan, before);
}

#[test]
#[trace("FR-097-AC-2")]
fn two_tickets_finish_one_deliverable_part_by_part() {
    let mut desk = planned();
    assert_eq!(desk.reached("import"), None);
    desk.end("EX-1");
    assert_eq!(desk.reached("import/reader"), Some(Level::InPlace));
    assert_eq!(desk.reached("import/writer"), None);
    assert_eq!(desk.reached("import"), None);
    desk.end("EX-2");
    assert_eq!(desk.reached("import"), Some(Level::InPlace));

    // A ticket that names no part works on every part, so the reader is open again.
    desk.give(&json!({"delivers":[{"ticket":"EX-4", "deliverable":"import"}]}))
        .unwrap();
    assert_eq!(desk.reached("import/reader"), None);
}

#[test]
#[trace("FR-097-AC-3")]
fn agreement_and_proof_come_from_tickets_or_from_marks() {
    let mut desk = planned();
    desk.mark("import", Level::Agreed).unwrap();
    assert_eq!(desk.reached("import"), Some(Level::Agreed));
    assert_eq!(desk.reached("import/reader"), Some(Level::Agreed));

    desk.give(&json!({"delivers":[
        {"ticket":"EX-4", "deliverable":"guide", "level":"agreed"},
        {"ticket":"EX-5", "deliverable":"guide", "level":"proven"}
    ]}))
    .unwrap();
    assert_eq!(desk.reached("guide"), None);
    desk.end("EX-4");
    assert_eq!(desk.reached("guide"), Some(Level::Agreed));
    desk.end("EX-5");
    assert_eq!(
        desk.reached("guide"),
        Some(Level::Agreed),
        "nothing is in place yet"
    );
    desk.end("EX-3");
    assert_eq!(desk.reached("guide"), Some(Level::Proven));
}

#[test]
#[trace("FR-099-AC-8")]
fn a_deliverable_names_what_is_left_up_to_its_own_level() {
    let mut desk = planned();
    let left = |desk: &Desk, name: &str| {
        let report = desk.report();
        let row = report.deliverables.iter().find(|row| row.name == name);
        row.map(|row| (row.tickets.clone(), row.missing.len()))
    };
    desk.give(&json!({"delivers":[{"ticket":"EX-5", "deliverable":"guide", "level":"proven"}]}))
        .unwrap();
    assert_eq!(left(&desk, "guide"), Some((tickets([3]), 0)));
    desk.end("EX-3");
    assert_eq!(left(&desk, "guide"), Some((Vec::new(), 0)));

    desk.give(&json!({"deliverables":[
        {"name":"import", "title":"Import service", "done_when":"a file is read", "level":"proven"}
    ]}))
    .unwrap();
    assert_eq!(left(&desk, "import"), Some((tickets([1, 2]), 2)));
    desk.end("EX-1");
    desk.end("EX-2");
    assert_eq!(left(&desk, "import"), Some((Vec::new(), 2)));
    let report = desk.report();
    let row = report.deliverables.iter().find(|row| row.name == "import");
    let gap = row.unwrap().missing[0].to_string();
    assert!(crate::plan::delivery::text(&report).contains(&format!("  GAP: {gap}")));
}

#[test]
#[trace("FR-097-AC-4")]
fn a_proof_lapses_when_its_work_is_finished_again_or_it_is_withdrawn() {
    let mut desk = planned();
    let early = desk.mark("import", Level::Proven).unwrap_err();
    assert!(early.message.contains("not in place"), "{early}");
    desk.end("EX-1");
    desk.end("EX-2");
    desk.mark("import/reader", Level::Proven).unwrap();
    assert_eq!(desk.reached("import/reader"), Some(Level::Proven));
    assert_eq!(desk.reached("import"), Some(Level::InPlace));
    desk.mark("import/writer", Level::Proven).unwrap();
    assert_eq!(
        desk.reached("import"),
        Some(Level::Proven),
        "each part is proven"
    );

    desk.give(&json!({"delivers":[{"ticket":"EX-4", "deliverable":"import", "part":"reader"}]}))
        .unwrap();
    desk.end("EX-4");
    assert_eq!(desk.reached("import/reader"), Some(Level::InPlace));
    assert_eq!(desk.reached("import/writer"), Some(Level::Proven));
    desk.settled(|e| {
        Deliver::Mark {
            piece: "import/writer".into(),
            level: Level::Proven,
            evidence: None,
            withdraw: true,
        }
        .apply(e)
    })
    .unwrap();
    assert_eq!(desk.reached("import/writer"), Some(Level::InPlace));
}

#[test]
#[trace("FR-097-AC-5")]
fn a_named_output_decides_in_place_of_the_ticket_state() {
    let mut desk = planned();
    let output = json!({"provider":"EX-1", "output":"file-format"});
    let scope = json!({"kind":"agreed_interface", "contract":"file-format-v1"});
    desk.plan.handoffs = serde_json::from_value(json!({
        "paths": [],
        "outputs": [{"revision":1, "output":{
            "id":output, "owner":"host:demo:owner", "issuer":"host:demo:owner", "scope":scope
        }}],
        "uses": [], "observations": []
    }))
    .unwrap();
    desk.give(&json!({"delivers":[
        {"ticket":"EX-1", "deliverable":"import", "part":"reader", "output":output}
    ]}))
    .unwrap();
    desk.end("EX-1");
    assert_eq!(
        desk.reached("import/reader"),
        None,
        "the ticket's end does not count"
    );
    desk.need("EX-4", "import/reader", Level::InPlace).unwrap();
    let gates = desk.gates();
    let Some(Gate::DeliverableOpen { need }) = gates["EX-4"].first() else {
        panic!("{gates:?}");
    };
    assert!(need.tickets.is_empty());
    assert!(
        matches!(&need.missing[0].cause, Cause::Unobserved { output } if output == "EX-1/file-format")
    );

    desk.plan.handoffs.observations = serde_json::from_value(json!([{
        "claim":{"output":output, "revision":1, "scope":scope, "reference":"decision 7"},
        "issuer":"host:demo:owner", "at_ms":START
    }]))
    .unwrap();
    assert_eq!(desk.reached("import/reader"), Some(Level::InPlace));
    assert!(!desk.gates().contains_key("EX-4"));
    assert!(desk.queue(LANE).contains(&"EX-4".to_owned()));
    // Another host, with a clock ahead of this one, saw it: the proof is taken all the same.
    desk.plan.handoffs.observations[0].at_ms = i64::MAX / 2;
    desk.mark("import/reader", Level::Proven).unwrap();
    desk.plan.handoffs.observations[0].at_ms = START;
    // Both reads judge an observation that has expired at the moment they are made.
    desk.plan.handoffs.observations[0].claim.expires_at_ms = Some(START + 1);
    assert!(!desk.queue(LANE).contains(&"EX-4".to_owned()));
    let now = Evidence::default().at(START + 2);
    assert!(explain(&desk.plan, &now, &FoldRules::new()).contains_key("EX-4"));
}

#[test]
#[trace("FR-097-AC-6")]
fn a_record_that_names_nothing_or_says_nothing_is_refused() {
    let mut desk = planned();
    desk.give(&milestone(json!([]))).unwrap();
    let refused = [
        (
            json!({"delivers":[{"ticket":"EX-9", "deliverable":"import"}]}),
            "EX-9",
        ),
        (
            json!({"delivers":[{"ticket":"EX-4", "deliverable":"other"}]}),
            "other",
        ),
        (
            json!({"delivers":[{"ticket":"EX-4", "deliverable":"import", "output":{"provider":"EX-4","output":"x"}}]}),
            "EX-4/x",
        ),
        (
            json!({"delivers":[{"ticket":"EX-4", "deliverable":"import", "dropped":true}]}),
            "dropped",
        ),
        (
            json!({"needs":[{"ticket":"EX-4", "deliverable":"import", "part":"index", "why":why("import/index",Level::InPlace,"r")}]}),
            "import/index",
        ),
        (
            json!({"needs":[{"ticket":"EX-4", "deliverable":"import", "reason":" "}]}),
            "reason",
        ),
        (
            json!({"deliverables":[{"name":"two words", "title":"t", "done_when":"d"}]}),
            "two words",
        ),
        (
            json!({"deliverables":[{"name":"x", "title":"", "done_when":"d"}]}),
            "title",
        ),
        (
            json!({"deliverables":[{"name":"x", "title":"t", "done_when":""}]}),
            "done_when",
        ),
        (
            json!({"deliverables":[{"name":"x", "title":"t", "done_when":"d"}, {"name":"x", "title":"u", "done_when":"d"}]}),
            "twice",
        ),
        (
            json!({"milestones":[{"name":"m", "title":"t", "contents":[]}]}),
            "contents",
        ),
        (
            json!({"milestones":[{"name":"m", "title":"t", "contents":[{"deliverable":"import"}, {"deliverable":"import"}]}]}),
            "twice",
        ),
        (milestone(json!([{"batch":"B9"}])), "B9"),
        (milestone(json!([{"wave":"w9"}])), "w9"),
        (milestone(json!([{"ticket":"EX-9"}])), "EX-9"),
        (
            json!({"targets":[{"name":"t", "title":"t", "on":{"milestone":"none"}, "by":"2027-01-01T00:00:00Z"}]}),
            "none",
        ),
        (json!({"remove":{"targets":["gone"]}}), "gone"),
        (json!({"remove":{"deliverables":["guide"]}}), "guide"),
        (json!({}), "already"),
        (
            json!({"milestones":[{"name":"m", "title":"t", "contents":[{"deliverable":"import", "part":"index"}]}]}),
            "import/index",
        ),
    ];
    for (document, named) in refused {
        let before = desk.plan.clone();
        let error = desk.give(&document).unwrap_err();
        assert!(error.message.contains(named), "{document}: {error}");
        assert_eq!(desk.plan, before);
    }
    assert!(desk.mark("import", Level::InPlace).is_err());
    let blank = desk.settled(|e| {
        Deliver::Mark {
            piece: "import".into(),
            level: Level::Agreed,
            evidence: Some(" ".into()),
            withdraw: false,
        }
        .apply(e)
    });
    assert!(blank.unwrap_err().message.contains("--evidence"));
    desk.end("EX-3");
    desk.plan.status_mut("EX-3").unwrap().lane = Some("tester".into());
    let error = desk.mark("guide", Level::Proven).unwrap_err();
    assert!(error.message.contains("someone else"), "{error}");
}

#[test]
#[trace("FR-097-AC-7")]
fn waits_that_lead_back_to_themselves_are_refused_by_every_command() {
    let mut desk = planned();
    let own = desk.need("EX-3", "guide", Level::InPlace).unwrap_err();
    assert!(own.message.contains("EX-3"), "{own}");
    // EX-3 may need the agreement that EX-4 brings on the thing it builds itself.
    desk.give(&json!({"delivers":[{"ticket":"EX-4", "deliverable":"guide", "level":"agreed"}]}))
        .unwrap();
    desk.need("EX-3", "guide", Level::Agreed).unwrap();

    // The milestone waits for EX-1 and opens B1; EX-1 then must not wait for a member of B1.
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([5]), None)
    });
    desk.done("batch create", |e| {
        e.batch_create("B2", &tickets([6]), None)
    });
    desk.give(&milestone(json!([{"batch":"B1"}]))).unwrap();
    let radius = |ticket: &str| RadiusEdit {
        depends_on: Some(vec![ticket.to_owned()]),
        ..RadiusEdit::default()
    };
    let before = desk.plan.clone();
    let error = desk
        .settled(|e| e.radius_set("EX-1", radius("EX-5")))
        .unwrap_err();
    assert!(
        error.message.contains("EX-1") && error.message.contains("EX-5"),
        "{error}"
    );
    assert_eq!(desk.plan, before);
    desk.settled(|e| e.radius_set("EX-1", radius("EX-6")))
        .unwrap();
    let error = desk
        .settled(|e| e.batch_waits_on("B2", &["B1".to_owned()]))
        .unwrap_err();
    assert!(error.message.contains("batch B2"), "{error}");
}

#[test]
#[trace("FR-097-AC-8", "FR-099-AC-5")]
fn a_cancelled_ticket_no_longer_delivers() {
    let mut desk = planned();
    desk.give(&milestone(json!([{"ticket":"EX-4"}]))).unwrap();
    desk.end("EX-1");
    desk.end("EX-2");
    desk.settled(|e| e.move_item("EX-3", "drop", None)).unwrap();
    assert!(desk.plan.status("EX-3").unwrap().ended);
    assert_eq!(desk.reached("guide"), None);
    let report = desk.report();
    assert!(!report.milestones[0].reached);
    let [gap] = report.gaps.as_slice() else {
        panic!("{:?}", report.gaps);
    };
    assert_eq!(gap.milestones, ["first"]);
    assert_eq!(
        gap.gap.cause,
        Cause::Cancelled {
            ticket: "EX-3".into()
        }
    );
    assert_eq!(desk.progress("EX-3"), Progress::Dropped);

    desk.give(&json!({
        "delivers":[{"ticket":"EX-5", "deliverable":"guide"}],
        "remove":{"delivers":[{"ticket":"EX-3", "deliverable":"guide"}]}
    }))
    .unwrap();
    desk.end("EX-5");
    assert_eq!(desk.reached("guide"), Some(Level::InPlace));
}

#[test]
#[trace("FR-097-AC-9", "FR-097-CON-1", "FR-099-AC-7")]
fn the_log_gives_the_records_of_an_earlier_cut() {
    use crate::factory::{
        fold::{FoldKind, Replay},
        view::{Section, SectionResult, derive},
    };
    let mut store = store();
    let rules = cancelling();
    write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.add(&tickets([1, 2]), REPO)
    })
    .unwrap();
    let bytes = serde_json::to_string(&stored(&mut store).1).unwrap();
    assert!(!bytes.contains("delivery"), "{bytes}");

    let dir = tempfile::tempdir().unwrap();
    let mut give = |name: &str, document: Value| {
        let file = dir.path().join(name);
        std::fs::write(&file, document.to_string()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
        write_plan(
            &mut store,
            &rules,
            &with_events("delivery apply", None),
            |e| {
                Deliver::Apply {
                    allow_incompatible_readers: true,
                    file: file.clone(),
                }
                .apply(e)
            },
        )
        .unwrap();
        plan_log(&mut store).last().unwrap().event_time.unwrap()
    };
    let first = give(
        "one",
        json!({
            "deliverables":[{"name":"a", "title":"First name", "done_when":"it is there"}],
            "delivers":[{"ticket":"EX-1", "deliverable":"a"}]
        }),
    );
    give(
        "two",
        json!({
            "deliverables":[{"name":"a", "title":"Second name", "done_when":"it is there"}],
            "needs":[{"ticket":"EX-2", "deliverable":"a", "why":why("a",Level::InPlace,"it uses it")}]
        }),
    );
    let (revision, plan) = stored(&mut store);
    let log = plan_log(&mut store);
    let fold_rules =
        FoldRules::new().with(FoldKind::Change, rules.of(Kind::Change).unwrap().clone());
    let view = |at, sections: &[Section]| {
        derive(
            &Replay {
                rules: &fold_rules,
                plan: &plan,
                program: PROGRAM,
                plan_revision: revision,
                runner: &Always(Verdict::Holds),
            },
            &log,
            Cut { at, known_at: None },
            sections,
        )
    };
    let read = |at| match view(at, &[Section::Delivery]).delivery {
        Some(SectionResult::Available { data, .. }) => data,
        other => panic!("{other:?}"),
    };
    let (then, now) = (read(Some(first)), read(None));
    assert_eq!(then.deliverables[0].title, "First name");
    assert_eq!(then.tickets.len(), 1);
    assert_eq!(now.deliverables[0].title, "Second name");
    assert_eq!(now.tickets.len(), 2);
    assert!(
        view(None, &[]).delivery.is_none(),
        "given only when asked for"
    );
    assert_eq!(plan_log(&mut store).len(), log.len());
}

#[test]
#[trace("FR-098-AC-1", "FR-098-AC-2")]
fn a_need_releases_as_soon_as_its_own_part_is_ready() {
    let mut desk = planned();
    desk.need("EX-4", "import/reader", Level::InPlace).unwrap();
    desk.need("EX-5", "import", Level::InPlace).unwrap();
    let offered = desk.queue(LANE);
    assert!(!offered.contains(&"EX-4".to_owned()) && !offered.contains(&"EX-5".to_owned()));
    let next = queue::next(&desk.plan, &desk.rules, LANE).unwrap();
    let gates = desk.gates();
    for ticket in ["EX-4", "EX-5"] {
        let withheld: Vec<_> = next
            .withheld
            .iter()
            .filter(|item| item.item == ticket)
            .map(|item| match &item.why {
                queue::Withhold::Evidence { hold } => hold.clone(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(withheld, gates[ticket]);
    }
    let Gate::DeliverableOpen { need } = &gates["EX-5"][0] else {
        panic!("{gates:?}");
    };
    assert_eq!(need.reason, "it reads the file");
    assert_eq!(need.tickets, tickets([1, 2]));

    desk.end("EX-1");
    let offered = desk.queue(LANE);
    assert!(
        offered.contains(&"EX-4".to_owned()),
        "the writer is still open"
    );
    assert!(!offered.contains(&"EX-5".to_owned()));
}

#[test]
#[trace("FR-098-AC-3", "FR-098-AC-4", "FR-098-AC-7")]
fn a_milestone_opens_a_batch_and_a_ticket_with_its_own_need_goes_ahead() {
    let mut desk = planned();
    desk.done("batch create", |e| {
        e.batch_create("A", &tickets([1, 2, 3]), None)
    });
    desk.done("batch create", |e| {
        e.batch_create("B", &tickets([4, 5]), None)
    });
    assert!(
        desk.queue(LANE).contains(&"B".to_owned()),
        "a later batch alone holds nothing"
    );
    desk.give(&milestone(json!([{"batch":"B"}]))).unwrap();
    desk.need("EX-4", "import/reader", Level::InPlace).unwrap();
    let levels = crate::plan::waves::waves(&desk.plan);
    assert_eq!(levels.waves[1].batches, ["B"]);
    assert_eq!(levels.waves[1].waits_on, ["A"]);
    assert!(!desk.queue(LANE).contains(&"B".to_owned()));

    desk.end("EX-1");
    let offered = desk.queue(LANE);
    assert!(offered.contains(&"EX-4".to_owned()), "{offered:?}");
    assert!(!offered.contains(&"EX-5".to_owned()) && !offered.contains(&"B".to_owned()));
    let gates = desk.gates();
    let Gate::MilestoneOpen { milestone } = &gates["EX-5"][0] else {
        panic!("{gates:?}");
    };
    assert_eq!(milestone.milestone, "first");
    assert_eq!(milestone.left.len(), 2);
    assert_eq!(milestone.tickets, tickets([2, 3]));

    desk.end("EX-2");
    desk.end("EX-3");
    assert!(desk.queue(LANE).contains(&"B".to_owned()));
}

#[test]
#[trace("FR-098-AC-5", "FR-098-AC-6", "FR-099-AC-4")]
fn only_a_recorded_link_opens_a_wave_and_it_may_cross_projects() {
    let mut desk = planned();
    let wave = |id: &str, order: u32, member: &str| json!({"id":id, "order":order, "name":id, "purpose":"work", "milestone":"external", "members":[member]});
    desk.plan.handoffs = serde_json::from_value(json!({
        "operation_model":true, "paths":[], "outputs":[], "uses":[], "observations":[],
        "waves":[wave("w1", 1, "EX-1"), wave("w2", 2, "EX-4"), wave("w3", 3, "EX-5")]
    }))
    .unwrap();
    desk.give(&json!({
        "milestones":[{
            "name":"first", "title":"First wave closed", "project":"Intake",
            "contents":[{"deliverable":"import"}], "opens":[{"wave":"w2"}, {"ticket":"EX-6"}]
        }],
        "targets":[
            {"name":"late", "title":"Trade fair", "on":{"milestone":"first"}, "by":"2020-01-01T00:00:00Z"},
            {"name":"book", "title":"Print date", "on":{"deliverable":"guide"}, "by":"2030-01-01T00:00:00Z"}
        ]
    }))
    .unwrap();
    let gates = desk.gates();
    assert!(gates.contains_key("EX-4") && gates.contains_key("EX-6"));
    assert!(!gates.contains_key("EX-5"), "no link opens the third wave");
    let report = report(&desk.plan, None, Some(START));
    let row = &report.milestones[0];
    assert_eq!(row.project.as_deref(), Some("Intake"));
    assert_eq!(row.holds, tickets([4, 6]));
    assert_eq!(
        serde_json::to_value(&row.held).unwrap(),
        json!([
            {"link":{"wave":"w2"}, "tickets":["EX-4"]},
            {"link":{"ticket":"EX-6"}, "tickets":["EX-6"]}
        ])
    );
    assert_eq!(row.targets, ["late"]);
    desk.give(&json!({"milestones":[{
        "name":"first", "title":"First wave closed", "contents":[{"deliverable":"import"}],
        "opens":[{"wave":"w2"}, {"ticket":"EX-4"}, {"ticket":"EX-6"}]
    }]}))
    .unwrap();
    desk.need("EX-6", "guide", Level::InPlace).unwrap();
    let held = |desk: &Desk| {
        let report = desk.report();
        let held = report.milestones[0].held.iter();
        let tickets = held.map(|row| row.tickets.clone()).collect::<Vec<_>>();
        (report.milestones[0].holds.clone(), tickets)
    };
    assert_eq!(
        held(&desk),
        (tickets([4]), vec![tickets([4]), tickets([4])]),
        "a ticket with its own need follows that"
    );
    desk.end("EX-1");
    desk.end("EX-2");
    assert_eq!(held(&desk), (Vec::new(), Vec::new()), "it is reached");
    let passed: Vec<_> = report
        .targets
        .iter()
        .map(|t| (t.name.as_str(), t.passed))
        .collect();
    assert_eq!(passed, [("book", Some(false)), ("late", Some(true))]);
}

#[test]
#[trace("FR-098-AC-3")]
fn a_milestone_follows_a_batch_that_is_split_or_merged() {
    let mut desk = planned();
    desk.done("batch create", |e| {
        e.batch_create("B", &tickets([4, 5]), None)
    });
    desk.done("batch create", |e| e.batch_create("C", &tickets([6]), None));
    desk.give(&milestone(json!([{"batch":"B"}]))).unwrap();
    desk.settled(|e| e.batch_split("B", "B2", &tickets([5])))
        .unwrap();
    assert!(desk.gates().contains_key("EX-5"));
    assert!(!desk.gates().contains_key("EX-6"));
    desk.settled(|e| e.batch_merge("C", "B2")).unwrap();
    let opens = &desk.plan.delivery.milestones[0].opens;
    assert_eq!(
        serde_json::to_value(opens).unwrap(),
        json!([{"batch":"B"}, {"batch":"C"}])
    );
}

#[test]
#[trace("FR-098-AC-9")]
fn work_that_releases_itself_inside_one_batch_is_offered_as_a_batch() {
    let mut desk = planned();
    desk.done("batch create", |e| {
        e.batch_create("A", &tickets([1, 4]), None)
    });
    desk.need("EX-4", "import/reader", Level::InPlace).unwrap();
    assert!(desk.queue(LANE).contains(&"A".to_owned()));
}

#[test]
#[trace("FR-098-AC-10")]
fn the_first_view_contract_gives_only_kinds_its_readers_know() {
    use crate::factory::{
        fold::Replay,
        view::{Section, SectionResult, derive},
    };
    let mut desk = planned();
    desk.give(&json!({"deliverables":[{"name":"price", "title":"Price list", "done_when":"it is signed"}]}))
        .unwrap();
    desk.need("EX-4", "import", Level::InPlace).unwrap();
    desk.need("EX-5", "price", Level::InPlace).unwrap();
    let view = derive(
        &Replay {
            rules: &FoldRules::new(),
            plan: &desk.plan,
            program: PROGRAM,
            plan_revision: 1,
            runner: &Always(Verdict::Holds),
        },
        &[],
        Cut::default(),
        &[Section::WhyNotMoving, Section::Timeline],
    );
    let whole = serde_json::to_string(&view).unwrap();
    assert!(!whole.contains("deliverable_open") && !whole.contains("milestone_open"));
    let Some(SectionResult::Available { data, .. }) = view.why_not_moving else {
        panic!("no holds");
    };
    let open: Vec<_> = data["EX-4"]
        .iter()
        .map(|hold| match hold {
            Gate::DependencyOpen { ticket, .. } => ticket.as_str(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(open, ["EX-1", "EX-2"]);
    let [Gate::ManualHold { wait }] = data["EX-5"].as_slice() else {
        panic!("{:?}", data["EX-5"]);
    };
    assert!(
        wait.reason.contains("no ticket delivers price"),
        "{}",
        wait.reason
    );
}

#[test]
#[trace("FR-099-AC-1", "FR-099-AC-2", "FR-099-AC-3", "FR-099-AC-6")]
fn the_report_says_what_is_left_before_a_release_and_why() {
    let mut desk = planned();
    let mut document = milestone(json!([]));
    document["milestones"][0]["release"] = json!({"version":"1.4", "ticket":"EX-6"});
    desk.give(&document).unwrap();
    desk.need("EX-3", "import/reader", Level::InPlace).unwrap();
    desk.done("radius set", |e| {
        e.radius_set(
            "EX-3",
            RadiusEdit {
                depends_on: Some(tickets([5])),
                ..RadiusEdit::default()
            },
        )
    });
    desk.end("EX-2");
    let about = |desk: &Desk, name: &str| {
        about(
            &desk.plan,
            desk.rules.of(Kind::Change).ok(),
            None,
            Some(name),
        )
    };
    let left = about(&desk, "1.4").unwrap();
    assert!(!left.releases[0].ready && !left.releases[0].shipped);
    assert_eq!(left.milestones[0].tickets, tickets([1, 3]));
    assert_eq!(left.without_reason, 1);
    let row = left
        .tickets
        .iter()
        .find(|row| row.ticket == "EX-3")
        .unwrap();
    assert_eq!(row.needs.len(), 2);
    assert_eq!(row.needs[0].reason.as_deref(), Some("it reads the file"));
    assert_eq!(
        (row.needs[1].on.as_str(), &row.needs[1].reason),
        ("EX-5", &None)
    );

    for name in ["first", "import", "ex-3", "EX-4"] {
        assert!(about(&desk, name).is_ok(), "{name}");
    }
    assert_eq!(
        about(&desk, "nothing").unwrap_err().code,
        PlanCode::UnknownItem
    );
    let text = crate::plan::delivery::text(&left);
    assert!(
        text.contains("release 1.4") && text.contains("no reason recorded"),
        "{text}"
    );
}

#[test]
#[trace("FR-097-AC-10", "FR-097-CON-2")]
fn a_plan_that_is_not_software_follows_the_same_rules() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("lifecycle.json"),
        json!({
            "format":"lifecycle/1", "id":"EXAMPLE-TASK", "title":"Task",
            "states":["Waiting", "Doing", "Finished"],
            "moves":[
                {"from":"Waiting", "to":"Doing", "operation":"take", "guard":null},
                {"from":"Doing", "to":"Finished", "operation":"complete", "guard":null}
            ]
        })
        .to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("pack.json"),
        json!({
            "format":"flow-rule-pack/2", "lifecycle":"EXAMPLE-TASK", "lifecycle_file":"lifecycle.json",
            "process":"EXAMPLE-OPENING", "domain":"example/site"
        })
        .to_string(),
    )
    .unwrap();
    let rules = Rules::load(
        &PackDirs {
            change_pack: Some(dir.path().into()),
            batch_pack: Some(packs().join("batch")),
            landing_pack: Some(packs().join("landing")),
            fsl: "fsl".into(),
        },
        Box::new(Always(Verdict::Holds)),
    )
    .unwrap()
    .with_observations(Box::new(Sources::at("aaa")));
    let mut desk = Desk::new(rules);
    desk.add(3);
    desk.give(&json!({
        "deliverables":[
            {"name":"lease", "title":"Lease signed", "done_when":"both parties have signed"},
            {"name":"room", "title":"Room fitted", "done_when":"the fire check has passed", "level":"proven"},
            {"name":"course", "title":"First course approved", "done_when":"the board has approved it"}
        ],
        "delivers":[
            {"ticket":"EX-1", "deliverable":"lease"},
            {"ticket":"EX-2", "deliverable":"room"},
            {"ticket":"EX-3", "deliverable":"course"}
        ],
        "needs":[{"ticket":"EX-2", "deliverable":"lease", "why":why("lease",Level::InPlace,"fitters need the keys")}],
        "milestones":[{"name":"opening", "title":"Opening day",
            "contents":[{"deliverable":"room"}, {"deliverable":"course"}]}],
        "targets":[{"name":"spring", "title":"Spring term", "on":{"milestone":"opening"}, "by":"2027-03-01T08:00:00Z"}]
    }))
    .unwrap();
    assert_eq!(desk.queue(LANE), tickets([1, 3]));
    desk.moves("EX-1", &["take", "complete"]);
    assert!(desk.queue(LANE).contains(&"EX-2".to_owned()));
    desk.moves("EX-2", &["take", "complete"]);
    desk.moves("EX-3", &["take", "complete"]);
    assert!(
        !desk.report().milestones[0].reached,
        "the room is not proven"
    );
    desk.mark("room", Level::Proven).unwrap();
    assert!(desk.report().milestones[0].reached);
}

#[test]
#[trace("FR-097-AC-8")]
fn a_cancelled_ticket_stays_cancelled_however_its_records_are_given() {
    let mut desk = planned();
    desk.need("EX-4", "guide", Level::InPlace).unwrap();
    desk.settled(|e| e.move_item("EX-3", "drop", None)).unwrap();
    // The same records again: the entry is as it was, and so is the hold.
    let again = json!({"delivers":[{"ticket":"EX-3", "deliverable":"guide"}]});
    assert!(desk.give(&again).unwrap_err().message.contains("already"));
    assert!(desk.gates().contains_key("EX-4"));
    // A ticket cancelled before it had any record.
    desk.settled(|e| e.move_item("EX-5", "drop", None)).unwrap();
    desk.give(&json!({"delivers":[{"ticket":"EX-5", "deliverable":"import", "part":"index"}]}))
        .unwrap();
    assert_eq!(desk.reached("import/index"), None);
    // One that only needs something, and one that was to carry a release out.
    desk.need("EX-6", "import", Level::InPlace).unwrap();
    let mut document = milestone(json!([]));
    document["milestones"][0]["release"] = json!({"version":"1.4", "ticket":"EX-6"});
    desk.give(&document).unwrap();
    desk.settled(|e| e.move_item("EX-6", "drop", None)).unwrap();
    assert_eq!(desk.progress("EX-6"), Progress::Dropped);
    assert!(!desk.report().releases[0].shipped);
    assert_eq!(desk.report().releases[0].progress, Some(Progress::Dropped));
    // Without the pack nobody can say whether a ticket that is over was done or cancelled.
    let none = PackDirs {
        change_pack: None,
        batch_pack: None,
        landing_pack: None,
        fsl: "fsl".into(),
    };
    desk.rules = Rules::load(&none, Box::new(Always(Verdict::Holds))).unwrap();
    assert!(
        desk.give(&json!({"delivers":[{"ticket":"EX-6", "deliverable":"guide"}]}))
            .is_err()
    );
}

#[test]
#[trace("FR-097-AC-3")]
fn agreement_or_proof_of_one_part_is_not_that_of_the_whole() {
    let mut desk = planned();
    desk.give(&json!({"delivers":[
        {"ticket":"EX-4", "deliverable":"import", "part":"reader", "level":"agreed"},
        {"ticket":"EX-5", "deliverable":"import", "part":"reader", "level":"proven"}
    ]}))
    .unwrap();
    desk.need("EX-6", "import", Level::Agreed).unwrap();
    desk.end("EX-4");
    assert_eq!(desk.reached("import/reader"), Some(Level::Agreed));
    assert_eq!(desk.reached("import"), None);
    assert!(desk.gates().contains_key("EX-6"));
    // The writer in place is agreed too, so then both parts are.
    desk.end("EX-2");
    assert_eq!(desk.reached("import"), Some(Level::Agreed));
    desk.end("EX-1");
    desk.end("EX-5");
    assert_eq!(desk.reached("import/reader"), Some(Level::Proven));
    assert_eq!(desk.reached("import"), Some(Level::InPlace));
    desk.mark("import/writer", Level::Proven).unwrap();
    assert_eq!(desk.reached("import"), Some(Level::Proven));
}

#[test]
#[trace("FR-098-AC-2")]
fn a_ticket_waits_for_the_agreement_on_its_own_work() {
    let mut desk = planned();
    desk.need("EX-3", "guide", Level::Agreed).unwrap();
    let gates = desk.gates();
    let Gate::DeliverableOpen { need } = &gates["EX-3"][0] else {
        panic!("{gates:?}");
    };
    assert!(need.tickets.is_empty());
    assert_eq!(need.missing[0].cause, Cause::MarkAwaited);
    assert!(!desk.queue(LANE).contains(&"EX-3".to_owned()));
    desk.mark("guide", Level::Agreed).unwrap();
    assert!(desk.queue(LANE).contains(&"EX-3".to_owned()));
}

#[test]
#[trace("FR-097-AC-4")]
fn new_open_work_on_one_part_leaves_the_proof_of_another() {
    let mut desk = planned();
    desk.end("EX-1");
    desk.end("EX-2");
    desk.mark("import", Level::Proven).unwrap();
    desk.give(&json!({"delivers":[{"ticket":"EX-4", "deliverable":"import", "part":"writer"}]}))
        .unwrap();
    assert_eq!(desk.reached("import/reader"), Some(Level::Proven));
    assert_eq!(desk.reached("import/writer"), None);
    desk.end("EX-4");
    assert_eq!(desk.reached("import"), Some(Level::InPlace));
}

#[test]
#[trace("FR-097-AC-7")]
fn work_that_is_over_and_withdrawn_evidence_make_no_chain() {
    let mut desk = planned();
    let depends = |ticket: &str| RadiusEdit {
        depends_on: Some(vec![ticket.to_owned()]),
        ..RadiusEdit::default()
    };
    // B1 holds EX-1, which is over, and waits on B0, whose member depended on EX-1.
    desk.done("batch create", |e| {
        e.batch_create("B1", &tickets([1, 2]), None)
    });
    desk.done("batch create", |e| {
        e.batch_create("B0", &tickets([4]), None)
    });
    desk.done("radius set", |e| e.radius_set("EX-4", depends("EX-1")));
    desk.end("EX-1");
    desk.done("waits on", |e| e.batch_waits_on("B1", &["B0".to_owned()]));
    desk.need("EX-5", "guide", Level::Proven).unwrap();

    // While the proof stands EX-3 may wait for EX-5. Taking the proof back is not refused.
    desk.done("radius set", |e| e.radius_set("EX-3", depends("EX-5")));
    desk.end("EX-3");
    desk.mark("guide", Level::Proven).unwrap();
    desk.plan.status_mut("EX-3").unwrap().ended = false;
    desk.settled(|e| {
        Deliver::Mark {
            piece: "guide".into(),
            level: Level::Proven,
            evidence: None,
            withdraw: true,
        }
        .apply(e)
    })
    .unwrap();
}

#[test]
#[trace("FR-097-AC-6")]
fn no_command_takes_away_what_the_records_name() {
    let mut desk = planned();
    let wave = json!({"id":"w2", "order":2, "name":"w2", "purpose":"work", "milestone":"external", "members":["EX-4"]});
    desk.plan.handoffs = serde_json::from_value(json!({
        "operation_model":true, "paths":[], "outputs":[], "uses":[], "observations":[],
        "waves":[wave]
    }))
    .unwrap();
    desk.give(&milestone(json!([{"wave":"w2"}]))).unwrap();
    let error = desk
        .settled(|e| {
            e.plan.handoffs.waves.clear();
            Ok(())
        })
        .unwrap_err();
    assert!(error.message.contains("w2"), "{error}");
}

#[test]
#[trace("FR-099-AC-2")]
fn only_started_work_is_blocked() {
    let mut desk = planned();
    desk.need("EX-3", "import", Level::InPlace).unwrap();
    // A cleared job waits for a lane, so it has not started.
    assert_eq!(desk.progress("EX-3"), Progress::Queued);
    desk.plan.status_mut("EX-3").unwrap().state = "Making".into();
    assert_eq!(desk.progress("EX-3"), Progress::Blocked);
    desk.end("EX-1");
    desk.end("EX-2");
    assert_eq!(desk.progress("EX-3"), Progress::Running);
    desk.done("batch create", |e| e.batch_create("B", &tickets([3]), None));
    let mut wait: Value = json!({"kind":null, "reason":"the customer decides", "on":null,
        "since_ms":START, "by":"tester", "resumes_to":""});
    desk.plan
        .batches
        .iter_mut()
        .for_each(|batch| batch.status.wait = Some(serde_json::from_value(wait.clone()).unwrap()));
    assert_eq!(desk.progress("EX-3"), Progress::Blocked, "its batch waits");
    // One that was put on hold before it started is still in the queue.
    desk.plan.batches.clear();
    wait["resumes_to"] = json!("Cleared");
    desk.plan.status_mut("EX-3").unwrap().wait = Some(serde_json::from_value(wait).unwrap());
    assert_eq!(desk.progress("EX-3"), Progress::Queued);
}

#[test]
#[trace("FR-099-AC-5")]
fn every_dropped_entry_is_a_gap() {
    let mut desk = planned();
    desk.give(&json!({"delivers":[{"ticket":"EX-4", "deliverable":"guide", "level":"agreed"}]}))
        .unwrap();
    desk.end("EX-3");
    desk.settled(|e| e.move_item("EX-4", "drop", None)).unwrap();
    let gaps = desk.report().gaps;
    assert!(
        gaps.iter().any(|row| row.gap.cause
            == Cause::Cancelled {
                ticket: "EX-4".into()
            }),
        "{gaps:?}"
    );
}

#[test]
#[trace("FR-098-AC-7")]
fn a_finished_member_puts_no_batch_in_a_later_wave() {
    let mut desk = planned();
    desk.done("batch create", |e| e.batch_create("A", &tickets([1]), None));
    desk.done("batch create", |e| {
        e.batch_create("N", &tickets([4, 6]), None)
    });
    desk.need("EX-4", "import/reader", Level::InPlace).unwrap();
    assert_eq!(crate::plan::waves::waves(&desk.plan).waves.len(), 2);
    desk.end("EX-4");
    assert_eq!(crate::plan::waves::waves(&desk.plan).waves.len(), 1);
}

#[test]
#[trace(
    "FR-097-AC-1",
    "FR-097-AC-6",
    "FR-097-AC-7",
    "FR-097-AC-8",
    "FR-097-AC-9",
    "FR-098-AC-3"
)]
fn the_command_line_settles_and_its_log_replays_every_record() {
    use crate::factory::{
        fold::{FoldKind, Replay},
        view::{Section, SectionResult, derive},
    };
    let mut store = store();
    let rules = cancelling();
    let mut run = |command: &str, change: &dyn Fn(&mut Editor<'_>) -> Result<(), PlanError>| {
        std::thread::sleep(std::time::Duration::from_millis(3));
        let result = write_plan(&mut store, &rules, &with_events(command, None), change);
        let log = plan_log(&mut store);
        (result.map(|_| ()), stored(&mut store), log)
    };
    let dir = tempfile::tempdir().unwrap();
    let file = |name: &str, document: Value| {
        let file = dir.path().join(name);
        std::fs::write(&file, document.to_string()).unwrap();
        file
    };
    run("add", &|e| e.add(&tickets(1..=5), REPO)).0.unwrap();
    run("batch create", &|e| {
        e.batch_create("B", &tickets([4, 5]), None)
    })
    .0
    .unwrap();
    let records = file(
        "one",
        json!({
            "deliverables":[{"name":"a", "title":"A", "done_when":"it is there"}],
            "delivers":[{"ticket":"EX-1", "deliverable":"a"}, {"ticket":"EX-2", "deliverable":"a"}],
            "milestones":[{"name":"m", "title":"M", "contents":[{"deliverable":"a"}], "opens":[{"batch":"B"}]}],
            "targets":[{"name":"t", "title":"T", "on":{"milestone":"m"}, "by":"2030-01-01T00:00:00Z"}]
        }),
    );
    run("delivery apply", &|e| {
        Deliver::Apply {
            allow_incompatible_readers: true,
            file: records.clone(),
        }
        .apply(e)
    })
    .0
    .unwrap();
    let (marked, _, log) = run("delivery mark", &|e| {
        Deliver::Mark {
            piece: "a".into(),
            level: Level::Agreed,
            evidence: Some("minutes".into()),
            withdraw: false,
        }
        .apply(e)
    });
    marked.unwrap();
    let first = log.last().unwrap().event_time.unwrap();

    // Refused through the command itself, with plan and log as they were.
    let before = run("noop", &|_| Err(PlanError::refused("no"))).1;
    let depends = || RadiusEdit {
        depends_on: Some(tickets([4])),
        ..RadiusEdit::default()
    };
    let (refused, after, same) = run("radius set", &|e| e.radius_set("EX-1", depends()));
    assert!(refused.unwrap_err().message.contains("wait on itself"));
    assert_eq!((after.0, same.len()), (before.0, log.len()));

    run("batch split", &|e| e.batch_split("B", "B2", &tickets([5])))
        .0
        .unwrap();
    run("move", &|e| e.move_item("EX-2", "drop", None))
        .0
        .unwrap();
    let removal = file("two", json!({"remove":{"targets":["t"]}}));
    let (removed, (revision, plan), log) = run("delivery apply", &|e| {
        Deliver::Apply {
            allow_incompatible_readers: true,
            file: removal.clone(),
        }
        .apply(e)
    });
    removed.unwrap();
    assert_eq!(plan.delivery.milestones[0].opens.len(), 2);
    assert!(
        plan.delivery
            .delivers
            .iter()
            .any(|d| d.ticket == "EX-2" && d.dropped)
    );

    let fold_rules =
        FoldRules::new().with(FoldKind::Change, rules.of(Kind::Change).unwrap().clone());
    let read = |at| {
        let view = derive(
            &Replay {
                rules: &fold_rules,
                plan: &plan,
                program: PROGRAM,
                plan_revision: revision,
                runner: &Always(Verdict::Holds),
            },
            &log,
            Cut { at, known_at: None },
            &[Section::Delivery],
        );
        match view.delivery {
            Some(SectionResult::Available { data, .. }) => data,
            other => panic!("{other:?}"),
        }
    };
    let (then, now) = (read(Some(first)), read(None));
    assert_eq!((then.targets.len(), now.targets.len()), (1, 0));
    assert_eq!(
        (
            then.milestones[0].opens.len(),
            now.milestones[0].opens.len()
        ),
        (1, 2)
    );
    assert_eq!(then.deliverables[0].reached, Some(Level::Agreed));
    assert!(then.gaps.is_empty() && now.gaps.len() == 1);
}

#[test]
#[trace("FR-097-AC-9")]
fn an_event_of_a_host_whose_clock_is_behind_follows_the_one_before() {
    let mut store = store();
    let rules = cancelling();
    let dir = tempfile::tempdir().unwrap();
    write_plan(&mut store, &rules, &with_events("add", None), |e| {
        e.plan.handoffs.operation_model = true;
        e.add(&tickets([1]), REPO)
    })
    .unwrap();
    for (title, behind) in [("One", 0), ("Two", 60_000)] {
        let file = dir.path().join("records.json");
        let document =
            json!({"deliverables":[{"name":"a", "title":title, "done_when":"it is there"}]});
        std::fs::write(&file, document.to_string()).unwrap();
        write_plan(
            &mut store,
            &rules,
            &with_events("delivery apply", None),
            |e| {
                e.delay_clock(behind);
                Deliver::Apply {
                    allow_incompatible_readers: true,
                    file: file.clone(),
                }
                .apply(e)
            },
        )
        .unwrap();
    }
    let times: Vec<_> = plan_log(&mut store)
        .iter()
        .filter(|event| format!("{event:?}").contains("it is there"))
        .map(|event| event.event_time.unwrap().millis())
        .collect();
    assert_eq!(times.len(), 2);
    assert!(times[0] < times[1], "{times:?}");
}

#[test]
#[trace("FR-097-AC-8")]
fn a_pack_that_cannot_tell_cancelled_from_done_records_no_delivery() {
    let mut desk = planned();
    let entry = json!({"delivers":[{"ticket":"EX-4", "deliverable":"guide"}]});
    desk.rules = rules();
    let error = desk.give(&entry).unwrap_err();
    assert!(error.message.contains("cancels"), "{error}");

    // A ticket that ended under another lifecycle keeps what was known of it.
    desk.rules = cancelling();
    desk.give(&entry).unwrap();
    desk.settled(|e| e.move_item("EX-4", "drop", None)).unwrap();
    // A host that still has the older pack changes nothing of that, and ends no such ticket.
    desk.rules = rules();
    desk.need("EX-6", "import", Level::InPlace).unwrap();
    assert!(
        desk.plan
            .delivery
            .delivers
            .iter()
            .any(|d| d.ticket == "EX-4" && d.dropped)
    );
    let error = desk
        .settled(|e| e.move_item("EX-3", "drop", None))
        .unwrap_err();
    assert!(error.message.contains("cancels"), "{error}");
    desk.rules = cancelling();
    desk.end("EX-5");
    for ticket in ["EX-4", "EX-5"] {
        desk.plan.status_mut(ticket).unwrap().lifecycle = "EARLIER".into();
    }
    desk.need("EX-6", "guide", Level::InPlace).unwrap();
    assert!(
        desk.plan
            .delivery
            .delivers
            .iter()
            .any(|d| d.ticket == "EX-4" && d.dropped)
    );
    let error = desk
        .give(&json!({"delivers":[{"ticket":"EX-5", "deliverable":"guide"}]}))
        .unwrap_err();
    assert!(error.message.contains("EX-5"), "{error}");
}

#[test]
#[trace("FR-097-AC-7")]
fn an_output_that_comes_before_its_ticket_ends_makes_no_chain() {
    let mut desk = planned();
    let step = |change: &str, from: &str, operation: &str, to: &str| json!({"change":change, "from":from, "operation":operation, "to":to});
    let output = |provider: &str, produced_at: Value| {
        json!({"revision":1, "output":{
            "id":{"provider":provider, "output":"o"}, "produced_at":produced_at,
            "owner":"host:demo:owner", "issuer":"host:demo:owner",
            "scope":{"kind":"agreed_interface", "contract":"c"}
        }})
    };
    let (begin, present) = (
        step("EX-1", "Taken", "begin", "Making"),
        step("EX-1", "Making", "present", "Checking"),
    );
    let finish = step("EX-4", "Checking", "finish", "Done");
    desk.plan.handoffs = serde_json::from_value(json!({
        "paths":[
            {"change":"EX-1", "operations":[begin, present]},
            {"change":"EX-4", "operations":[finish]}
        ],
        "outputs":[output("EX-1", begin), output("EX-4", finish)],
        "uses":[{"input":{"provider":"EX-4", "output":"o"}, "operation":present}],
        "observations":[]
    }))
    .unwrap();
    // EX-1 brings its output early, EX-4 needs it, and EX-1 then waits for what EX-4 makes.
    desk.give(&json!({
        "delivers":[{"ticket":"EX-1", "deliverable":"import", "part":"reader",
            "output":{"provider":"EX-1", "output":"o"}}],
        "needs":[{"ticket":"EX-4", "deliverable":"import", "part":"reader", "why":why("import/reader",Level::InPlace,"it reads the file")}]
    }))
    .unwrap();
    // Without the output EX-4 waits for the end of EX-1, and that is a chain.
    let error = desk
        .give(&json!({"delivers":[{"ticket":"EX-1", "deliverable":"import", "part":"reader"}]}))
        .unwrap_err();
    assert!(error.message.contains("wait on itself"), "{error}");
}

#[test]
#[trace("FR-097-AC-4")]
fn a_proof_counts_when_the_work_was_finished_on_a_faster_clock() {
    let mut desk = planned();
    desk.end("EX-3");
    desk.plan.status_mut("EX-3").unwrap().since_ms += 60_000;
    desk.mark("guide", Level::Proven).unwrap();
    assert_eq!(desk.reached("guide"), Some(Level::Proven));
}

#[test]
#[trace("FR-097-AC-8")]
fn cancelled_contribution_holds_other_levels_until_removed() {
    let mut desk = planned();
    let entry = json!({"ticket":"EX-4", "deliverable":"guide", "level":"agreed"});
    desk.give(&json!({"delivers":[entry]})).unwrap();
    desk.need("EX-5", "guide", Level::InPlace).unwrap();
    desk.end("EX-3");
    desk.settled(|e| e.move_item("EX-4", "drop", None)).unwrap();
    assert_eq!(desk.reached("guide"), None);
    assert!(desk.gates().contains_key("EX-5"));
    let report = desk.report();
    let guide = report
        .deliverables
        .iter()
        .find(|row| row.name == "guide")
        .unwrap();
    assert!(guide.missing.iter().any(|gap| gap.cause
        == Cause::Cancelled {
            ticket: "EX-4".into()
        }));
    desk.give(&json!({"remove":{"delivers":[entry]}})).unwrap();
    assert_eq!(desk.reached("guide"), Some(Level::InPlace));
    assert!(!desk.gates().contains_key("EX-5"));
}

#[test]
#[trace("FR-097-AC-8")]
fn an_existing_record_cannot_qualify_an_ambiguous_terminal_outcome() {
    let mut desk = planned();
    desk.end("EX-3");
    desk.plan.status_mut("EX-3").unwrap().lifecycle = "EARLIER".into();
    let before = desk.plan.clone();
    let error = desk
        .give(&json!({"delivers":[{"ticket":"EX-3", "deliverable":"import"}]}))
        .unwrap_err();
    assert!(error.message.contains("EX-3"));
    assert_eq!(desk.plan, before);
}

#[test]
#[trace("FR-097-AC-8", "FR-098-AC-8")]
fn a_terminal_bit_without_known_disposition_cannot_release_delivery() {
    let mut desk = planned();
    desk.need("EX-4", "guide", Level::InPlace).unwrap();
    desk.end("EX-3");
    let unqualified = report(&desk.plan, None, None);
    let guide = unqualified
        .deliverables
        .iter()
        .find(|row| row.name == "guide")
        .unwrap();
    assert!(!guide.done);
    assert!(
        matches!(guide.missing.first().map(|gap| &gap.cause), Some(Cause::OutcomeUnknown { ticket }) if ticket=="EX-3")
    );
    assert!(!desk.gates().contains_key("EX-4"));
    desk.plan.status_mut("EX-3").unwrap().state = "unrecognised".into();
    assert!(desk.gates().contains_key("EX-4"));
    assert!(queue::next(&desk.plan, &desk.rules, LANE).is_err());
}

#[test]
#[trace("FR-097-AC-11", "FR-097-CON-1", "FR-098-AC-8")]
fn legacy_reason_remains_readable_but_never_releases_a_need() {
    let mut desk = planned();
    desk.end("EX-3");
    let legacy = json!({"ticket":"EX-4", "deliverable":"guide", "reason":"approved"});
    assert!(desk.give(&json!({"needs":[legacy]})).is_err());
    desk.plan.delivery.needs = serde_json::from_value(json!([legacy])).unwrap();
    assert_eq!(
        serde_json::to_value(&desk.plan.delivery.needs[0]).unwrap(),
        legacy
    );
    assert!(desk.gates().contains_key("EX-4"));
    assert!(!desk.queue(LANE).contains(&"EX-4".to_owned()));
    desk.need("EX-4", "guide", Level::InPlace).unwrap();
    assert!(!desk.gates().contains_key("EX-4"));
    assert!(desk.queue(LANE).contains(&"EX-4".to_owned()));
}

#[test]
#[trace("FR-097-AC-11", "FR-097-AC-13")]
fn reason_definition_and_subject_are_pinned_and_replayed() {
    let mut desk = planned();
    let mut reason = why("guide", Level::InPlace, "diagnostic only");
    reason["kind"] = json!("handbook");
    let need = json!({"ticket":"EX-4", "deliverable":"guide", "why":reason});
    assert!(desk.give(&json!({"needs":[need]})).is_err());
    let definition = json!({"id":"handbook","revision":1,"subject_schema":"deliverable","subject_revision":1,"producer_required":false,"evidence_owner":"M04","evaluator":"FR-097","evaluator_revision":1});
    let events = desk
        .give(&json!({"reason_kinds":[definition],"needs":[need]}))
        .unwrap();
    assert_eq!(events.len(), 2);
    let before = desk.plan.clone();
    for (path, value) in [
        ("/why/kind_revision", json!(2)),
        ("/why/subject/deliverable", json!("import")),
        ("/why/subject/level", json!("proven")),
    ] {
        let mut changed = need.clone();
        *changed.pointer_mut(path).unwrap() = value;
        assert!(desk.give(&json!({"needs":[changed]})).is_err());
        assert_eq!(desk.plan, before);
    }
    desk.end("EX-3");
    assert!(!desk.gates().contains_key("EX-4"));
    desk.plan.delivery.reason_kinds.clear();
    assert!(desk.gates().contains_key("EX-4"));
}

#[test]
#[trace("FR-097-AC-8")]
fn conflicting_current_terminal_operation_holds_the_contribution() {
    let mut desk = planned();
    desk.end("EX-3");
    assert_eq!(desk.reached("guide"), Some(Level::InPlace));
    let time = desk.plan.status("EX-3").unwrap().since_ms;
    let mut move_record = desk
        .plan
        .history
        .iter()
        .find(|event| event.item == "EX-3" && event.operation.is_some())
        .unwrap()
        .clone();
    move_record.operation = Some("drop".into());
    move_record.at_ms = time;
    move_record.to = Some("Done".into());
    desk.plan.history.push(move_record);
    assert_eq!(desk.reached("guide"), None);
}

#[test]
#[trace("FR-097-AC-11", "FR-097-AC-13", "FR-098-AC-8")]
fn typed_external_edges_hold_controller_assignment_and_queue_until_owner_readback() {
    let mut desk = planned();
    let edge = json!({"id":"approval","waiting_task":{"kind":"change","id":"EX-4","revision":2},
        "producing_task":{"kind":"change","id":"EX-3","revision":3},
        "source":{"type":"tracker","reference":"relation-1"},
        "why":{"kind":"decision","kind_revision":1,"subject":{"decision":"design","disposition":"approved"}}});
    let before = desk.plan.clone();
    let events = desk.give(&json!({"dependency_edges":[edge]})).unwrap();
    assert_eq!(events.len(), 1);
    for (path, replacement) in [
        ("/waiting_task/revision", json!(0)),
        ("/producing_task/id", json!("EX-4")),
        ("/producing_task/id", json!("EX-99")),
        ("/why/kind", json!("unknown")),
        ("/source/reference", json!("")),
    ] {
        let mut change = edge.clone();
        *change.pointer_mut(path).unwrap() = replacement;
        assert!(desk.give(&json!({"dependency_edges":[change]})).is_err());
    }
    let mut cycle = edge.clone();
    cycle["id"] = json!("reverse");
    cycle["waiting_task"] = edge["producing_task"].clone();
    cycle["producing_task"] = edge["waiting_task"].clone();
    assert!(desk.give(&json!({"dependency_edges":[cycle]})).is_err());
    desk.end("EX-3");
    assert!(desk.gates().contains_key("EX-4"));
    assert!(!desk.queue(LANE).contains(&"EX-4".into()));
    assert!(
        desk.try_as("assign", |e| e.assign("EX-4", Some(LANE)))
            .is_err()
    );
    let mut e = Editor::new(
        desk.plan.clone(),
        &desk.rules,
        "controller",
        "test",
        desk.now_ms,
    );
    e.controller().unwrap();
    assert!(e.skipped.iter().any(|s| s.item == "EX-4"
        && s.operation == "readiness"
        && s.reason.contains("original cause")));
    let removed = desk
        .give(&json!({"remove":{"dependency_edges":["approval"]}}))
        .unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(desk.plan.delivery, before.delivery);
    assert!(!desk.gates().contains_key("EX-4"));
}

#[test]
#[trace("FR-098-AC-1")]
fn assignment_checks_delivery_holds_without_named_handoffs() {
    let mut desk = planned();
    desk.need("EX-4", "guide", Level::InPlace).unwrap();
    assert!(
        desk.try_as("assign", |e| e.assign("EX-4", Some(LANE)))
            .is_err()
    );
    desk.end("EX-3");
    desk.try_as("assign", |e| e.assign("EX-4", Some(LANE)))
        .unwrap();
}

#[test]
#[trace("FR-097-CON-1", "FR-097-AC-13")]
fn dependency_edges_require_reader_confirmation_and_omit_empty_sets() {
    let mut desk = planned();
    let document = serde_json::to_value(&desk.plan).unwrap();
    assert!(document["delivery"].get("dependency_edges").is_none());
    assert!(
        crate::program_review::PROGRAM_READER_CAPABILITIES.contains(&"delivery.dependency-edges")
    );
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("typed.json");
    let edge = json!({"id":"approval","waiting_task":{"kind":"change","id":"EX-4","revision":2},
        "source":{"type":"plan"},"why":{"kind":"decision","kind_revision":1,"subject":{"decision":"d","disposition":"approved"}}});
    std::fs::write(&file, json!({"dependency_edges":[edge]}).to_string()).unwrap();
    let refused = desk
        .settled(|editor| {
            Deliver::Apply {
                file,
                allow_incompatible_readers: false,
            }
            .apply(editor)
        })
        .unwrap_err();
    assert!(refused.message.contains("delivery.dependency-edges"));
    assert_eq!(serde_json::to_value(&desk.plan).unwrap(), document);
}

#[test]
#[trace("FR-097-AC-1", "FR-097-AC-9", "FR-097-AC-13")]
fn ticket_delivery_declares_empty_sets_and_replays_one_ticket_atomically() {
    let mut desk = planned();
    let old = desk.plan.clone();
    let mut declarations = tickets(1..=6).into_iter().map(|ticket| {
        let rows:Vec<_> = desk.plan.delivery.delivers.iter().filter(|r|r.ticket==ticket)
            .map(|r|json!({"ticket":ticket,"deliverable":r.deliverable,"part":r.part,"level":r.level})).collect();
        json!({"ticket":ticket,"delivers":rows,"needs":[]})
    }).collect::<Vec<_>>();
    assert!(
        desk.give(&json!({"ticket_delivery": &declarations[..5]}))
            .is_err()
    );
    declarations[5].as_object_mut().unwrap().remove("needs");
    assert!(
        desk.give(&json!({"ticket_delivery": declarations}))
            .is_err()
    );
    declarations[5]["needs"] = json!([]);
    assert_eq!(desk.plan.delivery, old.delivery);
    let events = desk.give(&json!({"ticket_delivery":declarations})).unwrap();
    assert_eq!(events.len(), 6);
    assert!(crate::plan::delivery::anchored(&desk.plan));
    let mut replay = old;
    for event in &events {
        crate::plan::handoff::apply_activity(&mut replay, event, true);
    }
    assert_eq!(replay.delivery, desk.plan.delivery);
    assert!(
        desk.give(&json!({"remove":{"ticket_delivery":["EX-6"]}}))
            .is_err()
    );
    assert!(
        desk.give(&json!({"remove":{"delivers":[{"ticket":"EX-3","deliverable":"guide"}]}}))
            .is_err()
    );
    let edit = desk
        .settled(|e| {
            Deliver::Deliver {
                ticket: "EX-3".into(),
                piece: "guide".into(),
                level: Level::default(),
                output: None,
                remove: true,
            }
            .apply(e)
        })
        .unwrap();
    assert_eq!(edit.len(), 1);
    assert!(desk.plan.delivery.ticket_delivery[2].delivers.is_empty());
    let mut reverse = desk.plan.clone();
    crate::plan::handoff::apply_activity(&mut reverse, &edit[0], false);
    assert_eq!(reverse.delivery, replay.delivery);
    desk.plan.delivery.ticket_delivery.pop();
    assert!(!desk.queue(LANE).contains(&"EX-6".into()));
}

#[test]
#[trace("FR-097-AC-11")]
fn controller_checks_local_declarations_before_requesting_e325() {
    let mut desk = Desk::with_jobs(1);
    desk.rules = cancelling();
    desk.give(
        &json!({"ticket_delivery":[{"ticket":"EX-1","delivers":[],"needs":[]}],
        "deliverables":[{"name":"guide","title":"Guide","done_when":"published"}]}),
    )
    .unwrap();
    let reason = |desk: &Desk| {
        let mut editor = Editor::new(
            desk.plan.clone(),
            &desk.rules,
            "controller",
            "fixture",
            desk.now_ms,
        );
        editor.controller().unwrap();
        editor
            .skipped
            .iter()
            .find(|s| s.operation == "commit_governing_plan")
            .unwrap()
            .reason
            .clone()
    };
    assert!(reason(&desk).contains("owners"));
    desk.plan.delivery.deliverables[0].owner = Some("team".into());
    assert!(reason(&desk).contains("planning-controller"));
}

#[test]
#[trace("FR-097-AC-8")]
fn controller_keeps_terminal_projection_separate_from_original_satisfaction() {
    let mut desk = Desk::with_jobs(2);
    desk.rules = cancelling();
    let held = |desk: &Desk| {
        let mut editor = Editor::new(
            desk.plan.clone(),
            &desk.rules,
            "controller",
            "fixture",
            desk.now_ms,
        );
        editor.controller().unwrap();
        let result = editor
            .skipped
            .iter()
            .find(|s| s.operation == "commit_satisfaction")
            .map(|s| s.reason.clone());
        assert!(
            editor
                .events()
                .iter()
                .all(|e| e.operation.as_deref() != Some("commit_satisfaction"))
        );
        result
    };
    desk.end("EX-1");
    assert_eq!(held(&desk), None);
    desk.give(&json!({"ticket_delivery":[
        {"ticket":"EX-1","delivers":[],"needs":[]},
        {"ticket":"EX-2","delivers":[],"needs":[]}
    ]}))
    .unwrap();
    assert_eq!(held(&desk), None);
    desk.end("EX-2");
    let reason = held(&desk).unwrap();
    assert!(reason.contains("E029") && reason.contains("M06") && reason.contains("E326"));
    assert_eq!(held(&desk), Some(reason));
    desk.plan.delivery.ticket_delivery.pop();
    assert!(held(&desk).unwrap().contains("declarations"));
    desk.plan.delivery.ticket_delivery.clear();
    assert_eq!(held(&desk), None);
}
