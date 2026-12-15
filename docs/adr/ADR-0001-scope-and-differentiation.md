# ADR-0001: Scope and differentiation

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

Cargo already has tools for known vulnerabilities (`cargo-audit`), license and
ban policy (`cargo-deny`), and human audit records (`cargo-vet`). Those tools
do not score the risk of code the compiler runs while building a downstream
crate, and they do not turn crates.io index metadata into build-time signals.
cargoward is the Rust member of the ward family, next to Lockward (npm) and
bomward (SBOM diffs). Roadmap v1 also schedules advisory matching, report
formats, and a GitHub Action as later work packages. This ADR fixes the
product boundary those packages have to respect.

## Decision Drivers

- Build scripts and procedural macros execute on the developer and CI host.
- Registry metadata (yanked releases, owner changes, brand-new publishes,
  look-alike names) often moves before a CVE exists.
- One product should not pretend to be the license gate or the human-audit
  log.
- Report formats have to fit CI code scanning and SBOM pipelines.
- The roadmap already names the work packages. This record defines scope, not
  a second roadmap.

## Considered Options

1. A thin wrapper around `cargo-audit` with a different CLI.
2. A supply-chain firewall whose distinguishing checks are build-time code
   and crates.io metadata, with known advisories, text/JSON/SARIF/CycloneDX
   output, and a later GitHub Action scheduled around that core.
3. An in-process sandbox that blocks `build.rs` and proc-macros at runtime.

## Decision

Chosen option: **2**.

cargoward complements `cargo-audit`, `cargo-deny`, and `cargo-vet`. Its
distinguishing checks are heuristics for code that runs at build time
(`build.rs`, proc-macros) and metadata signals from the crates.io index
(yanked releases, new or changed owners, very young versions, typosquatting).
Known-vulnerability matching is in scope as a later work package so one
command can fail a build, and it does not replace `cargo-audit`. License
policy and human audits stay with `cargo-deny` and `cargo-vet`. Planned
outputs are text, JSON, SARIF, and CycloneDX. A GitHub Action is a later
deliverable, not part of the library. Runtime sandboxing of build scripts is
out of scope.

## Consequences

- AP0 ships no detection. `scan` is a stub (ADR-0009).
- Analysis lives in `cargoward-core` (ADR-0002). The CLI only adapts input
  and output.
- Implementers do not add license bans, `cargo-vet` imports, or a sandbox
  under this decision.
- Advisory matching, report emitters, and the GitHub Action wait for their
  own work packages and, where they narrow this boundary, for a new ADR.
