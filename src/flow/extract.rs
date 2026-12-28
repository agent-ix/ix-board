// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow extract-traces`: writes the nightly trace extract (`flow-traces/1`) of one program's
//! coordinator from its check-in log. It takes the two facts the kb note
//! `Agent session traces rule pack` declares and nothing else: it holds no rule, limit or
//! duty. Which obligations exist and when each is done is read from the declared note by the
//! same code as `schedule obligations`.

use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::measured::TRACES_FORMAT;
use super::pack::{time_seconds, time_text};
use super::path_evidence::PathEvidence;
use super::{FlowCode, FlowError};

const DAY: i64 = 86_400;

/// `flow extract-traces` inputs.
#[derive(Args, Debug)]
pub struct ExtractArgs {
    /// The program whose coordinator's check-in log is read.
    #[arg(long)]
    pub program: String,
    /// The check-in log: lines that each start with a UTC RFC 3339 time. Default:
    /// `~/.local/state/dev-team/<program>/checkins.md`.
    #[arg(long, value_name = "FILE")]
    pub checkins: Option<PathBuf>,
    /// Start of the window, RFC 3339. Default: one day before `--to`.
    #[arg(long, value_name = "TIME", requires = "to")]
    pub from: Option<String>,
    /// End of the window, RFC 3339. Default: the start of today, UTC.
    #[arg(long, value_name = "TIME")]
    pub to: Option<String>,
    /// The trace name. Default: `<program>/<date>` for a whole UTC day, else
    /// `<program>/<from>..<to>`.
    #[arg(long)]
    pub trace: Option<String>,
    /// The kb note that declares the obligations: its `## Obligations` table.
    #[arg(long, value_name = "FILE", env = "IX_BOARD_OBLIGATIONS")]
    pub declared: PathBuf,
    /// Recorded actions, one JSON line each. Default: the program's own file.
    #[arg(long, value_name = "FILE")]
    pub actions: Option<PathBuf>,
    /// Only the obligations of this role count.
    #[arg(long)]
    pub role: String,
    /// The extract file to write, replacing any earlier one.
    #[arg(long, value_name = "FILE")]
    pub out: PathBuf,
}

fn failed(reason: impl std::fmt::Display) -> FlowError {
    FlowError::new(FlowCode::Source, format!("trace extract: {reason}"))
}

fn instant(text: &str) -> Result<i64, FlowError> {
    time_seconds(text).ok_or_else(|| failed(format!("`{text}` is not an RFC 3339 time")))
}

/// The window `[from, to)` in Unix seconds: the one named, else the UTC day before today.
#[implements("FR-080-AC-1")]
fn window(args: &ExtractArgs, now: i64) -> Result<(i64, i64), FlowError> {
    let to = match &args.to {
        Some(text) => instant(text)?,
        None => now - now.rem_euclid(DAY),
    };
    let from = match &args.from {
        Some(text) => instant(text)?,
        None => to - DAY,
    };
    if from >= to {
        return Err(failed("the window ends before it starts"));
    }
    Ok((from, to))
}

/// The times of the log lines in `[from, to)`. A line that does not start with a time, such as
/// a continuation, is not a wake.
#[implements("FR-080-AC-2")]
fn wake_times(log: &str, from: i64, to: i64) -> Vec<i64> {
    let mut times: Vec<i64> = log
        .lines()
        .filter_map(|line| time_seconds(line.split_whitespace().next()?))
        .filter(|at| (from..to).contains(at))
        .collect();
    times.sort_unstable();
    times
}

/// The longest stretch of the window `[from, to)` with no wake, in whole seconds: the largest
/// difference between consecutive points of the window start, the wakes and the window end. A
/// window with no wake is silent for all of it.
#[implements("FR-080-AC-2")]
fn longest_gap(times: &[i64], from: i64, to: i64) -> i64 {
    let points: Vec<i64> = std::iter::once(from)
        .chain(times.iter().copied())
        .chain(std::iter::once(to))
        .collect();
    points
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .max()
        .unwrap_or(0)
}

fn whole_day(from: i64, to: i64) -> Option<NaiveDate> {
    (from.rem_euclid(DAY) == 0 && to - from == DAY)
        .then(|| DateTime::<Utc>::from_timestamp(from, 0).map(|time| time.date_naive()))
        .flatten()
}

fn trace_name(program: &str, from: i64, to: i64) -> String {
    match whole_day(from, to) {
        Some(day) => format!("{program}/{day}"),
        None => format!("{program}/{}..{}", time_text(from), time_text(to)),
    }
}

fn home_checkins(program: &str) -> Result<PathBuf, FlowError> {
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .ok_or_else(|| failed("HOME is not set; name the log with --checkins"))?;
    Ok(Path::new(&home)
        .join(".local/state/dev-team")
        .join(program)
        .join("checkins.md"))
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct TraceSources<P> {
    checkins: P,
    obligations: P,
    actions: P,
}

impl TraceSources<PathBuf> {
    fn canonicalize(&self) -> std::io::Result<Self> {
        Ok(Self {
            checkins: self.checkins.canonicalize()?,
            obligations: self.obligations.canonicalize()?,
            actions: self.actions.canonicalize()?,
        })
    }

    fn evidence(&self) -> TraceSources<PathEvidence> {
        TraceSources {
            checkins: PathEvidence::new(&self.checkins),
            obligations: PathEvidence::new(&self.obligations),
            actions: PathEvidence::new(&self.actions),
        }
    }

    fn configured(program: &str) -> Result<Self, FlowError> {
        let obligations = std::env::var_os("IX_BOARD_OBLIGATIONS")
            .filter(|path| !path.is_empty())
            .ok_or_else(|| {
                failed("IX_BOARD_OBLIGATIONS must name the configured obligations note")
            })?;
        Ok(Self {
            checkins: home_checkins(program)?,
            obligations: obligations.into(),
            actions: crate::schedule::program_actions(program).map_err(failed)?,
        })
    }

    #[implements("FR-073-AC-5", "FR-080-AC-3")]
    fn facts(&self, from: i64, to: i64, role: &str) -> Result<(Vec<i64>, Value), FlowError> {
        let log = std::fs::read_to_string(&self.checkins)
            .map_err(|error| failed(format!("{}: {error}", self.checkins.display())))?;
        let times = wake_times(&log, from, to);
        let report = crate::schedule::obligations::check(
            &self.obligations,
            Some(&self.actions),
            to,
            Some(role),
        )
        .map_err(failed)?;
        let facts = json!({
            "longest_wake_gap_seconds": longest_gap(&times, from, to),
            "obligations_done": report.clean(),
        });
        Ok((times, facts))
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TraceProvenance {
    sources: TraceSources<PathEvidence>,
    from: String,
    to: String,
    role: String,
}

impl TraceProvenance {
    #[implements("FR-073-AC-5")]
    pub(super) fn verify(&self, program: &str, read_at: i64) -> Result<Value, FlowError> {
        let configured = TraceSources::configured(program)?
            .canonicalize()
            .map_err(failed)?;
        let role = std::env::var("IX_BOARD_TRACE_ROLE")
            .ok()
            .filter(|role| !role.trim().is_empty())
            .ok_or_else(|| failed("IX_BOARD_TRACE_ROLE must name the configured role"))?;
        if self.sources != configured.evidence() || self.role != role {
            return Err(failed(
                "trace inputs do not match the configured program sources and role",
            ));
        }
        let (from, to) = (instant(&self.from)?, instant(&self.to)?);
        if from >= to || to > read_at {
            return Err(failed("trace window must end at or before extraction"));
        }
        configured.facts(from, to, &role).map(|(_, facts)| facts)
    }
}

/// The `flow-traces/1` document for the window.
///
/// # Errors
///
/// [`FlowCode::Source`] when the log or the declared obligations cannot be read.
#[implements("FR-080-AC-1", "FR-080-AC-2", "FR-080-AC-3")]
pub fn extract(args: &ExtractArgs, now: i64) -> Result<serde_json::Value, FlowError> {
    let (from, to) = window(args, now)?;
    let log_path = match &args.checkins {
        Some(path) => path.clone(),
        None => home_checkins(&args.program)?,
    };
    let actions = match (&args.actions, args.program.as_str()) {
        (Some(path), _) => path.clone(),
        (None, program) => crate::schedule::program_actions(program).map_err(failed)?,
    };
    let sources = TraceSources {
        checkins: log_path,
        obligations: args.declared.clone(),
        actions,
    };
    let canonical = sources.canonicalize().ok();
    let (times, facts) = canonical
        .as_ref()
        .unwrap_or(&sources)
        .facts(from, to, &args.role)?;
    let input_provenance = canonical.map(|sources| TraceProvenance {
        sources: sources.evidence(),
        from: time_text(from),
        to: time_text(to),
        role: args.role.clone(),
    });
    let trace = args
        .trace
        .clone()
        .unwrap_or_else(|| trace_name(&args.program, from, to));
    Ok(json!({
        "format": TRACES_FORMAT,
        "program": args.program,
        "provenance": input_provenance,
        "source": format!("check-in log of the {} coordinator and the declared obligations of role {}", args.program, args.role),
        "extracted_at": DateTime::<Utc>::from_timestamp(now, 0)
            .map_or_else(|| now.to_string(), |time| time.to_rfc3339_opts(SecondsFormat::Secs, true)),
        "traces": [{
            "trace": trace,
            "title": format!(
                "{} coordinator, {} to {}: {} wakes",
                args.program,
                time_text(from),
                time_text(to),
                times.len()
            ),
            "facts": facts,
        }],
    }))
}

/// Writes `document` to `path` whole: a reader never sees half a file.
///
/// # Errors
///
/// [`FlowCode::Source`] when the file cannot be written.
#[implements("FR-080-AC-3")]
pub fn write(path: &Path, document: &serde_json::Value) -> Result<(), FlowError> {
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, format!("{document:#}\n"))
        .and_then(|()| std::fs::rename(&temporary, path))
        .map_err(|error| failed(format!("{}: {error}", path.display())))
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    const LOG: &str = "\
2026-12-24T01:00:00Z wake: before the window
2026-12-24T02:00:00Z wake: first
a continuation line without a time
2026-12-24T02:10:00Z wake: 10 minutes later
2026-12-24T02:25:30Z wake: 15 minutes 30 seconds later
2026-12-24T06:00:00Z wake: at the end, outside the window
";

    fn seconds(text: &str) -> i64 {
        time_seconds(text).unwrap()
    }

    #[test]
    #[trace("FR-080-AC-2")]
    fn the_longest_gap_counts_the_window_edges_and_the_wakes_inside_it() {
        let times = wake_times(
            LOG,
            seconds("2026-12-24T02:00:00Z"),
            seconds("2026-12-24T06:00:00Z"),
        );
        let (from, to) = (
            seconds("2026-12-24T02:00:00Z"),
            seconds("2026-12-24T06:00:00Z"),
        );
        assert_eq!(times.len(), 3);
        // The quiet time after the last wake, 02:25:30 to 06:00, is the longest.
        assert_eq!(longest_gap(&times, from, to), 3 * 3600 + 34 * 60 + 30);
        // The 01:00 line is outside the window, so it starts no gap.
        assert_eq!(times[0], from);
        // One wake at the start: the rest of the window is the gap.
        assert_eq!(longest_gap(&times[..1], from, from + 600), 600);
        // The quiet time before the first wake counts: lead 500 beats tail 100.
        assert_eq!(longest_gap(&[from + 500], from, from + 600), 500);
        // The quiet time after the last wake counts: tail 500 beats lead 100.
        assert_eq!(longest_gap(&[from + 100], from, from + 600), 500);
        // A gap between two wakes counts: 300 beats lead 100 and tail 200.
        assert_eq!(
            longest_gap(&[from + 100, from + 400], from, from + 600),
            300
        );
    }

    /// A coordinator that never wakes is silent for the whole window, not a gap of 0.
    #[test]
    #[trace("FR-080-AC-2")]
    fn a_window_with_no_wake_is_silent_for_all_of_it() {
        let (from, to) = (
            seconds("2026-12-24T14:30:00Z"),
            seconds("2026-12-25T00:00:00Z"),
        );
        assert!(wake_times(LOG, from, to).is_empty());
        assert_eq!(longest_gap(&[], from, to), 9 * 3600 + 30 * 60);
    }

    #[test]
    #[trace("FR-080-AC-3")]
    fn the_extract_gives_the_declared_facts_and_is_written_whole() {
        let dir = tempfile::tempdir().unwrap();
        let declared = dir.path().join("obligations.md");
        std::fs::write(
            &declared,
            "---\nowner: x\n---\n\n# O\n\n## Obligations\n\n\
             | Id | Title | Role | Every | At | Zone | Window |\n|---|---|---|---|---|---|---|\n\
             | wake | Wake | coordinator | PT30M | | | |\n",
        )
        .unwrap();
        let log = dir.path().join("checkins.md");
        std::fs::write(&log, LOG).unwrap();
        let actions = dir.path().join("actions.jsonl");
        let args = |actions: &Path| ExtractArgs {
            program: "P".into(),
            checkins: Some(log.clone()),
            from: Some("2026-12-24T02:00:00Z".into()),
            to: Some("2026-12-24T06:00:00Z".into()),
            trace: Some("P/night".into()),
            declared: declared.clone(),
            actions: Some(actions.to_path_buf()),
            role: "coordinator".into(),
            out: dir.path().join("out.json"),
        };

        // No action recorded: the declared duty is not done.
        let document = extract(&args(&actions), seconds("2026-12-25T00:30:00Z")).unwrap();
        let facts = &document["traces"][0]["facts"];
        assert_eq!(document["format"], "flow-traces/1");
        assert_eq!(document["program"], "P");
        assert_eq!(document["traces"][0]["trace"], "P/night");
        assert_eq!(facts["longest_wake_gap_seconds"], 12870);
        assert_eq!(facts["obligations_done"], false);

        // An action inside the declared interval before the end of the window: done.
        std::fs::write(
            &actions,
            "{\"obligation\":\"wake\",\"at\":\"2026-12-24T05:50:00Z\"}\n",
        )
        .unwrap();
        let document = extract(&args(&actions), seconds("2026-12-25T00:30:00Z")).unwrap();
        assert_eq!(document["traces"][0]["facts"]["obligations_done"], true);

        let out = dir.path().join("out.json");
        write(&out, &document).unwrap();
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(written, document);
        assert!(!out.with_extension("json.tmp").exists());

        let missing = ExtractArgs {
            checkins: Some(dir.path().join("none.md")),
            ..args(&actions)
        };
        assert_eq!(extract(&missing, 0).unwrap_err().code, FlowCode::Source);
    }

    #[test]
    #[trace("FR-080-AC-1")]
    fn the_default_window_is_the_utc_day_before_today() {
        let args = ExtractArgs {
            program: "P".into(),
            checkins: None,
            from: None,
            to: None,
            trace: None,
            declared: "d".into(),
            actions: None,
            role: "r".into(),
            out: "o".into(),
        };
        let now = seconds("2026-12-25T00:30:00Z");
        let (from, to) = window(&args, now).unwrap();
        assert_eq!(time_text(from), "2026-12-24T00:00:00Z");
        assert_eq!(time_text(to), "2026-12-25T00:00:00Z");
        assert_eq!(trace_name("P", from, to), "P/2026-12-24");
        assert_eq!(
            trace_name("P", from + 7200, from + 21_600),
            "P/2026-12-24T02:00:00Z..2026-12-24T06:00:00Z"
        );
        // `--to` alone: the day before it, not the UTC day.
        let to_only = ExtractArgs {
            to: Some("2026-12-24T12:30:00Z".into()),
            ..args
        };
        let (from, to) = window(&to_only, now).unwrap();
        assert_eq!(time_text(from), "2026-12-23T12:30:00Z");
        assert_eq!(time_text(to), "2026-12-24T12:30:00Z");
        let backwards = ExtractArgs {
            from: Some("2026-12-25T00:00:00Z".into()),
            ..to_only
        };
        assert!(window(&backwards, now).is_err());
    }

    /// What `flow snapshot` reads is what the extractor writes: the two facts come back typed by
    /// a pack that declares them.
    #[test]
    #[trace("FR-080-AC-3")]
    fn the_extract_is_read_back_by_flow_snapshot() {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in [
            ("model.fsl", ""),
            ("rules.fsl", ""),
            ("limits.json", r#"{"source":"s","values":{}}"#),
            (
                "pack.json",
                r#"{"format":"flow-rule-pack/2","lifecycle":"l","process":"p","domain":"d",
                "model":"model.fsl","rules_file":"rules.fsl","limits_file":"limits.json",
                "limit_type":"L","limit_population":"limits","limit_field":"amount",
                "fact_types":{},
                "rules":[{"clause":"C","title":"t","type":"T","population":"p",
                  "facts":{"longest_wake_gap_seconds":"integer","obligations_done":"boolean"}}]}"#,
            ),
        ] {
            std::fs::write(dir.path().join(name), text).unwrap();
        }
        let pack = super::super::pack::Pack::load(dir.path()).unwrap();
        let log = dir.path().join("checkins.md");
        std::fs::write(&log, LOG).unwrap();
        let declared = dir.path().join("obligations.md");
        std::fs::write(
            &declared,
            "---\nowner: x\n---\n\n## Obligations\n\n\
             | Id | Title | Role | Every | At | Zone | Window |\n|---|---|---|---|---|---|---|\n\
             | wake | Wake | coordinator | PT30M | | | |\n",
        )
        .unwrap();
        let out = dir.path().join("extract.json");
        let args = ExtractArgs {
            program: "P".into(),
            checkins: Some(log),
            from: Some("2026-12-24T02:00:00Z".into()),
            to: Some("2026-12-24T06:00:00Z".into()),
            trace: None,
            declared,
            actions: Some(dir.path().join("none.jsonl")),
            role: "coordinator".into(),
            out: out.clone(),
        };
        write(&out, &extract(&args, 0).unwrap()).unwrap();
        let subjects = super::super::measured::read_traces(&pack, &out).unwrap();
        let [subject] = subjects.as_slice() else {
            panic!("{subjects:?}");
        };
        assert!(subject.missing.is_empty(), "{:?}", subject.missing);
        assert_eq!(
            subject.facts["longest_wake_gap_seconds"].value,
            super::super::pack::FactValue::Integer(12870)
        );
        assert_eq!(
            subject.facts["obligations_done"].value,
            super::super::pack::FactValue::Boolean(false)
        );
    }
}
