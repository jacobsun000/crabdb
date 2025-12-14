# Repository Guidelines

## Project Structure & Module Organization
- `src/main.rs` hosts the REPL entry point plus pager, table, and row logic; keep new storage primitives in focused private modules before wiring them into `main.rs`.
- `tests/cli.rs` provides integration tests that exercise the binary with scripted input; mirror that pattern for user-facing behavior changes.
- `run.sh` is a convenience wrapper around `cargo run`; feel free to pass a database path argument (defaults to `storage.db` beside the executable).

## Build, Test, and Development Commands
- `cargo build` — verifies the crate compiles on Rust 2024; run before opening a PR.
- `cargo run -- ./storage.db` — starts the REPL against the sample database; substitute a temp path while experimenting.
- `cargo test` — executes the CLI regression suite under `tests/`; keep it green before pushing.
- `cargo fmt && cargo clippy --all-targets --all-features` — enforce standard formatting and lint coverage; CI expects both to pass.

## Coding Style & Naming Conventions
- Follow `rustfmt` defaults (4-space indent, trailing commas, grouped `use` blocks).
- Favor descriptive snake_case for functions/variables and UpperCamelCase for types/enums; mirror existing names like `StatementKind` or `Pager`.
- Keep REPL output strings exactly aligned with current snapshots because the tests perform strict equality checks.

## Testing Guidelines
- Extend `tests/cli.rs` with new scripted sequences; name helpers descriptively (e.g., `test_insert_max_length_string`).
- When altering on-disk layout, add persistence regressions that reuse a shared temp DB file via `run_script_ex`.
- Aim for scenario-based coverage instead of unit tests so behavior stays aligned with user-visible workflows.

## Commit & Pull Request Guidelines
- Use concise, present-tense commit subjects (`Add pager delete op`) and include context in the body when touching storage or parsing logic.
- Reference related issues in the PR description, enumerate behavioral changes, and include manual test notes or REPL transcripts when applicable.
- Request review once `cargo fmt`, `cargo clippy`, and `cargo test` all pass locally; attach screenshots or logs if you changed CLI prompts or error text.
