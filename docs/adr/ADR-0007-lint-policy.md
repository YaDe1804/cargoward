# ADR-0007: Lint and formatting policy

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

The workspace has two crates plus integration tests. Lint levels need one
source of truth so CI and laptops do not drift. Public items must be
documented (work-package exit criterion, ADR-0011). Unsafe is already
forbidden (ADR-0006). The toolchain pins rustfmt (ADR-0005).

## Decision Drivers

- Pedantic clippy catches API and style issues worth seeing on a new code
  base.
- Developers need a local edit loop that is not denied on every warning
  inside the editor, while CI still fails the branch.
- Formatting must be deterministic on Windows and Unix.
- Missing rustdoc should fail CI rather than depend on review memory.

## Considered Options

1. Default rustc and clippy warnings, format locally by habit.
2. Workspace clippy `pedantic` at warn, workspace `missing_docs` at warn,
   `unsafe_code` at forbid. CI runs
   `cargo clippy --all-targets -- -D warnings`. `rustfmt.toml` sets
   `style_edition = "2024"`, `max_width = 100`, and Unix newlines.
3. Deny pedantic inside `Cargo.toml`, so every warning is a local compile
   error.

## Decision

Chosen option: **2**.

Pedantic stays a warning in the manifest so individual lints can be allowed
in a reviewed attribute when they conflict with a higher ADR. CI denies
every warning, including rustc warnings and `missing_docs`. `cargo fmt
--check` is the format gate. Option 3 was rejected because a deny-by-default
pedantic set makes targeted allows noisier than a CI gate.

## Consequences

- New public items need rustdoc or CI fails.
- `#[allow(clippy::...)]` is acceptable only with a reason that cites the
  lint and why the ADR still holds. Disabling `unsafe_code` is not
  acceptable (ADR-0006).
- Raising the clippy group beyond pedantic, or switching the format edition,
  is a new ADR.
