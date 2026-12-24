// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `plan landing test`: the test of a landing group on the main head it recorded. The pull
//! requests of its batches are merged onto that head in landing order, in a scratch checkout,
//! and the repository's own gate runs on the result.

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use ix_trace_rs::implements;

use super::document::Plan;
use super::queue::members;
use super::rules::Rules;
use super::{PlanCode, PlanError};

/// What the test found.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Outcome {
    /// Whether the merged pull requests passed the gate.
    pub passed: bool,
    /// The main head it ran on.
    pub base: String,
    /// The state the group was in when it began.
    pub state: String,
    /// What happened, in a line.
    pub detail: String,
}

/// What a landing group test runs on.
#[derive(Debug)]
pub(super) struct Tested {
    /// The repository, owner/name.
    pub repository: String,
    /// The main head it was recorded for.
    pub base: String,
    /// The open pull requests to merge, in order, as `(pull request, head commit)`.
    pub merges: Vec<(String, String)>,
}

/// The open pull requests of the group, in landing order. A merged one is on main already.
pub(super) fn heads(plan: &Plan, rules: &Rules, group: &str) -> Result<Tested, PlanError> {
    let found = plan
        .landing_group(group)
        .ok_or_else(|| PlanError::refused(format!("{group} is not a landing group of the plan")))?;
    let base = found.base.clone().ok_or_else(|| {
        PlanError::refused(format!("{group} has no recorded main head to test on"))
    })?;
    let sources = rules
        .observations()
        .ok_or_else(|| PlanError::refused("no source of the pull requests was given"))?;
    let mut merges = Vec::new();
    for batch in members(plan, group) {
        for ticket in members(plan, &batch) {
            let read = sources.open_pull_request_heads(&ticket).map_err(|reason| {
                PlanError::refused(format!(
                    "the pull requests of {ticket} in {batch} cannot be read: {reason}"
                ))
            })?;
            merges.extend(read);
        }
    }
    let prefix = format!("{}#", found.repository);
    merges.retain(|(pull_request, _)| pull_request.starts_with(&prefix));
    if merges.is_empty() {
        return Err(PlanError::refused(format!(
            "{group} holds no open pull request of {}",
            found.repository
        )));
    }
    Ok(Tested {
        repository: found.repository.clone(),
        base,
        merges,
    })
}

fn git(dir: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Process::new("git")
        .current_dir(dir)
        .args(arguments)
        .env("GIT_AUTHOR_NAME", "ix-board landing test")
        .env("GIT_AUTHOR_EMAIL", "landing-test@localhost")
        .env("GIT_COMMITTER_NAME", "ix-board landing test")
        .env("GIT_COMMITTER_EMAIL", "landing-test@localhost")
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    } else {
        Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Removes the scratch checkout when the test is over, whatever it found.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Clones `repository` with `gh`, which carries the credentials of the host.
fn gh_clone(repository: &str) -> impl Fn(&Path) -> Result<(), String> + '_ {
    move |scratch| {
        let clone = Process::new("gh")
            .args(["repo", "clone", repository])
            .arg(scratch)
            .output()
            .map_err(|error| format!("gh: {error}"))?;
        if clone.status.success() {
            Ok(())
        } else {
            Err(format!(
                "gh repo clone {repository} failed: {}",
                String::from_utf8_lossy(&clone.stderr).trim()
            ))
        }
    }
}

/// Merges `merges` onto `base` in a clone of `repository` and runs `gate` there. A merge that
/// conflicts or a gate that fails is a failed test, not an error.
fn test(
    clone: &dyn Fn(&Path) -> Result<(), String>,
    repository: &str,
    base: &str,
    merges: &[(String, String)],
    gate: &[String],
    scratch: &Path,
) -> Result<Outcome, String> {
    clone(scratch)?;
    git(scratch, &["checkout", "--detach", base])?;
    for (pull_request, head) in merges {
        git(scratch, &["fetch", "origin", head])?;
        if let Err(reason) = git(scratch, &["merge", "--no-edit", head]) {
            return Ok(Outcome {
                passed: false,
                base: base.to_owned(),
                state: String::new(),
                detail: format!("{pull_request} does not merge onto the others: {reason}"),
            });
        }
    }
    let default = ["make".to_owned(), "test".to_owned()];
    let gate = if gate.is_empty() {
        // The gate nobody named is the repository's `test` target; without one there is no
        // test result to record.
        let probe = Process::new("make")
            .args(["-n", "test"])
            .current_dir(scratch)
            .output()
            .map_err(|error| format!("make: {error}"))?;
        if !probe.status.success() {
            return Err(format!(
                "{repository} has no `test` target to run and no gate was named: name its gate \
                 after `--` in the command the pack asks with"
            ));
        }
        &default[..]
    } else {
        gate
    };
    let (program, arguments) = gate
        .split_first()
        .ok_or_else(|| "the gate is empty".to_owned())?;
    let status = Process::new(program)
        .args(arguments)
        .current_dir(scratch)
        .status()
        .map_err(|error| format!("{program}: {error}"))?;
    // A gate the system ended (a signal, a memory cap, a cancel) has no result to record.
    if status.code().is_none() {
        return Err(format!("{program} was ended by a signal: no test result"));
    }
    Ok(Outcome {
        base: base.to_owned(),
        state: String::new(),
        passed: status.success(),
        detail: if status.success() {
            format!(
                "{} merged onto {base} and passed {}",
                merges.len(),
                gate.join(" ")
            )
        } else {
            format!(
                "{} failed on {} merged onto {base}",
                gate.join(" "),
                merges.len()
            )
        },
    })
}

/// How the command ends once the result is recorded: a test that failed is recorded and still
/// exits non-zero, so the build that ran it does not show success.
///
/// # Errors
///
/// [`PlanCode::TestFailed`] when the test did not pass.
#[implements("FR-076-AC-21")]
pub(super) fn exit(passed: bool, group: &str, operation: &str) -> Result<(), PlanError> {
    if passed {
        Ok(())
    } else {
        Err(PlanError::new(
            PlanCode::TestFailed,
            format!("the test of {group} failed and {operation} is recorded"),
        ))
    }
}

/// Tests landing group `group`: reads what it holds from the plan and the pull request heads from
/// the sources, merges them onto its recorded main head in a scratch checkout under the system
/// temporary directory, and runs `gate` in it.
///
/// # Errors
///
/// The group, its recorded head or its pull requests cannot be read, or the checkout cannot be
/// made.
#[implements("FR-076-AC-21")]
pub(super) fn run(
    plan: &Plan,
    rules: &Rules,
    group: &str,
    gate: &[String],
) -> Result<Outcome, PlanError> {
    let Tested {
        repository,
        base,
        merges,
    } = heads(plan, rules, group)?;
    let state = plan
        .landing_group(group)
        .map(|found| found.status.state.clone())
        .unwrap_or_default();
    let scratch = Scratch(std::env::temp_dir().join(format!(
        "ix-board-landing-test-{group}-{}",
        std::process::id()
    )));
    let mut outcome = test(
        &gh_clone(&repository),
        &repository,
        &base,
        &merges,
        gate,
        &scratch.0,
    )
    .map_err(|reason| PlanError::new(PlanCode::Store, reason))?;
    outcome.state = state;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use ix_trace_rs::trace;

    use super::*;

    /// A repository with `main` and one branch that adds a file, as a local remote.
    fn remote() -> (tempdir_lite::Dir, String, String) {
        let dir = tempdir_lite::Dir::new("remote");
        let path = dir.path();
        let run = |arguments: &[&str]| {
            let status = Command::new("git")
                .current_dir(path)
                .args(arguments)
                .env("GIT_AUTHOR_NAME", "t")
                .env("GIT_AUTHOR_EMAIL", "t@t")
                .env("GIT_COMMITTER_NAME", "t")
                .env("GIT_COMMITTER_EMAIL", "t@t")
                .status()
                .unwrap();
            assert!(status.success(), "{arguments:?}");
        };
        run(&["init", "-q", "-b", "main"]);
        std::fs::write(path.join("base.txt"), "base\n").unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "base"]);
        let base = git(path, &["rev-parse", "HEAD"]).unwrap();
        run(&["checkout", "-q", "-b", "feature"]);
        std::fs::write(path.join("feature.txt"), "feature\n").unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "feature"]);
        let head = git(path, &["rev-parse", "HEAD"]).unwrap();
        run(&["checkout", "-q", "main"]);
        (dir, base, head)
    }

    fn local_clone(remote: &Path) -> impl Fn(&Path) -> Result<(), String> + '_ {
        move |scratch| {
            let status = Command::new("git")
                .args(["clone", "-q"])
                .arg(remote)
                .arg(scratch)
                .status()
                .map_err(|error| error.to_string())?;
            if status.success() {
                Ok(())
            } else {
                Err("clone failed".to_owned())
            }
        }
    }

    fn gate(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    #[test]
    #[trace("FR-076-AC-21")]
    fn the_merged_pull_requests_are_what_the_gate_runs_on() {
        let (remote, base, head) = remote();
        let merges = vec![("example-org/parcels#7".to_owned(), head)];
        let work = tempdir_lite::Dir::new("work");
        let seen = test(
            &local_clone(remote.path()),
            "example-org/parcels",
            &base,
            &merges,
            &gate(&["test", "-f", "feature.txt"]),
            &work.path().join("a"),
        )
        .unwrap();
        assert!(seen.passed, "{}", seen.detail);
        // A gate that the merged tree does not satisfy is a failed test, not an error.
        let missing = test(
            &local_clone(remote.path()),
            "example-org/parcels",
            &base,
            &merges,
            &gate(&["test", "-f", "other.txt"]),
            &work.path().join("b"),
        )
        .unwrap();
        assert!(!missing.passed);
        assert!(missing.detail.contains("failed on 1"), "{}", missing.detail);
    }

    #[test]
    #[trace("FR-076-AC-21")]
    fn a_pull_request_that_does_not_merge_fails_the_test_and_names_itself() {
        let (remote, _base, head) = remote();
        // Main moves and edits the same file the branch adds, so the branch no longer merges.
        let path = remote.path();
        std::fs::write(path.join("feature.txt"), "main\n").unwrap();
        git(path, &["add", "."]).unwrap();
        git(path, &["commit", "-q", "-m", "main takes the file"]).unwrap();
        let moved = git(path, &["rev-parse", "HEAD"]).unwrap();
        let merges = vec![("example-org/parcels#7".to_owned(), head)];
        let work = tempdir_lite::Dir::new("work2");
        let found = test(
            &local_clone(remote.path()),
            "example-org/parcels",
            &moved,
            &merges,
            &gate(&["true"]),
            &work.path().join("c"),
        )
        .unwrap();
        assert!(!found.passed);
        assert!(
            found.detail.contains("example-org/parcels#7"),
            "{}",
            found.detail
        );
    }

    #[test]
    #[trace("FR-076-AC-21")]
    fn a_gate_that_a_signal_ended_has_no_result_to_record() {
        let (remote, base, head) = remote();
        let merges = vec![("example-org/parcels#7".to_owned(), head)];
        let work = tempdir_lite::Dir::new("work3");
        let error = test(
            &local_clone(remote.path()),
            "example-org/parcels",
            &base,
            &merges,
            &gate(&["sh", "-c", "kill -KILL $$"]),
            &work.path().join("d"),
        )
        .unwrap_err();
        assert!(error.contains("signal"), "{error}");
    }

    #[test]
    #[trace("FR-076-AC-21")]
    fn a_repository_without_a_test_target_has_no_result_to_record_unless_a_gate_is_named() {
        let (remote, base, head) = remote();
        let merges = vec![("example-org/parcels#7".to_owned(), head)];
        let work = tempdir_lite::Dir::new("work4");
        // No Makefile in the fixture: `make test` is not a result, it is an absent gate.
        let error = test(
            &local_clone(remote.path()),
            "example-org/parcels",
            &base,
            &merges,
            &[],
            &work.path().join("e"),
        )
        .unwrap_err();
        assert!(error.contains("no `test` target"), "{error}");
        assert!(error.contains("after `--`"), "{error}");
    }

    #[test]
    #[trace("FR-076-AC-21")]
    fn a_recorded_failure_exits_non_zero_and_a_recorded_pass_exits_zero() {
        assert!(exit(true, "L1", "pass_test").is_ok());
        let error = exit(false, "L1", "fail_test").unwrap_err();
        assert_eq!(error.code, PlanCode::TestFailed);
        assert_eq!(error.code.exit(), 1);
        assert!(error.message.contains("L1"), "{error}");
        assert!(error.message.contains("fail_test"), "{error}");
    }

    /// A scratch directory removed on drop, without a new dependency.
    mod tempdir_lite {
        use std::path::{Path, PathBuf};

        pub(super) struct Dir(PathBuf);

        impl Dir {
            pub(super) fn new(name: &str) -> Self {
                static NEXT: std::sync::atomic::AtomicUsize =
                    std::sync::atomic::AtomicUsize::new(0);
                let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let path = std::env::temp_dir().join(format!(
                    "ix-board-landing-test-unit-{name}-{n}-{}",
                    std::process::id()
                ));
                let _ = std::fs::remove_dir_all(&path);
                std::fs::create_dir_all(&path).unwrap();
                Self(path)
            }

            pub(super) fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }
}
