# ix-board

ix-board is a command-line tool and Rust library that reads a Linear workspace and answers planning questions (ready queue, scope reports, program review, agent activity, drift) from structured data. Ticket prose is data and never drives a decision. See [README.md](README.md) and [docs/](docs/how-it-works.md).

## Commands

```bash
make fmt            # format with rustfmt
make fmt-check      # verify formatting (CI gate)
make lint           # clippy with -D warnings
make test           # cargo test
make build          # release build
make clean          # cargo clean
make deny           # cargo deny check licenses
make audit-unsafe   # check that every unsafe block has a // SAFETY: comment
make ci             # fmt-check + lint + test + deny + audit-unsafe
```

## Safety scaffolding

Backported from `agent-ix/ecaz`:

- `clippy.toml` pins MSRV to `1.98.1` and caps cognitive complexity / arg count
- `deny.toml` allow-lists licenses and denies unknown registries/git sources
- `scripts/check_unsafe_comments.sh` runs in CI and locally via `make audit-unsafe`. Every `unsafe {` block must have a `// SAFETY:` comment within the 3 preceding lines, or be listed in `scripts/unsafe_comment_baseline.txt`. Update the baseline with `bash scripts/check_unsafe_comments.sh --update-baseline`.
- `rustfmt.toml` uses 100-char width and `StdExternalCrate` import grouping. CI fails on drift.
- `rust-toolchain.toml` pins to Rust 1.100.0 + rustfmt + clippy.

## Layout

```
src/lib.rs             # read service, ready queue, scope reports, project chunk
src/main.rs            # clap command tree and text renderers
src/cache.rs           # SQLite snapshot cache (five-minute TTL) and hygiene baseline
src/linear.rs          # Linear GraphQL client
src/scope.rs           # selector resolution and leaf progress
src/hygiene.rs         # scope hygiene report and diff
src/program_review.rs  # program document schema, program check, roadmap
src/program_registry.rs # program lookup, selection and edits
src/program_store.rs   # program documents in ix-relay (revision-checked writes)
src/work_scope.rs      # scope type, reference resolution, membership
src/scope_cli.rs       # scope, program and skills command groups
src/skills_check.rs    # skills check: skill-file invocations against the command tree
src/{chain,orphans,reconcile}.rs   # program review commands
src/drift.rs           # drift evidence, signals and alerts
src/agents/            # agents verdicts, Herdr and harness adapters
examples/              # export_schema (JSON Schema for wire types)
tests/                 # integration tests and fixtures
spec/                  # requirements artifacts
docs/                  # user documentation and figures (docs/images/figures.json via `ixd build`)
plugin/                # Claude Code and Codex plugin skills
scripts/               # local tooling
```
