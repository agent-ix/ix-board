// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stages local cadence LaunchAgents without loading or starting them.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use clap::Parser;
use ix_trace_rs::implements;

#[derive(Parser)]
#[command(about = "Render cadence LaunchAgents using this user's home and host identity")]
struct Args {
    /// Program selected by the due checker.
    #[arg(long)]
    program: String,
    /// Team selected by the due checker and retro job.
    #[arg(long)]
    team: String,
    /// Herdr host label (defaults to IX_BOARD_HOST, then the local hostname).
    #[arg(long)]
    host: Option<String>,
    /// Installed ix-board binary (defaults to ~/.local/bin/ix-board).
    #[arg(long)]
    binary: Option<PathBuf>,
    /// Staging directory (defaults to ~/Library/LaunchAgents).
    #[arg(long)]
    output_dir: Option<PathBuf>,
    /// Replace existing plists whose contents differ from the rendered templates.
    #[arg(long)]
    force: bool,
}

const TEMPLATES: [(&str, &str); 5] = [
    (
        "self-test",
        include_str!("../../deploy/launchd/com.agentix.ix-board-cadence-self-test.plist.in"),
    ),
    (
        "retro",
        include_str!("../../deploy/launchd/com.agentix.ix-board-cadence-retro.plist.in"),
    ),
    (
        "hygiene",
        include_str!("../../deploy/launchd/com.agentix.ix-board-cadence-hygiene.plist.in"),
    ),
    (
        "host",
        include_str!("../../deploy/launchd/com.agentix.ix-board-cadence-host.plist.in"),
    ),
    (
        "due",
        include_str!("../../deploy/launchd/com.agentix.ix-board-cadence-due.plist.in"),
    ),
];

#[implements("FR-034-AC-30", "FR-049-AC-12")]
fn main() -> io::Result<()> {
    let args = Args::parse();
    let home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("HOME is required"))?;
    let host = args
        .host
        .or_else(|| std::env::var("IX_BOARD_HOST").ok())
        .map(Ok)
        .unwrap_or_else(|| {
            let output = Command::new("hostname").output()?;
            if !output.status.success() {
                return Err(io::Error::other("hostname failed; pass --host"));
            }
            String::from_utf8(output.stdout)
                .map(|s| s.trim().to_owned())
                .map_err(io::Error::other)
        })?;
    if host.trim().is_empty() || args.program.trim().is_empty() || args.team.trim().is_empty() {
        return Err(io::Error::other("host, program and team must be nonempty"));
    }
    let binary = args
        .binary
        .unwrap_or_else(|| home.join(".local/bin/ix-board"));
    let output_dir = args
        .output_dir
        .unwrap_or_else(|| home.join("Library/LaunchAgents"));
    let rendered = render(&home, &binary, &host, &args.program, &args.team)?;
    std::fs::create_dir_all(&output_dir)?;
    std::fs::create_dir_all(home.join("Library/Logs"))?;
    for (name, content) in rendered {
        let path = output_dir.join(format!("com.agentix.ix-board-cadence-{name}.plist"));
        let outcome = install_file(&path, &content, args.force)?;
        println!("{outcome}: {}", path.display());
    }
    Ok(())
}

#[implements("FR-049-AC-12")]
fn install_file(path: &Path, content: &str, force: bool) -> io::Result<&'static str> {
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut file) => {
            file.write_all(content.as_bytes())?;
            Ok("created")
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if std::fs::read(path)? == content.as_bytes() {
                Ok("unchanged")
            } else if force {
                std::fs::write(path, content)?;
                Ok("overwritten (--force)")
            } else {
                Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    format!(
                        "refused: {} differs; use --force to replace it",
                        path.display()
                    ),
                ))
            }
        }
        Err(error) => Err(error),
    }
}

fn xml(value: &str) -> io::Result<String> {
    if value.chars().any(|ch| ch.is_control()) {
        return Err(io::Error::other(
            "launchd values must not contain control characters",
        ));
    }
    Ok(value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;"))
}

#[implements("FR-049-AC-12")]
fn render(
    home: &Path,
    binary: &Path,
    host: &str,
    program: &str,
    team: &str,
) -> io::Result<Vec<(&'static str, String)>> {
    fn path_text(path: &Path) -> io::Result<&str> {
        path.to_str()
            .ok_or_else(|| io::Error::other("launchd paths must be UTF-8"))
    }
    let values = [
        xml(path_text(home)?)?,
        xml(path_text(binary)?)?,
        xml(host)?,
        xml(program)?,
        xml(team)?,
        xml(&team.to_ascii_lowercase())?,
    ];
    Ok(TEMPLATES
        .iter()
        .map(|(name, template)| {
            // Split once so replacement values are never interpreted as template tokens.
            let mut rendered = String::new();
            for (index, segment) in template.split('@').enumerate() {
                if index % 2 == 0 {
                    rendered.push_str(segment);
                } else {
                    rendered.push_str(match segment {
                        "HOME" => &values[0],
                        "BINARY" => &values[1],
                        "HOST" => &values[2],
                        "PROGRAM" => &values[3],
                        "TEAM" => &values[4],
                        "JOB_TEAM" => &values[5],
                        _ => segment,
                    });
                }
            }
            (*name, rendered)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-049-AC-12")]
    fn templates_render_user_paths_identity_and_xml_values() {
        for (home, escaped_home) in [
            ("/home/a & b", "/home/a &amp; b"),
            ("/home/a < b", "/home/a &lt; b"),
        ] {
            let output = render(
                Path::new(home),
                Path::new("/opt/ix-board"),
                "host-a",
                "Example",
                "DEV",
            )
            .unwrap();
            assert_eq!(output.len(), 5);
            for (name, text) in &output {
                assert!(text.contains("/opt/ix-board"));
                assert!(text.contains(&format!("{escaped_home}/Library/Logs")));
                assert!(text.contains("<string>host-a</string>"));
                assert!(!text.contains('@'));
                let parsed = plist::Value::from_reader_xml(text.as_bytes()).unwrap();
                let fields = parsed.as_dictionary().unwrap();
                if *name == "self-test" {
                    assert_eq!(fields["StartInterval"].as_unsigned_integer(), Some(3600));
                    assert!(
                        fields["ProgramArguments"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|arg| arg.as_string() == Some("fleet-self-test"))
                    );
                }
                let expected = format!("{home}/Library/Logs/ix-board-cadence-{name}.log");
                assert_eq!(
                    fields["StandardOutPath"].as_string(),
                    Some(expected.as_str())
                );
            }
            assert!(output[0].1.contains("retro-dev"));
            assert!(output[3].1.contains("<string>Example</string>"));
        }
        assert!(
            render(
                Path::new("/home/user"),
                Path::new("/bin/ix-board"),
                "bad\nhost",
                "P",
                "T"
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-049-AC-12")]
    fn existing_equal_plist_is_an_unchanged_no_op() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("job.plist");
        assert_eq!(install_file(&path, "rendered", false).unwrap(), "created");
        let modified = path.metadata().unwrap().modified().unwrap();
        assert_eq!(install_file(&path, "rendered", false).unwrap(), "unchanged");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "rendered");
        assert_eq!(path.metadata().unwrap().modified().unwrap(), modified);
    }

    #[test]
    #[trace("FR-049-AC-12")]
    fn existing_different_plist_is_refused_and_preserves_operator_edits() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("job.plist");
        std::fs::write(&path, "operator edits").unwrap();
        let error = install_file(&path, "rendered", false).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert!(error.to_string().contains("--force"));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "operator edits");
    }

    #[test]
    #[trace("FR-049-AC-12")]
    fn force_flag_overwrites_an_existing_different_plist() {
        let args = Args::try_parse_from([
            "installer",
            "--program",
            "Example",
            "--team",
            "DEV",
            "--force",
        ])
        .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("job.plist");
        std::fs::write(&path, "operator edits").unwrap();
        assert_eq!(
            install_file(&path, "rendered", args.force).unwrap(),
            "overwritten (--force)"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "rendered");
    }
}
