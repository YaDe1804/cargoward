# ADR-0013: AGENTS.md as tool-neutral source of agent rules

- Status: Accepted
- Date: 2026-12-15
- Supersedes: none
- Superseded by: none

## Context

AP0 kept agent instructions in two places: `AGENTS.md` and the Cursor rule
`.cursor/rules/project-standards.mdc`. ADR-0011 made the Cursor rule always
apply and assigned it the pointer plus the work-package exit criteria. The
two files drifted: the Cursor rule named the ADR file convention
`ADR-NNNN-...` while `AGENTS.md` asked for `NNNN-...`, and `AGENTS.md` lacked
details such as the process pointer, the exact immutability edit rule, and
the full language list. Agents other than Cursor read `AGENTS.md`, so
duplicated rules can give different instructions per tool.

## Decision Drivers

- One normative rule set for every coding agent, regardless of tool.
- Tool-specific files must not become a second source of truth.
- Cursor must still load the rules automatically.
- Every rule in the repository must be discoverable from a tool-neutral file.

## Considered Options

1. Keep both files complete and synchronize them manually.
2. Make `AGENTS.md` the single authoritative source, merge missing rules into
   it, and reduce `.cursor/rules/project-standards.mdc` to a pointer that
   keeps `alwaysApply: true`.
3. Keep only the Cursor rule and remove `AGENTS.md`.

## Decision

Chosen option: **2**.

`AGENTS.md` is the only source of agent rules in this repository. The Cursor
rule keeps its frontmatter with `alwaysApply: true` and only points to
`AGENTS.md`. The ADR filename convention is aligned with the files on disk:
`ADR-NNNN-title-in-kebab-case.md`. Option 1 was rejected because duplicated
rules drift. Option 3 was rejected because it binds the repository to Cursor
and leaves other agents without a rule file.

## Consequences

- Rule changes are edited in `AGENTS.md` only.
- `.cursor/rules/project-standards.mdc` must not duplicate rules; it points
  back to `AGENTS.md`.
- The ADR process in `docs/adr/README.md` and the decisions in ADR-0001
  through ADR-0012 remain in force. ADR-0011 is not superseded because its
  decision-record and roadmap rules are unchanged.
- Later tool-specific adapters need only reference `AGENTS.md`.
