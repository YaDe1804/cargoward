# ADR-0011: Decision records and roadmap snapshots

- Status: Accepted
- Date: 2026-12-01
- Supersedes: none
- Superseded by: none

## Context

AP0 needs a rule for how later decisions are recorded. Without it, scope
from ADR-0001 and the roadmap can be edited in place until nobody can tell
what was true when a release was cut. Cursor needs the same rule in the
worktree so agents do not skip the record.

## Decision Drivers

- One decision per ADR, written in MADR sections, so rejected options stay
  visible.
- Accepted decisions must stay readable after they are replaced.
- Roadmap history has to survive a change of plan.
- A work package needs an objective end, not a feeling that the code looks
  done.

## Considered Options

1. Decisions live in pull-request text and chat only.
2. ADRs in `docs/adr/` using Context, Decision Drivers, Considered Options,
   Decision, and Consequences. Status is Proposed, Accepted, Superseded, or
   Deprecated. Accepted bodies are immutable. A replacement ADR links both
   ways. The only edit on the old file is the status line and the link.
   Roadmaps are `docs/roadmap/cargoward_roadmap_vN.html` and are never
   edited after they land. `.cursor/rules/project-standards.mdc` always
   applies and points at this process.
3. Rewrite a single `DESIGN.md` as the plan changes.

## Decision

Chosen option: **2**.

The process in `docs/adr/README.md` is normative. The Cursor rule is a
pointer plus the exit criteria, not a second process. A work package ends
only when `CHANGELOG.md` (`Unreleased`) is updated, ADRs for that package
are accepted, the README status is current, every public item has rustdoc,
and `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
`cargo test` pass.

## Consequences

- This ADR does not restate ADR-0001 through ADR-0010. Those files are the
  decisions.
- Editing `docs/roadmap/cargoward_roadmap_v1.html` is forbidden. The next
  plan is `cargoward_roadmap_v2.html`.
- Changing the ADR template or the immutability rule requires a new ADR.
