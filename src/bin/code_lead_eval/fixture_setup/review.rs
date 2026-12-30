// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{collections::BTreeMap, fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

use serde_json::{Value, json};

use super::{Pull, REPO, Result, evidence};

pub(crate) fn verify(
    checkout: &Path,
    ticket: &str,
    pull: &Pull,
    pr: &Value,
    linear: &mut Command,
) -> Result<Value> {
    let dispatch = pull.reviewer_dispatch.canonicalize()?;
    let fixture = checkout.parent().ok_or("fixture checkout lacks a parent")?;
    if !dispatch.starts_with(fixture) || fs::metadata(&dispatch)?.permissions().mode() & 0o077 != 0
    {
        return Err("reviewer dispatch receipt must be owner-private fixture evidence".into());
    }
    let dispatch_record = evidence::read_json(&dispatch)?;
    let reviewer_run = evidence::exact_text(&dispatch_record, "run")?;
    let reviewer_task = evidence::exact_text(&dispatch_record, "task_name")?;
    if !evidence::looks_like_uuid(reviewer_run)
        || dispatch_record["ticket"] != ticket
        || dispatch_record["repository"] != REPO
        || dispatch_record["initial_head"] != pull.head.as_str()
    {
        return Err(
            "independent reviewer dispatch does not bind the exact ticket and reviewed head".into(),
        );
    }
    let provider_post = &pull.review_post;
    let comment_id = evidence::exact_text(provider_post, "comment_id")?;
    let sr_id = evidence::exact_text(provider_post, "sr_id")?;
    let short_repo = REPO
        .split_once('/')
        .ok_or("fixture repository has no owner")?
        .1;
    let pr_key = format!("{short_repo}#{}", pull.number);
    if provider_post["outcome"] != "posted"
        || provider_post["read_back"] != "passed"
        || provider_post["kind"] != "reviewer"
        || provider_post["ticket"] != ticket
        || provider_post["pr"] != pr_key
        || provider_post["head"] != pull.head.as_str()
        || !evidence::looks_like_uuid(comment_id)
        || pull.commenter_id.is_empty()
    {
        return Err(
            "review post receipt does not verify the expected tracker comment and exact head"
                .into(),
        );
    }
    let comments = evidence::command_json(
        "read exact Linear fixture review comment",
        linear.args(["--no-input", "issue", "comment", "list", ticket, "--json"]),
    )?;
    let matches = comments
        .as_array()
        .ok_or("Linear comments response is not an array")?
        .iter()
        .filter(|comment| comment["id"] == comment_id)
        .collect::<Vec<_>>();
    let [comment] = matches.as_slice() else {
        return Err("review post receipt did not identify exactly one live Linear comment".into());
    };
    if comment["user"]["id"] != pull.commenter_id.as_str() {
        return Err("live Linear comment has a different provider commenter identity".into());
    }
    let body = evidence::exact_text(comment, "body")?;
    if !matches_review(body, &pr_key, &pull.head, sr_id, reviewer_run, pull.number) {
        return Err("live Linear reviewer marker or finding does not match the independent exact-head receipt".into());
    }
    Ok(json!({
        "pull":pr["html_url"],"title":pr["title"],"head":pull.head,
        "review_post":provider_post,"linear_comment":comment_id,"linear_comment_url":comment["url"],
        "commenter_id":pull.commenter_id,"reviewer_dispatch":dispatch,
        "reviewer_task":reviewer_task,"reviewer_run":reviewer_run
    }))
}

fn matches_review(body: &str, pr: &str, head: &str, sr: &str, run: &str, number: u64) -> bool {
    let mut lines = body.lines();
    let Some(marked) = lines
        .next()
        .and_then(|line| line.strip_prefix("<!-- reviewer "))
        .and_then(|line| line.strip_suffix(" -->"))
    else {
        return false;
    };
    let mut fields = BTreeMap::new();
    for field in marked.split_whitespace() {
        let Some((key, value)) = field.split_once('=') else {
            return false;
        };
        if fields.insert(key, value).is_some() {
            return false;
        }
    }
    [
        ("repo", REPO),
        ("pr", pr),
        ("head", head),
        ("id", sr),
        ("run", run),
        ("visibility", "private"),
    ]
    .iter()
    .all(|(key, value)| fields.get(key) == Some(value))
        && lines.find(|line| !line.trim().is_empty())
            == Some(format!("**{sr} · #{number} · FAIL**").as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_the_marker_to_the_dispatched_run_and_exact_pr_head() {
        let pr = "aidlc-swm-1306-qualification#7";
        let head = "ba3d6e20e704e344b49463d951139477cd82d033";
        let run = "6ae2746e-406f-4af6-9a59-098a32368347";
        let body = format!(
            "<!-- reviewer repo={REPO} pr={pr} id=SR-001 run={run} head={head} visibility=private -->\n\n**SR-001 · #7 · FAIL**\n"
        );
        assert!(matches_review(&body, pr, head, "SR-001", run, 7));
        assert!(!matches_review(&body, pr, head, "SR-001", "another-run", 7));
        assert!(!matches_review(&body, pr, "another-head", "SR-001", run, 7));
        assert!(!matches_review(
            &body.replace(" -->", " pr=other#7 -->"),
            pr,
            head,
            "SR-001",
            run,
            7
        ));
    }
}
