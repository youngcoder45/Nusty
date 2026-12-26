# Contributing to Nusty

Thank you for your interest in contributing to **Nusty**!

## Development Setup

1. Ensure you have a recent Rust toolchain installed (`rustup update`).
2. Clone the repository and run the test suite:
   ```bash
   cargo test
   ```
3. Launch the app locally:
   ```bash
   cargo run
   ```

## Code Quality Checks

Before opening a pull request, please run:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Guidelines

- Keep changes focused and modular.
- Add unit tests for new data model, parsing, or storage behavior in `src/model.rs`, `src/markdown.rs` or `src/storage.rs`.
- Avoid introducing compiler warnings.
- Update `README.md` if you add user-facing features or shortcuts.

## Submitting a Pull Request

1. Fork the repository and create a feature branch from `main`.
2. Make your changes and verify all CI checks pass locally.
3. Open a pull request using the provided PR template.
