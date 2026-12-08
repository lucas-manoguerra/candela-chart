# ADR-0027: Property-based testing for numerical scale contracts

- Status: Accepted
- Date: 2026-12-07

## Context

Price transforms, coordinate mappings, and tick calculations operate over broad numeric domains. Hand-written examples cover important edge cases, but they cannot efficiently explore combinations of signed bases, magnitudes, and floating-point boundaries. The crate targets Rust 1.85, so test tooling must preserve that MSRV.

## Decision

Adopt `proptest` as a development-only dependency for numerical invariants in `candela-chart`.

- Pin `proptest` to `1.9.0`, whose declared MSRV is Rust 1.82, below the crate's Rust 1.85 baseline. Newer releases are not selected until their MSRV is compatible with the project.
- Disable default features and enable only `std`; process forking, timeouts, and other optional features are not required by the current property tests.
- Use property tests for signed percentage/indexed transforms, signed logarithmic round-trips, and logarithmic monotonicity.
- Keep focused example-based tests for named edge cases and error contracts. Property tests complement rather than replace them.
- Use explicit relative tolerances derived from the magnitude under test; do not use approximate equality as a substitute for defining numeric error budgets.

## Consequences

- Numerical contracts are exercised over 256 generated cases per property test, with shrinking available when a failure occurs.
- The production dependency graph and public API remain unchanged.
- The selected version is intentionally pinned to protect the declared MSRV. Upgrading requires checking the candidate crate's `rust-version` and validating the complete workspace.

## Deferred tools

- `mockall` and `wiremock`: adopt only when a meaningful external trait or HTTP adapter requires isolation.
- `insta`: adopt when stable, substantial textual or serialized outputs need reviewed snapshots.
- `pretty_assertions`: not needed for the current small scalar assertions.
- `criterion`: current release MSRV exceeds this crate's baseline; `divan` is the preferred candidate when representative benchmarks are added.
- `approx`: explicit domain-specific tolerances are clearer for the current invariants and avoid another test dependency.
