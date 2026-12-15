# ADR-0012: Dependency and tool versions

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

AP0's dependency graph is the CLI stack and the test stack, nothing else.
Floating to whatever `cargo add` resolves six months later, and floating CI
tools independently of `deny.toml`, makes license review unreproducible.
The MSRV pin is ADR-0005. The checker that enforces versions and licenses
in CI is ADR-0008.

## Decision Drivers

- Current stable crates, not year-old majors and not git snapshots.
- A lockfile so CI, `cargo-deny`, and developers resolve the same graph.
- Dependabot can move versions, but a human accepts the diff and the ADR
  stays true until the policy itself changes.
- No wildcard requirements.

## Considered Options

1. Exact `version = "=x.y.z"` on every crate and no lockfile.
2. Caret requirements on the current stable release, `Cargo.lock` committed,
   Dependabot weekly for `cargo` and `github-actions`. cargo-deny 0.22.2
   runs from the pinned action, not as a workspace dependency.
3. Git dependencies on default branches.

## Decision

Chosen option: **2**.

Direct requirements at the time of this decision:

| Crate | Requirement | Role |
| --- | --- | --- |
| `thiserror` | 2.0.21 | Core errors |
| `anyhow` | 1.0.105 | CLI errors only |
| `clap` | 4.6.10, feature `derive` | CLI parsing |
| `assert_cmd` | 2.2.2 | CLI tests |
| `predicates` | 3.1.4 | CLI output assertions |

Option 1 was rejected because caret ranges plus a lockfile are the Cargo
default and still reviewable. Option 3 was rejected because git tips bypass
the registry policy in `deny.toml`.

## Consequences

- `Cargo.lock` is a source file. Updates are intentional diffs.
- A new direct dependency is a change to this table only by superseding this
  ADR. Transitive crates do not each get an ADR.
- `cargo-deny` stays outside the compiled graph so the scanner and the
  scanner's policy tool do not share a version resolution.
- Wildcard requirements fail CI (ADR-0008).
