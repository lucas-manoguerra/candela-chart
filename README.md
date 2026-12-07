# candela-chart

A native, reusable financial charting library implemented in Rust.

> **Status:** early development. The crate currently provides validated time coordinates, chart values, observations, and an ordered series buffer. Rendering and TradingView feature parity are not yet implemented.

## Goals

- Provide reusable financial charting capabilities without a JavaScript/TypeScript runtime.
- Keep the chart core independent from GPUI and application-specific code.
- Offer explicit, testable APIs for time-series data, scales, layout, rendering, and interaction as those capabilities are implemented.
- Prioritize correctness, predictable performance, and long-term API stability.

## Reference and licensing

TradingView Lightweight Charts v5.3.0 is a public functional reference for researching expected behavior and documented capabilities. This project does not copy its source code, tests, fixtures, assets, branding, or proprietary materials. Upstream licensing and attribution requirements must be reviewed before using the upstream library or incorporating any upstream material.

## Repository layout

~~~text
.
├── .github/workflows/       # CI and benchmark validation
├── docs/
│   ├── architecture/        # Design boundaries
│   ├── decisions/           # Architecture Decision Records
│   ├── development/         # Setup and validation
│   ├── research/            # Functional reference research
│   └── specifications/      # Observable data and API contracts
├── src/
│   ├── data/                # Observations and ordered series storage
│   ├── time/                # Explicit time coordinate types
│   ├── values/              # Validated chart values
│   └── lib.rs               # Public crate API
├── Cargo.toml
└── rust-toolchain.toml
~~~

The project starts as one crate. Modules and workspace crates will be introduced only when their responsibilities and contracts are established.

## Requirements

- Stable Rust (see rust-toolchain.toml).
- Git.

## Validate

~~~powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --all-targets --all-features
cargo doc --no-deps
~~~

## Public API quick start

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer},
    time::TimePoint,
    values::FiniteValue,
};

let mut series = SeriesBuffer::new();
series.update(Observation::value(
    TimePoint::UtcTimestampMillis(1_735_689_600_000),
    FiniteValue::new(100.25)?,
)?)?;
# Ok::<(), candela_chart::data::DataError>(())
~~~

See the [series data contract](docs/specifications/series-data-contract.md) for update semantics and validation rules.

## Documentation

- [Architecture overview](docs/architecture/overview.md)
- [Development setup](docs/development/setup.md)
- [Initial roadmap](docs/roadmap.md)
- [Lightweight Charts v5.3.0 research baseline](docs/research/lightweight-charts-v5.3-baseline.md)
- [Series data contract](docs/specifications/series-data-contract.md)
- [ADR-0001: Single-crate start](docs/decisions/0001-single-crate-start.md)
- [ADR-0002: Functional reference policy](docs/decisions/0002-functional-reference-policy.md)
- [ADR-0003: Time and series data contracts](docs/decisions/0003-time-and-series-data-contracts.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Related project

The desktop trading application is maintained separately in [candela](https://github.com/lucas-manoguerra/candela).

## License

No license has been selected yet. Until a license is approved and added, all rights are reserved; public visibility does not grant permission to reuse this code.
