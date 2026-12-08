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
cargo test --lib --tests --all-features
cargo test --doc
cargo doc --no-deps
```

## API documentation

```powershell
cargo doc --no-deps --open
```

## Benchmarks

```powershell
cargo bench --no-run
cargo bench --bench price_scale
```

See [Performance benchmarks](benchmarks.md) for workloads, allocation profiling, and reproducibility guidance.

Add tests for each externally observable behavior. Add benchmarks only for performance-sensitive paths with a reproducible baseline and workload description.
