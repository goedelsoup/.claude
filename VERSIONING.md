# Versioning

This repository is a **monorepo**: the reusable Claude Code configuration at the
root is unversioned and rolling (consumers track `main`), while each tool or
package under `tools/*` is **versioned independently**.

## Subprojects

Every directory under `tools/*` that contains a `mise.toml` is a mise subproject
(see [`mise.toml`](mise.toml) — `monorepo_root` + `[monorepo] config_roots`).
Its tasks are addressable from the repo root as `//<path>:<task>`:

```bash
mise tasks --all                       # list every task in the monorepo
mise run //tools/claudesync:test       # one subproject
mise run //...:test                    # fan out across all subprojects
mise run //:ci                         # root aggregate task
```

## Version of record

Each subproject owns its version in its native manifest:

| Subproject          | Manifest                       | Version field |
| ------------------- | ------------------------------ | ------------- |
| `tools/claudesync`  | `tools/claudesync/Cargo.toml`  | `package.version` |

`mise run //tools/claudesync:version` prints the current value.

## Scheme

- Each package uses **Semantic Versioning** (`MAJOR.MINOR.PATCH`) independently;
  bumping one package does not require touching another.
- A release is a git tag namespaced by package: `claudesync-v0.1.0`. This keeps
  many independently versioned packages unambiguous in one tag namespace.
- Every package keeps a `CHANGELOG.md` (Keep a Changelog format) next to its
  manifest. Move entries from `Unreleased` into a dated version section when you
  bump the version and cut a tag.

## Releasing a package (example: claudesync)

1. Update `tools/claudesync/Cargo.toml` `version`.
2. Move the `Unreleased` notes into a new section in
   `tools/claudesync/CHANGELOG.md`.
3. Commit, then tag:

   ```bash
   git tag claudesync-v$(mise run //tools/claudesync:version | awk '{print $2}')
   git push --tags
   ```

The root configuration itself is intentionally **not** tagged or versioned —
consumers pull the latest via `claudesync update`.
