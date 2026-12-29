# =============================================================================
# ix-board Makefile
# =============================================================================

CARGO ?= cargo

.PHONY: help
help:
	@echo "Available targets:"
	@echo "  make figures          - Regenerate docs/images from docs/images/figures.json (ixd build)"
	@echo "  make figures-check    - Fail when docs/images are stale; writes nothing"
	@echo "  make fmt              - Format with rustfmt"
	@echo "  make fmt-check        - Verify formatting (CI gate)"
	@echo "  make lint             - Clippy with -D warnings"
	@echo "  make test             - cargo test"
	@echo "  make build            - Release build"
	@echo "  make clean            - cargo clean"
	@echo "  make deny             - cargo deny check licenses"
	@echo "  make audit-unsafe     - Enforce // SAFETY: comments on unsafe blocks"
	@echo "  make ci               - All CI gates locally (fmt-check + lint + test + deny + audit-unsafe)"
	@echo "  make module-package   - Package the ix board module (VERSION=X.Y.Z)"

# =============================================================================
# Format / Lint / Test
# =============================================================================

.PHONY: fmt
fmt:
	$(CARGO) fmt --all

.PHONY: fmt-check
fmt-check:
	$(CARGO) fmt --all -- --check

.PHONY: lint
lint:
	$(CARGO) clippy --all-targets -- -D warnings

.PHONY: test
test:
	$(CARGO) test

.PHONY: build
build:
	$(CARGO) build --release

.PHONY: build-team-exporter
build-team-exporter:
	$(CARGO) build --release --bin ix-team-exporter

.PHONY: clean
clean:
	$(CARGO) clean

# =============================================================================
# Supply chain & safety
# =============================================================================

.PHONY: deny
deny:
	$(CARGO) deny check licenses

.PHONY: cargo-audit
cargo-audit:
	$(CARGO) audit

.PHONY: audit-unsafe
audit-unsafe:
	bash scripts/check_unsafe_comments.sh

# =============================================================================
# Composite
# =============================================================================

.PHONY: ci
ci: fmt-check lint test deny audit-unsafe

# =============================================================================
# Documentation figures
# =============================================================================
# docs/images/figures.json defines the figures; `ixd build` (agent-ix/ix-diagrams) renders them.
# Install it with: cargo install --git https://github.com/agent-ix/ix-diagrams ix-diagrams

IXD ?= ixd

.PHONY: figures
figures:
	$(IXD) build docs/images/figures.json --out docs/images

.PHONY: figures-check
figures-check:
	$(IXD) build docs/images/figures.json --out docs/images --check

# =============================================================================
# Scheduled jobs
# =============================================================================

# Install the plan controller timer for one program: make install-plan-controller PROGRAM=FPC
# Put the pack directories in ~/.config/ix-board/plan-controller.env first (see docs/cli-reference.md).
.PHONY: install-plan-controller
install-plan-controller:
	@test -n "$(PROGRAM)" || { echo "name the program: make install-plan-controller PROGRAM=<name>"; exit 2; }
	mkdir -p $(HOME)/.config/systemd/user
	cp deploy/systemd-user/ix-board-plan-controller@.service deploy/systemd-user/ix-board-plan-controller@.timer $(HOME)/.config/systemd/user/
	systemctl --user daemon-reload
	systemctl --user enable --now ix-board-plan-controller@$(PROGRAM).timer

# Install the daily flow round timer for one program: make install-flow-round PROGRAM=FPC
# The sources come from [flow] of ~/.config/ix-board/config.toml (see docs/cli-reference.md).
.PHONY: install-flow-round
install-flow-round:
	@test -n "$(PROGRAM)" || { echo "name the program: make install-flow-round PROGRAM=<name>"; exit 2; }
	mkdir -p $(HOME)/.config/systemd/user
	cp deploy/systemd-user/ix-board-flow-round@.service deploy/systemd-user/ix-board-flow-round@.timer $(HOME)/.config/systemd/user/
	systemctl --user daemon-reload
	systemctl --user enable --now ix-board-flow-round@$(PROGRAM).timer

# Install the daily general metrics timer for one program: make install-flow-metrics PROGRAM=FPC
# The change pack and the sources come from [flow] of ~/.config/ix-board/config.toml.
.PHONY: install-flow-metrics
install-flow-metrics:
	@test -n "$(PROGRAM)" || { echo "name the program: make install-flow-metrics PROGRAM=<name>"; exit 2; }
	mkdir -p $(HOME)/.config/systemd/user
	cp deploy/systemd-user/ix-board-flow-metrics@.service deploy/systemd-user/ix-board-flow-metrics@.timer $(HOME)/.config/systemd/user/
	systemctl --user daemon-reload
	systemctl --user enable --now ix-board-flow-metrics@$(PROGRAM).timer

# Install the nightly trace extract timer for one program: make install-trace-extract PROGRAM=FPC
# Put IX_BOARD_OBLIGATIONS, IX_BOARD_FLOW_PACK, IX_BOARD_FSL and IX_BOARD_TRACE_ROLE in
# ~/.config/ix-board/trace-extract.env first (see docs/cli-reference.md).
.PHONY: install-trace-extract
install-trace-extract:
	@test -n "$(PROGRAM)" || { echo "name the program: make install-trace-extract PROGRAM=<name>"; exit 2; }
	mkdir -p $(HOME)/.config/systemd/user
	cp deploy/systemd-user/ix-board-trace-extract@.service deploy/systemd-user/ix-board-trace-extract@.timer $(HOME)/.config/systemd/user/
	systemctl --user daemon-reload
	systemctl --user enable --now ix-board-trace-extract@$(PROGRAM).timer

# =============================================================================
# ix module
# =============================================================================
# `ix board` runs the released ix-board. The package format, digest and index come
# from ix-module-release of quire-cli. Build one binary for each platform first.

IX_MODULE_RELEASE_REV ?= 43875f49eb78bfbe218fc6be475a1fdb9847a0f2
MODULE_BINARIES ?= dist/bin
MODULE_OUT ?= dist/ix-module
MODULE_TOOLS ?= $(CURDIR)/target/module-tools

# make module-package VERSION=X.Y.Z
.PHONY: module-package
module-package:
	@test -n "$(VERSION)" || { echo "name the version: make module-package VERSION=<X.Y.Z>"; exit 2; }
	$(CARGO) install --locked --git https://github.com/agent-ix/quire-cli --rev $(IX_MODULE_RELEASE_REV) --root $(MODULE_TOOLS) ix-module-release
	$(MODULE_TOOLS)/bin/ix-module-release package --version "$(VERSION)" --module module --out $(MODULE_OUT) \
		linux/x86_64=$(MODULE_BINARIES)/x86_64-unknown-linux-gnu/ix-board \
		linux/aarch64=$(MODULE_BINARIES)/aarch64-unknown-linux-gnu/ix-board \
		macos/aarch64=$(MODULE_BINARIES)/aarch64-apple-darwin/ix-board
