// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::io::Cursor;

use clap::Parser;
use ix_trace_rs::trace;
use serde_json::json;

use super::*;
use crate::MarkerComment;
use crate::flow::evaluate::Subject;
use crate::flow::observe::{Evidence, PullRequestRead, Read as SourceRead, observe};
use crate::flow::pack::{FactValue, Pack};
use crate::review::tests::{pack_dir, recorded, recorded_review};

fn head(c: char) -> String {
    c.to_string().repeat(40)
}

fn merge_line(at: char) -> String {
    format!(
        "gh pr merge 42 -R example-org/example-repo --squash --admin --match-head-commit {}",
        head(at)
    )
}

fn pull_request() -> ChangePullRequest {
    ChangePullRequest {
        repository: "example-org/example-repo".into(),
        number: 42,
        url: "https://github.com/example-org/example-repo/pull/42".into(),
        title: "a change".into(),
        head_ref: "dev/x".into(),
        head: head('a'),
        head_repository: None,
        draft: false,
        conflicting: Some(false),
        created_at: 0,
        merged_at: Some(1),
        draft_change: None,
    }
}

/// Sources with canned answers.
struct Canned {
    pull_request: Result<(), String>,
    records: Result<Vec<Vec<MarkerComment>>, String>,
    delay: Duration,
}

impl Canned {
    fn holding(tickets: Vec<Vec<MarkerComment>>) -> Self {
        Self {
            pull_request: Ok(()),
            records: Ok(tickets),
            delay: Duration::ZERO,
        }
    }
}

fn by_ticket(tickets: &[Vec<MarkerComment>]) -> BTreeMap<String, Records> {
    tickets
        .iter()
        .enumerate()
        .map(|(at, comments)| (format!("ticket-{at}"), record::read(comments)))
        .collect()
}

impl Reads for Canned {
    fn pull_request(&self, repository: &str, number: u64) -> Result<ChangePullRequest, String> {
        assert_eq!((repository, number), ("example-org/example-repo", 42));
        self.pull_request.clone().map(|()| pull_request())
    }

    fn records(&self, _: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String> {
        std::thread::sleep(self.delay);
        self.records.clone().map(|tickets| by_ticket(&tickets))
    }
}

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    gate: GateArgs,
}

fn args(more: &[&str]) -> GateArgs {
    let base = ["gate", "--mode", "enforce"];
    Cli::try_parse_from(base.iter().chain(more)).unwrap().gate
}

fn gate(args: &GateArgs, input: &str, reads: Canned) -> (u8, Vec<String>) {
    let mut err = Vec::new();
    let code = run_with(
        args,
        Cursor::new(input.to_owned().into_bytes()),
        move || Box::new(reads),
        &mut err,
    );
    let text = String::from_utf8(err).unwrap();
    (code, text.lines().map(str::to_owned).collect())
}

/// The gate on one command line with the example pack.
fn on_line(line: &str, reads: Canned) -> (u8, Vec<String>) {
    gate(&args(&["--pack", pack_dir(), "--command", line]), "", reads)
}

fn reviewed_by(methods: &[(&str, char)]) -> Canned {
    Canned::holding(vec![recorded(methods)])
}

fn event(tool: &str, input: &serde_json::Value) -> String {
    json!({
        "hook_event_name": "PreToolUse",
        "session_id": "s",
        "cwd": "/",
        "tool_name": tool,
        "tool_input": input,
    })
    .to_string()
}

/// Runs the gate where any source, the pack included, would be noticed.
fn untouched(more: &[&str], input: &str) -> (u8, String) {
    let mut err = Vec::new();
    let mut given = vec!["--pack", "/nonexistent/pack", "--mode", "neither"];
    given.extend(more);
    let args = Cli::try_parse_from(std::iter::once("gate").chain(given))
        .unwrap()
        .gate;
    let (sender, receiver) = mpsc::channel();
    let code = run_with(
        &args,
        Cursor::new(input.to_owned().into_bytes()),
        move || {
            sender.send(()).unwrap();
            Box::new(reviewed_by(&[]))
        },
        &mut err,
    );
    assert!(receiver.try_recv().is_err(), "a source was opened");
    (code, String::from_utf8(err).unwrap())
}

#[test]
#[trace("FR-072-AC-1")]
fn a_command_that_merges_nothing_is_allowed_without_reading_anything() {
    let mentions = format!("git commit -m '{}'", merge_line('a'));
    let document = format!("cat > notes.md <<'EOF'\n{}\nEOF", merge_line('a'));
    for line in [
        "cargo test",
        "gh pr view 42 -R example-org/example-repo",
        "gh pr merge --help",
        "gh pr merge 42 --disable-auto",
        &mentions,
        &document,
    ] {
        assert_eq!(
            untouched(&["--command", line], ""),
            (0, String::new()),
            "{line}"
        );
        let event = event("Bash", &json!({ "command": line }));
        assert_eq!(untouched(&[], &event), (0, String::new()), "{line}");
    }
    // Another tool has no command line.
    let other = event("Write", &json!({ "content": merge_line('a') }));
    assert_eq!(untouched(&[], &other), (0, String::new()));
}

fn only(line: &str) -> Merge {
    match merges(line).unwrap().as_slice() {
        [Ok(merge)] => merge.clone(),
        other => panic!("{line}: {other:?}"),
    }
}

#[test]
#[trace("FR-072-AC-2")]
fn a_merge_is_found_in_every_place_and_spelling() {
    let sha = head('a');
    let merge = Merge {
        repository: "example-org/example-repo".into(),
        number: 42,
        head: sha.clone(),
    };
    let plain = merge_line('a');
    for line in [
        plain.clone(),
        format!("cd /x && {plain} 2>&1 | tail -3"),
        format!("if ! ({plain}); then exit 1; fi"),
        format!("out=$({plain})"),
        format!("echo \"$({plain})\""),
        format!("GH_TOKEN=x timeout 60 /usr/bin/{plain}"),
        format!("bash -lc '{plain}'"),
        format!("ssh host \"{plain}\""),
        format!("bash <<'E'\n{plain}\nE"),
        format!("git commit -m \"$(cat <<'E'\nnot a (merge\nE\n)\" && {plain}"),
        format!("gh -R example-org/example-repo pr merge 42 --match-head-commit={sha}"),
        format!("gh pr -R=example-org/example-repo merge -sd \\\n  --match-head-commit '{sha}' 42"),
        format!(
            "gh pr merge '#42' -Rexample-org/example-repo -b \"$BODY\" --match-head-commit {sha}"
        ),
        format!(
            "gh pr merge 42 --repo github.com/example-org/example-repo -t 7 --match-head-commit {sha}"
        ),
        format!(
            "gh pr merge https://github.com/example-org/example-repo/pull/42 --match-head-commit {sha}"
        ),
    ] {
        assert_eq!(only(&line), merge, "{line}");
    }
    let two = format!("{plain}; {}", plain.replace("42", "43"));
    assert_eq!(merges(&two).unwrap().len(), 2);
}

#[test]
#[trace("FR-072-AC-3")]
fn a_merge_that_does_not_name_its_pull_request_or_head_is_refused_unread() {
    let sha = head('a');
    let repo = "-R example-org/example-repo";
    for (line, reason) in [
        (
            format!("gh pr merge 42 {repo} --squash"),
            "the head is not given",
        ),
        (
            format!("gh pr merge 42 {repo} --match-head-commit abc123"),
            "abc123 is not a full",
        ),
        (
            format!("gh pr merge 42 {repo} --match-head-commit \"$HEAD\""),
            "the head comes from a shell expression",
        ),
        (
            format!("gh pr merge 42 {repo} --match-head-commit"),
            "--match-head-commit has no value",
        ),
        (
            format!("gh pr merge 42 --match-head-commit {sha}"),
            "the repository is not given",
        ),
        (
            format!("gh pr merge {repo} --match-head-commit {sha}"),
            "the pull request is not given",
        ),
        (
            format!("gh pr merge my-branch {repo} --match-head-commit {sha}"),
            "my-branch is not a pull request number",
        ),
        (
            format!("for n in 1 2; do gh pr merge $n {repo} --match-head-commit {sha}; done"),
            "the pull request comes from a shell expression",
        ),
        (
            format!("gh pr merge 42 {repo} --match-head-commit {sha} --force"),
            "has no flag --force",
        ),
        (
            format!("gh pr merge 42 {repo} --match-head-commit {sha} -m 'open"),
            "cannot be read: a ' is missing",
        ),
    ] {
        let (sender, receiver) = mpsc::channel::<()>();
        let mut err = Vec::new();
        let code = run_with(
            &args(&["--pack", pack_dir(), "--command", &line]),
            std::io::empty(),
            move || {
                sender.send(()).unwrap();
                Box::new(reviewed_by(&[]))
            },
            &mut err,
        );
        let text = String::from_utf8(err).unwrap();
        assert_eq!(code, 2, "{line}: {text}");
        assert!(text.contains(reason), "{line}: {text}");
        assert!(receiver.try_recv().is_err(), "{line}: a source was opened");
    }
}

#[test]
#[trace("FR-072-AC-4")]
fn a_merge_needs_every_required_method_recorded_for_its_head() {
    let line = merge_line('a');
    let both = || reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]);
    assert_eq!(on_line(&line, both()), (0, Vec::new()));
    let hook = event("Bash", &json!({ "command": line }));
    assert_eq!(
        gate(&args(&["--pack", pack_dir()]), &hook, both()),
        (0, Vec::new())
    );

    let name = "example-org/example-repo#42";
    assert_eq!(
        on_line(&line, reviewed_by(&[("code-review", 'a')])),
        (
            2,
            vec![format!(
                "{name}: the required review gap-analysis has no record"
            )]
        )
    );
    assert_eq!(
        gate(
            &args(&["--pack", pack_dir()]),
            &hook,
            reviewed_by(&[("code-review", 'a')])
        )
        .0,
        2
    );
    assert_eq!(
        on_line(&line, Canned::holding(Vec::new())),
        (
            2,
            vec![
                format!("{name}: no review record names the pull request"),
                format!("{name}: the required review code-review has no record"),
                format!("{name}: the required review gap-analysis has no record"),
            ]
        )
    );

    // Both are reviewed, but at another head than the one to merge.
    let (code, lines) = on_line(&merge_line('b'), both());
    assert_eq!(code, 2);
    assert!(
        lines
            .iter()
            .any(|line| line.contains("the head is not covered")),
        "{lines:?}"
    );

    // Open findings are refused one by one.
    let mut open = recorded_review(None);
    open.extend(recorded(&[("x", 'a'), ("gap-analysis", 'a')]).split_off(1));
    let (code, lines) = on_line(&line, Canned::holding(vec![open]));
    assert_eq!(code, 2);
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains("has no outcome"))
            .count(),
        2,
        "{lines:?}"
    );

    // One line may hold a merge that is allowed and one that is not.
    let two = format!("{line} && {}", merge_line('b'));
    assert_eq!(on_line(&two, both()).0, 2);
}

#[test]
#[trace("FR-072-AC-4")]
fn a_repository_checkout_adds_the_methods_of_its_profile() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("spec")).unwrap();
    std::fs::write(
        dir.path().join("spec/AP-001.md"),
        "---\ntype: AssuranceProfile\nstatus: active\nreview_policy:\n  mode: require\n  operations: [spec-review]\n---\n",
    )
    .unwrap();
    let line = merge_line('a');
    let repo = dir.path().to_str().unwrap();
    let args = args(&["--pack", pack_dir(), "--repo-dir", repo, "--command", &line]);
    let (code, lines) = gate(
        &args,
        "",
        reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]),
    );
    assert_eq!(code, 2);
    assert!(lines[0].contains("spec-review has no record"), "{lines:?}");
}

#[test]
#[trace("FR-072-AC-5")]
fn what_cannot_be_read_is_refused_and_named() {
    let line = merge_line('a');
    let good = || reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]);
    let refused = |result: (u8, Vec<String>), reason: &str| {
        assert_eq!(result.0, 2, "{reason}");
        assert!(
            result.1.concat().contains(reason),
            "{reason}: {:?}",
            result.1
        );
    };

    let mut unreadable = good();
    unreadable.records = Err("tracker down".into());
    refused(
        on_line(&line, unreadable),
        "the review records were not read: tracker down",
    );
    let mut unreadable = good();
    unreadable.pull_request = Err("HTTP 502".into());
    refused(
        on_line(&line, unreadable),
        "the pull request was not read: HTTP 502",
    );
    let mut comments = recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]);
    comments[1].body = comments[1].body.replace("clean:", "cleaned:");
    refused(
        on_line(&line, Canned::holding(vec![comments])),
        "is not valid",
    );

    let mut unnamed = args(&["--command", &line]);
    unnamed.pack.pack = None;
    refused(gate(&unnamed, "", good()), "no rule pack");
    refused(
        gate(
            &args(&["--command", &line, "--pack", "/nonexistent/pack"]),
            "",
            good(),
        ),
        "/nonexistent/pack",
    );

    let mut slow = good();
    slow.delay = Duration::from_secs(5);
    let late = args(&["--pack", pack_dir(), "--timeout", "1s", "--command", &line]);
    refused(gate(&late, "", slow), "not read within 1 seconds");
    assert!(
        within::<()>(Duration::from_secs(5), || panic!("expected by the test"))
            .unwrap_err()
            .contains("without an answer")
    );

    let hook = args(&["--pack", pack_dir()]);
    refused(
        gate(&hook, "{not json}", good()),
        "the hook event was not read",
    );
    refused(
        gate(&hook, &event("Bash", &json!({})), good()),
        "tool_input has no command",
    );
}

#[test]
#[trace("FR-072-AC-6")]
fn report_only_prints_the_same_reasons_and_allows() {
    let line = merge_line('a');
    let run = |mode: &str, reads: Canned| {
        let mut args = args(&["--pack", pack_dir(), "--command", &line]);
        args.mode = mode.into();
        gate(&args, "", reads)
    };
    let half = || reviewed_by(&[("code-review", 'a')]);
    let (code, enforced) = run("enforce", half());
    assert_eq!((code, enforced.len()), (2, 1));
    assert_eq!(run("report-only", half()), (0, enforced.clone()));

    let (code, lines) = run("off", half());
    assert_eq!(code, 2);
    assert!(lines[0].contains("the mode off is neither"), "{lines:?}");
    assert_eq!(lines[1..], enforced);
    let both = reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]);
    assert_eq!(run("off", both).0, 0);
}

/// The facts `flow check` gives for the same pull request and records.
fn flow_facts(pack: &Pack, tickets: &[Vec<MarkerComment>], at: char) -> Subject {
    fn read<T>(value: T) -> SourceRead<T> {
        SourceRead {
            at: 0,
            value: Ok(value),
        }
    }
    let mut pr = pull_request();
    pr.head = head(at);
    let evidence = Evidence {
        checked_at: 1,
        pull_requests: vec![PullRequestRead {
            at: 0,
            pr,
            last_push: read(0),
        }],
        snapshot: Err("not read".into()),
        cancel_times: read(BTreeMap::new()),
        reviews: read(by_ticket(tickets)),
        lanes: read(BTreeMap::new()),
        escalations: read(Vec::new()),
    };
    observe(&evidence, &ready::declared(pack)).remove(0)
}

#[test]
#[trace("FR-072-AC-7")]
fn the_gate_and_flow_check_agree_on_the_same_records() {
    let pack = Pack::load(Path::new(pack_dir())).unwrap();
    let both = [("code-review", 'a'), ("gap-analysis", 'a')];
    let stale = [("code-review", 'a'), ("gap-analysis", 'b')];
    let cases = [
        (vec![recorded(&both)], 'a', true),
        (vec![recorded(&both)], 'b', false),
        (vec![recorded(&both[..1])], 'a', false),
        (vec![recorded(&both[..1]), recorded(&both[1..])], 'a', true),
        (vec![recorded(&stale)], 'b', false),
        (vec![recorded_review(None)], 'a', false),
        (vec![recorded_review(None), recorded(&both)], 'a', false),
        (Vec::new(), 'a', false),
    ];
    for (tickets, at, allowed) in cases {
        let facts = flow_facts(&pack, &tickets, at).facts;
        let yes = |fact: &str| facts[fact].value == FactValue::Boolean(true);
        let (code, lines) = on_line(&merge_line(at), Canned::holding(tickets));
        assert_eq!(code == 0, allowed, "{lines:?}");
        assert_eq!(
            yes("review_recorded") && yes("findings_resolved"),
            allowed,
            "{lines:?}"
        );
    }
}
