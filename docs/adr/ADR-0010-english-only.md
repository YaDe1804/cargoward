# ADR-0010: English as the only project language

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

The ward family is discussed in more than one human language. The repository
is the interface for contributors, packagers, and CI logs. Mixed languages
in diagnostics make snapshots and SARIF rules brittle. ADR-0001 makes the
CLI and the report formats part of the product contract.

## Decision Drivers

- Diagnostics, ADRs, and issue templates are part of the product, not
  comments around it.
- Search and review only work if one language is canonical.
- Translation of user-facing help can be added later without making the
  source bilingual now.

## Considered Options

1. German for docs and commits, English for identifiers only.
2. English for source, CLI text, rustdoc, ADRs, READMEs, issue templates,
   and commit messages. Identifiers are English too.
3. Bilingual docs, kept in pairs.

## Decision

Chosen option: **2**.

Repository artifacts are English. A conversation outside the repository may
use another language, but anything committed is English. Option 3 is
rejected because paired docs drift. Option 1 is rejected because the CLI
contract and the family tools are English.

## Consequences

- New CLI strings, rustdoc, and ADRs are written in English.
- A localization catalog would be a new ADR with a single source language
  still equal to English.
- This ADR does not require translating third-party license texts. `LICENSE`
  stays the unmodified English AGPL (ADR-0004).
