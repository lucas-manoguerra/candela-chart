# Development setup

## Requirements

- Stable Rust with `rustfmt` and `clippy` components.
- Git.
- Windows 10/11 for the initial local workflow; CI currently targets Linux.

## Build and validate

From the repository root:

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --all-targets --all-features
cargo doc --no-deps
```

## API documentation

```powershell
cargo doc --no-deps --open
```

Add tests for each externally observable behavior. Add benchmarks only for performance-sensitive paths with a reproducible baseline and workload description.
