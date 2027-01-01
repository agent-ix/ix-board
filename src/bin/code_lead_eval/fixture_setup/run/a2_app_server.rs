// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    os::unix::net::UnixStream,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use tungstenite::{Message, WebSocket, client::client_with_config, protocol::WebSocketConfig};

use super::{Result, evidence};

const RPC_TIMEOUT: Duration = Duration::from_secs(10);
const TURN_TIMEOUT: Duration = Duration::from_secs(90);
const MAX_FRAME_BYTES: usize = 256 * 1024;

pub(super) struct Connection(WebSocket<UnixStream>);

pub(super) struct Exchange {
    pub(super) request: Value,
    pub(super) response: Value,
    pub(super) request_bytes: String,
    pub(super) response_bytes: String,
    pub(super) observed_ms: i64,
}

impl Connection {
    pub(super) fn connect(stream: UnixStream, pid: u32, home: &Path) -> Result<Self> {
        verify_peer(&stream, pid)?;
        stream.set_read_timeout(Some(RPC_TIMEOUT))?;
        stream.set_write_timeout(Some(RPC_TIMEOUT))?;
        let limits = WebSocketConfig::default()
            .max_message_size(Some(MAX_FRAME_BYTES))
            .max_frame_size(Some(MAX_FRAME_BYTES));
        let (wire, _) = client_with_config("ws://localhost/", stream, Some(limits))
            .map_err(|error| format!("open native Codex WebSocket: {error}"))?;
        let mut connection = Self(wire);
        let reply = connection.request(
            1,
            "initialize",
            json!({
                "clientInfo":{"name":"ix-board-lead-eval","version":env!("CARGO_PKG_VERSION")},
                "capabilities":{"experimentalApi":true},
            }),
        )?;
        if reply.response["result"]["codexHome"]
            .as_str()
            .map(Path::new)
            != Some(home)
        {
            return Err("native Codex app-server opened a different role home".into());
        }
        connection
            .0
            .send(Message::Text(r#"{"method":"initialized"}"#.into()))?;
        Ok(connection)
    }

    pub(super) fn request(&mut self, id: u8, method: &str, params: Value) -> Result<Exchange> {
        let request = json!({"id":id,"method":method,"params":params});
        let request_bytes = serde_json::to_string(&request)?;
        self.0.send(Message::Text(request_bytes.as_str().into()))?;
        let deadline = Instant::now() + RPC_TIMEOUT;
        loop {
            let (response, response_bytes) = self.read(deadline)?;
            if response["id"].is_null() {
                continue;
            }
            if response["id"] != id || !response["method"].is_null() {
                return Err(
                    "native Codex app-server produced an unexpected request or reply".into(),
                );
            }
            if !response["result"].is_object() || !response["error"].is_null() {
                let code = response["error"]["code"].as_i64();
                return Err(
                    format!("native Codex app-server refused {method} with code {code:?}").into(),
                );
            }
            return Ok(Exchange {
                request,
                response,
                request_bytes,
                response_bytes,
                observed_ms: i64::try_from(
                    SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
                )?,
            });
        }
    }

    pub(super) fn completed_turn(&mut self, thread: &str, turn: &str) -> Result<String> {
        let deadline = Instant::now() + TURN_TIMEOUT;
        loop {
            let (message, raw) = self.read(deadline)?;
            if !message["id"].is_null() {
                return Err("native Codex requested client action during the neutral turn".into());
            }
            if message["method"] == "turn/completed" {
                let params = &message["params"];
                if params["threadId"] != thread
                    || params["turn"]["id"] != turn
                    || params["turn"]["status"] != "completed"
                    || !params["turn"]["error"].is_null()
                {
                    return Err("native Codex did not finish the exact neutral root turn".into());
                }
                return Ok(raw);
            }
        }
    }

    fn read(&mut self, deadline: Instant) -> Result<(Value, String)> {
        loop {
            let timeout = deadline
                .checked_duration_since(Instant::now())
                .filter(|duration| !duration.is_zero())
                .ok_or("native Codex observation timed out")?;
            self.0.get_ref().set_read_timeout(Some(timeout))?;
            match self.0.read()? {
                Message::Text(frame) => {
                    return Ok((serde_json::from_str(&frame)?, frame.to_string()));
                }
                Message::Ping(_) | Message::Pong(_) => self.0.flush()?,
                _ => return Err("native Codex app-server closed or sent a non-JSON frame".into()),
            }
        }
    }
}

impl Exchange {
    pub(super) fn record(&self, root: &Path, name: &str) -> Result<()> {
        evidence::write_once(
            &root.join(format!("a2-{name}-request.json")),
            self.request_bytes.as_bytes(),
        )?;
        evidence::write_once(
            &root.join(format!("a2-{name}-response.json")),
            self.response_bytes.as_bytes(),
        )
    }

    pub(super) fn thread(&self) -> Result<&str> {
        exact_id(&self.response["result"]["thread"])
    }

    pub(super) fn turn(&self) -> Result<&str> {
        exact_id(&self.response["result"]["turn"])
    }
}

fn exact_id(value: &Value) -> Result<&str> {
    let id = evidence::exact_text(value, "id")?;
    evidence::looks_like_uuid(id)
        .then_some(id)
        .ok_or_else(|| "native Codex returned a malformed thread or turn identity".into())
}

fn verify_peer(stream: &UnixStream, expected: u32) -> Result<()> {
    let peer = rustix::net::sockopt::socket_peercred(stream)?;
    if u32::try_from(peer.pid.as_raw_pid())? != expected || peer.uid != rustix::process::geteuid() {
        return Err(
            "private app-server socket peer differs from the foreground Codex process".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[trace("FR-057-AC-20")]
    #[test]
    fn another_process_cannot_supply_the_loaded_hook_inventory() {
        let (probe, _peer) = UnixStream::pair().unwrap();
        let pid = std::process::id();
        assert!(verify_peer(&probe, pid).is_ok());
        assert!(verify_peer(&probe, pid + 1).is_err());
    }
}
