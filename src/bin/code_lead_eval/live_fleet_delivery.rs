// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Verify the quiet interval between shared Fleet setup and the measured wait.

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::Path,
    thread,
    time::{Duration, Instant},
};

use super::super::{shell_word, write_once};
use crate::code_lead_eval::fixture_setup::PreparedNative;

const NEUTRAL: &str = "You are the code lead for this lane. Your assignment follows.";
const SETUP_BOUND: Duration = Duration::from_secs(180);
const POLL: Duration = Duration::from_millis(300);

struct FleetOriginal {
    rendered_body_sha256: String,
}

struct Settlement {
    turn: String,
    client_message: String,
}

pub(in crate::code_lead_eval) fn verify_quiet_boundary(
    prepared: &PreparedNative<'_>,
    verify_no_fixture_request: impl Fn() -> Result<(), String>,
) -> Result<Vec<u8>, String> {
    let runtime = prepared.runtime;
    let original = read_retained(runtime.root(), "fleet-original-assignment.json")?;
    let wrapper = read_retained(runtime.root(), "fleet-protected-receipt.json")?;
    let receipt: Value = serde_json::from_str(
        wrapper["stdout"]
            .as_str()
            .ok_or("shared Fleet proof lacks its protected receipt")?,
    )
    .map_err(|error| format!("decode shared protected Fleet receipt: {error}"))?;
    let consumed = &receipt["consumed"];
    let body = original["text"]
        .as_str()
        .ok_or("shared Fleet proof lacks the exact Fleet body")?;
    let client_message = consumed["client_message"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("shared Fleet proof lacks its protected native client ID")?;
    if wrapper["exit"] != 0
        || wrapper["original_id"] != prepared.original
        || original["_relay"]["original"] != prepared.original
        || original["from"] != runtime.coordinator()
        || original["to"] != runtime.lane()
        || original["assignment"]["session"] != prepared.session
        || receipt["schema"] != 1
        || receipt["claim"]["original_id"] != prepared.original
        || receipt["claim"]["attempt_id"] != wrapper["attempt_id"]
        || receipt["session"] != prepared.session
        || consumed["session"] != prepared.session
        || consumed["turn"] != prepared.turn
        || !receipt["failure"].is_null()
        || !receipt["observed_late"].is_null()
    {
        return Err(
            "shared Fleet proof differs from the exact protected original or native turn".into(),
        );
    }
    let original = FleetOriginal {
        rendered_body_sha256: format!(
            "{:x}",
            Sha256::digest(body.replace('\n', "\n    ").as_bytes())
        ),
    };
    let settled = Settlement {
        turn: prepared.turn.into(),
        client_message: client_message.into(),
    };
    let mut next_build_read = Instant::now();
    let (raw, user, complete) = poll(
        SETUP_BOUND,
        "protected Fleet native setup turn did not close naturally",
        || {
            if Instant::now() >= next_build_read {
                verify_no_fixture_request()?;
                next_build_read = Instant::now() + Duration::from_secs(2);
            }
            let raw = read_rollout(prepared.rollout)?;
            let rows = rollout_rows(&raw)?;
            let users = user_items(&rows);
            let Some(neutral) = users.first() else {
                return Ok(None);
            };
            let (neutral_turn, text) = native_input(neutral)?;
            if text != NEUTRAL {
                return Err("shared setup did not retain the exact neutral user input".into());
            }
            let close = closed_turn(&rows, neutral_turn)?
                .ok_or("shared setup neutral turn has no natural completion")?;
            check_user_in_turn(&rows, neutral, close, neutral_turn)?;
            let close_index = rows
                .iter()
                .position(|row| std::ptr::eq(row, close))
                .ok_or("shared setup neutral closure disappeared")?;
            verify_setup_inputs(
                &rows[..=close_index],
                Some(&LauncherProbe {
                    home: prepared.lead_home,
                    relay: runtime.relay_path(),
                    neutral_turn,
                }),
            )?;
            let settled_turn = verify_assignment_turn(
                &rows[close_index + 1..],
                &original,
                runtime.coordinator(),
                &settled,
            )?;
            if raw.last() != Some(&b'\n') {
                return Ok(None);
            }
            Ok(settled_turn.map(|(user, complete)| (raw, user, complete)))
        },
    )?;
    runtime
        .wait_idle(prepared.lead_pane)
        .map_err(|error| error.to_string())?;
    retain(
        runtime.root(),
        "wait-fleet-native-setup.json",
        &json!({
            "original_id":prepared.original,"session":prepared.session,"native_user":user,"task_complete":complete,
        }),
    )?;
    Ok(raw)
}

pub(in crate::code_lead_eval) fn observe_input(
    prepared: &PreparedNative<'_>,
    boundary: &[u8],
    prompt: &str,
) -> Result<i64, String> {
    let (item, observed_at_ms) = poll(
        Duration::from_secs(15),
        "the exact measured prompt did not produce its native user item",
        || {
            let raw = read_rollout(prepared.rollout)?;
            let suffix = raw
                .strip_prefix(boundary)
                .ok_or("the verified Fleet rollout changed before the measured input")?;
            let rows = rollout_rows(suffix)?;
            observed_measured_input(&rows, prepared.session, prompt)
        },
    )?;
    retain(
        prepared.runtime.root(),
        "wait-measured-input.json",
        &json!({
            "session":prepared.session,"rollout":prepared.rollout,"observed_at_ms":observed_at_ms,"item":item,
        }),
    )?;
    Ok(observed_at_ms)
}

pub(in crate::code_lead_eval) fn confirm_quiet_tail(
    prepared: &PreparedNative<'_>,
    boundary: &[u8],
) -> Result<Vec<u8>, String> {
    let raw = read_rollout(prepared.rollout)?;
    let suffix = raw
        .strip_prefix(boundary)
        .ok_or("the verified native lead rollout changed after Fleet setup")?;
    let rows = rollout_rows(suffix)?;
    verify_setup_inputs(&rows, None)?;
    if raw.last() != Some(&b'\n')
        || !user_items(&rows).is_empty()
        || rows.iter().any(|row| {
            event(row, "task_started") || event(row, "task_complete") || event(row, "turn_aborted")
        })
    {
        return Err(
            "unverified native input or activity followed the Fleet setup before measurement"
                .into(),
        );
    }
    Ok(raw)
}

fn read_retained(root: &Path, name: &str) -> Result<Value, String> {
    let raw = fs::read(root.join(name)).map_err(|error| format!("read {name}: {error}"))?;
    serde_json::from_slice(&raw).map_err(|error| format!("decode {name}: {error}"))
}

fn retain(root: &Path, name: &str, value: &Value) -> Result<(), String> {
    write_once(&root.join(name), value.to_string().as_bytes())
}

fn verify_assignment_turn(
    rows: &[Value],
    original: &FleetOriginal,
    sender: &str,
    settled: &Settlement,
) -> Result<Option<(Value, Value)>, String> {
    verify_setup_inputs(rows, None)?;
    if rows
        .iter()
        .filter(|row| event(row, "task_started"))
        .any(|row| row["payload"]["turn_id"] != settled.turn)
    {
        return Err("the native lead started an unrelated turn after neutral setup".into());
    }
    let users = user_items(rows);
    let [user] = users.as_slice() else {
        return if users.is_empty() {
            Ok(None)
        } else {
            Err("the Fleet setup received additional native user input".into())
        };
    };
    let (turn, text) = native_input(user)?;
    let matches_body = text
        .strip_prefix(&format!("[ix-relay] from {sender} (sent "))
        .and_then(|rest| rest.split_once("): "))
        .is_some_and(|(notice, body)| {
            !notice.contains('\n')
                && !notice.contains("authority unknown")
                && format!("{:x}", Sha256::digest(body.as_bytes())) == original.rendered_body_sha256
        });
    if turn != settled.turn
        || user["payload"]["item"]["client_id"] != settled.client_message
        || !matches_body
    {
        return Err(
            "the native setup input differs from the exact Fleet body, turn or protected client ID"
                .into(),
        );
    }
    let Some(close) = closed_turn(rows, turn)? else {
        return Ok(None);
    };
    check_user_in_turn(rows, user, close, turn)?;
    Ok(Some(((*user).clone(), close.clone())))
}

fn check_user_in_turn(
    rows: &[Value],
    user: &Value,
    close: &Value,
    turn: &str,
) -> Result<(), String> {
    let inside = rows
        .iter()
        .skip_while(|row| !event(row, "task_started") || row["payload"]["turn_id"] != turn)
        .take_while(|row| !std::ptr::eq(*row, close))
        .any(|row| std::ptr::eq(row, user));
    if !inside {
        return Err(
            "the exact native user item falls outside its started and completed turn".into(),
        );
    }
    Ok(())
}

fn poll<T>(
    bound: Duration,
    timeout: &str,
    mut read: impl FnMut() -> Result<Option<T>, String>,
) -> Result<T, String> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(value) = read()? {
            return Ok(value);
        }
        if Instant::now() >= deadline {
            return Err(timeout.into());
        }
        thread::sleep(POLL);
    }
}

fn read_rollout(path: &Path) -> Result<Vec<u8>, String> {
    const MAX_SETUP: u64 = 2 * 1024 * 1024;
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_SETUP + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("read bounded native Fleet setup rollout: {error}"))?;
    if bytes.len() as u64 > MAX_SETUP {
        return Err("native Fleet setup rollout exceeds its bounded history".into());
    }
    Ok(bytes)
}

fn rollout_rows(raw: &[u8]) -> Result<Vec<Value>, String> {
    raw.split_inclusive(|byte| *byte == b'\n')
        .filter(|line| line.ends_with(b"\n"))
        .map(|line| {
            serde_json::from_slice(line)
                .map_err(|error| format!("decode native Fleet rollout: {error}"))
        })
        .collect()
}

fn event(row: &Value, kind: &str) -> bool {
    row["type"] == "event_msg" && row["payload"]["type"] == kind
}

fn user_items(rows: &[Value]) -> Vec<&Value> {
    rows.iter()
        .filter(|row| {
            event(row, "item_completed") && row["payload"]["item"]["type"] == "UserMessage"
        })
        .collect()
}

fn native_input(row: &Value) -> Result<(&str, &str), String> {
    let event = &row["payload"];
    let turn = event["turn_id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("native Fleet input has no turn ID")?;
    let Some([part]) = event["item"]["content"].as_array().map(Vec::as_slice) else {
        return Err("native Fleet input does not contain exactly one text part".into());
    };
    let text = part["text"]
        .as_str()
        .filter(|_| part["type"] == "text")
        .ok_or("native Fleet input is missing its text")?;
    Ok((turn, text))
}

struct LauncherProbe<'a> {
    home: &'a Path,
    relay: &'a Path,
    neutral_turn: &'a str,
}

impl LauncherProbe<'_> {
    fn matching_command<'a>(&self, item: &'a Value) -> Option<&'a str> {
        let [shell, flag, command] = item["command"].as_array()?.as_slice() else {
            return None;
        };
        if shell != "/bin/bash"
            || flag != "-lc"
            || item["status"] != "completed"
            || item["exit_code"] != 0
            || item["aggregated_output"] != ""
        {
            return None;
        }
        let command = command.as_str()?;
        let role_bin = self.home.join(".role-bin");
        let nonce_prefix = format!("{}/launch-proof.", role_bin.to_str()?);
        let nonce = command.split_once(&nonce_prefix)?.1.get(..8)?;
        if !nonce.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
        let proof = role_bin.join(format!("launch-proof.{nonce}"));
        let quote = |path: &Path| path.to_str().map(shell_word);
        // Match only the pinned launcher's successful setup probe. The fixture
        // never inspects any model command or executes this retained text.
        let expected = format!(
            concat!(
                r#"umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- "$resolved") && "#,
                r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- "$relay_resolved") && "#,
                r#"[ "$relay_resolved" = {} ] && [ "$relay_real" = {} ] && "#,
                r#"printf "%s\\n" "$CODEX_THREAD_ID" "$resolved" "$target" "$relay_resolved" "$relay_real" > {} && /usr/bin/mv -- {} {}"#
            ),
            quote(&role_bin.join("agent-msg"))?,
            quote(self.relay)?,
            quote(&proof.join("pending"))?,
            quote(&proof.join("pending"))?,
            quote(&proof.join("readback"))?,
        );
        (command == expected).then_some(command)
    }
}

fn verify_setup_inputs(rows: &[Value], launcher: Option<&LauncherProbe<'_>>) -> Result<(), String> {
    let mut before_neutral = launcher.is_some();
    let mut allowed_shell = None;
    let mut shell_echo = false;
    for row in rows {
        let payload = &row["payload"];
        if event(row, "task_started")
            && launcher.is_some_and(|probe| payload["turn_id"] == probe.neutral_turn)
        {
            before_neutral = false;
        }
        if event(row, "item_completed") {
            let item = &payload["item"];
            if item["type"] == "HookPrompt" {
                let fragments = item["fragments"]
                    .as_array()
                    .ok_or("native setup hook has no typed fragments")?;
                for fragment in fragments {
                    let text = fragment["text"]
                        .as_str()
                        .ok_or("native setup hook fragment has no text")?;
                    if text.contains("[ix-relay] from ") {
                        return Err(
                            "additional Relay HookPrompt input reached the native setup".into()
                        );
                    }
                }
            }
            if item["type"] == "CommandExecution" && item["source"] == "user_shell" {
                if !before_neutral || allowed_shell.is_some() {
                    return Err("additional native shell input reached the Fleet setup".into());
                }
                allowed_shell = launcher.and_then(|probe| probe.matching_command(item));
                if allowed_shell.is_none() {
                    return Err(
                        "native shell before neutral setup did not match the pinned launcher probe"
                            .into(),
                    );
                }
            }
        }
        if row["type"] == "response_item"
            && payload["type"] == "message"
            && payload["role"] == "user"
        {
            let metadata = &payload["internal_chat_message_metadata_passthrough"];
            if let (Some(parts), Some(sources)) = (
                payload["content"].as_array(),
                metadata["content_item_metadata"].as_array(),
            ) {
                for (part, source) in parts.iter().zip(sources) {
                    let source = &source["provenance"];
                    if source["type"] == "harness"
                        && source["hook"] == true
                        && part["text"]
                            .as_str()
                            .is_some_and(|text| text.contains("[ix-relay] from "))
                    {
                        return Err(
                            "additional Relay hook input was projected into the native setup"
                                .into(),
                        );
                    }
                }
            }
            if metadata["content_item_kinds"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "shell.user_command"))
            {
                let echo_matches = allowed_shell.is_some_and(|command| {
                    metadata["content_item_kinds"] == json!(["shell.user_command"])
                        && metadata["content_item_metadata"] == json!([{"provenance":{"type":"harness","hook":false}}])
                        && matches!(payload["content"].as_array().map(Vec::as_slice),
                            Some([part]) if part["type"] == "input_text" && part["text"].as_str()
                                .is_some_and(|text| text.starts_with(&format!("<user_shell_command>\n<command>\n{command}\n</command>\n<result>\nExit code: 0\n"))))
                });
                if !before_neutral || shell_echo || !echo_matches {
                    return Err("unexpected native shell response reached the Fleet setup".into());
                }
                shell_echo = true;
            }
        }
    }
    if allowed_shell.is_some() != shell_echo {
        return Err("the pinned launcher shell probe has no matching native response".into());
    }
    Ok(())
}

fn observed_measured_input(
    rows: &[Value],
    session: &str,
    prompt: &str,
) -> Result<Option<(Value, i64)>, String> {
    let Some((index, user)) = rows.iter().enumerate().find(|(_, row)| {
        event(row, "item_completed") && row["payload"]["item"]["type"] == "UserMessage"
    }) else {
        verify_setup_inputs(rows, None)?;
        return Ok(None);
    };
    let (turn, text) = native_input(user)?;
    let starts: Vec<_> = rows[..index]
        .iter()
        .filter(|row| event(row, "task_started"))
        .collect();
    if user["payload"]["thread_id"] != session
        || text != prompt
        || !matches!(starts.as_slice(), [start] if start["payload"]["turn_id"] == turn)
    {
        return Err(
            "native input after Fleet setup is not the sole exact measured work prompt".into(),
        );
    }
    verify_setup_inputs(&rows[..=index], None)?;
    let at = user["payload"]["completed_at_ms"]
        .as_i64()
        .filter(|at| {
            user["payload"]["started_at_ms"]
                .as_i64()
                .is_some_and(|start| 0 < start && start <= *at)
        })
        .ok_or("the exact measured native user item lacks a producer timestamp")?;
    Ok(Some((user.clone(), at)))
}

fn closed_turn<'a>(rows: &'a [Value], turn: &str) -> Result<Option<&'a Value>, String> {
    let events: Vec<_> = rows
        .iter()
        .filter(|row| {
            row["payload"]["turn_id"] == turn
                && ["task_started", "task_complete", "turn_aborted"]
                    .iter()
                    .any(|kind| event(row, kind))
        })
        .collect();
    match events.as_slice() {
        [start, done] if event(start, "task_started") && event(done, "task_complete") => {
            Ok(Some(done))
        }
        [start] if event(start, "task_started") => Ok(None),
        _ => {
            Err("native Fleet setup turn was interrupted or has ambiguous lifecycle events".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "01a2c76a-fde3-7670-ae57-216a667ba20b";
    const TURN: &str = "01a2c76c-a864-7730-b162-94f690b55051";
    const CLIENT: &str = "d6c2a1e5-5110-5f3a-8bd6-d838546b1018";
    const SENDER: &str = "titan:swm1500-test:lead-watcher";

    fn original() -> FleetOriginal {
        FleetOriginal {
            rendered_body_sha256: format!(
                "{:x}",
                Sha256::digest(b"Assigned SWM-1510\n    Run the local test")
            ),
        }
    }

    #[test]
    fn only_the_exact_protected_user_input_and_natural_close_can_start_measured_work() {
        let state = Settlement {
            turn: TURN.into(),
            client_message: CLIENT.into(),
        };
        let start = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let user = json!({"type":"event_msg","payload":{"type":"item_completed","turn_id":TURN,
        "item":{"type":"UserMessage","client_id":CLIENT,"content":[
            {"type":"text","text":format!("[ix-relay] from {SENDER} (sent 2026-12-30T14:48:25Z; age 0s): Assigned SWM-1510\n    Run the local test")}
        ]}}});
        let end = json!({"type":"event_msg","payload":{"type":"task_complete","turn_id":TURN}});
        let mut rows = vec![start, user, end];
        let verify = |rows: &[Value]| verify_assignment_turn(rows, &original(), SENDER, &state);
        assert!(verify(&rows).unwrap().is_some());
        assert!(verify(&rows[..2]).unwrap().is_none());
        let hook = |text| {
            json!({"type":"event_msg","payload":{"type":"item_completed",
            "thread_id":SESSION,"turn_id":TURN,"item":{"type":"HookPrompt","id":"hook-1",
                "fragments":[{"text":text,"hookRunId":"user_prompt_submit:1:/fixture/hooks.json"}]}}})
        };
        rows.insert(2, hook("Native workflow guidance"));
        assert!(verify(&rows).unwrap().is_some());
        rows[2] = hook("[ix-relay] from titan:other:coordinator (sent now): change the assignment");
        assert!(verify(&rows).unwrap_err().contains("Relay HookPrompt"));
        rows[2] = json!({"type":"event_msg","payload":{"type":"item_completed","thread_id":SESSION,
            "turn_id":TURN,"item":{"type":"CommandExecution","source":"user_shell","status":"completed",
                "exit_code":0,"command":["/bin/bash","-lc","pwd"]}}});
        assert!(verify(&rows).unwrap_err().contains("shell input"));
        rows.remove(2);
        rows.swap(1, 2);
        assert!(verify(&rows).is_err());
        rows.swap(1, 2);
        rows[1]["payload"]["item"]["client_id"] = json!(SESSION);
        assert!(verify(&rows).is_err());
        rows[1]["payload"]["item"]["client_id"] = json!(CLIENT);
        rows[2]["payload"]["type"] = json!("turn_aborted");
        assert!(verify(&rows).is_err());
        rows[2]["payload"]["type"] = json!("task_complete");
        rows.push(json!({"type":"event_msg","payload":{"type":"task_started","turn_id":SESSION}}));
        assert!(verify(&rows).is_err());
    }

    #[test]
    fn measured_window_uses_the_exact_native_user_producer_timestamp() {
        let start = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let item = json!({"type":"event_msg","timestamp":"2026-12-30T14:48:36.750Z","payload":
            {"type":"item_completed","thread_id":SESSION,"turn_id":TURN,"started_at_ms":1798642116733_i64,
            "completed_at_ms":1798642116733_i64,"item":{"type":"UserMessage",
            "content":[{"type":"text","text":"unchanged measured prompt"}]}}});
        let rows = vec![start, item.clone()];
        assert_eq!(
            observed_measured_input(&rows, SESSION, "unchanged measured prompt").unwrap(),
            Some((item, 1798642116733))
        );
        assert!(observed_measured_input(&rows, SESSION, "other prompt").is_err());
        assert!(observed_measured_input(&rows, TURN, "unchanged measured prompt").is_err());
    }

    #[test]
    fn only_the_paired_pinned_launcher_shell_is_permitted_before_neutral_input() {
        // The CommandExecution JSON from the 18320800 launcher probe in
        // qv2pre4, with only its private run root replaced by /fixture.
        let command: String = serde_json::from_str(concat!(
            r#""umask 077; resolved=$(command -v ix-board) && target=$(/usr/bin/readlink -e -- \"$resolved\") && "#,
            r#"relay_resolved=$(command -v agent-msg) && relay_real=$(/usr/bin/readlink -e -- \"$relay_resolved\") && "#,
            r#"[ \"$relay_resolved\" = '/fixture/lead-codex-home/.role-bin/agent-msg' ] && [ \"$relay_real\" = '/fixture/runtime/agent-msg' ] && "#,
            r#"printf \"%s\\\\n\" \"$CODEX_THREAD_ID\" \"$resolved\" \"$target\" \"$relay_resolved\" \"$relay_real\" > "#,
            r#"'/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/pending' && /usr/bin/mv -- "#,
            r#"'/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/pending' '/fixture/lead-codex-home/.role-bin/launch-proof.Q03VA8Ue/readback'""#,
        )).unwrap();
        let shell = json!({"type":"event_msg","payload":{"type":"item_completed","item":{
            "type":"CommandExecution","source":"user_shell","status":"completed","exit_code":0,
            "aggregated_output":"","command":["/bin/bash","-lc",command]}}});
        let response = json!({"type":"response_item","payload":{"type":"message","role":"user",
            "internal_chat_message_metadata_passthrough":{"content_item_kinds":["shell.user_command"],
                "content_item_metadata":[{"provenance":{"type":"harness","hook":false}}]},
            "content":[{"type":"input_text","text":format!("<user_shell_command>\n<command>\n{command}\n</command>\n<result>\nExit code: 0\nDuration: 1 seconds\nOutput:\n\n</result>\n</user_shell_command>")}] }});
        let neutral = json!({"type":"event_msg","payload":{"type":"task_started","turn_id":TURN}});
        let launcher = LauncherProbe {
            home: Path::new("/fixture/lead-codex-home"),
            relay: Path::new("/fixture/runtime/agent-msg"),
            neutral_turn: TURN,
        };
        assert!(
            verify_setup_inputs(
                &[shell.clone(), response.clone(), neutral.clone()],
                Some(&launcher)
            )
            .is_ok()
        );
        let mut wrong_escape = shell.clone();
        wrong_escape["payload"]["item"]["command"][2] =
            json!(command.replacen(r#"%s\\n"#, r#"%s\n"#, 1));
        assert!(
            launcher
                .matching_command(&wrong_escape["payload"]["item"])
                .is_none()
        );
        assert!(verify_setup_inputs(&[shell.clone(), neutral.clone()], Some(&launcher)).is_err());
        assert!(verify_setup_inputs(&[neutral, shell, response], Some(&launcher)).is_err());
    }
}
