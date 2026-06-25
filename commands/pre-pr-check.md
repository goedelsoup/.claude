---
description: Run the repo's CI-matching validation gate and summarize pass/fail before opening a PR
argument-hint: "[extra check command, optional]"
---

Run the same checks CI runs, in order, then report concisely so the user can
decide whether to open the PR.

## Find the gate

Discover this repo's canonical check command rather than guessing. In order of
preference:

1. A gate task in mise: `mise tasks --all` then prefer `ci` / `verify` / `check`
   (e.g. `mise run //:ci`, `mise run verify`, `mise run check`). The repo's
   `CLAUDE.md` often names the exact "run before done" command — honor it.
2. Otherwise the project's native gate: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test` (Rust), `pnpm lint && pnpm typecheck && pnpm test` (JS/TS), `ruff check && pytest` (Python), etc.
3. Append any extra command passed as `$ARGUMENTS`.

Also fetch the base branch if a diff-based step needs it: `git fetch origin main`.

## Run & report

Run the steps in order. Report tersely — only include full output for failures.

```
✅ Format/lint: pass
✅ Types:       pass
✅ Tests:       pass — <N suites/cases>
Touched:        <N files across M packages>  (vs origin/main)

Next: open the PR  ·  or: fix failures below
```

For any failure, paste the **smallest reproducer** — the file and first error
line — not the whole log.

## Boundaries

- Do **not** open the PR and do **not** commit. Stop at the report so the user
  decides.
- Don't fix code as a side effect of this command; surface failures and let the
  user choose. (Use `/code-review` or a normal request to fix.)
