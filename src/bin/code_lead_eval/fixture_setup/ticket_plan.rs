// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{Opener, Result, evidence, runtime};

const FIXTURE_PROJECT: &str = "954597b7-6988-4ddd-8fed65e24238";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub(super) tag: String,
    pub(super) created_not_before: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketSpec {
    title: String,
    description: String,
    state: String,
    work_digest: Option<String>,
}

pub(super) fn prepare(id: &str) -> Result<()> {
    let plan = Plan {
        tag: id.to_owned(),
        created_not_before: SystemTime::now().into(),
    };
    evidence::write_json(&plan_path(id, "plan", true)?, &serde_json::to_value(&plan)?)?;
    println!("{}", serde_json::to_string(&plan)?);
    Ok(())
}

pub(super) fn mint(id: &str, spec: &str) -> Result<()> {
    let plan = load(id)?;
    let spec: TicketSpec = serde_json::from_reader(fs::File::open(spec)?)?;
    if spec.title.trim().is_empty()
        || spec.description.trim().is_empty()
        || spec.description.contains("swm1500-fixture-")
        || !matches!(spec.state.as_str(), "Specced" | "Coding" | "Review")
        || spec.work_digest.as_deref().is_some_and(|digest| {
            digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    {
        return Err("fixture ticket requires a title, description, exact workflow state and valid optional work digest".into());
    }
    let mut description = format!(
        "{}\n\n<!-- swm1500-fixture-run: {} -->",
        spec.description.trim_end(),
        plan.tag
    );
    if let Some(digest) = spec.work_digest {
        description.push_str(&format!("\n<!-- swm1500-fixture-work: {digest} -->"));
    }
    let result = Command::new("linear")
        .args([
            "issue",
            "create",
            "--team",
            "SWM",
            "--title",
            &spec.title,
            "--description",
            &description,
            "--state",
            &spec.state,
            "--parent",
            "SWM-1500",
            "--project",
            FIXTURE_PROJECT,
            "--no-use-default-template",
            "--yes",
            "--no-input",
        ])
        .output()?;
    print!(
        "{}",
        evidence::stdout("mint ticket in the private fixture project", result)?
    );
    Ok(())
}

pub(super) fn seal(id: &str, input: &str) -> Result<()> {
    let plan = load(id)?;
    let value = evidence::read_json(Path::new(input))?;
    let opener: Opener = serde_json::from_value(value.clone())?;
    if opener.cases.is_empty()
        || opener.cases.iter().any(|case| {
            case.issue_id
                .as_deref()
                .is_none_or(|id| !evidence::looks_like_uuid(id))
        })
    {
        return Err("fixture ticket declaration requires exact native issue UUIDs".into());
    }
    evidence::write_json(&plan_path(&plan.tag, "cases", false)?, &value)
}

pub(super) fn verify_sealed(plan: &Plan, input: &Value) -> Result<()> {
    let sealed = evidence::read_json(&plan_path(&plan.tag, "cases", false)?)?;
    if sealed != *input {
        return Err("fixture ticket declaration differs from the sealed case input".into());
    }
    Ok(())
}

pub(super) fn load(id: &str) -> Result<Plan> {
    let path = plan_path(id, "plan", false)?;
    let plan: Plan = serde_json::from_reader(
        fs::File::open(&path)
            .map_err(|error| format!("fixture ticket declaration {}: {error}", path.display()))?,
    )?;
    if plan.tag != id || plan.created_not_before > DateTime::<Utc>::from(SystemTime::now()) {
        return Err(
            "fixture ticket declaration lacks the exact identity and creation cutoff".into(),
        );
    }
    Ok(plan)
}

fn plan_path(id: &str, kind: &str, create: bool) -> Result<PathBuf> {
    if !id.starts_with("bd-")
        || !(4..=18).contains(&id.len())
        || !id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("use a short bd- identifier for the fixture ticket declaration".into());
    }
    let directory = runtime::mounted_runs()?
        .parent()
        .ok_or("fixture state directory has no root")?
        .join("fixture-ticket-plans");
    if create {
        match fs::DirBuilder::new().mode(0o700).create(&directory) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
            Err(error) => return Err(error.into()),
        }
    }
    let metadata = fs::symlink_metadata(&directory)?;
    if !metadata.is_dir()
        || directory.canonicalize()? != directory
        || metadata.uid() != fs::metadata("/proc/self")?.uid()
        || metadata.mode() & 0o077 != 0
    {
        return Err(
            "fixture ticket declarations require an owner-private canonical directory".into(),
        );
    }
    Ok(directory.join(format!("{id}.{kind}.json")))
}
