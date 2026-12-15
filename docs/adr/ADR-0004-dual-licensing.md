# ADR-0004: Dual licensing

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

cargoward is part of the ward family. Lockward is distributed under
AGPL-3.0-only with a commercial license for use the AGPL does not permit.
The AGPL's "How to Apply" text suggests offering later versions. That offer
is not automatic: the copyright holder chooses the grant. The project has
no separate legal entity and no published mailbox. The copyright line used
in source is "The cargoward Contributors".

## Decision Drivers

- Family alignment with Lockward.
- Network-copyleft for the open-source grant, without an open-ended "any
  later version" grant.
- A real commercial path for organizations that cannot accept the AGPL.
- SPDX identifiers that `cargo` and `cargo-deny` understand.
- No invented contact address.

## Considered Options

1. MIT OR Apache-2.0, matching most of crates.io.
2. AGPL-3.0-or-later only.
3. AGPL-3.0-only, plus a commercial license granted by separate written
   agreement. Full AGPL text in `LICENSE`. Short notice in
   `COMMERCIAL-LICENSE.md`. SPDX `AGPL-3.0-only` on every `.rs` file.
4. Business Source License with a change date.

## Decision

Chosen option: **3**.

Open-source use is AGPL-3.0-only. Later AGPL versions are not granted.
`LICENSE` is the unmodified GNU AGPL version 3 text. `COMMERCIAL-LICENSE.md`
states that a commercial license is a separate agreement from the copyright
holder, The cargoward Contributors, and that public issues are not a
licensing channel. Every Rust source file starts with the copyright line and
`SPDX-License-Identifier: AGPL-3.0-only`. The Cargo `license` field is
`AGPL-3.0-only`.

## Consequences

- `cargo-deny` must allow `AGPL-3.0-only` (ADR-0008).
- Adding a mailbox, a company name, or a contributor license agreement is a
  new ADR, not an edit of this one.
- Dependencies must stay compatible with this distribution. Their licenses
  are allow-listed in `deny.toml`, not relicensed.
