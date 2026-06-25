# Changelog

All notable changes to `claudesync` are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this package
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases are tagged `claudesync-v<version>` (see [../../VERSIONING.md](../../VERSIONING.md)).

## [Unreleased]

### Added

- Reusable components mined from sibling repos: `change-impact` and
  `explore-subsystem` agents; `pre-pr-check` and `find-mock-data` commands;
  `adr-authoring` and `definition-of-done` skills.
- Expanded base `settings.json` allowlist (read-only `gh`, `rg`/`fd`,
  `mise exec`, `git fetch`, `WebSearch`).

## [0.1.0] - 2026-06-25

### Added

- `validate` — check skill/agent frontmatter and `settings.json` validity.
- `list` — enumerate reusable components in a repo.
- `sync` — install config into a target's `.claude/` via `--mode link`
  (symlink) or `--mode copy` (files + SHA-256 manifest), with optional
  `--components` subset selection.
- `status` — report drift: local modifications, missing files, available
  upgrades, or broken symlinks.
- `update` — `git pull --ff-only` then re-apply in the recorded mode.

[Unreleased]: https://github.com/goedelsoup/.claude/compare/claudesync-v0.1.0...HEAD
[0.1.0]: https://github.com/goedelsoup/.claude/releases/tag/claudesync-v0.1.0
