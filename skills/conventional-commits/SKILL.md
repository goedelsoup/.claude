---
name: conventional-commits
description: Write git commit messages that follow the Conventional Commits spec. Use when authoring a commit, amending a message, or setting up commit tooling.
---

# Conventional Commits

Produce commit messages in the form:

```
<type>(<optional scope>): <description>

<optional body>

<optional footer(s)>
```

## Types

- `feat` — a new feature
- `fix` — a bug fix
- `docs` — documentation only
- `refactor` — code change that neither fixes a bug nor adds a feature
- `perf` — performance improvement
- `test` — adding or correcting tests
- `build` / `ci` — build system or CI changes
- `chore` — anything else that doesn't touch src or tests

## Rules

1. Description is imperative, lower-case, no trailing period: "add", not "Added".
2. Keep the subject line ≤ 72 characters.
3. A breaking change is marked with `!` after the type/scope **and** a
   `BREAKING CHANGE:` footer explaining the migration.
4. Reference issues in the footer: `Refs: #123` or `Closes: #123`.

## Example

```
feat(sync): support symlink installs alongside copy mode

Adds a --mode flag so consumers can choose instant-upgrade symlinks or
self-contained copies tracked by a manifest.

Closes: #12
```
