# candela-chart

A native, reusable financial charting library implemented in Rust.

> **Status:** early development. This repository currently contains the crate and engineering foundation only; no chart rendering or TradingView feature parity is claimed yet.

## Goals

- Provide reusable financial charting capabilities without a JavaScript/TypeScript runtime.
- Keep the chart core independent from GPUI and application-specific code.
- Offer explicit, testable APIs for time-series data, scales, layout, rendering, and interaction as those capabilities are implemented.
- Prioritize correctness, predictable performance, and long-term API stability.

## Reference and licensing

TradingView Lightweight Charts is a public functional reference for researching expected behavior and documented capabilities. This project does not copy its source code, assets, branding, or proprietary materials. Upstream licenses and attribution requirements must be reviewed before any reuse or adaptation.

## Repository layout

```text
.
├── .github/workflows/       # CI and benchmark validation
├── docs/
│   ├── architecture/        # Design boundaries
│   ├── decisions/           # Architecture Decision Records
│   └── development/         # Setup and validation
├── src/lib.rs               # Public crate root
├── Cargo.toml
└── rust-toolchain.toml
```

The project starts as one crate. Modules and workspace crates will be introduced only when their responsibilities and contracts are established.

## Requirements

- Stable Rust (see `rust-toolchain.toml`).
- Git.

## Validate

```powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --all-targets --all-features
cargo doc --no-deps
```

## Documentation

- [Initial roadmap](docs/roadmap.md)

- [Architecture overview](docs/architecture/overview.md)
- [Development setup](docs/development/setup.md)
- [ADR-0001: Single-crate start](docs/decisions/0001-single-crate-start.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Related project

The desktop trading application is maintained separately in [`candela`](https://github.com/lucas-manoguerra/candela).

## License

No license has been selected yet. Until a license is approved and added, all rights are reserved; public visibility does not grant permission to reuse this code.
