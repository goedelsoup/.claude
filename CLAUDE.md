# Working in this repository

This is `goedelsoup/.claude` — a **library of reusable Claude Code
configuration**, not an application. It is consumed by other codebases via the
`claudesync` CLI (`tools/claudesync`).

## Conventions

- **Skills** live in `skills/<name>/SKILL.md` and require YAML frontmatter with
  `name` and `description`.
- **Agents** live in `agents/<name>.md` and require frontmatter with `name` and
  `description`.
- **Commands** live in `commands/<name>.md`; frontmatter is optional but, when
  present, must be valid YAML.
- After adding or changing any component, run `claudesync validate` (or
  `just validate`). CI enforces it.

## The claudesync CLI

- Source: `tools/claudesync` (a cargo crate with both a `lib` and a `bin`).
- Keep logic in the library (`src/lib.rs` and its modules) so it stays unit
  testable; `src/main.rs` should be a thin CLI shell.
- Every behavior change needs a test. Prefer testing library functions
  directly; use `tests/` (with `assert_cmd`) only for end-to-end CLI behavior.
- Run `mise run //:ci` before committing: `fmt --check`, `clippy -D warnings`,
  tests, and repo validation.

## Monorepo & tasks

Tasks and toolchains are managed by [mise](https://mise.jdx.dev); this repo runs
in mise's monorepo mode (`monorepo_root` in `mise.toml`).

- Each tool under `tools/*` is a subproject with its own `mise.toml`, addressed
  as `//tools/<name>:<task>`. Root tasks are `//:<task>`.
- `mise run //...:<task>` fans a task across all subprojects.
- New tools/packages go under `tools/<name>/` with their own `mise.toml` and are
  versioned independently — see [VERSIONING.md](VERSIONING.md).

## Toolchain

Rust is pinned in `mise.toml` and `rust-toolchain.toml` (kept in sync). Run
`mise install` to provision it. The host cargo also lives at `~/.cargo/bin`; if
`cargo` is "not found" outside mise, add it to `PATH`.
