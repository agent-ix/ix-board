---
id: FR-093
title: "Ship ix-board as the ix board module"
type: FR
relationships:
  - target: "ix://agent-ix/ix-cli/spec/functional/optional/FR-200"
    type: depends_on
  - target: "ix://agent-ix/ix-cli/spec/functional/optional/FR-201"
    type: depends_on
  - target: "ix://agent-ix/ix-module/FR-001"
    type: depends_on
---
# FR-093: Ship ix-board as the ix board module

## Description

The repository SHALL package the released `ix-board` program as the `ix` module
`agent-ix/board`, one package for each platform, so that `ix board <arguments>`
runs `ix-board <arguments>`.

## Behavior

- `module/ix-module.toml` SHALL claim the `board` root with one passthrough route
  at the root, so that `ix` passes every argument, stream and the exit status
  through. `ix board --help` shows the module's help, which is the rule of the
  host.
- The platforms are `linux/x86_64`, `linux/aarch64` and `macos/aarch64`.
- `make module-package` SHALL write each package and `ix-index.json` with the
  `ix-module-release` tool of quire-cli at a full commit, so that one package
  format and one digest exist.
- Each package holds the manifest, `bin/ix-board` and one test case. The module
  holds no service: `ix-team-exporter`, `ix-board-install-launchd` and the unit
  files stay with the standalone install.
- Every installer and service file of this repository SHALL start the standalone
  program in `~/.local/bin`, so that no service runs a module copy. The content
  store of `ix` is never on their search path.
- `ix-board` has no command that replaces its own program. The module copy is
  updated by `ix`, and the standalone copy as before.
- The variables the host passes to the module are those of
  [ix-cli FR-201](ix://agent-ix/ix-cli/spec/functional/optional/FR-201). The
  manifest cannot add one.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-093-AC-1 | The checked-in manifest parses as a module manifest, claims `board` with one passthrough route to `bin/ix-board` at the root, and names the three platforms. | Test |
| FR-093-AC-2 | `make module-package` installs `ix-module-release` at a full commit and runs `package` with one binary for each platform of the manifest, and no other. It stops when no version is given. | Test |
| FR-093-AC-3 | Every systemd unit starts its program from `~/.local/bin`, the launchd collector searches `~/.local/bin` first, and the launchd installer renders `~/.local/bin/ix-board` when no binary is given. | Test |
| FR-093-AC-4 | `ix board <arguments>` and `ix-board <arguments>` give the same streams and exit status, inside and outside a Herdr pane, except for a help flag before any subcommand. | Demonstration |

## Dependencies

- [ix-cli FR-200](ix://agent-ix/ix-cli/spec/functional/optional/FR-200) reserves the root.
- [ix-module FR-001](ix://agent-ix/ix-module/FR-001) is the manifest contract.
