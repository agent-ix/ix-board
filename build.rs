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
fn main() {}

#[cfg(feature = "declared-lead-policy")]
fn main() {
    if let Err(error) = verify_and_embed() {
        eprintln!("declared lead policy build refused: {error}");
        std::process::exit(1);
    }
}

#[cfg(feature = "declared-lead-policy")]
fn verify_and_embed() -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::{env, fs, path::PathBuf};

    let policy = input("IX_BOARD_DECLARED_LEAD_POLICY")?;
    let lifecycle = input("IX_BOARD_DECLARED_LEAD_LIFECYCLE")?;
    let execution = input("IX_BOARD_DECLARED_LEAD_EXECUTION")?;
    let checks = input("IX_BOARD_DECLARED_LEAD_CHECKS")?;
    let digest = format!("{:x}", Sha256::digest(&policy));
    println!("cargo:rerun-if-env-changed=IX_BOARD_DECLARED_LEAD_POLICY_SHA256");
    if let Some(pin) = env::var_os("IX_BOARD_DECLARED_LEAD_POLICY_SHA256")
        && pin.to_str() != Some(digest.as_str())
    {
        return Err("policy bytes do not match their release digest".into());
    }
    let parsed = engine::Policy::parse(&policy, &lifecycle, &execution)
        .map_err(|error| error.to_string())?;
    let count =
        conformance::verify(&parsed, &checks, &digest).map_err(|error| error.to_string())?;
    let dir = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing build output directory")?);
    for (name, bytes) in [
        ("declared-lead-policy.json", &policy),
        ("declared-lead-lifecycle.json", &lifecycle),
        ("declared-lead-execution.json", &execution),
    ] {
        fs::write(dir.join(name), bytes).map_err(|_| format!("could not embed verified {name}"))?;
    }
    println!("cargo:rustc-env=IX_BOARD_EMBEDDED_LEAD_POLICY_SHA256={digest}");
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
