# ADR-0005: MSRV and pinned toolchain

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

Edition 2024 became stable in Rust 1.85.0 (2025-02-20). On 2026-12-01 the
stable channel is 1.100.1, released 2026-11-27. A pre-alpha project that
claims an old MSRV without a CI job on that compiler will break it by
accident. ADR-0002 already selects edition 2024.

## Decision Drivers

- Reproducible local and CI builds.
- One compiler to reason about while the API is still closed (ADR-0002).
- The edition floor and the supported compiler are different facts and must
  not be collapsed into a floating `stable` channel.

## Considered Options

1. `rust-version = "1.85.0"` and CI on the floating stable channel.
2. Pin both `rust-toolchain.toml` and `rust-version` to 1.100.1. CI installs
   that toolchain with rustfmt and clippy.
3. Track nightly.

## Decision

Chosen option: **2**.

`rust-toolchain.toml` pins channel `1.100.1` with the `clippy` and `rustfmt`
components and the `minimal` profile. `workspace.package.rust-version` is
`1.100.1`. The MSRV is the compiler we actually run, not the edition floor.
Edition 2024 is why the MSRV cannot be below 1.85.0. It is not a promise
that 1.85.0 works.

## Consequences

- A dependency that raises its MSRV above 1.100.1 cannot be merged until
  this ADR is superseded and the toolchain pin moves with it.
- Lowering the MSRV requires a new ADR and a CI job that builds on that
  older compiler. This ADR does not add that job.
- Developers and CI use the toolchain file. They do not float on `stable`.
