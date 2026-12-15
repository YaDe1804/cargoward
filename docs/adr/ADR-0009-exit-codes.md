# ADR-0009: Exit codes

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

Lockward and bomward share a process status convention so a wrapper can run
the ward family and branch on the status. cargoward joins that convention.
AP0 has no policy engine and no scanner. The core crate must not decide
process status (ADR-0002, ADR-0006).

## Decision Drivers

- A policy failure and a broken tool are different outcomes for CI.
- `cargo ward --help` and `cargo ward version` are success paths.
- An unfinished command must not look like a clean scan.
- Status values have to match Lockward and bomward without importing their
  code.

## Considered Options

1. Shell convention only: 0 success, non-zero failure, with no reserved
   policy status.
2. Three codes, mapped only in the CLI: 0 success, 1 policy violation,
   2 error (usage, I/O, or an operation that has no implementation).
3. HTTP-style codes (200, 422, 500).

## Decision

Chosen option: **2**.

| Code | Meaning |
| --- | --- |
| 0 | The command finished and no policy failed. |
| 1 | A configured policy failed. |
| 2 | The command did not finish its job. |

`version` prints `cargo-ward <version>` and exits 0. `scan` has no
implementation in AP0. It prints an error that contains `not implemented`
and exits 2. That is an operational error, not a policy violation, so it
must not exit 1. Clap's own status is preserved for `--help` (0) and usage
errors (2). The core `Error` type does not carry an exit code.

## Consequences

- Future findings that fail policy exit 1. Crashes, unreadable lockfiles,
  and usage errors exit 2.
- CI workflows can treat 1 as "the dependency graph failed review" and 2 as
  "the job itself failed".
- Changing a code, or teaching core about process status, requires a new ADR.
