# Contributing

Thank you for contributing to cargoward. By submitting a change you agree
that it is licensed under AGPL-3.0-only plus the commercial-license terms
in [COMMERCIAL-LICENSE.md](COMMERCIAL-LICENSE.md), as decided in
[ADR-0004](docs/adr/ADR-0004-dual-licensing.md).

## Language

Write code, CLI text, docs, ADRs, issues, and commits in English
([ADR-0010](docs/adr/ADR-0010-english-only.md)).

## Decisions

Record architecture, dependency, tool, license, format, interface, CI,
naming, and rejected-alternative decisions in `docs/adr/` before the code,
or in the same change. Follow
[the ADR process](docs/adr/README.md). Do not edit the body of an accepted
ADR. Do not edit files in `docs/roadmap/`. Add a new
`cargoward_roadmap_vN.html` when the plan changes.

Do not add placeholders or `TODO` markers unless the marker cites an issue.

## Code

- Rust 1.100.1, edition 2024 (`rust-toolchain.toml`, [ADR-0005](docs/adr/ADR-0005-msrv-and-toolchain.md)).
- `thiserror` in `cargoward-core`, `anyhow` only in the CLI.
- No `unwrap` or `expect` outside tests. No `unsafe`
  ([ADR-0006](docs/adr/ADR-0006-error-handling-and-unsafe.md)).
- Every `.rs` file starts with the copyright and SPDX header.
- Document every public item.
- Keep `Cargo.lock` in the commit. New direct dependencies supersede
  [ADR-0012](docs/adr/ADR-0012-dependency-versions.md).

Before opening a pull request:

```text
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Update `CHANGELOG.md` under `Unreleased`. The code of conduct is
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Security reports follow
[SECURITY.md](SECURITY.md), not the public issue tracker.
