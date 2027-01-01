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
use crate::review::tests::{pack_dir, planned, recorded, recorded_review, risk_pack, two_levels};

fn head(c: char) -> String {
    c.to_string().repeat(40)
}

fn merge_line(at: char) -> String {
    format!(
        "gh pr merge 42 -R example-org/example-repo --squash --admin --match-head-commit {}",
        head(at)
    )
}

fn pull_request(at: char) -> ChangePullRequest {
    ChangePullRequest {
        repository: "example-org/example-repo".into(),
        number: 42,
        url: "https://github.com/example-org/example-repo/pull/42".into(),
        title: "a change".into(),
        body: String::new(),
        head_ref: "dev/x".into(),
        head: head(at),
        head_repository: None,
        draft: false,
        conflicting: Some(false),
        created_at: 0,
        merged_at: Some(1),
        draft_change: None,
        updated_at: 1,
    }
}

/// Sources with canned answers.
struct Canned {
    pull_request: Result<ChangePullRequest, String>,
    profiles: Result<Vec<MarkdownFile>, String>,
    records: Result<Vec<Vec<MarkerComment>>, String>,
    programs: Result<Programs, String>,
    delay: Duration,
}

impl Canned {
    fn holding(tickets: Vec<Vec<MarkerComment>>) -> Self {
        Self {
            pull_request: Ok(pull_request('a')),
            profiles: Ok(Vec::new()),
            records: Ok(tickets),
            programs: Ok(Programs::default()),
            delay: Duration::ZERO,
        }
    }

    fn at(self, at: char) -> Self {
        Self {
            pull_request: Ok(pull_request(at)),
            ..self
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
        self.pull_request.clone()
    }

    fn profiles(&self, repository: &str, commit: &str) -> Result<Vec<MarkdownFile>, String> {
        let pr = self.pull_request.as_ref().unwrap();
        assert_eq!(
            (repository, commit),
            (pr.repository.as_str(), pr.head.as_str())
        );
        self.profiles.clone()
    }

    fn records(&self, _: &ChangePullRequest) -> Result<BTreeMap<String, Records>, String> {
        std::thread::sleep(self.delay);
        self.records.clone().map(|tickets| by_ticket(&tickets))
    }

    fn programs(&self) -> Result<Programs, String> {
        self.programs.clone()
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
fn a_command_that_mentions_no_merge_is_allowed_without_reading_anything() {
    for line in [
        "cargo test",
        "gh pr view 42 -R example-org/example-repo --json mergeable,mergedAt",
        "git fetch && git merge origin/main",
        "gh pr create --title 'Emerge from the merged state'",
        "echo $((1<<2)) > high-merge.txt",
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

/// Runs the gate on `line` and says whether it opened a source.
fn traced(line: &str) -> (u8, String, bool) {
    let (sender, receiver) = mpsc::channel::<()>();
    let mut err = Vec::new();
    let code = run_with(
        &args(&["--pack", pack_dir(), "--command", line]),
        std::io::empty(),
        move || {
            let _ = sender.send(());
            Box::new(reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]))
        },
        &mut err,
    );
    let text = String::from_utf8(err).unwrap();
    (code, text, receiver.try_recv().is_ok())
}

fn refused_unread(line: &str) {
    let (code, text, read) = traced(line);
    assert_eq!(code, 2, "{line}: {text}");
    assert_eq!(text.trim_end(), PLAIN_FORM, "{line}");
    assert!(!read, "{line}: a source was opened");
}

/// Ways to write or to speak of a merge in a shell. None is the plain form, which needs a head.
const OTHER_FORMS: [&str; 74] = [
    "gh pr merge 42 -R o/r --squash",
    "GH_TOKEN=x gh pr merge 42 -R o/r",
    "env GH_TOKEN=x gh pr merge 42 -R o/r",
    "command gh pr merge 42 -R o/r",
    "\\gh pr merge 42 -R o/r",
    "exec gh pr merge 42 -R o/r",
    "/usr/bin/gh pr merge 42 -R o/r",
    "\"gh\" 'pr' merge 42 -R o/r",
    "g\"h\" pr merge 42 -R o/r",
    "gh pr mer''ge 42 -R o/r",
    "gh pr mer$''ge 42 -R o/r",
    "gh pr m\\erge 42 -R o/r",
    "echo 42 | xargs gh pr merge -R o/r",
    "echo 42 | xargs -I{} sh -c 'gh pr merge {} -R o/r'",
    "eval 'gh pr merge 42 -R o/r'",
    "eval gh pr merge 42 -R o/r",
    "eval \"gh pr\" merge 42 -R o/r",
    "gh pr \\\nmerge 42 -R o/r",
    "gh pr mer\\\nge 42 -R o/r",
    "gh pr mer\\\r\nge 42 -R o/r",
    "cd /x && git pull && gh pr merge 42 -R o/r",
    "gh pr merge 42 -R o/r &",
    "bash -c 'gh pr merge 42 -R o/r'",
    "bash -c \"bash -c 'gh pr merge 42 -R o/r'\"",
    "sudo -u x bash -lc 'gh pr merge 42 -R o/r'",
    "ssh h 'gh pr merge 42 -R o/r'",
    "bash <<'E'\ngh pr merge 42 -R o/r\nE",
    "bash <<< 'gh pr merge 42 -R o/r'",
    "echo 'gh pr merge 42 -R o/r' | bash",
    "cat <<'E' | bash\ngh pr merge 42 -R o/r\nE",
    "cat <<E\n$(gh pr merge 42 -R o/r)\nE",
    "cat <(gh pr merge 42 -R o/r)",
    "source <(echo 'gh pr merge 42 -R o/r')",
    ": ${x:-$(gh pr merge 42 -R o/r)}",
    "echo $(( $(gh pr merge 42 -R o/r) ))",
    "m() { gh pr merge 42 -R o/r; }; m",
    "alias m='gh pr merge'; m 42 -R o/r",
    "trap 'gh pr merge 42 -R o/r' EXIT",
    "env -S 'gh pr merge 42 -R o/r'",
    "su x -c 'gh pr merge 42 -R o/r'",
    "flock /tmp/l -c 'gh pr merge 42 -R o/r'",
    "watch -n 9 'gh pr merge 42 -R o/r'",
    "parallel 'gh pr merge {} -R o/r' ::: 42",
    "ksh -c 'gh pr merge 42 -R o/r'",
    "fish -c 'gh pr merge 42 -R o/r'",
    "python3 -c 'import os; os.system(\"gh pr merge 42 -R o/r\")'",
    "G=gh; $G pr merge 42 -R o/r",
    "c='gh pr merge 42 -R o/r'; $c",
    "gh pr {merge,} 42 -R o/r",
    "gh api -X PUT repos/o/r/pulls/42/merge",
    "gh api repos/o/r/merges -f base=main -f head=x",
    "gh api graphql -f query='mutation { mergePullRequest(input: {}) { clientMutationId } }'",
    "gh api graphql -f query='mutation { enablePullRequestAutoMerge(input: {}) { x } }'",
    "gh api graphql -f query='mutation { enqueuePullRequest(input: {}) { x } }'",
    "gh pr merge 42 -R o/r --help=false",
    "gh pr merge 42 -R o/r --squash --disable-auto=false",
    "gh pr merge 42 -R o/r --disable-auto",
    "gh pr merge --help",
    "x=\"$(case a in a) gh pr merge 42 -R o/r;; esac)\"",
    "case a in a) gh pr merge 42 -R o/r;; esac",
    "while read n; do gh pr merge \"$n\" -R o/r; done < l",
    "x=$((1<<2))\ngh pr merge 42 -R o/r",
    "if ! gh pr merge 42 -R o/r; then exit 1; fi",
    "GH PR MERGE 42 -R o/r",
    // These merge nothing and are refused all the same.
    "echo hi # gh pr merge 42 -R o/r",
    "git commit -m 'gh pr merge 42 -R o/r'",
    "echo gh pr merge 42 -R o/r",
    "echo \"gh pr merge",
    "cat > n.md <<'E'\nrun gh pr merge 42\nE",
    "echo $((1<<2)) > gh-pr-merge.txt\nls",
    "gh pr list --search merge",
    "git merge origin/main && gh pr view 42",
    "grep -rn 'gh pr merge' docs",
    "gh pr merge",
];

#[test]
#[trace("FR-072-AC-2")]
fn no_command_that_mentions_a_merge_is_allowed_unjudged() {
    let sha = head('a');
    for form in OTHER_FORMS {
        refused_unread(form);
        // Naming the head does not make another form plain, except where only the head missed.
        let named = form.replace(
            "-R o/r",
            &format!("-R example-org/example-repo --match-head-commit {sha}"),
        );
        let (code, text, read) = traced(&named);
        assert!(
            read || (code == 2 && text.trim_end() == PLAIN_FORM),
            "{named}: allowed unjudged"
        );
    }
}

#[test]
#[trace("FR-072-AC-3")]
fn the_plain_form_is_judged_and_nothing_near_it_is() {
    let sha = head('a');
    let merge = Merge {
        repository: "example-org/example-repo".into(),
        number: 42,
        head: sha.clone(),
    };
    let plain = merge_line('a');
    for line in [
        plain.clone(),
        format!("  {plain}\n"),
        format!("cd ~/dev/x && git fetch -q origin && {plain}"),
        format!("GH_TOKEN=x GH_PAGER= {plain}"),
        format!("gh pr merge 42 --match-head-commit {sha} -R example-org/example-repo"),
        format!("gh  pr merge 42\t--rebase --match-head-commit {sha} -R example-org/example-repo"),
    ] {
        assert_eq!(plain_line(&line), Some(merge.clone()), "{line}");
        assert_eq!(traced(&line), (0, String::new(), true), "{line}");
    }

    let base = "gh pr merge 42 -R example-org/example-repo";
    let given = format!("--match-head-commit {sha}");
    for line in [
        format!("{base} --squash"),
        format!("{base} --match-head-commit"),
        format!("{base} --match-head-commit abc123"),
        format!("{base} --match-head-commit {}", sha.to_uppercase()),
        format!("{base} --match-head-commit \"$HEAD\""),
        format!("{base} --match-head-commit={sha}"),
        format!("{base} {given} {given}"),
        format!("{base} {given} -R example-org/other"),
        format!("{base} {given} --squash --rebase"),
        format!("{base} {given} --auto"),
        format!("{base} {given} --admin=false"),
        format!("{base} {given} --delete-branch"),
        format!("{base} {given} 43"),
        format!("{base} {given} | tail -3"),
        format!("{base} {given} 2>&1"),
        format!("{base} {given}; true"),
        format!("{base} {given} || true"),
        format!("{base} {given} && echo done"),
        format!("{base} {given} &&"),
        format!("{base} {given}\n{base} --auto"),
        format!("gh pr merge 42 {given}"),
        format!("gh pr merge 42 -R example-repo {given}"),
        format!("gh pr merge 42 -R a/b/c {given}"),
        format!("gh pr merge -R example-org/example-repo {given}"),
        format!("gh pr merge my-branch -R example-org/example-repo {given}"),
        format!("gh pr merge https://github.com/example-org/example-repo/pull/42 {given}"),
        format!("gh pr merge 41 --auto && {plain}"),
        format!("{plain} && {plain}"),
        format!("env {plain}"),
        format!("1X=y {plain}"),
    ] {
        refused_unread(&line);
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

    // The head to merge is not the pull request's.
    let (code, lines) = on_line(&merge_line('b'), both());
    assert_eq!(code, 2);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].contains("is not the pull request's current head"),
        "{lines:?}"
    );

    // Both are reviewed, but at an older head.
    let (code, lines) = on_line(&merge_line('b'), both().at('b'));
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
}

#[test]
#[trace("FR-072-AC-4")]
fn the_repositorys_assurance_profile_adds_its_methods_without_a_checkout() {
    let mut reads = reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')]);
    reads.profiles = Ok(vec![MarkdownFile {
        path: "spec/AP-001.md".into(),
        text: "---\ntype: AssuranceProfile\nstatus: active\nreview_policy:\n  mode: require\n  operations: [spec-review]\n---\n".into(),
    }]);
    let (code, lines) = on_line(&merge_line('a'), reads);
    assert_eq!(code, 2);
    assert_eq!(
        lines,
        ["example-org/example-repo#42: the required review spec-review has no record"]
    );
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
#[trace("FR-1685-AC-7", "FR-067-AC-12")]
fn a_named_checkout_and_one_line_final_fix_supply_no_current_review_authority() {
    let dir = tempfile::tempdir().unwrap();
    let commit = |text: &str| {
        std::fs::write(dir.path().join("f"), text).unwrap();
        git(dir.path(), &["add", "f"]);
        git(dir.path(), &["commit", "-q", "-m", "c"]);
        git(dir.path(), &["rev-parse", "HEAD"])
    };
    git(dir.path(), &["init", "-q"]);
    let remote = "git@github.com:Example-Org/example-repo.git";
    git(dir.path(), &["remote", "add", "origin", remote]);
    let (reviewed, fixed) = (commit("one\ntwo\n"), commit("one\nthree\n"));

    let reads = || {
        let mut comments = recorded(&[("code-review", 'a'), ("gap-analysis", 'a')]);
        let mut fix = comments[0].clone();
        fix.id = Some("fix".into());
        fix.body = format!(
            "<!-- lead-record repo=example-org/example-repo pr=example-repo#42 kind=final-fix from={} head={fixed} fnd=SR-001/FND-001 -->",
            head('a')
        );
        comments.push(fix);
        for comment in &mut comments {
            comment.body = comment.body.replace(&head('a'), &reviewed);
        }
        let mut reads = Canned::holding(vec![comments]);
        reads.pull_request = Ok(ChangePullRequest {
            head: fixed.clone(),
            ..pull_request('a')
        });
        reads
    };
    let line = merge_line('a').replace(&head('a'), &fixed);
    let named = args(&[
        "--pack",
        pack_dir(),
        "--repo-dir",
        dir.path().to_str().unwrap(),
        "--command",
        &line,
    ]);
    let result = gate(&named, "", reads());
    assert_eq!(result.0, 2);
    assert!(
        result
            .1
            .iter()
            .any(|reason| reason.contains("owner readback"))
    );
    // The working directory does not hold the commits.
    assert_eq!(on_line(&line, reads()).0, 2);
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
    refused(gate(&late, "", slow), "no answer within 1 seconds");
    assert!(
        within::<()>(Duration::from_secs(5), || panic!("expected by the test"))
            .unwrap_err()
            .contains("without an answer")
    );

    let hook = args(&["--pack", pack_dir()]);
    let mut unreadable = good();
    unreadable.profiles = Err("HTTP 500".into());
    refused(
        on_line(&line, unreadable),
        "the assurance profiles were not read: HTTP 500",
    );
    let elsewhere = tempfile::tempdir().unwrap();
    git(elsewhere.path(), &["init", "-q"]);
    let other = "https://github.com/example-org/other.git";
    git(elsewhere.path(), &["remote", "add", "origin", other]);
    let dir = elsewhere.path().to_str().unwrap();
    let wrong = args(&["--pack", pack_dir(), "--repo-dir", dir, "--command", &line]);
    refused(
        gate(&wrong, "", good()),
        "is not a checkout of example-org/example-repo",
    );

    refused(
        gate(&hook, "{not json}", good()),
        "the hook event was not read",
    );
    let large = event("Bash", &json!({ "command": "x".repeat(1024 * 1024) }));
    refused(gate(&hook, &large, good()), "stdin exceeds 1 MiB");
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

#[test]
#[trace("FR-072-AC-5")]
fn an_event_that_never_ends_is_refused_before_the_hook_times_out() {
    struct Open(mpsc::Receiver<()>);
    impl Read for Open {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            let _ = self.0.recv();
            Ok(0)
        }
    }
    let (held, open) = mpsc::channel();
    let started = std::time::Instant::now();
    let mut err = Vec::new();
    let code = run_with(
        &args(&["--pack", pack_dir()]),
        Open(open),
        || Box::new(reviewed_by(&[])),
        &mut err,
    );
    assert_eq!(code, 2);
    assert!(
        String::from_utf8(err)
            .unwrap()
            .contains("deadline exceeded")
    );
    assert!(started.elapsed() < Duration::from_secs(15));
    drop(held);
}

/// The facts `flow check` gives for the same pull request and records.
fn flow_facts(pack: &Pack, tickets: &[Vec<MarkerComment>], at: char) -> Subject {
    fn read<T>(value: T) -> SourceRead<T> {
        SourceRead {
            at: 0,
            value: Ok(value),
        }
    }
    let evidence = Evidence {
        deferred: Default::default(),
        checked_at: 1,
        pull_requests: vec![PullRequestRead {
            at: 0,
            pr: pull_request(at),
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
        let (code, lines) = on_line(&merge_line(at), Canned::holding(tickets).at(at));
        assert_eq!(code == 0, allowed, "{lines:?}");
        assert_eq!(
            yes("review_recorded") && yes("findings_resolved"),
            allowed,
            "{lines:?}"
        );
    }
}

#[test]
#[trace("FR-072-AC-8")]
fn the_hook_example_is_report_only_and_requires_an_explicit_owner_install() {
    let example: serde_json::Value =
        serde_json::from_str(include_str!("../../plugin/hooks/merge-gate.example.json")).unwrap();
    let root = example.as_object().unwrap();
    assert_eq!(root.len(), 1, "the example must not edit permissions");
    let hooks = root["hooks"].as_object().unwrap();
    assert_eq!(hooks.len(), 1, "the example must not install other hooks");
    let pre_tool_use = hooks["PreToolUse"].as_array().unwrap();
    assert_eq!(pre_tool_use.len(), 1);
    let entry = &pre_tool_use[0];
    assert_eq!(entry["matcher"], "Bash");
    let commands = entry["hooks"].as_array().unwrap();
    assert_eq!(commands.len(), 1);
    let command = &commands[0];
    assert_eq!(command["type"], "command");
    let command_line = command["command"].as_str().unwrap();
    assert_eq!(
        command_line,
        concat!(
            "IX_BOARD_MERGE_GATE=report-only ix-board review gate ",
            "--pack /absolute/path/to/pack --timeout 45s"
        )
    );
    let gate_timeout_secs = command_line
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
        .find(|words| words[0] == "--timeout")
        .and_then(|words| words[1].strip_suffix('s'))
        .and_then(|seconds| seconds.parse::<u64>().ok())
        .unwrap();
    assert!(command["timeout"].as_u64().unwrap() > gate_timeout_secs);
}

#[test]
#[trace("FR-081-AC-6")]
fn the_gate_requires_the_methods_of_the_level_the_plan_records_for_the_pull_request() {
    let dir = risk_pack(&two_levels());
    let pack = dir.path().to_str().unwrap();
    let line = merge_line('a');
    let titled = |programs: Result<Programs, String>| Canned {
        pull_request: Ok(ChangePullRequest {
            title: "EX-7: a change".into(),
            ..pull_request('a')
        }),
        programs,
        ..reviewed_by(&[("code-review", 'a'), ("gap-analysis", 'a')])
    };
    let run = |reads: Canned| gate(&args(&["--pack", pack, "--command", &line]), "", reads);

    let (code, lines) = run(titled(Ok(Programs::of([planned(
        "DEMO",
        "EX-7",
        Some("high"),
    )]))));
    assert_eq!(code, 2);
    assert_eq!(
        lines,
        ["example-org/example-repo#42: the required review security-review has no record"]
    );
    // A ticket the pull request does not name, or one with a lower level, needs the floor only.
    for programs in [
        Programs::of([planned("DEMO", "EX-8", Some("high"))]),
        Programs::of([planned("DEMO", "EX-7", Some("low"))]),
        Programs::default(),
    ] {
        assert_eq!(run(titled(Ok(programs))), (0, Vec::new()));
    }
    // Plans that cannot be read refuse.
    let (code, lines) = run(titled(Err("the relay cannot be reached".into())));
    assert_eq!(code, 2);
    assert!(
        lines[0].contains("program plans that record risk levels were not read"),
        "{lines:?}"
    );
}
