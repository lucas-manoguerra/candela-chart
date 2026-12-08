# Contributing

## Engineering principles

- Keep the crate renderer- and UI-framework-neutral at its core.
- Design public APIs deliberately; avoid exposing internal representation without a use case.
- Prefer safe Rust. `unsafe` is forbidden by crate lint unless a separately reviewed architectural change justifies revisiting that policy.
- Keep modules cohesive and files focused; split by responsibility rather than line count alone.
- Validate behavior with tests and performance claims with reproducible benchmarks.

## Local checks

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --lib --tests --all-features
cargo test --doc
cargo doc --no-deps
cargo bench --no-run
```

## Branches and pull requests

Do not commit directly to `main`. Use task branches and focused pull requests. Prefer Conventional Commit-style messages (`feat:`, `fix:`, `docs:`, `test:`, `chore:`).

Pull requests must document public API impact, validation, performance evidence when relevant, and any compatibility or license implications.
