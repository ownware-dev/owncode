---
name: write-adr
description: Create a new Architecture Decision Record (ADR) under docs/adr/ whenever introducing a major architectural change or selecting a key dependency.
---

# Write an Architecture Decision Record

1. List `docs/adr/` to find the next sequential 4-digit number (`NNNN`).
2. Create `docs/adr/NNNN-short-kebab-title.md` in crisp technical English using this structure:
   * `# ADR-NNNN: <Title>`
   * Metadata: `Date`, `Status` (`Proposed` | `Accepted` | `Superseded by ADR-XXXX`).
   * `## Context` — the problem, constraints, and real-world facts driving the decision.
   * `## Decision` — the concrete choice made.
   * `## Consequences` — positive tradeoffs, negative tradeoffs, and follow-up mitigations.
   * `## Alternatives Considered` — concise bullet list of rejected options and why.
3. Reference the new ADR in the pull request description and `AGENTS.md` if it alters repository rules.
