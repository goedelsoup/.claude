---
description: Locate hardcoded, mock, seed, fixture, and placeholder data so it's clear what's real vs. fake
argument-hint: "[path or glob to scope the search — omit for whole repo]"
---

Reconnaissance only: find where the codebase uses mock/placeholder data instead
of real wiring, so the user knows what still needs to be made real.

Scope: `$ARGUMENTS` if provided, otherwise the whole repo (skip `node_modules`,
`target`, `dist`, `.venv`, build output).

## Search heuristics (adapt extensions to the repo's languages)

```bash
# Files whose names announce mock/fixture/seed data
fd -t f '(mock|fixture|seed|placeholder|sample|dummy)' <scope>

# Conventionally-named mock constants
rg -nP '^(export\s+|pub\s+)?(const|let|static)\s+[A-Z][A-Za-z]*(_?MOCK|_?FIXTURES?|Mock|Fixtures?|Sample|Data)\b' <scope>

# Inline markers
rg -n 'mockData|HARDCODED|PLACEHOLDER|TODO.*(mock|real|wire)|FIXME.*(mock|stub)' <scope>

# Stubbed returns / hardcoded arrays standing in for a data source
rg -nP 'return\s*\[\s*\{' <scope>
```

Cross-check anything you find against the real data layer (API clients, DB
queries, repositories) to confirm it's actually a stand-in and not legitimate
test fixtures or constants.

## Report

Group by area. For each: `file:line` — what it mocks — and whether it looks
load-bearing (a UI/feature wired to it) or dormant. Distinguish **production
code using mock data** (needs attention) from **test fixtures** (fine).

## Boundaries

- Do **not** modify any files. This is reconnaissance; the user decides what to
  make real.
