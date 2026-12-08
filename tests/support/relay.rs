// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A throwaway relay (Redis in `docker`, redis:7) holding program documents, for CLI tests of
//! commands that read programs. Each fixture is its own container, removed on drop.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;
use std::time::Duration;

use ix_board::program_review::ProgramScope;
use relay_core::Relay;

/// The relay key prefix the fixture uses.
pub const PREFIX: &str = "t:";

/// A running throwaway relay.
pub struct TestRelay {
    container: String,
    /// `redis://` URL of the relay.
    pub url: String,
}

impl TestRelay {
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
            .output()
            .expect("docker");
        assert!(out.status.success(), "docker run failed");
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
        let me = Self {
            container,
            url: format!("redis://127.0.0.1:{port}"),
        };
        let mut relay = me.connect();
        for program in programs {
            let body = program.to_body().unwrap();
            relay
                .put_program_doc(&program.program, None, &body, "test")
                .unwrap();
        }
        me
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
                return relay.with_prefix(PREFIX.to_owned());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        panic!("redis did not come up");
    }

    /// The program store over this relay.
    pub fn store(&self) -> ix_board::program_store::RelayStore {
        ix_board::program_store::RelayStore::open(&self.url, PREFIX, Duration::from_secs(5))
            .expect("program store")
    }

    /// Points a command at this relay, with no relay configuration file.
    pub fn env<'a>(&self, command: &'a mut Command) -> &'a mut Command {
        command
            .env("IX_RELAY_URL", &self.url)
            .env("IX_RELAY_PREFIX", PREFIX)
            .env("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml")
    }

    /// The environment pairs of [`Self::env`].
    pub fn vars(&self) -> [(&'static str, String); 3] {
        [
            ("IX_RELAY_URL", self.url.clone()),
            ("IX_RELAY_PREFIX", PREFIX.to_owned()),
            ("IX_RELAY_CONFIG", "/nonexistent/ix-relay.toml".to_owned()),
        ]
    }
}

impl Drop for TestRelay {
    fn drop(&mut self) {
        let _ = Command::new("docker")
            .args(["rm", "-f", &self.container])
            .output();
    }
}
