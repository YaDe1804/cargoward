# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Pre-alpha workspace: `cargoward-core` and the `cargoward` package, binary
  `cargo-ward`, with `version` and a `scan` stub.
- AGPL-3.0-only grant, commercial-license notice, and SPDX headers.
- CI for formatting, clippy, tests on Linux, Windows, and macOS, and
  cargo-deny. Actions are pinned by commit.
- Architecture decision records ADR-0001 through ADR-0013.
- Project rule for ADRs, English, and immutable roadmap snapshots.

### Changed

- Consolidated agent rules in `AGENTS.md` as the single authoritative source;
  `.cursor/rules/project-standards.mdc` now only points to it (ADR-0013).

### Fixed

- rustfmt formatting, `clippy::needless_pass_by_value` in the CLI entry
  point, and missing crate-level rustdoc in integration tests.
- Versioned the workspace-internal `cargoward-core` dependency and aligned
  `deny.toml` license allowances with the resolved dependency graph so
  `cargo deny check` passes.
