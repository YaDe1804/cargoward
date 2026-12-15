# cargoward

Supply-chain firewall for Rust and Cargo dependencies. Member of the ward
family, with Lockward (npm) and bomward (SBOM diffs).

**Status: pre-alpha.** AP0 (roadmap v1 foundation) is complete: the
workspace, `cargo ward version`, and the `scan` stub pass the CI gates.
`cargo ward scan` is not implemented and exits 2. Nothing here is a security
boundary yet. Packages are marked `publish = false`.

## What it will do

cargoward complements the tools that already sit on a Cargo build:

| Tool | Job it keeps |
| --- | --- |
| `cargo-audit` | Known vulnerabilities from the RustSec advisory database |
| `cargo-deny` | License, ban, source, and advisory policy |
| `cargo-vet` | Human audit records of crate versions |
| cargoward | Risk heuristics for code that runs at build time (`build.rs`, proc-macros), plus crates.io index signals: yanked releases, new or changed owners, very young versions, typosquatting |

Planned outputs are text, JSON, SARIF, and CycloneDX. A GitHub Action is a
later deliverable. The product boundary is
[ADR-0001](docs/adr/ADR-0001-scope-and-differentiation.md). The schedule is
the roadmap, not this file.

`cargo-warden` on crates.io is a different project (a code-quality plugin,
command `cargo warden`). cargoward does not use that name. See
[ADR-0003](docs/adr/ADR-0003-package-and-binary-names.md).

## Commands

The crates.io package name is `cargoward`. The binary is `cargo-ward`, so
Cargo dispatches `cargo ward`.

```text
cargo ward version
cargo ward scan
```

`version` prints `cargo-ward <version>` and exits 0. `scan` prints
`not implemented` and exits 2.

### Exit codes

Shared with Lockward and bomward ([ADR-0009](docs/adr/ADR-0009-exit-codes.md)):

| Code | Meaning |
| --- | --- |
| 0 | Success. No policy failed. |
| 1 | Policy violation. |
| 2 | Error: usage, I/O, or an unimplemented command. |

## Workspace

| Path | Package | Role |
| --- | --- | --- |
| `crates/cargoward-core` | `cargoward-core` | Model and analysis. No CLI, filesystem, or network I/O. |
| `crates/cargoward-cli` | `cargoward` | Binary `cargo-ward`. |

Edition 2024. The MSRV and the pinned toolchain are both Rust 1.100.1
([ADR-0005](docs/adr/ADR-0005-msrv-and-toolchain.md)).

## Roadmap

Roadmap snapshots are immutable HTML files. Existing versions are never
edited. The current snapshot is
[roadmap v1](docs/roadmap/cargoward_roadmap_v1.html) (2026-12-01).

## License

Open-source use is [AGPL-3.0-only](LICENSE). A commercial license is a
separate agreement with the copyright holder. See
[COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md).

## Development

```text
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo deny check
```

`rust-toolchain.toml` selects the compiler. Decisions live in
[docs/adr](docs/adr/README.md). Coding-agent rules are in
[AGENTS.md](AGENTS.md). Contribution rules are in
[CONTRIBUTING.md](CONTRIBUTING.md). Security reports follow
[SECURITY.md](SECURITY.md).
