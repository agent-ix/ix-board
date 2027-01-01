// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Project GitHub's expandable REST responses into the strict Repo wire records.
use super::Selection;
use serde_json::{Value, json};

fn pull(row: &Value) -> Value {
    let head = &row["head"];
    let repo = (!head["repo"].is_null()).then(|| json!({"full_name":head["repo"]["full_name"]}));
    json!({
        "repository_id":row["base"]["repo"]["node_id"], "pull_id":row["node_id"],
        "base_sha":row["base"]["sha"], "number":row["number"], "state":row["state"],
        "draft":row["draft"],"created_at":row["created_at"],"updated_at":row["updated_at"],
        "closed_at":row["closed_at"],"merged_at":row["merged_at"],"merge_commit_sha":row["merge_commit_sha"],
        "title":row["title"], "head":{"sha":head["sha"],"ref":head["ref"],"repo":repo}
    })
}

pub(super) fn decode(selection: Selection<'_>, value: Value) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    let mut write = |row| -> Result<(), String> {
        serde_json::to_writer(&mut output, &row).map_err(|e| e.to_string())?;
        output.push(b'\n');
        Ok(())
    };
    match selection {
        Selection::Pull(number) if value["number"].as_u64() == Some(number) => write(pull(&value))?,
        Selection::Mergeability(number) if value["number"].as_u64() == Some(number) => {
            let sha = |v: &Value| (!v.is_null()).then(|| json!({"sha":v["sha"]}));
            write(
                json!({"mergeable":value["mergeable"],"base":sha(&value["base"]),"head":sha(&value["head"])}),
            )?;
        }
        Selection::Checks(head) if value["sha"].as_str() == Some(head) => {
            let statuses = value["statuses"]
                .as_array()
                .ok_or("missing GitHub statuses")?
                .iter()
                .map(|row| json!({"updated_at":row["updated_at"]}))
                .collect::<Vec<_>>();
            write(json!({"state":value["state"],"statuses":statuses}))?;
        }
        Selection::Events(_) | Selection::Recent { .. } | Selection::Oldest | Selection::Probe => {
            let rows = value.as_array().ok_or("missing GitHub rows")?;
            let events = matches!(selection, Selection::Events(_));
            let limit = if matches!(selection, Selection::Probe) {
                1
            } else {
                100
            };
            if !events && rows.len() > limit {
                return Err("oversized GitHub page".into());
            }
            for row in rows {
                write(if events {
                    json!({"event":row["event"],"created_at":row["created_at"]})
                } else {
                    pull(row)
                })?;
            }
        }
        _ => return Err("GitHub reply does not match requested Repo subject".into()),
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::super::{GitHubPull, GitHubPullEvent, GitHubStatus, decode_mergeability};
    use super::*;
    use ix_trace_rs::trace;
    #[test]
    #[trace("FR-088-AC-28", "FR-088-AC-29")]
    fn exact_repo_projections_preserve_pins_and_decline_mismatched_subjects() {
        let item = json!({"number":7,"state":"open","draft":false,"created_at":"start","updated_at":"end",
            "title":"work","node_id":"pull","head":{"sha":"head","ref":"work","repo":null},
            "base":{"sha":"base","repo":{"node_id":"repository"}},"mergeable":null,"body":"ignored"});
        let detail = decode(Selection::Pull(7), item.clone()).unwrap();
        let pull: GitHubPull = serde_json::from_slice(&detail).unwrap();
        assert_eq!(pull.detail_key().unwrap().repository_id, "repository");
        assert_eq!(
            detail,
            decode(
                Selection::Recent {
                    page: 1,
                    ordered: true
                },
                json!([item])
            )
            .unwrap()
        );
        assert!(decode(Selection::Pull(8), item.clone()).is_err());
        assert!(
            decode_mergeability(&decode(Selection::Mergeability(7), item).unwrap())
                .unwrap()
                .is_none()
        );
        let events = decode(
            Selection::Events(7),
            json!([{"event":"closed","body":"ignored"}]),
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<GitHubPullEvent>(&events)
                .unwrap()
                .event,
            "closed"
        );
        let status = json!({"sha":"head","state":"pending","statuses":[{"updated_at":"now","description":"ignored"}]});
        assert!(decode(Selection::Checks("other"), status.clone()).is_err());
        let encoded = decode(Selection::Checks("head"), status).unwrap();
        assert_eq!(
            serde_json::from_slice::<GitHubStatus>(&encoded)
                .unwrap()
                .statuses
                .len(),
            1
        );
    }
}
