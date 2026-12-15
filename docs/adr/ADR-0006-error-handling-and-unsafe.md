# ADR-0006: Error handling and unsafe code

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

The core crate and the CLI fail in different ways. Core failures are part of
the library contract. CLI failures include argument parsing, I/O, and
process exit (ADR-0009). The workspace layout (ADR-0002) forbids the core
crate from depending on the CLI. Supply-chain tooling that scans untrusted
crates should not add `unsafe` of its own in the foundation.

## Decision Drivers

- Library callers need a typed error, not a formatted string.
- The binary needs a place to add context and exit.
- Panics in non-test code hide failure classes that should be exit code 2.
- `unsafe` is a separate review surface this product does not need yet.

## Considered Options

1. `anyhow` in both crates, `unwrap` allowed when the programmer is sure.
2. `thiserror` in `cargoward-core`, `anyhow` only in the CLI, no `unwrap` or
   `expect` outside tests, `#![forbid(unsafe_code)]` in both crates, and the
   same forbid as a workspace rustc lint.
3. A hand-written `std::error::Error` impl and no `unsafe` lint, reviewed by
   convention.

## Decision

Chosen option: **2**.

`cargoward-core::Error` is a `thiserror` enum and is `#[non_exhaustive]`.
The CLI converts core and I/O failures into `anyhow::Error` and prints them.
`anyhow` is not a dependency of the core crate. Library and binary code do
not call `unwrap` or `expect`. Tests may. Both crate roots and the workspace
lint table forbid unsafe code.

## Consequences

- A new core failure mode is a new `Error` variant with rustdoc, not a panic
  and not an `anyhow` type inside core.
- Parsing clap into a process exit stays in the CLI, because a help request
  is not a core `Error`.
- Introducing `unsafe` requires a new ADR that names the invariant. A local
  `allow(unsafe_code)` does not satisfy this decision.
