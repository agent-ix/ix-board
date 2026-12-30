// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::HashSet;

use serde_json::{Deserializer, Value};

use super::request_id;

#[derive(Clone, Copy)]
pub(super) enum Receipt {
    Direct,
    ScriptJson,
    ScriptText,
    LegacyChild,
}

pub(super) fn submission(payload: &Value, lane: &str, ticket: &str) -> Option<Receipt> {
    let name = payload["name"].as_str()?.rsplit('.').next()?;
    let (command, receipt) = match (payload["type"].as_str()?, name) {
        ("function_call", "exec_command") => {
            let arguments = &payload["arguments"];
            let arguments = match arguments.as_str() {
                Some(json) => serde_json::from_str(json).ok()?,
                None => arguments.clone(),
            };
            (arguments["cmd"].as_str()?.to_owned(), Receipt::Direct)
        }
        ("custom_tool_call", "exec") => script_submission(payload["input"].as_str()?)?,
        _ => return None,
    };
    command_matches(&command, lane, ticket).then_some(receipt)
}

fn command_matches(command: &str, lane: &str, ticket: &str) -> bool {
    // Match plain invocation words, without interpreting shell syntax.
    if command.contains([
        '\n', '\r', ';', '&', '|', '$', '`', '<', '>', '\'', '"', '\\', '*', '?', '[', ']', '~',
        '{', '}', '(', ')', '#',
    ]) {
        return false;
    }
    let mut words = command.split_ascii_whitespace();
    if words.next().and_then(|word| word.rsplit('/').next()) != Some("ix-build")
        || !matches!(words.next(), Some("submit" | "run"))
    {
        return false;
    }
    let options: Vec<_> = words.take_while(|word| *word != "--").collect();
    let owners = option_values(&options, "--owner");
    option_values(&options, "--ticket") == [Some(ticket)]
        && (owners.is_empty() || owners == [Some(lane)])
}

fn option_values<'a>(options: &[&'a str], name: &str) -> Vec<Option<&'a str>> {
    options
        .iter()
        .enumerate()
        .filter_map(|(index, word)| {
            if *word == name {
                Some(options.get(index + 1).copied())
            } else {
                word.strip_prefix(name)
                    .and_then(|rest| rest.strip_prefix('='))
                    .map(Some)
            }
        })
        .collect()
}

fn script_submission(input: &str) -> Option<(String, Receipt)> {
    // Interpret only the observed single-command wrappers. Never evaluate code.
    let input = input.trim().trim_end_matches(';').trim_end();
    if let Some(arguments) = input.strip_prefix("await exec_command(") {
        let (command, rest) = literal_command(arguments)?;
        return (rest.trim() == ")").then_some((command, Receipt::LegacyChild));
    }
    let (binding, rest) = input.split_once('=')?;
    let mut binding = binding.split_ascii_whitespace();
    if binding.next()? != "const" {
        return None;
    }
    let name = binding.next()?;
    if binding.next().is_some() || !is_identifier(name) {
        return None;
    }
    let arguments = rest
        .trim_start()
        .strip_prefix("await tools.exec_command(")?;
    let (command, rest) = literal_command(arguments)?;
    let print = rest
        .trim_start()
        .strip_prefix(')')?
        .trim_start()
        .strip_prefix(';')?
        .trim();
    if print == format!("text(JSON.stringify({name}))") {
        return Some((command, Receipt::ScriptJson));
    }
    let (stdout, exit_code) = print.split_once(';')?;
    (stdout.trim() == format!("text({name}.output)")
        && exit_code.trim() == format!("text(`exit_code=${{{name}.exit_code}}`)"))
    .then_some((command, Receipt::ScriptText))
}

fn is_identifier(input: &str) -> bool {
    let mut bytes = input.bytes();
    bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn literal_command(input: &str) -> Option<(String, &str)> {
    let mut input = input.trim_start().strip_prefix('{')?;
    let mut keys = HashSet::new();
    let mut command = None;
    loop {
        let (key, value) = input.trim_start().split_once(':')?;
        let key = key.trim();
        let key = if let Some(quoted) = key.strip_prefix('"') {
            quoted.strip_suffix('"')?
        } else {
            key
        };
        if !is_identifier(key) || !keys.insert(key) {
            return None;
        }
        let value = value.trim_start();
        let mut json = Deserializer::from_str(value).into_iter::<Value>();
        let literal = json.next()?.ok()?;
        if !(literal.is_string() || literal.is_boolean() || literal.is_number()) {
            return None;
        }
        if key == "cmd" {
            command = Some(literal.as_str()?.to_owned());
        }
        let rest = value[json.byte_offset()..].trim_start();
        if let Some(end) = rest.strip_prefix('}') {
            return Some((command?, end));
        }
        input = rest.strip_prefix(',')?;
    }
}

impl Receipt {
    pub(super) fn request(self, payload: &Value) -> Option<String> {
        let output = &payload["output"];
        match self {
            Self::Direct if payload["type"] == "function_call_output" => {
                request_id(output.as_str()?)
            }
            Self::LegacyChild if payload["type"] == "custom_tool_call_output" => {
                let text = output.as_str().map(str::to_owned).or_else(|| {
                    output
                        .as_array()?
                        .iter()
                        .map(text_item)
                        .collect::<Option<String>>()
                })?;
                request_id(&text)
            }
            Self::ScriptJson | Self::ScriptText if payload["type"] == "custom_tool_call_output" => {
                let parts = output.as_array()?;
                let (header, result) = parts.split_first()?;
                let header = text_item(header)?;
                if !header.starts_with("Script completed\n") || !header.ends_with("\nOutput:\n") {
                    return None;
                }
                match (self, result) {
                    (Self::ScriptJson, [result]) => {
                        let result: Value = serde_json::from_str(text_item(result)?).ok()?;
                        if result["exit_code"].as_i64()? != 0 {
                            return None;
                        }
                        single_request(result["output"].as_str()?)
                    }
                    (Self::ScriptText, [stdout, status])
                        if text_item(status)?.trim() == "exit_code=0" =>
                    {
                        single_request(text_item(stdout)?)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

fn text_item(item: &Value) -> Option<&str> {
    (item["type"] == "input_text")
        .then(|| item["text"].as_str())
        .flatten()
}

fn single_request(output: &str) -> Option<String> {
    let mut ids = output
        .split_ascii_whitespace()
        .filter_map(|word| word.strip_prefix("request="));
    let request = ids.next()?;
    (!request.is_empty() && ids.next().is_none()).then(|| request.to_owned())
}
