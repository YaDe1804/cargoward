# Architecture decision records

An ADR is the record of one decision. Code, manifests, and CI implement
accepted ADRs. They do not replace them.

Write the ADR before the change, or in the same change that introduces it.
Use [template.md](template.md). The sections are the MADR headings this
project requires: Context, Decision Drivers, Considered Options, Decision,
Consequences.

## Status

| Status | Meaning |
| --- | --- |
| Proposed | Under discussion. Code does not depend on it yet. |
| Accepted | In force. Implementations match it. |
| Superseded | Replaced by a newer ADR. The old body stays as written. |
| Deprecated | No longer in force, and nothing replaced it. |

## Numbering and file names

Take the next free number, including superseded records. Do not reuse a
number. File name: `ADR-NNNN-kebab-case-title.md`.

## Superseding an accepted ADR

Do not rewrite the Context, Decision Drivers, Considered Options, Decision,
or Consequences of an Accepted ADR.

1. Add a new ADR with status Accepted.
2. In the new ADR, set `Supersedes` to the old number and link it.
3. The only edit on the old file is the status line (`Superseded`) and
   `Superseded by`, linking to the new ADR.

The index below is not an ADR. Update it when an ADR is added or superseded.

## Work-package checklist

A work package is not done until:

- `CHANGELOG.md` has an `Unreleased` entry
- every decision in the package has an ADR
- the README status is current
- every public Rust item has rustdoc
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
  `cargo test` pass

## Index

| ADR | Title | Status |
| --- | --- | --- |
| [ADR-0001](ADR-0001-scope-and-differentiation.md) | Scope and differentiation | Accepted |
| [ADR-0002](ADR-0002-workspace-layout.md) | Workspace layout | Accepted |
| [ADR-0003](ADR-0003-package-and-binary-names.md) | Package name and cargo subcommand | Accepted |
| [ADR-0004](ADR-0004-dual-licensing.md) | Dual licensing | Accepted |
| [ADR-0005](ADR-0005-msrv-and-toolchain.md) | MSRV and pinned toolchain | Accepted |
| [ADR-0006](ADR-0006-error-handling-and-unsafe.md) | Error handling and unsafe code | Accepted |
| [ADR-0007](ADR-0007-lint-policy.md) | Lint and formatting policy | Accepted |
| [ADR-0008](ADR-0008-ci-design.md) | CI design | Accepted |
| [ADR-0009](ADR-0009-exit-codes.md) | Exit codes | Accepted |
| [ADR-0010](ADR-0010-english-only.md) | English as the only project language | Accepted |
| [ADR-0011](ADR-0011-decision-records-and-roadmaps.md) | Decision records and roadmap snapshots | Accepted |
| [ADR-0012](ADR-0012-dependency-versions.md) | Dependency and tool versions | Accepted |
| [ADR-0013](ADR-0013-agents-md-as-tool-neutral-source.md) | AGENTS.md as tool-neutral source of agent rules | Accepted |
