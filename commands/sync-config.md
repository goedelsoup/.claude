---
description: Install or upgrade the goedelsoup/.claude reusable config in the current repo
argument-hint: "[link|copy]"
---

Use the `claudesync` CLI to install or upgrade this org's reusable Claude Code
configuration in the current working directory.

Mode: `$1` (default to `link` if empty).

Steps:

1. Confirm `claudesync` is available (`claudesync --version`). If not, build it
   from `~/Code/goedelsoup/.claude` with `mise run //tools/claudesync:install`.
2. Run `claudesync status .` to show current drift, if any.
3. Run `claudesync sync . --mode ${1:-link}` to apply the latest config.
4. Summarize what changed (components linked/copied) and remind the user to
   review `.claude/` before committing.

Do not overwrite a project's existing `settings.local.json` or hand-written
components without surfacing the conflict first.
