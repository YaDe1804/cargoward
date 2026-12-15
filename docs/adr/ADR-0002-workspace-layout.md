# ADR-0002: Workspace layout

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

The product needs a library for the model and analysis, and a Cargo
subcommand for humans and CI. Those two change for different reasons. Mixing
them would force every analysis test to build clap and would let file and
terminal I/O leak into the model. Names of the crates are decided in
ADR-0003. Error types are decided in ADR-0006.

## Decision Drivers

- Analysis must be testable without a terminal or a filesystem.
- The CLI must be free to change flags without rewriting the model.
- Edition 2024 is the current stable edition.
- The repository is a single product, not a set of independently versioned
  releases, during pre-alpha.

## Considered Options

1. One crate that both parses input and prints reports.
2. A Cargo workspace: `cargoward-core` for the model and analysis,
   `crates/cargoward-cli` for the binary, resolver 3, edition 2024.
3. Publish the core crate as its own product with a stable API in AP0.

## Decision

Chosen option: **2**.

`cargoward-core` holds the domain model and analysis. It does not depend on
the CLI, clap, or anyhow, and it does not open files, sockets, or a
terminal. Callers pass already loaded input. The CLI crate reads the
environment and renders results. The workspace uses resolver 3 and edition
2024. Both packages inherit `publish = false` until a later release ADR
turns publication on. The core crate is not a supported public API in AP0.

## Consequences

- AP1 parsing of `Cargo.lock` is a pure function of text the CLI has already
  read.
- A dependency from core to the CLI crate is a bug.
- Filesystem, network, and process exits belong in the CLI (exit codes:
  ADR-0009).
- Turning `publish` on, or promising core's API, requires a new ADR.
