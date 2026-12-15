# ADR-0008: CI design

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

The foundation has to prove formatting, lints, tests, licenses, advisories,
and duplicate crates on every change. GitHub-hosted runners are the CI
environment. Actions that float on a tag can change behavior without a diff
in this repository. The toolchain pin is ADR-0005. The lint command is
ADR-0007. The license allow-list has to accept this project's
`AGPL-3.0-only` grant (ADR-0004) and the MIT OR Apache-2.0 dependencies
(ADR-0012).

## Decision Drivers

- A compromised or retagged action must not move silently.
- The default token should not be able to write to the repository.
- Tests have to run on the three desktop operating systems the roadmap
  ships binaries for.
- License, advisory, yanked-crate, and duplicate-version failures are
  release blockers, not reports.

## Considered Options

1. Unpinned `actions/checkout@v7` and friends, `permissions: write-all`,
   tests only on Ubuntu.
2. SHA-pinned actions, workflow `permissions: contents: read`, fmt and
   clippy on Ubuntu, `cargo test` on Ubuntu, Windows, and macOS, and
   `cargo-deny` for advisories, licenses, bans (duplicate versions and
   wildcards), and sources.
3. Self-hosted runners with a floating toolchain.

## Decision

Chosen option: **2**.

`.github/workflows/ci.yml` pins:

- `actions/checkout` at `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1)
- `dtolnay/rust-toolchain` at `df2a88e9fe4098bad09cb42c3dec7187f15861fc`
  (master, 2026-11-15), which installs `rust-toolchain.toml`
- `EmbarkStudios/cargo-deny-action` at
  `bb119f768ea239e765aeaef5769558d4f21213aa` (v2.1.5, cargo-deny 0.22.2)

`deny.toml` denies unknown registries and git sources, yanked crates,
duplicate versions, and wildcard requirements. Advisory, unmaintained, and
unsound findings fail the job. The license list is the SPDX set the resolved
graph actually uses, plus `AGPL-3.0-only`.

## Consequences

- Moving an action or widening token permissions requires a new ADR, then
  the pin edit.
- `cargo-deny` is not vendored into the Rust workspace. The action's
  cargo-deny 0.22.2 is the CI checker (ADR-0012).
- Adding a crate whose license is outside `deny.toml` fails CI until the
  allow-list decision is superseded.
- Branch protection is a repository setting, not a file in this ADR. The
  workflow is written so a protected `main` can require these jobs.
