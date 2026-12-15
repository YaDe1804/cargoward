# AGENTS.md – cargoward

Binding rules for every AI coding agent (Devin, OpenCode, Cursor, others) working in this repository.
This file is the single authoritative source for agent rules; tool-specific files only point here.
If anything here conflicts with a task description, stop and ask instead of guessing.

## Project

- **cargoward** – supply-chain firewall for Rust/Cargo dependencies. Part of the "ward" family
  (Lockward for npm, bomward for SBOM diffs).
- Core differentiator: risk analysis of code that runs at **build time** (`build.rs`, proc-macros),
  plus registry signals (yanked, owner changes, very young versions, typosquatting). Known-CVE
  matching (RustSec/OSV) is table stakes, not the focus.
- Crate name on crates.io: `cargoward`. Binary name: `cargo-ward` (invoked as `cargo ward ...`).
- License: AGPL-3.0-only + commercial license (dual licensing). Every `.rs` file carries an SPDX header.
- Language: **English only** – code, identifiers, CLI text, docs, ADRs, issues, PR texts, and commits.

## Workflow

- `main` is protected. All work happens on a branch and lands via pull request.
- Branch names: `ap<N>-<short-topic>` (e.g. `ap1-lockfile-ingest`) or `fix/<topic>`.
- Commits: Conventional Commits (`feat:`, `fix:`, `docs:`, `chore:`, `refactor:`, `test:`, `ci:`).
- One work package (AP) per PR unless the task says otherwise. Keep PRs reviewable.
- Never push to `main`, never force-push, never rewrite published history.

## Definition of done (every PR)

Close a work package only when all of these are true:

1. `cargo fmt --check` passes.
2. `cargo clippy --all-targets --all-features -- -D warnings` passes.
3. `cargo test --all-features` passes; new logic has tests (unit + fixture-based where applicable).
4. `cargo deny check` passes.
5. Every public item has rustdoc.
6. `CHANGELOG.md` updated under `## [Unreleased]` (Keep a Changelog format).
7. README status matches the product and is current.
8. All decisions made in the PR are recorded as accepted ADRs (see below).
9. PR description lists: what changed, which ADRs were added, how it was tested, open follow-ups.

## Architecture decision records (mandatory)

- **Every** decision is documented as an ADR in `docs/adr/` – architecture, dependencies (adding,
  replacing, removing a crate), tools, data formats, interfaces, CI, naming, licensing, and
  alternatives that were rejected.
- Write the ADR **before or together with** the code that implements it. No undocumented decisions.
- Format: MADR (Context, Decision Drivers, Considered Options, Decision, Consequences).
  Use `docs/adr/template.md`. Process: `docs/adr/README.md`. Number sequentially
  (`ADR-0001`, …). File name: `ADR-NNNN-title-in-kebab-case.md`.
- Status: Proposed / Accepted / Superseded / Deprecated.
- Accepted ADRs are **never edited** in substance. Do not rewrite the body of an Accepted ADR.
  A changed decision gets a new ADR that supersedes the old one; both link to each other. The only
  edit allowed on the old file is the status line and the supersession links. Keep the index in
  `docs/adr/README.md` up to date.

## Roadmaps

- Roadmaps live in `docs/roadmap/` as standalone HTML files: `cargoward_roadmap_vN.html`.
- **Never modify or overwrite an existing roadmap version.** A new snapshot is a new file.
  Roadmaps are maintained by the project owner; agents do not create or edit them unless a task
  explicitly asks for a new version.

## Code quality

- Follow accepted ADRs. Depend on current stable releases. Enterprise-grade: idiomatic Rust,
  no shortcuts.
- `#![forbid(unsafe_code)]` in all crates.
- Errors: `thiserror` in libraries, `anyhow` only in the CLI binary. No `unwrap()`/`expect()`
  outside tests.
- Library crates do no direct terminal I/O; the CLI owns presentation.
- No placeholder code, no `todo!()`, no TODO comments without a linked GitHub issue. A marker
  must cite an issue, for example `// Tracked in issue #15.`.
- Exit codes: `0` = ok, `1` = policy violation / findings above threshold, `2` = error.
  Keep consistent with Lockward and bomward.
- Network access must be optional: every feature that queries crates.io, the index or advisory
  databases needs an offline mode with a verified local cache, and tests must not hit the network
  (use recorded fixtures).
- Be polite to crates.io: respect its crawler policy, set a descriptive User-Agent, rate-limit,
  and cache.

## Security of the tool itself

- cargoward analyses untrusted code. It must **never execute** analysed code: no building,
  no running `build.rs`, no proc-macro expansion of dependencies. Analysis is static only.
- Treat all input (lockfiles, manifests, downloaded `.crate` archives) as hostile: size limits,
  path-traversal checks when unpacking, no symlink following, timeouts on network calls.
- Parsers get fuzz targets (`cargo fuzz`) before the first release.

## CI

- GitHub Actions are pinned by full commit SHA, `permissions` are minimal (`contents: read`
  unless a job needs more).
- Matrix: ubuntu, windows, macos.
