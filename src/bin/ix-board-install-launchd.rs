// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stages local cadence LaunchAgents without loading or starting them.

use std::io;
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
}

const TEMPLATES: [(&str, &str); 4] = [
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

#[implements("FR-049-AC-12")]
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
        std::fs::write(&path, content)?;
        println!("{}", path.display());
    }
    Ok(())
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
        let output = render(
            Path::new("/home/a & b"),
            Path::new("/opt/ix-board"),
            "host-a",
            "Example",
            "DEV",
        )
        .unwrap();
        assert_eq!(output.len(), 4);
        for (_, text) in &output {
            assert!(text.contains("/opt/ix-board"));
            assert!(text.contains("/home/a &amp; b/Library/Logs"));
            assert!(text.contains("<string>host-a</string>"));
            assert!(!text.contains('@'));
        }
        assert!(output[0].1.contains("retro-dev"));
        assert!(output[3].1.contains("<string>Example</string>"));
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
}
