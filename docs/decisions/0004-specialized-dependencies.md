# ADR-0004: Specialized dependencies and domain boundaries

- Status: Accepted
- Date: 2026-12-07
- Supersedes: [ADR-0003](0003-time-and-series-data-contracts.md) for timestamp representation and dependency selection

## Context

Candela and candela-chart require correct date/time, financial arithmetic, geometry, and numerical operations. Reimplementing mature general-purpose primitives would increase correctness and maintenance risk. At the same time, third-party types in public APIs can create long-term coupling and make dependency replacement difficult.

## Decisions

1. Prefer mature, actively maintained, purpose-built Rust libraries over handwritten general-purpose date/time, decimal, geometry, and linear algebra implementations.
2. Keep third-party types behind Candela-owned wrappers or adapters whenever the dependency is likely to change or its semantics should not become part of the public contract.
3. Use Jiff for absolute timestamps and Gregorian civil dates in candela-chart. Its IANA timezone database and DST-aware operations are available for future exchange-calendar/session features. The chart API wraps Jiff's Timestamp and civil::Date rather than exposing them directly.
4. Keep date-only market coordinates distinct from absolute timestamps. Never infer a timezone or convert a date to midnight implicitly.
5. Use rust_decimal as the leading candidate for exact decimal financial-domain values in the Candela desktop application (prices, quantities, balances, fees, and P&L where decimal arithmetic is appropriate). Do not use chart-rendering f64 values for accounting or order calculations. Instrument tick size, lot size, currency scale, and rounding policy remain explicit domain constraints; Decimal alone does not encode them.
6. Evaluate Euclid for strongly typed coordinate spaces, dimensions, points, vectors, rectangles, and affine transforms when chart layout/scale geometry is introduced.
7. Evaluate Kurbo for curve and path geometry when drawing tools, annotations, and path rendering are introduced. Avoid duplicating its vocabulary types with Euclid without an adapter boundary.
8. Evaluate nalgebra for small/medium general linear algebra only where concrete algorithms require it. Evaluate faer for medium/large dense matrix workloads only after profiling demonstrates a need. Do not add either preemptively for simple 2D transforms already covered by geometry libraries.
9. Select statistics/technical-analysis libraries per algorithm after reviewing formula conventions, warm-up behavior, missing-data semantics, numerical stability, streaming complexity, licensing, and test coverage. No general time-series crate is adopted at this stage.
10. Pin compatible semver ranges, commit Cargo.lock for application binaries, review transitive dependencies and licenses, and use minimal feature sets consistent with required platform behavior.

## Alternatives considered

- **Handwritten calendar and timezone logic:** rejected; leap years, DST transitions, historical timezone rules, and ambiguous civil times are specialized domain problems.
- **Expose Jiff types directly:** rejected to reduce public API coupling.
- **Use Decimal for all chart coordinates:** rejected; rendering and scale transforms need efficient floating-point operations, while exact financial arithmetic belongs in the application domain.
- **Adopt every candidate immediately:** rejected; unused dependencies increase build time, binary size, audit surface, and maintenance burden.
- **Use one large linear algebra library for all geometry:** rejected; low-dimensional graphics geometry and large dense numerical matrices have different workloads.

## Consequences

- Jiff becomes a direct dependency of candela-chart for time-domain primitives.
- Existing timestamp API changes from integer milliseconds to an explicit wrapper supporting nanosecond precision.
- CalendarDate remains timezone-free and delegates date validity to Jiff.
- rust_decimal, Euclid, Kurbo, nalgebra, and faer remain candidates until their owning modules are implemented.
- Dependency changes require a documented reason, license/MSRV review, targeted tests, and benchmark evidence where performance is relevant.

## References

- [Jiff 1.1.0 documentation](https://docs.rs/jiff/1.1.0/jiff/)
- [rust_decimal documentation](https://docs.rs/rust_decimal/latest/rust_decimal/)
- [Euclid documentation](https://docs.rs/euclid/latest/euclid/)
- [Kurbo documentation](https://docs.rs/kurbo/latest/kurbo/)
- [nalgebra documentation](https://docs.rs/nalgebra/latest/nalgebra/)
- [faer documentation](https://docs.rs/faer/latest/faer/)
