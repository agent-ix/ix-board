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

/// The lines of the recipe of `target`, with its continuation lines joined.
fn recipe(target: &str) -> String {
    MAKEFILE
        .replace("\\\n", " ")
        .lines()
        .skip_while(|line| !line.starts_with(&format!("{target}:")))
        .skip(1)
        .take_while(|line| line.starts_with('\t'))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
#[trace("FR-093-AC-2")]
fn module_package_packages_one_binary_for_each_platform() {
    let recipe = recipe("module-package");
    let revision = MAKEFILE
        .lines()
        .find_map(|line| line.strip_prefix("IX_MODULE_RELEASE_REV ?= "))
        .expect("the tool is pinned");
    assert_eq!(revision.len(), 40, "a full commit: {revision}");
    assert!(revision.chars().all(|digit| digit.is_ascii_hexdigit()));
    assert!(
        recipe.contains("--rev $(IX_MODULE_RELEASE_REV)"),
        "{recipe}"
    );
    assert!(recipe.contains("test -n \"$(VERSION)\""), "{recipe}");

    let packaged: Vec<_> = recipe
        .split_whitespace()
        .filter_map(|word| word.split_once('='))
        .filter(|(platform, _)| platform.contains('/'))
        .collect();
    assert_eq!(
        packaged
            .iter()
            .map(|(platform, _)| *platform)
            .collect::<Vec<_>>(),
        PLATFORMS
    );
    for (platform, binary) in packaged {
        assert!(binary.ends_with("/ix-board"), "{platform}: {binary}");
    }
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
