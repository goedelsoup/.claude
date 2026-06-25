# goedelsoup/.claude

Reusable [Claude Code](https://claude.com/claude-code) configuration — skills,
agents, slash commands, and base settings — shared across every codebase under
`~/Code/goedelsoup`, plus **`claudesync`**, a small Rust CLI that installs and
upgrades that configuration into individual repos.

Skills, agents, and commands follow Claude Code's native conventions, so this
directory works as-is when used as a project's `.claude/` directory or symlinked
into `~/.claude`. Everything else (the CLI, task config, CI) is ignored by Claude
Code and just supports developing the library.

## Layout

```
.
├── agents/                # Reusable subagent definitions (*.md with frontmatter)
├── skills/                # Reusable skills (one dir each, containing SKILL.md)
├── commands/              # Reusable slash commands (*.md)
├── settings.json          # Base settings (permission allowlist) to merge into a project
├── tools/claudesync/      # The Rust sync/upgrade CLI (a cargo crate)
├── mise.toml              # Task runner + toolchains (mise monorepo mode)
├── rust-toolchain.toml    # Pinned Rust toolchain (kept in sync with mise.toml)
├── VERSIONING.md          # How the monorepo's subprojects are versioned
└── .github/workflows/     # CI: lint, test, repo validation, coverage
```

## claudesync

`claudesync` keeps this library and the codebases that consume it in sync. It
installs components into a target's `.claude/` directory and tells you when they
have drifted.

```bash
# Validate that every component in this repo is well-formed
claudesync validate

# List the reusable components available here
claudesync list

# Install this config into another codebase (symlink mode — instant upgrades)
claudesync sync ~/Code/goedelsoup/cadenza --mode link

# ...or as self-contained copies tracked by a manifest
claudesync sync ~/Code/goedelsoup/cadenza --mode copy

# Show drift between a target and this repo
claudesync status ~/Code/goedelsoup/cadenza

# Pull the latest config and re-apply it to a target
claudesync update ~/Code/goedelsoup/cadenza
```

Two install modes, picked with `--mode`:

- **`link`** symlinks `target/.claude/<component>` back to this repo. Upgrades
  are a `git pull` away and there is no drift — at the cost of the target
  depending on this repo staying put.
- **`copy`** copies files into the target and records a manifest
  (`target/.claude/.claudesync-manifest.json`) of SHA-256 hashes, so `status`
  can detect local edits and available upgrades, and `update` re-applies cleanly.

Pass `--components skills,agents,commands` to install a subset.

## Development

This repo prioritizes testing: the `claudesync` CLI has unit and integration
tests, and the configuration itself is validated in CI on every push.

Tasks and toolchains are managed with [mise](https://mise.jdx.dev). The repo
runs in mise's **monorepo mode** — each tool under `tools/*` is an independently
versioned subproject (see [VERSIONING.md](VERSIONING.md)), addressed as
`//tools/<name>:<task>`, with repo-wide tasks under `//:`.

```bash
mise install                      # provision the pinned Rust toolchain
mise tasks --all                  # list every task in the monorepo

mise run //:validate              # validate this repo's reusable config
mise run //:ci                    # everything CI runs (lint + test + validate)

mise run //tools/claudesync:test  # one subproject's tests
mise run //...:test               # fan a task across all subprojects
```

From inside `tools/claudesync/` the bare task names also work (`mise run test`).

## License

MIT — see [LICENSE](LICENSE).
