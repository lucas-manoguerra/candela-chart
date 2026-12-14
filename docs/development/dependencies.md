# Dependency policy

Candela prefers specialized, maintained Rust libraries for general-purpose algorithms and data representations. The goal is not to maximize dependency count; it is to avoid maintaining complex primitives that should be delegated to mature implementations.

## Selection criteria

Every direct dependency must be evaluated for:

- Correctness guarantees and domain semantics.
- Maintenance activity, release history, issue response, and ecosystem adoption.
- MSRV and target compatibility (Windows, macOS, Linux; CI starts on Linux).
- License compatibility and attribution obligations.
- Dependency tree, feature flags, compile time, binary size, and security posture.
- Performance for representative workloads, measured rather than assumed.
- API stability and the cost of isolating it behind an adapter.

## Current decisions

| Concern | Candidate | Status | Owning boundary |
| --- | --- | --- | --- |
| Absolute timestamps and civil dates | Jiff | Adopted in candela-chart | time wrappers |
| Exact decimal financial values | rust_decimal | Candidate | Candela application financial domain |
| Property-based testing | proptest 1.9.0 | Adopted (dev-only; MSRV-compatible pin) | candela-chart numerical tests |
| Statistical micro-benchmarks | divan 0.1.21 | Adopted (dev-only; MSRV-compatible pin) | Per-crate benchmark targets |
| Typed 2D coordinate spaces | Euclid 0.22.14 | Adopted (internal adapter; exact pin) | Chart geometry/layout |
| Curves and paths | Kurbo | Candidate | Drawing/render geometry |
| General linear algebra | nalgebra | Deferred | Numerical algorithms that require it |
| Large dense matrices | faer | Deferred | Profiled numerical workloads |
| Technical analysis/statistics | Evaluate per algorithm | Not selected | Indicator subsystem |

## Domain rules

- Chart rendering values and coordinates may use validated f64 values.
- Order, execution, account, and accounting calculations must not use binary floating-point as their exact representation.
- Decimal precision does not replace instrument metadata: tick size, lot size, currency scale, and explicit rounding rules must be modeled separately.
- Date-only exchange sessions remain date-only until a venue calendar and timezone policy maps them to instants.
- Third-party types should not leak into public APIs unless there is a deliberate interoperability reason.

## Dependency change checklist

1. Identify the owning module and required capability.
2. Compare at least one viable alternative.
3. Check current maintenance, MSRV, supported targets, licenses, and transitive dependencies.
4. Select only necessary Cargo features.
5. Add an ADR for material architectural choices.
6. Add adapter-level and domain-level tests.
7. Benchmark hot paths when performance is a selection criterion.
8. Update this document and the relevant API specification.
