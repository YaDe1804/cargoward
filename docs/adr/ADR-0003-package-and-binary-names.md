# ADR-0003: Package name and cargo subcommand

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

`cargo install <name>` uses the package name. `cargo <cmd>` requires a
binary named `cargo-<cmd>`. Cargo then invokes that binary with `<cmd>` as
the first argument. The crates.io package `cargo-warden` (0.3.1, published
2026-11-13 by zkz098) is a code-quality plugin. Its command is
`cargo warden` and its binary is `cargo-warden`. An unrelated GitHub project
also named cargo-warden sandboxes build scripts with eBPF. Neither is this
product (ADR-0001).

## Decision Drivers

- `cargo ward` must work after installation.
- The crates.io name must not be `cargo-warden` and must match the product
  name used by the ward family.
- Direct invocation of the binary must keep working for tests and scripts.
- Publication is deferred (ADR-0002), but the names must be right before the
  first publish.

## Considered Options

1. Package `cargoward`, binary `cargo-ward`, accept a leading `ward` argument.
2. Package `cargo-ward`, binary `cargo-ward`.
3. Package `cargoward`, binary `cargoward`, so the command is not a Cargo
   subcommand.
4. Package or binary `cargo-warden`.

## Decision

Chosen option: **1**.

The crates.io package name is `cargoward`. The only binary is `cargo-ward`,
built from `crates/cargoward-cli`. The CLI strips a leading `ward` argument
inserted by Cargo and otherwise parses the remaining arguments unchanged.
Option 4 is rejected because that name is already a different crate and a
different command. Option 2 is rejected because the required package name is
`cargoward`. Option 3 is rejected because it breaks `cargo ward`.

## Consequences

- `cargo install cargoward` is the future install line. It does not collide
  with `cargo install cargo-warden`.
- `cargo ward` and `cargo warden` stay different commands.
- Tests invoke `cargo-ward` with the argument `ward`, which is what Cargo
  does.
- Renaming the package or the binary requires a new ADR.
