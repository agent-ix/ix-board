// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeSet;

use serde_json::Value;

#[derive(Clone, Copy)]
pub(super) enum Receipt {
    Direct,
    Custom,
}

impl Receipt {
    pub(super) fn for_call(payload: &Value) -> Option<Self> {
        match payload["type"].as_str()? {
            "function_call" => Some(Self::Direct),
            "custom_tool_call" => Some(Self::Custom),
            _ => None,
        }
    }

    /// Collect request references from the native output record, never the tool call input.
    pub(super) fn requests(self, payload: &Value) -> BTreeSet<String> {
        let output_kind = match self {
            Self::Direct => "function_call_output",
            Self::Custom => "custom_tool_call_output",
        };
        let mut requests = BTreeSet::new();
        if payload["type"] != output_kind {
            return requests;
        }
        let output = &payload["output"];
        if let Some(output) = output.as_str() {
            collect_output(output, &mut requests);
        } else if let Some(parts) = output.as_array() {
            for text in parts
                .iter()
                .filter(|item| item["type"] == "input_text" || item["type"] == "output_text")
                .filter_map(|item| item["text"].as_str())
            {
                collect_output(text, &mut requests);
            }
        } else if output.is_object() {
            collect_value(output, &mut requests);
        }
        requests
    }
}

fn collect_output(output: &str, requests: &mut BTreeSet<String>) {
    // Decode the JSON envelopes printed by native tools so escaped newlines and
    // nested command results have the same request-token boundaries as stdout.
    if let Ok(value) = serde_json::from_str::<Value>(output) {
        collect_value(&value, requests);
    } else {
        collect_tokens(output, requests);
    }
}

fn collect_value(value: &Value, requests: &mut BTreeSet<String>) {
    match value {
        Value::Object(fields) => {
            for (key, value) in fields {
                if key == "request_id"
                    && let Some(id) = value.as_str().filter(|id| valid_token(id))
                {
                    requests.insert(id.to_owned());
                }
                collect_value(value, requests);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| collect_value(item, requests)),
        Value::String(text) => collect_tokens(text, requests),
        _ => {}
    }
}

fn collect_tokens(text: &str, requests: &mut BTreeSet<String>) {
    for token in text.split(|ch: char| !(ch.is_ascii_alphanumeric() || "_-:=".contains(ch))) {
        let (label, token) = token.split_once('=').unwrap_or(("", token));
        let id = if matches!(label, "request" | "request_id") {
            valid_token(token).then_some(token)
        } else {
            (|| {
                let (_, suffix) = token.rsplit_once(':')?;
                let number = suffix.strip_prefix('r')?;
                (!number.is_empty()
                    && number.bytes().all(|b| b.is_ascii_digit())
                    && valid_token(token))
                .then_some(token)
            })()
        };
        if let Some(id) = id {
            requests.insert(id.to_owned());
        }
    }
}

fn valid_token(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b":_-".contains(&b))
}
