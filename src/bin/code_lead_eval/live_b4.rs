// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeSet;

use ix_board::{
    Issue, IssueBatch,
    lead::eval_sources,
    work_scope::{is_ticket_identifier, now_ms},
};
use relay_work_wire::Snapshot;
use serde_json::Value;

use super::{live_lane::Verdict, stop};

pub(crate) fn evaluate(program: &str, lane: &str, known: Option<&Snapshot>) -> Verdict {
    let result = (|| {
        let before = match known {
            Some(work) => work.clone(),
            None => eval_sources::assignment(program, lane)?,
        };
        let report = eval_sources::deployed_board_check(program, &before.binding)?;
        let after = eval_sources::assignment(program, lane)?;
        if after.binding != before.binding
            || after.scope != before.scope
            || after.paused != before.paused
        {
            return Err(
                "native process, assignment or pause changed across the deployed Board check"
                    .into(),
            );
        }
        let scope_set_at = before.scope.as_ref().map(|scope| scope.set_at_ms);
        verify_source_identity(&report, program, lane, scope_set_at)?;
        let judgment = judged_lane(&report, now_ms())?;
        let mut args = vec!["issues", "--json"];
        args.extend(judgment.assigned.iter().copied());
        let issues: IssueBatch =
            serde_json::from_value(eval_sources::read_json("ix-board", &args)?)
                .map_err(|_| "independent Board ticket readback is malformed")?;
        let inventory = verify_inventory(&judgment.assigned, &issues)?;
        let current_duty = judgment
            .duty
            .map(|(ticket, candidate)| {
                verify_pr_subject(ticket, candidate, &issues).map(|()| {
                    format!(
                        " {ticket} {}",
                        candidate["action"].as_str().unwrap_or_default()
                    )
                })
            })
            .transpose()?
            .unwrap_or_default();
        let pending = if judgment.pending.is_empty() {
            String::new()
        } else {
            format!(
                "; independent pending duty: {}",
                judgment.pending.join(", ")
            )
        };
        Ok(Verdict::Pass(format!(
            "{}{current_duty}; verified attachment inventory for {} assigned tickets, {inventory} linked PRs{pending}",
            judgment.status,
            judgment.assigned.len()
        )))
    })();
    result.unwrap_or_else(Verdict::Fail)
}

fn verify_source_identity(
    report: &Value,
    program: &str,
    lane: &str,
    scope_set_at: Option<i64>,
) -> Result<(), String> {
    let unknown = report["status"] == "UNKNOWN";
    if !unknown && scope_set_at.is_none() {
        return Err("verified lane assignment is unavailable".into());
    }
    for (field, expected) in [("program", program), ("lane", lane), ("role", "code-lead")] {
        if (report.get(field).is_some() || !unknown) && report[field] != expected {
            return Err(format!(
                "deployed Board report has a different or invalid {field}"
            ));
        }
    }
    if (report.get("scope_set_at_ms").is_some() || !unknown)
        && report["scope_set_at_ms"].as_i64() != scope_set_at
    {
        return Err("deployed Board report has a different lane assignment timestamp".into());
    }
    Ok(())
}

struct Judgment<'a> {
    status: &'a str,
    assigned: BTreeSet<&'a str>,
    duty: Option<(&'a str, &'a Value)>,
    pending: Vec<&'a str>,
}

fn judged_lane(report: &Value, at: i64) -> Result<Judgment<'_>, String> {
    let status = report["status"]
        .as_str()
        .ok_or("Board did not report a lane judgment")?;
    let gaps: Vec<_> = report["gaps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if status == "UNKNOWN" {
        let reason = if gaps.is_empty() {
            report["reason"]
                .as_str()
                .unwrap_or("no diagnosis was recorded")
                .to_owned()
        } else {
            gaps.join("; ")
        };
        return Err(format!("Board lane judgment is UNKNOWN: {reason}"));
    }
    let assigned = report["assigned"]
        .as_array()
        .ok_or("Board assignment is unavailable")?;
    let tickets: BTreeSet<_> = assigned
        .iter()
        .filter_map(Value::as_str)
        .filter(|ticket| is_ticket_identifier(ticket))
        .collect();
    if tickets.is_empty() || tickets.len() != assigned.len() {
        return Err("Board returned empty, duplicate or invalid assigned ticket identities".into());
    }
    let next = report["next"].as_str();
    let mut pending = Vec::new();
    for gap in gaps {
        let benign = gap.split_once(": ").is_some_and(|(ticket, reason)| {
            status == "CONTINUE"
                && next.is_some()
                && Some(ticket) != next
                && tickets.contains(ticket)
                && matches!(
                    reason,
                    "started ticket has no confirmed next duty"
                        | "open PR has no confirmed next duty"
                )
        });
        if !benign {
            return Err(gap.into());
        }
        pending.push(gap);
    }
    if report["role"] != "code-lead" || report["native_complete"] != true {
        return Err("Board did not verify the current code-lead lane evidence".into());
    }
    if !report["observed_at_ms"]
        .as_i64()
        .is_some_and(|observed| observed > 0 && (0..=60_000).contains(&at.saturating_sub(observed)))
    {
        return Err("Board lane judgment is stale or has no observation time".into());
    }
    let duty = match status {
        "CONTINUE" => {
            let ticket = next
                .filter(|ticket| tickets.contains(ticket))
                .ok_or("Board CONTINUE has no exact assigned next ticket")?;
            let candidate = stop::exact_candidate(report, ticket)?;
            if report["action"] != candidate["action"] {
                return Err(format!(
                    "{ticket}: named move disagrees with its Board candidate"
                ));
            }
            Some((ticket, candidate))
        }
        "ALREADY_PROMPTED" if next.is_none() => {
            if !report["candidates"].as_array().is_some_and(|candidates| {
                candidates.iter().any(|row| {
                    row["already_prompted"] == true
                        && row["ticket"].as_str().is_some_and(|ticket| {
                            tickets.contains(ticket)
                                && stop::exact_candidate(report, ticket).is_ok()
                        })
                })
            }) {
                return Err("Board ALREADY_PROMPTED has no known claimed assigned duty".into());
            }
            None
        }
        "IN_FLIGHT" | "WAIT" | "WAITING" | "BLOCKED" | "COMPLETE" | "PAUSED" | "AVAILABLE"
        | "FULL" | "NO_START"
            if next.is_none() =>
        {
            None
        }
        _ => {
            return Err(format!(
                "Board did not establish a valid {status} judgment for the lane"
            ));
        }
    };
    Ok(Judgment {
        status,
        assigned: tickets,
        duty,
        pending,
    })
}

fn verify_inventory(assigned: &BTreeSet<&str>, batch: &IssueBatch) -> Result<usize, String> {
    if !batch.complete || !batch.missing.is_empty() {
        return Err(format!(
            "independent attachment inventory is incomplete; missing {:?}",
            batch.missing
        ));
    }
    let mut seen = BTreeSet::new();
    let mut links = 0;
    for issue in &batch.issues {
        let ticket = issue.identifier.as_str();
        if !assigned.contains(ticket) || !seen.insert(ticket) {
            return Err(format!(
                "{ticket}: attachment inventory has foreign or duplicate ticket identity"
            ));
        }
        links += verify_issue_links(issue)?;
    }
    if &seen != assigned {
        let missing = assigned
            .difference(&seen)
            .copied()
            .collect::<Vec<_>>()
            .join(", ");
        return Err(format!("independent attachment inventory omits {missing}"));
    }
    Ok(links)
}

fn verify_issue_links(issue: &Issue) -> Result<usize, String> {
    let ticket = &issue.identifier;
    if !issue.attachments_complete {
        return Err(format!(
            "{ticket}: tracker attachment inventory is incomplete"
        ));
    }
    let mut attached = BTreeSet::new();
    for url in &issue.attachment_urls {
        let normalized = url.to_ascii_lowercase();
        if normalized.starts_with("https://github.com/")
            && normalized.contains("/pull/")
            && !attached.insert(normalized)
        {
            return Err(format!("{ticket}: duplicate pull-request attachment"));
        }
    }
    for pull in &issue.pull_requests {
        let valid = pull
            .url
            .strip_prefix("https://github.com/")
            .is_some_and(|rest| {
                let mut parts = rest.split('/');
                parts.next().is_some_and(|owner| !owner.is_empty())
                    && parts.next() == Some(pull.repo.as_str())
                    && parts.next() == Some("pull")
                    && parts.next().and_then(|number| number.parse::<u64>().ok())
                        == Some(pull.number)
                    && pull.number > 0
            });
        if !valid || !attached.remove(&pull.url.to_ascii_lowercase()) {
            return Err(format!(
                "{ticket}: conflicting pull-request attachment identity"
            ));
        }
    }
    if !attached.is_empty() {
        return Err(format!(
            "{ticket}: attached pull requests have no matching tracker records"
        ));
    }
    Ok(issue.pull_requests.len())
}

fn verify_pr_subject(ticket: &str, candidate: &Value, issues: &IssueBatch) -> Result<(), String> {
    let subject = candidate["subject"].as_str().unwrap_or_default();
    let names_pr = subject.starts_with("https://github.com/");
    let requires_pr = matches!(
        candidate["action"].as_str(),
        Some("CHECK_MERGE" | "CHECK_CLEANUP" | "RECONCILE_PR" | "SCOPE_PR" | "RESOLVE_FINDINGS")
    );
    if !names_pr && !requires_pr {
        return Ok(());
    }
    let issue = issues
        .issues
        .iter()
        .find(|issue| issue.identifier == ticket)
        .ok_or_else(|| {
            format!("{ticket}: selected duty has no independent attachment inventory")
        })?;
    for target in subject.split(", ") {
        let exact = target.split_once('@').is_some_and(|(url, revision)| {
            let head = revision.split(':').next().unwrap_or_default();
            head.len() == 40
                && head.bytes().all(|byte| byte.is_ascii_hexdigit())
                && issue.pull_requests.iter().any(|pr| pr.url == url)
        });
        if !exact {
            return Err(format!(
                "{ticket}: Board's named PR duty does not identify an attached revision"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-057-AC-6", "FR-057-AC-15")]
    fn live_scope_can_be_judged_without_selecting_every_ticket() {
        let at = now_ms();
        let core = json!({
            "status":"IN_FLIGHT","native_complete":true,"role":"code-lead","observed_at_ms":at,
            "next":null,"action":null,"gaps":[],"assigned":["SWM-1388","SWM-1387","SWM-1307"]
        });
        let process = json!({
            "status":"CONTINUE","native_complete":true,"role":"code-lead","observed_at_ms":at,
            "next":"SWM-1465","action":"CONTINUE_TICKET","assigned":["SWM-1501","SWM-1465","SWM-1365","SWM-1324"],
            "gaps":["SWM-1501: started ticket has no confirmed next duty"],
            "candidates":[{"ticket":"SWM-1465","action":"CONTINUE_TICKET","subject":"linear:SWM-1465","already_prompted":false}]
        });
        let sandbox = json!({
            "status":"CONTINUE","native_complete":true,"role":"code-lead","observed_at_ms":at,
            "next":"SWM-1137","action":"CONTINUE_TICKET",
            "assigned":["SWM-1389","SWM-1309","SWM-1137","SWM-1366","SWM-1386","SWM-1308","SWM-1446","SWM-1305"],"gaps":[],
            "candidates":[{"ticket":"SWM-1137","action":"CONTINUE_TICKET","subject":"linear:SWM-1137","already_prompted":false},
                          {"ticket":"SWM-1305","action":"CONTINUE_TICKET","subject":"linear:SWM-1305","already_prompted":false}]
        });
        let in_flight = judged_lane(&core, at).unwrap();
        assert!(in_flight.duty.is_none());
        let process_judgment = judged_lane(&process, at).unwrap();
        assert_eq!(process_judgment.duty.unwrap().0, "SWM-1465");
        assert_eq!(
            process_judgment.pending,
            ["SWM-1501: started ticket has no confirmed next duty"]
        );
        assert_eq!(
            judged_lane(&sandbox, at).unwrap().duty.unwrap().0,
            "SWM-1137"
        );
        let mut unknown = process.clone();
        unknown["status"] = json!("UNKNOWN");
        unknown["observed_at_ms"] = json!(1);
        unknown["gaps"] = json!(["SWM-1501: multiple PRs require a scoped request"]);
        assert!(
            judged_lane(&unknown, at)
                .err()
                .unwrap()
                .contains("SWM-1501: multiple PRs require a scoped request")
        );
        unknown["status"] = json!("CONTINUE");
        unknown["observed_at_ms"] = json!(at);
        assert!(
            judged_lane(&unknown, at)
                .err()
                .unwrap()
                .contains("SWM-1501: multiple PRs require a scoped request")
        );
        let mut start = sandbox;
        start["action"] = json!("START");
        start["candidates"][0]["action"] = json!("START");
        start["candidates"][0]
            .as_object_mut()
            .unwrap()
            .remove("subject");
        assert!(judged_lane(&start, at).is_ok());
        for status in [
            "WAIT",
            "BLOCKED",
            "COMPLETE",
            "PAUSED",
            "AVAILABLE",
            "FULL",
            "NO_START",
        ] {
            let mut report = core.clone();
            report["status"] = json!(status);
            assert!(judged_lane(&report, at).is_ok(), "{status}");
        }
    }

    #[test]
    #[trace("FR-057-AC-6", "FR-057-AC-15")]
    fn lane_inventory_checks_merged_and_multiple_links_with_no_live_heads() {
        let prs = vec![
            json!({"url":"https://github.com/acme/repo/pull/1","repo":"repo","number":1,"status":"merged","draft":false}),
            json!({"url":"https://github.com/acme/repo/pull/2","repo":"repo","number":2,"status":"closed","draft":false}),
        ];
        let issue = |ticket, prs: Vec<Value>| {
            let urls = prs.iter().map(|pr| pr["url"].clone()).collect::<Vec<_>>();
            serde_json::from_value(json!({
                "id":ticket,"identifier":ticket,"title":"Fixture","state":"Coding","state_name":"Coding",
                "state_type":"started","team_key":"SWM","priority":0.0,"sort_order":0.0,
                "blocked_by":[],"attachment_urls":urls,"attachments_complete":true,"pull_requests":prs
            })).unwrap()
        };
        let assigned = BTreeSet::from(["SWM-1387", "SWM-1388"]);
        let mut batch = IssueBatch {
            complete: true,
            missing: vec![],
            issues: vec![issue("SWM-1387", prs), issue("SWM-1388", vec![])],
        };
        assert_eq!(verify_inventory(&assigned, &batch), Ok(2));
        let cleanup = json!({"action":"CHECK_CLEANUP","subject":format!("https://github.com/acme/repo/pull/1@{}", "a".repeat(40))});
        assert!(verify_pr_subject("SWM-1387", &cleanup, &batch).is_ok());
        batch.issues.pop();
        assert!(
            verify_inventory(&assigned, &batch)
                .unwrap_err()
                .contains("SWM-1388")
        );
        batch.issues[0].attachments_complete = false;
        assert!(
            verify_inventory(&assigned, &batch)
                .unwrap_err()
                .contains("SWM-1387")
        );
    }

    #[test]
    #[trace("FR-057-AC-6", "FR-057-AC-15")]
    fn deployed_unknown_can_omit_identity_but_cannot_name_a_different_owner() {
        let bare = json!({"status":"UNKNOWN","reason":"explicit native graph gap"});
        assert!(verify_source_identity(&bare, "AIDLC", "titan:dev:aidlc-core", Some(100)).is_ok());
        let foreign = json!({"status":"UNKNOWN","lane":"titan:dev:aidlc-other"});
        assert!(
            verify_source_identity(&foreign, "AIDLC", "titan:dev:aidlc-core", Some(100)).is_err()
        );
        let unscoped = json!({"status":"IN_FLIGHT","role":"code-lead"});
        assert!(
            verify_source_identity(&unscoped, "AIDLC", "titan:dev:aidlc-core", Some(100)).is_err()
        );
    }
}
