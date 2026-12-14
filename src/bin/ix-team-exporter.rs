// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Cached Prometheus metrics for explicitly configured operational teams.
#![forbid(unsafe_code)]
use clap::Parser;
use ix_board::session_cost::{Collector as SessionCost, SessionCostConfig, TrackerKeys};
use ix_board::team_metrics::{Collector, Config, Error, now_ms};
use ix_trace_rs::implements;
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::PathBuf,
    sync::{Arc, RwLock, mpsc},
    thread,
    time::{Duration, Instant},
};

#[derive(Parser)]
#[command(
    version,
    about = "Export bounded operational-team flow and effort metrics"
)]
struct Args {
    /// Version-one configuration JSON, containing only credential references/paths.
    #[arg(long)]
    config: PathBuf,
    /// Validate configuration and exit without source reads or persistent writes.
    #[arg(long)]
    check_config: bool,
}
struct Cache {
    metrics: String,
    updated: Instant,
    stale_after: Duration,
}
#[implements("FR-033-AC-8")]
fn serve(mut stream: TcpStream, cache: &RwLock<Cache>) -> Result<(), Error> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut bytes = Vec::with_capacity(1024);
    let deadline = Instant::now() + Duration::from_secs(2);
    let line_end = loop {
        if let Some(end) = bytes.windows(2).position(|part| part == b"\r\n") {
            break end;
        }
        if bytes.len() >= 4096 || Instant::now() >= deadline {
            return Err(Error::Invalid("HTTP request line exceeded budget"));
        }
        stream.set_read_timeout(Some(
            deadline
                .saturating_duration_since(Instant::now())
                .max(Duration::from_millis(1)),
        ))?;
        let mut part = [0; 1024];
        let n = stream.read(&mut part)?;
        if n == 0 {
            return Err(Error::Invalid("incomplete HTTP request line"));
        }
        bytes.extend_from_slice(&part[..n]);
    };
    let first = std::str::from_utf8(&bytes[..line_end]).unwrap_or("");
    let cache = cache
        .read()
        .map_err(|_| Error::Invalid("metrics cache poisoned"))?;
    let (status, body, content) = match first {
        "GET /metrics HTTP/1.1" | "GET /metrics HTTP/1.0"
            if cache.updated.elapsed() >= cache.stale_after =>
        {
            (
                "503 Service Unavailable",
                "collection worker stale\n".into(),
                "text/plain",
            )
        }
        "GET /metrics HTTP/1.1" | "GET /metrics HTTP/1.0" => (
            "200 OK",
            cache.metrics.clone(),
            "text/plain; version=0.0.4; charset=utf-8",
        ),
        "GET /healthz HTTP/1.1" | "GET /healthz HTTP/1.0" => {
            ("200 OK", "ok\n".into(), "text/plain")
        }
        "GET /readyz HTTP/1.1" | "GET /readyz HTTP/1.0"
            if cache.updated.elapsed() < cache.stale_after =>
        {
            ("200 OK", "ready\n".into(), "text/plain")
        }
        "GET /readyz HTTP/1.1" | "GET /readyz HTTP/1.0" => (
            "503 Service Unavailable",
            "collection worker stale\n".into(),
            "text/plain",
        ),
        _ => ("404 Not Found", "not found\n".into(), "text/plain"),
    };
    drop(cache);
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )?;
    Ok(())
}
/// The cached collector metrics, the session cost counters, and the last committed `fleet tick`
/// when a ledger is configured.
fn metrics_text(
    collector: &Collector,
    config: &Config,
    sessions: &RwLock<String>,
    now: i64,
) -> Result<String, Error> {
    let mut text = collector.metrics(now)?;
    text.push_str(
        &sessions
            .read()
            .map_err(|_| Error::Invalid("session cost text poisoned"))?,
    );
    if let Some(path) = &config.fleet_ledger {
        let interval = i64::try_from(config.fleet_tick_interval_seconds * 1000).unwrap_or(i64::MAX);
        match ix_board::fleet::ledger::tick_metrics(path, now, interval) {
            Ok(tick) => text.push_str(&tick),
            Err(error) => eprintln!("fleet tick metrics: {error}"),
        }
        match ix_board::fleet::ledger::capacity::metrics(path) {
            Ok(capacity) => text.push_str(&capacity),
            Err(error) => eprintln!("fleet capacity metrics: {error}"),
        }
    }
    Ok(text)
}
/// Starts the session cost collector on its own thread; its first pass may read days of
/// transcripts, so it never delays the team metrics.
#[implements("FR-065-AC-5", "FR-065-AC-6")]
fn spawn_session_cost(
    config: &Config,
    session_cost: SessionCostConfig,
    output: Arc<RwLock<String>>,
) -> Result<(), Error> {
    let keys = TrackerKeys::new(
        config
            .scopes
            .iter()
            .filter_map(|scope| Some((scope.selectors.team.clone()?, scope.program.clone()))),
    );
    let mut collector = SessionCost::open(
        session_cost,
        keys,
        config.retention_seconds,
        now_ms()? / 1000,
    )
    .map_err(|error| Error::Source(error.to_string()))?;
    let interval = Duration::from_secs(config.activity_interval_seconds);
    thread::spawn(move || {
        loop {
            let tick = Instant::now();
            match now_ms() {
                Ok(now) => {
                    if let Err(error) = collector.pass(now / 1000) {
                        eprintln!("session cost: {error}");
                    }
                    match output.write() {
                        Ok(mut text) => *text = collector.render(),
                        Err(_) => return,
                    }
                }
                Err(error) => eprintln!("session cost clock: {error}"),
            }
            thread::sleep(interval.saturating_sub(tick.elapsed()));
        }
    });
    Ok(())
}
#[implements("FR-033-AC-12")]
fn run() -> Result<(), Error> {
    // SystemHost's local lifecycle transport invokes the current executable.
    // Support the same bounded, read-only protocol as the ix-board CLI.
    if std::env::args().skip(1).collect::<Vec<_>>() == ["__agent-probe"] {
        let home = std::env::var_os("HOME").ok_or(Error::Invalid("home unavailable"))?;
        let response = ix_board::agents::serve_probe(std::io::stdin().lock(), &PathBuf::from(home))
            .map_err(|e| Error::Source(e.to_string()))?;
        println!("{response}");
        return Ok(());
    }
    let args = Args::parse();
    let config = Config::load(&args.config)?;
    if args.check_config {
        println!("team metrics configuration valid");
        return Ok(());
    }
    let listener = TcpListener::bind(config.listen)?;
    let sessions = Arc::new(RwLock::new(String::new()));
    if let Some(session_cost) = config.session_cost.clone() {
        spawn_session_cost(&config, session_cost, Arc::clone(&sessions))?;
    }
    let mut collector = Collector::open(config.clone())?;
    let cache = Arc::new(RwLock::new(Cache {
        metrics: metrics_text(&collector, &config, &sessions, now_ms()?)?,
        updated: Instant::now(),
        stale_after: Duration::from_secs(
            config.activity_interval_seconds.saturating_mul(3).max(120),
        ),
    }));
    let (sender, receiver) = mpsc::sync_channel(1);
    // One worker visits scopes serially, sharing the hourly GitHub admission.
    {
        let tracker_config = config.clone();
        let sender = sender.clone();
        thread::spawn(move || {
            loop {
                match now_ms() {
                    Ok(now) => {
                        if sender
                            .send(Collector::tracker(&tracker_config, now))
                            .is_err()
                        {
                            return;
                        }
                    }
                    Err(error) => eprintln!("tracker clock: {error}"),
                }
                thread::sleep(Duration::from_secs(tracker_config.tracker_interval_seconds));
            }
        });
    }
    drop(sender);
    let output = Arc::clone(&cache);
    let worker_config = config.clone();
    let worker_sessions = Arc::clone(&sessions);
    thread::spawn(move || {
        loop {
            let tick = Instant::now();
            let result = (|| -> Result<(), Error> {
                while let Ok(batch) = receiver.try_recv() {
                    collector.apply_tracker(batch)?;
                }
                if let Err(error) = collector.activity(now_ms()?) {
                    eprintln!("activity evidence: {error}");
                }
                let metrics =
                    metrics_text(&collector, &worker_config, &worker_sessions, now_ms()?)?;
                let mut target = output
                    .write()
                    .map_err(|_| Error::Invalid("metrics cache poisoned"))?;
                target.metrics = metrics;
                target.updated = Instant::now();
                Ok(())
            })();
            if let Err(error) = result {
                eprintln!("team collection: {error}");
            }
            thread::sleep(
                Duration::from_secs(config.activity_interval_seconds)
                    .saturating_sub(tick.elapsed()),
            );
        }
    });
    // One bounded request at a time: no unbounded task/thread-per-scrape growth.
    for stream in listener.incoming() {
        if let Err(error) = serve(stream?, &cache) {
            eprintln!("metrics HTTP: {error}");
        }
    }
    Ok(())
}
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    #[trace("FR-033-AC-8")]
    #[test]
    fn five_minute_activity_interval_keeps_http_ready_between_updates() {
        for (path, stale_after, expected) in [
            ("metrics", 900, "200 OK"),
            ("readyz", 900, "200 OK"),
            ("metrics", 120, "503 Service Unavailable"),
            ("readyz", 120, "503 Service Unavailable"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let cache = RwLock::new(Cache {
                metrics: "cached_metric 1\n".into(),
                updated: Instant::now()
                    .checked_sub(Duration::from_secs(180))
                    .unwrap(),
                stale_after: Duration::from_secs(stale_after),
            });
            let worker = thread::spawn(move || {
                let (stream, _) = listener.accept().unwrap();
                serve(stream, &cache).unwrap();
            });
            let mut client = TcpStream::connect(address).unwrap();
            write!(client, "GET /{path} HTTP/1.1\r\n\r\n").unwrap();
            let mut response = String::new();
            client.read_to_string(&mut response).unwrap();
            worker.join().unwrap();
            assert!(
                response.starts_with(&format!("HTTP/1.1 {expected}")),
                "{response}"
            );
        }
    }
    #[trace("FR-033-AC-8")]
    #[test]
    fn fragmented_http_line_serves_the_cached_metrics() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let cache = Arc::new(RwLock::new(Cache {
            metrics: "test_metric 7\n".into(),
            updated: Instant::now(),
            stale_after: Duration::from_secs(900),
        }));
        let target = Arc::clone(&cache);
        let worker = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            serve(stream, &target).unwrap();
        });
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(b"GET /met").unwrap();
        client
            .write_all(b"rics HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut response = String::new();
        client.read_to_string(&mut response).unwrap();
        worker.join().unwrap();
        assert!(response.starts_with("HTTP/1.1 200 OK"));
        assert!(response.ends_with("test_metric 7\n"));
    }
}
