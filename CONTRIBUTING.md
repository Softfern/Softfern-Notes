# Contributing to Softfern Notes

Thank you for helping build simple software for everyone.

## Getting started

1. Fork the repository and create a topic branch from `main`.
2. Install stable Rust 1.88+ and the platform prerequisites in the README.
3. Run `cargo test --all-features` before making changes.

## Ground rules

- Keep the application native: no Electron, Tauri, web views or web frontends.
- Keep notes and settings local. Never add telemetry, analytics or mandatory network calls.
- Use the bundled Hugeicons Stroke Rounded icons through `src/ui/components/icon.rs`.
- Keep database access in `src/database`, services in `src/services` and views in `src/ui`.
- Do not add dependencies without a clear need; explain additions in your pull request.

## Before opening a pull request

Run all four checks:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo build --release
```

Describe what changed, why it changed, which platforms you tested and any known limitations. New behaviour should include a unit test where practical. Never claim a feature is tested unless you actually ran the test.

## Reporting bugs and requesting features

Use the issue templates. Include the operating system, application version, reproduction steps and expected versus actual behaviour.

Security issues must be reported privately as described in [SECURITY.md](SECURITY.md).

By contributing you agree that your contribution is licensed under the MIT License.
