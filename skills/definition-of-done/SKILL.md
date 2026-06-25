---
name: definition-of-done
description: The bar for calling engineering work "done" in these repos — run the gate, add regression tests, and land via PR only when asked. Use before declaring a task complete or opening a pull request.
---

# Definition of done

Work is not done when the code compiles. It is done when the gate is green, the
behavior is tested, and it's landed the way this org lands work.

## 1. Run the gate before declaring done

Every repo has a single command that mirrors CI. Find it and run it — green is
the bar, not "it builds".

- Prefer the mise task: `mise run //:ci`, `mise run verify`, or `mise run check`
  (`mise tasks --all` to discover it; `CLAUDE.md` usually names the exact one).
- The gate is the source of truth. Per-package or partial checks are **not**
  enough — run the whole gate before saying done or opening a PR.
- See the [[pre-pr-check]] command for the discover-and-run-the-gate workflow.

## 2. Test the behavior — regression on every bug

- New behavior ships with a test that asserts the behavior (not just that it
  runs).
- **Every bug fix starts with a failing test that reproduces the bug**, written
  *before* the fix. Then make it pass. The test is the proof the bug is gone.
- A flaky test is a real failure — fix it, don't `.skip` it.
- For Rust specifics (where tests live, the loop), see [[rust-tdd]].

## 3. Land it the org way

- **PRs only, and only when asked.** Never commit to `main` directly. Work on a
  git worktree / branch and open a pull request when the user asks to land it.
- Subagents that edit files should run with **worktree isolation** so parallel
  work doesn't collide.
- One logical change per PR. Branch and PR carry the change `type:`
  (`feat/`, `fix/`, `chore/`, `docs/` …) and reference the issue they close
  (`Closes #N`). See [[conventional-commits]] for message form.

## 4. Keep docs in lockstep

If the change alters behavior an architecture doc, diagram, or `CLAUDE.md`
describes, update that doc **in the same PR**. A diagram that no longer matches
the code is worse than none. Significant decisions get an ADR ([[adr-authoring]]).
