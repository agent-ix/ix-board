// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#[cfg(feature = "declared-lead-policy")]
#[path = "src/lead/declared_policy/conformance.rs"]
mod conformance;
#[cfg(feature = "declared-lead-policy")]
#[allow(dead_code, unused_imports)]
#[path = "src/lead/declared_policy/engine.rs"]
mod engine;

#[cfg(not(feature = "declared-lead-policy"))]
fn main() {
    source_registry();
}

#[cfg(feature = "declared-lead-policy")]
fn main() {
    source_registry();
    if let Err(error) = verify_and_embed() {
        eprintln!("declared lead policy build refused: {error}");
        std::process::exit(1);
    }
}

#[cfg(feature = "declared-lead-policy")]
fn verify_and_embed() -> Result<(), String> {
    use engine::PolicyFormat;
    use sha2::{Digest, Sha256};
    use std::{env, fs, path::PathBuf};

    let policy = input("IX_BOARD_DECLARED_LEAD_POLICY")?;
    let lifecycle = input("IX_BOARD_DECLARED_LEAD_LIFECYCLE")?;
    let execution = input("IX_BOARD_DECLARED_LEAD_EXECUTION")?;
    let checks = input("IX_BOARD_DECLARED_LEAD_CHECKS")?;
    let digest = format!("{:x}", Sha256::digest(&policy));
    println!("cargo:rerun-if-env-changed=IX_BOARD_DECLARED_LEAD_POLICY_SHA256");
    let parsed = engine::Policy::parse(&policy, &lifecycle, &execution)
        .map_err(|error| error.to_string())?;
    match env::var_os("IX_BOARD_DECLARED_LEAD_POLICY_SHA256") {
        Some(pin) if pin.to_str() != Some(digest.as_str()) => {
            return Err("policy bytes do not match their release digest".into());
        }
        None if parsed.format() == PolicyFormat::V2 => {
            return Err("the request wait policy requires an exact release digest".into());
        }
        _ => {}
    }
    let count =
        conformance::verify(&parsed, &checks, &digest).map_err(|error| error.to_string())?;
    let (legacy, legacy_digest) = match parsed.format() {
        PolicyFormat::V1 => (policy.clone(), digest.clone()),
        PolicyFormat::V2 => {
            const LEGACY_PIN: &str =
                "8c388dff38d799fb4cd580ddb1ddf91d01ecb15aee3e79783b2a074cb3248641";
            let legacy = input("IX_BOARD_DECLARED_LEAD_LEGACY_POLICY")?;
            let legacy_checks = input("IX_BOARD_DECLARED_LEAD_LEGACY_CHECKS")?;
            let legacy_digest = format!("{:x}", Sha256::digest(&legacy));
            if legacy_digest != LEGACY_PIN {
                return Err("retained v1 policy bytes do not match their release digest".into());
            }
            let legacy_policy = engine::Policy::parse(&legacy, &lifecycle, &execution)
                .map_err(|error| error.to_string())?;
            let legacy_count = conformance::verify(&legacy_policy, &legacy_checks, &legacy_digest)
                .map_err(|error| error.to_string())?;
            println!(
                "cargo:warning=retained declared lead policy {legacy_digest} passed {legacy_count} conformance scenarios"
            );
            (legacy, legacy_digest)
        }
    };
    let dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing build output directory")?);
    for (name, bytes) in [
        ("declared-lead-policy.json", &policy),
        ("declared-lead-legacy-policy.json", &legacy),
        ("declared-lead-lifecycle.json", &lifecycle),
        ("declared-lead-execution.json", &execution),
    ] {
        fs::write(dir.join(name), bytes).map_err(|_| format!("could not embed verified {name}"))?;
    }
    println!("cargo:rustc-env=IX_BOARD_EMBEDDED_LEAD_POLICY_SHA256={digest}");
    println!("cargo:rustc-env=IX_BOARD_EMBEDDED_LEAD_LEGACY_POLICY_SHA256={legacy_digest}");
    println!("cargo:warning=declared lead policy {digest} passed {count} conformance scenarios");
    Ok(())
}

#[cfg(feature = "declared-lead-policy")]
fn input(variable: &str) -> Result<Vec<u8>, String> {
    use std::{env, fs::File, io::Read, path::PathBuf};

    const MAX_INPUT: u64 = 8 * 1024 * 1024;
    println!("cargo:rerun-if-env-changed={variable}");
    let path =
        PathBuf::from(env::var_os(variable).ok_or_else(|| format!("{variable} is required"))?);
    println!("cargo:rerun-if-changed={}", path.display());
    let file = File::open(path).map_err(|_| format!("could not open {variable}"))?;
    if !file
        .metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.len() <= MAX_INPUT)
    {
        return Err(format!("{variable} must be a bounded regular file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_INPUT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| format!("could not read {variable}"))?;
    if bytes.len() as u64 > MAX_INPUT {
        return Err(format!("{variable} is too large"));
    }
    Ok(bytes)
}

/// Compile the repository-owned closed command table. A malformed, duplicate
/// or unsupported row is a build failure, never an implicit permission.
fn source_registry() {
    use std::{collections::BTreeSet, env, fs, path::PathBuf};
    const CONTRACT: &str = "spec/contracts/EVIDENCE-OPERATIONS.md";
    println!("cargo:rerun-if-changed={CONTRACT}");
    let text = fs::read_to_string(CONTRACT).expect("read source operation contract");
    let (_, section) = text
        .split_once("## Exact parsed coverage")
        .expect("M50 exact command coverage");
    let (table, _) = section
        .split_once("## Closed provider profiles")
        .expect("M50 profile section");
    let mut rows = BTreeSet::new();
    let mut generated = String::from("const COMMANDS:&[(&str,Profile,RequestClass,bool)]=&[\n");
    for line in table.lines().filter(|line| line.starts_with('|')).skip(2) {
        let cells: Vec<_> = line
            .strip_prefix('|')
            .and_then(|s| s.strip_suffix('|'))
            .expect("closed M50 command row")
            .split('|')
            .map(str::trim)
            .collect();
        let [leaf, profile, class, parser, platform] = cells.as_slice() else {
            panic!("invalid M50 row {line}")
        };
        assert!(
            rows.insert(*leaf) && !leaf.is_empty() && parser.starts_with("src/"),
            "invalid or duplicate M50 command {line}"
        );
        let profile = match *profile {
            "W" => "Workspace",
            "S" => "Summary",
            "LOCAL" => "Local",
            "BOARD-OWNER" => "BoardOwner",
            "HOST" => "Host",
            "PROBLEM" => "Problem",
            "PROJECT" => "Project",
            "PLAN" => "Plan",
            "CONTROL" => "Control",
            "FLEET" => "Fleet",
            "HISTORY" => "History",
            "CADENCE" => "Cadence",
            "REVIEW" => "Review",
            "LEAD" => "Lead",
            "INGEST" => "Ingest",
            "FLOW" => "Flow",
            "METRICS" => "Metrics",
            _ => panic!("unknown M50 profile {line}"),
        };
        let class = match *class {
            "operator" => "Operator",
            "background" => "Background",
            _ => panic!("unknown M50 class {line}"),
        };
        let platform = match *platform {
            "Linux only" => "cfg!(target_os=\"linux\")",
            "all supported platforms" | "hidden native" => "true",
            _ => panic!("unknown M50 platform {line}"),
        };
        generated.push_str(&format!(
            "({leaf:?},Profile::{profile},RequestClass::{class},{platform}),\n"
        ));
    }
    assert!(!rows.is_empty(), "missing M50 command rows");
    generated.push_str("];\n");
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("cargo output directory"))
        .join("source_commands.rs");
    fs::write(path, generated).expect("write M50 source registry");
}
