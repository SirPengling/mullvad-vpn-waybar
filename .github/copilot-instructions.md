# Copilot instructions (mullvad-waybar)

## Build, run, test, lint

- Build: `cargo build`
- Run: `cargo run`
- Test (there are currently no tests, but this is the standard entrypoint): `cargo test`
  - Run a single test by name: `cargo test <test_name>`
  - Run tests matching a module path: `cargo test some::module::tests::test_name`
- Format:
  - Apply formatting: `cargo fmt --all`
  - Check formatting (CI-style): `cargo fmt --all -- --check`
- Lint (Clippy): `cargo clippy --all-targets -- -D warnings`

> Note: this crate uses Rust **edition = "2024"** (see `Cargo.toml`), so you need a rustc/toolchain new enough to support it.

## High-level architecture

- Single **binary crate** with one entrypoint: `src/main.rs`.
- Current behavior is a stub: `main()` prints `Hello, world!` to stdout.
- No internal modules or dependencies are defined yet (`Cargo.toml` has an empty `[dependencies]`).

## Key repo conventions

- Build artifacts are not committed: `/target` is ignored (see `.gitignore`).
- `Cargo.lock` is committed (keep it updated when dependencies change).
