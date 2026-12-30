// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{Result, evidence};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub(crate) fn observe(root: &str) -> Result<()> {
    let root = Path::new(root).canonicalize()?;
    let ready = evidence::read_json(&root.join("ready-for-delivery.json"))?;
    if ready["authority"] != "authenticated Fleet scope and exact case readbacks"
        || ready["scenario"] != "blocked"
    {
        return Err("capture requires a D2 fixture with verified Fleet scope and cases".into());
    }
    let lane = evidence::exact_text(&ready, "lane")?;
    let program = evidence::exact_text(&ready, "program")?;
    let pins = evidence::read_json(&root.join("pins.json"))?;
    let scope = evidence::read_json(&root.join("scope-identity.json"))?;
    if scope["lane"] != lane
        || scope["program"] != program
        || scope["tickets"].as_array().map(Vec::len) != Some(2)
    {
        return Err("capture fixture is outside the exact private mixed-assignment scope".into());
    }
    let tracker = evidence::exact_text(&scope, "tracker_cache")?;
    let board = evidence::exact_text(&pins, "board")?;
    let relay = evidence::exact_text(&pins, "relay")?;
    let socket = fs::read_to_string(root.join("herdr-socket.txt"))?;
    let relay_url = format!("redis+unix://{}", root.join("redis.sock").display());
    let prefix = evidence::exact_text(&scope, "relay_prefix")?;
    let command = |executable: &str| {
        let mut command = Command::new(executable);
        command
            .env("HERDR_SOCKET_PATH", &socket)
            .env("IX_RELAY_CONFIG", root.join("relay.toml"))
            .env("IX_RELAY_URL", &relay_url)
            .env("IX_RELAY_PREFIX", prefix)
            .env("TMPDIR", root.join("t"))
            .env("TMP", root.join("t"))
            .env("TEMP", root.join("t"))
            .env("IX_BOARD_LEDGER_PATH", root.join("fleet.sqlite3"))
            .env("IX_BOARD_CACHE_PATH", tracker);
        command
    };
    let mut output = evidence::output_file(&root.join("d2-exact-native-reads.jsonl"))?;
    evidence::poll_at(
        "the sole D2 opener",
        Duration::from_secs(1800),
        Duration::from_millis(250),
        || {
            if root.join("lead-opener-readback.json").is_file() {
                return Ok(Some(()));
            }
            if root.join("driver-error.json").is_file() {
                return Err("D2 driver stopped before observing its sole opener".into());
            }
            Ok(None)
        },
    )?;
    let deadline = Instant::now() + Duration::from_secs(1800);
    loop {
        let binding = capture(command(relay).args(["work", "--lead", lane, "snapshot"]))?;
        let events = capture(command(board).args([
            "lead",
            "events",
            "--program",
            program,
            "--lane",
            lane,
            "--json",
        ]))?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        writeln!(
            output,
            "{}",
            json!({"sampled_at_ms":now,"lane":lane,"program":program,"native_work":binding,"lead_events":events})
        )?;
        if root.join("lead-turn-complete.json").is_file()
            || root.join("lead-turn-interrupted.json").is_file()
            || root.join("driver-error.json").is_file()
            || Instant::now() >= deadline
        {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(1));
    }
}

fn capture(command: &mut Command) -> Result<Value> {
    let output = command.output()?;
    Ok(json!({
        "exit":output.status.code(),"stdout":String::from_utf8_lossy(&output.stdout),
        "stderr":String::from_utf8_lossy(&output.stderr)
    }))
}
