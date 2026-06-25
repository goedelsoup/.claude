---
name: adr-authoring
description: Author and maintain Architecture Decision Records (ADRs). Use when capturing a significant technical decision, recording why an option was rejected, or superseding a prior decision. ADRs are the source of truth for *why* the code is shaped as it is.
---

# Architecture Decision Records

An ADR captures one significant decision and the reasoning behind it, so the
"why" survives long after the people and the PR. Treat ADRs as the source of
truth for architectural intent — code and `CLAUDE.md` reference them by id.

## When to write one

- A choice that constrains future work (a framework, a boundary, a protocol).
- A **rejection** — record decisions *not* taken, so they aren't re-litigated.
- A reversal — supersede an earlier ADR rather than editing it.

Not every change needs an ADR. Reach for one when a future maintainer would
otherwise ask "why on earth is it done this way?"

## Convention

- **Location:** `docs/adr/`. One file per decision, numbered and kebab-cased:
  `NNN-short-title.md` (e.g. `017-no-global-event-bus.md`). Zero-pad to the
  width the repo already uses (3 or 4 digits).
- **Index:** maintain `docs/adr/README.md` with a status table. Mark
  **load-bearing** ADRs and give each an explicit **"Do not …"** note so the
  invariant is obvious without opening the file.
- **Status vocabulary:** `Proposed` · `Accepted` · `Provisional` · `Deferred` ·
  `Rejected` · `Superseded by ADR-NNN`.
- **Supersede, don't rewrite.** Each ADR is an immutable record of a moment. A
  new decision gets a new number and sets the old one's status to
  `Superseded by ADR-NNN`; the new ADR notes what it supersedes/amends.

## Template

```markdown
# ADR-NNN: <decision in a short noun phrase>

- Status: Accepted
- Date: YYYY-MM-DD
- Deciders: <names, optional>

## Context

What forces are at play — the problem, constraints, and options considered.
State the options you rejected and why; that is half the value of the record.

## Decision

The choice, in the active voice: "We will …". Be specific enough to act on.

## Consequences

What becomes easier and what becomes harder. Note any new invariant this
creates and whether it is **load-bearing** (breaking it requires a superseding
ADR). List follow-up work.
```

The metadata header (Status/Date/Deciders) is optional but recommended; at
minimum every ADR needs a **Status** and the Context/Decision/Consequences body.

## Workflow

1. Pick the next number (check `docs/adr/` and the index).
2. Write the file from the template; record the noes alongside the yes.
3. Update `docs/adr/README.md` (status table; flag if load-bearing).
4. If this reverses a prior decision, set that ADR's status to
   `Superseded by ADR-NNN`.
5. Reference the ADR id from the code or `CLAUDE.md` where the invariant lives.
