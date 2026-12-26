//! The `ix board` module: its manifest, its packaging and the programs that services run.

use std::fs;
use std::path::Path;

use assert_cmd::Command;
use ix_module::manifest::{DispatchMode, ModuleManifest};
use ix_trace_rs::trace;

const MANIFEST: &str = include_str!("../module/ix-module.toml");
const MAKEFILE: &str = include_str!("../Makefile");

const PLATFORMS: [&str; 3] = ["linux/x86_64", "linux/aarch64", "macos/aarch64"];

#[test]
#[trace("FR-093-AC-1")]
fn the_manifest_claims_board_and_passes_everything_through() {
    let manifest = ModuleManifest::parse(MANIFEST).expect("module manifest");
    assert_eq!(manifest.id.to_string(), "agent-ix/board");
    let [command] = manifest.commands.as_slice() else {
        panic!("one command");
    };
    let [route] = command.routes.as_slice() else {
        panic!("one route");
    };
    assert_eq!(command.root, "board");
    assert!(route.path.is_empty());
    assert_eq!(route.executable.entrypoint, "bin/ix-board");
    assert_eq!(route.executable.mode, DispatchMode::Passthrough);
    let platforms: Vec<_> = manifest
        .compatibility
        .platforms
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(platforms, PLATFORMS);
}

#[test]
#[trace("FR-093-AC-2")]
fn module_package_requires_a_version_and_packages_each_platform()
-> Result<(), Box<dyn std::error::Error>> {
    let work = tempfile::tempdir()?;
    let root = work.path();
    fs::write(root.join("Makefile"), MAKEFILE)?;
    fs::create_dir_all(root.join("tools/bin"))?;
    // Both tools record their actual arguments, in invocation order, without network access.
    fs::write(
        root.join("record.rs"),
        r#"
fn main() -> std::io::Result<()> {
    use std::io::Write;
    let mut log = std::fs::File::options().append(true).create(true).open("calls")?;
    for arg in std::env::args() {
        writeln!(log, "{arg}")?;
    }
    Ok(())
}
"#,
    )?;
    let compiler = std::process::Command::new("rustc")
        .current_dir(root)
        .args(["record.rs", "-o", "cargo"])
        .status()?;
    assert!(compiler.success());
    fs::hard_link(root.join("cargo"), root.join("tools/bin/ix-module-release"))?;

    let mut make = std::process::Command::new("make");
    make.current_dir(root)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .args(["module-package", "CARGO=./cargo", "MODULE_TOOLS=tools"]);
    let calls = root.join("calls");
    let missing = make.output()?;
    assert!(!missing.status.success());
    assert!(!calls.exists(), "a tool ran without a version");

    let output = make.arg("VERSION=1.2.3").output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let log = fs::read_to_string(calls)?;
    assert_eq!(
        log.lines().collect::<Vec<_>>(),
        [
            "./cargo",
            "install",
            "--locked",
            "--git",
            "https://github.com/agent-ix/quire-cli",
            "--rev",
            "43875f49eb78bfbe218fc6be475a1fdb9847a0f2",
            "--root",
            "tools",
            "ix-module-release",
            "tools/bin/ix-module-release",
            "package",
            "--version",
            "1.2.3",
            "--module",
            "module",
            "--out",
            "dist/ix-module",
            "linux/x86_64=dist/bin/x86_64-unknown-linux-gnu/ix-board",
            "linux/aarch64=dist/bin/aarch64-unknown-linux-gnu/ix-board",
            "macos/aarch64=dist/bin/aarch64-apple-darwin/ix-board",
        ]
    );
    Ok(())
}

#[test]
#[trace("FR-093-AC-3")]
fn service_files_start_the_standalone_program() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("deploy");
    let mut started = 0;
    for unit in fs::read_dir(root.join("systemd-user")).expect("units") {
        let path = unit.expect("unit").path();
        if path
            .extension()
            .is_none_or(|extension| extension != "service")
        {
            continue;
        }
        let text = fs::read_to_string(&path).expect("unit file");
        for command in text
            .lines()
            .filter_map(|line| line.strip_prefix("ExecStart="))
        {
            assert!(
                command.starts_with("%h/.local/bin/ix-"),
                "{}: {command}",
                path.display()
            );
            started += 1;
        }
    }
    assert!(started > 0, "no unit was read");

    let collector =
        fs::read_to_string(root.join("launchd/com.agentix.ix-board-saturation-collector.plist"))
            .expect("collector");
    assert!(
        collector.contains("PATH=\"$HOME/.local/bin:") && collector.contains("exec ix-board "),
        "{collector}"
    );
}

#[test]
#[trace("FR-093-AC-3")]
fn the_launchd_installer_renders_the_standalone_program_by_default() {
    let home = tempfile::tempdir().expect("home");
    let output = home.path().join("agents");
    Command::cargo_bin("ix-board-install-launchd")
        .expect("installer")
        .env("HOME", home.path())
        .args(["--program", "QSL", "--host", "host-a", "--output-dir"])
        .arg(&output)
        .assert()
        .success();

    let expected = format!(
        "<string>{}</string>",
        home.path().join(".local/bin/ix-board").display()
    );
    let mut rendered = 0;
    for plist in fs::read_dir(&output).expect("rendered") {
        let text = fs::read_to_string(plist.expect("plist").path()).expect("plist");
        assert!(text.contains(&expected), "{text}");
        rendered += 1;
    }
    assert!(rendered > 0, "nothing was rendered");
}
