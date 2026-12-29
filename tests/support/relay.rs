// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A throwaway Redis relay holding program documents, for CLI tests of commands that read
//! programs. Each fixture is an isolated container or local Redis process, removed on drop.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use ix_board::program_review::ProgramScope;
use relay_core::Relay;

/// The relay key prefix the fixture uses.
pub const PREFIX: &str = "t:";

/// A running throwaway relay.
pub struct TestRelay {
    container: Option<String>,
    server: Option<Child>,
    scratch: Option<tempfile::TempDir>,
    /// Private to this test when using an external Redis.
    pub prefix: String,
    /// `redis://` URL of the relay.
    pub url: String,
}

impl TestRelay {
    /// Uses an isolated namespace on IX_RELAY_TEST_URL or starts the usual Docker fixture.
    pub fn isolated(programs: impl IntoIterator<Item = ProgramScope>) -> Self {
        let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
            return Self::with_programs(programs);
        };
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Self {
            container: None,
            server: None,
            scratch: None,
            prefix: format!("test:{}:{nonce}:", std::process::id()),
            url,
        }
        .seed(programs)
    }

    /// Starts a relay holding `programs`.
    pub fn with_programs(programs: impl IntoIterator<Item = ProgramScope>) -> Self {
        // The server stops itself after ten minutes, so a fixture that is never dropped (a
        // shared one) is still removed.
        let out = Command::new("docker")
            .args([
                "run",
                "-d",
                "--rm",
                "-p",
                "127.0.0.1::6379",
                "redis:7",
                "timeout",
                "600",
                "redis-server",
            ])
            .output();
        let me = match out {
            Ok(out) if out.status.success() => {
                let container = String::from_utf8(out.stdout).unwrap().trim().to_owned();
                let port = Command::new("docker")
                    .args(["port", &container, "6379/tcp"])
                    .output()
                    .unwrap();
                let port: u16 = String::from_utf8(port.stdout)
                    .unwrap()
                    .lines()
                    .next()
                    .and_then(|line| line.rsplit(':').next())
                    .and_then(|port| port.trim().parse().ok())
                    .expect("mapped port");
                Self {
                    container: Some(container),
                    server: None,
                    scratch: None,
                    prefix: PREFIX.to_owned(),
                    url: format!("redis://127.0.0.1:{port}"),
                }
            }
            _ => {
                let scratch = tempfile::tempdir().expect("Redis socket directory");
                let socket = scratch.path().join("redis.sock");
                let server = Command::new("redis-server")
                    .args([
                        "--port",
                        "0",
                        "--unixsocket",
                        socket.to_str().expect("Redis socket path is UTF-8"),
                        "--unixsocketperm",
                        "700",
                        "--save",
                        "",
                        "--appendonly",
                        "no",
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                    .expect("docker or redis-server for the relay test fixture");
                Self {
                    container: None,
                    server: Some(server),
                    scratch: Some(scratch),
                    prefix: PREFIX.to_owned(),
                    url: format!("redis+unix://{}", socket.display()),
                }
            }
        };
        me.seed(programs)
    }

    fn seed(self, programs: impl IntoIterator<Item = ProgramScope>) -> Self {
        let mut relay = self.connect();
        for program in programs {
            let body = program.to_body().unwrap();
            relay
                .put_program_doc(&program.program, None, &body, "test")
                .unwrap();
        }
        self
    }

    /// One relay per test binary holding `programs`, started on first use.
    pub fn shared(programs: impl FnOnce() -> Vec<ProgramScope>) -> &'static Self {
        static SHARED: std::sync::OnceLock<TestRelay> = std::sync::OnceLock::new();
        SHARED.get_or_init(|| Self::with_programs(programs()))
    }

    /// A connection with the fixture prefix.
    pub fn connect(&self) -> Relay {
        for _ in 0..100 {
            if let Ok(mut relay) = Relay::connect(&self.url, Duration::from_secs(5))
                && relay.program_docs().is_ok()
            {
                return relay.with_prefix(self.prefix.clone());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("redis did not come up");
    }

    /// The program store over this relay.
    pub fn store(&self) -> ix_board::program_store::RelayStore {
        ix_board::program_store::RelayStore::open(&self.url, &self.prefix, Duration::from_secs(5))
            .expect("program store")
    }

    /// Points a command at this relay, with no relay configuration file.
    pub fn env<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        command
            .env("IX_RELAY_URL", &self.url)
            .env("IX_RELAY_PREFIX", &self.prefix)
            .env("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml")
    }

    /// The environment pairs of [`Self::env`].
    pub fn vars(&self) -> [(&'static str, String); 3] {
        [
            ("IX_RELAY_URL", self.url.clone()),
            ("IX_RELAY_PREFIX", self.prefix.clone()),
            ("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml".to_owned()),
        ]
    }
}

impl Drop for TestRelay {
    fn drop(&mut self) {
        if let Some(container) = &self.container {
            let _ = Command::new("docker")
                .args(["rm", "-f", container])
                .output();
        }
        if let Some(server) = &mut self.server {
            let _ = server.kill();
            let _ = server.wait();
        }
        let Ok(mut conn) = redis::Client::open(self.url.as_str())
            .and_then(|client| client.get_connection_with_timeout(Duration::from_secs(5)))
        else {
            return;
        };
        let mut cursor = 0_u64;
        loop {
            let Ok((next, keys)): Result<(u64, Vec<String>), _> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(format!("{}*", self.prefix))
                .arg("COUNT")
                .arg(1000)
                .query(&mut conn)
            else {
                return;
            };
            if !keys.is_empty() {
                let _ = redis::cmd("DEL").arg(keys).exec(&mut conn);
            }
            if next == 0 {
                return;
            }
            cursor = next;
        }
    }
}
