// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    process::Command,
    time::SystemTime,
};

use super::{Result, evidence, runtime};

const FIXTURE_PROJECT: &str = "954597b7-6988-4ddd-884b-8fed65e24238";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub(super) root: PathBuf,
    pub(super) tag: String,
    pub(super) created_not_before: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketSpec {
    title: String,
    description: String,
    state: String,
}

pub(super) fn prepare(root: &str) -> Result<()> {
    let root = unused_root(Path::new(root))?;
    let tag = run_tag(&root)?.to_owned();
    let plan = Plan {
        root,
        tag,
        created_not_before: SystemTime::now().into(),
    };
    let receipt = plan_path(&plan.tag)?;
    evidence::write_json(&receipt, &serde_json::to_value(&plan)?)?;
    println!("{}", serde_json::to_string(&plan)?);
    Ok(())
}

pub(super) fn mint(root: &str, spec: &str) -> Result<()> {
    let root = unused_root(Path::new(root))?;
    let plan = load(&root, run_tag(&root)?)?;
    let spec: TicketSpec = serde_json::from_reader(fs::File::open(spec)?)?;
    if spec.title.trim().is_empty()
        || spec.description.trim().is_empty()
        || spec.description.contains("swm1500-fixture-run:")
        || !matches!(spec.state.as_str(), "Specced" | "Coding" | "Review")
    {
        return Err("fixture ticket requires a title, description and an exact Specced, Coding or Review state".into());
    }
    let description = format!(
        "{}\n\n<!-- swm1500-fixture-run: {} -->",
        spec.description.trim_end(),
        plan.tag
    );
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

pub(super) fn load(root: &Path, tag: &str) -> Result<Plan> {
    if run_tag(root)? != tag {
        return Err("fixture ticket plan tag must equal its private run directory".into());
    }
    let path = plan_path(tag)?;
    let plan: Plan = serde_json::from_reader(
        fs::File::open(&path)
            .map_err(|error| format!("fixture ticket plan {}: {error}", path.display()))?,
    )?;
    if plan.root != root
        || plan.tag != tag
        || plan.created_not_before > DateTime::<Utc>::from(SystemTime::now())
    {
        return Err(
            "fixture ticket plan does not identify the exact run and its creation time".into(),
        );
    }
    Ok(plan)
}

fn unused_root(path: &Path) -> Result<PathBuf> {
    let root = runtime::canonical_run_root(path)?;
    match fs::symlink_metadata(&root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(root),
        Err(error) => Err(error.into()),
        Ok(_) => Err("fixture ticket preparation requires an unused private run root".into()),
    }
}

fn run_tag(root: &Path) -> Result<&str> {
    let tag = root
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("missing run tag")?;
    if !tag.starts_with("bd-")
        || !(4..=18).contains(&tag.len())
        || !tag
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("use an unused short bd- tag for the fixture ticket plan".into());
    }
    Ok(tag)
}

fn plan_path(tag: &str) -> Result<PathBuf> {
    let directory = runtime::mounted_runs()?
        .parent()
        .ok_or("fixture state directory has no root")?
        .join("fixture-ticket-plans");
    match fs::DirBuilder::new().mode(0o700).create(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    let metadata = fs::symlink_metadata(&directory)?;
    if !metadata.is_dir()
        || directory.canonicalize()? != directory
        || metadata.uid() != fs::metadata("/proc/self")?.uid()
        || metadata.mode() & 0o077 != 0
    {
        return Err("fixture ticket plans require an owner-private canonical directory".into());
    }
    Ok(directory.join(format!("{tag}.json")))
}
