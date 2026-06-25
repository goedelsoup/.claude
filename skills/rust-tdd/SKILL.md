---
name: rust-tdd
description: Test-driven workflow conventions for Rust crates in this org — where tests live, how to structure them, and the commands to run. Use when adding or changing Rust code.
---

# Rust test-driven development

This org prioritizes testing. When touching a Rust crate, follow this loop.

## Where tests go

- **Unit tests** live in the same file as the code under test, in a
  `#[cfg(test)] mod tests { ... }` block. Prefer these — they can exercise
  private functions and run fastest.
- **Integration tests** live in `tests/*.rs` and exercise the public API or the
  built binary (via `assert_cmd`). Use them for end-to-end behavior only.
- Keep logic in the library (`src/lib.rs`) and make `main.rs` a thin shell so
  behavior is unit-testable without spawning a process.

## Loop

1. Write a failing test that captures the desired behavior.
2. Implement the minimum to make it pass.
3. Refactor with the test green.
4. Run the gate before committing:

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Conventions

- Name tests after the behavior: `fn rejects_missing_frontmatter()`, not
  `fn test1()`.
- Use `tempfile::tempdir()` for filesystem tests; never write to the repo.
- Assert on errors, not just happy paths — a parser is only as good as its
  rejection of bad input.
- Coverage is informative, not a target: `cargo llvm-cov --summary-only`.
