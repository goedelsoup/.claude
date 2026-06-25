# goedelsoup/.claude

Reusable [Claude Code](https://claude.com/claude-code) configuration — skills,
agents, slash commands, and base settings — shared across every codebase under
`~/Code/goedelsoup`, plus **`claudesync`**, a small Rust utility that installs
and upgrades this configuration into individual repos.

## Layout

```
.
├── agents/                # Reusable subagent definitions (*.md with frontmatter)
├── skills/                # Reusable skills (one dir each, containing SKILL.md)
├── commands/              # Reusable slash commands (*.md)
├── settings.json          # Base settings to merge into a project
├── tools/claudesync/      # The Rust sync/upgrade CLI (cargo crate)
├── justfile               # Task runner: test, lint, validate, install
└── .github/workflows/     # CI: fmt, clippy, test, coverage, repo validation
```

Each `skills/`, `agents/`, and `commands/` entry follows Claude Code's native
conventions, so the directory works as-is when used as a project's `.claude/`
directory (or symlinked into `~/.claude`).

## claudesync

`claudesync` keeps this repo and the codebases that consume it in sync.

```bash
# Validate that every component in this repo is well-formed
claudesync validate

# List the reusable components available here
claudesync list

# Install this config into another codebase (symlink mode — instant upgrades)
claudesync sync ~/Code/goedelsoup/cadenza --mode link

# Install as self-contained copies (tracked by a manifest)
claudesync sync ~/Code/goedelsoup/cadenza --mode copy

# Show drift between a target and this repo
claudesync status ~/Code/goedelsoup/cadenza

# Pull the latest config and re-apply it to a target
claudesync update ~/Code/goedelsoup/cadenza
```

- **`--mode link`** symlinks `target/.claude/<component>` back to this repo.
  Upgrades are a `git pull` away and there is no drift, but the target depends
  on this repo staying at its path.
- **`--mode copy`** copies files into the target and records a manifest
  (`target/.claude/.claudesync-manifest.json`) with SHA-256 hashes so `status`
  can detect drift and `update` can re-apply cleanly.

## Development

This repo prioritizes testing. The `claudesync` CLI has unit and integration
tests, and the configuration itself is validated in CI.

Tasks and toolchains are managed with [mise](https://mise.jdx.dev). The repo is
a **monorepo**: each tool under `tools/*` is an independently versioned
subproject (see [VERSIONING.md](VERSIONING.md)).

```bash
mise install                      # provision the pinned Rust toolchain
mise tasks --all                  # list every task in the monorepo

mise run //:validate              # validate this repo's reusable config
mise run //:ci                    # everything CI runs (lint + test + validate)

mise run //tools/claudesync:test  # one subproject's tests
mise run //...:test               # fan tests across all subprojects
```

From inside `tools/claudesync/` the bare task names also work (`mise run test`).

## License

MIT — see [LICENSE](LICENSE).
