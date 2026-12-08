# ADR-0029: Divan for reproducible micro-benchmarks

- Status: Accepted
- Date: 2026-12-07

## Context

Candela has performance-sensitive scale transforms and tick generation. Correctness tests cannot establish latency or allocation behavior, and benchmarks need to remain on stable Rust. The crate's declared MSRV is 1.85. Criterion 0.8.2 currently declares Rust 1.86, while Divan 0.1.21 declares Rust 1.80.

## Decision

Adopt `divan` 0.1.21 as an exact-pinned, development-only dependency for `candela-chart`.

- Disable default features to avoid optional CLI help functionality not required by the benchmark suite.
- Use `AllocProfiler` only in the dedicated benchmark executable; production library and application allocators remain unchanged.
- Benchmark fixed, deterministic price-scale workloads: normal/logarithmic tick rebuilds, cold versus retained builder buffers, and batched normal/logarithmic price-to-coordinate mapping.
- Prewarm retained-buffer cases outside the timed closure so allocation counts describe steady-state rebuilds.
- Compile benchmark targets in pull-request CI, but keep timing execution outside ordinary CI tests. A manually dispatched Linux workflow runs the suite and uploads the output for 30 days. Do not enforce thresholds until a dedicated, stable runner and variance baseline exist.
- Keep `cargo test` focused on unit and integration targets rather than executing benchmark harnesses.

## Consequences

- The crate gains reproducible latency and allocation measurements without changing production dependencies or public APIs.
- Divan's declared MSRV is below Rust 1.85, preserving project compatibility.
- Criterion is not selected because its current release exceeds the project's MSRV; reevaluate if the MSRV changes or a concrete feature justifies it.
- Benchmark numbers are environment-dependent and must be interpreted with recorded hardware/compiler metadata.

## References

- [Divan 0.1.21](https://docs.rs/divan/0.1.21/divan/).
- [Criterion 0.8.2](https://docs.rs/criterion/0.8.2/criterion/).
- [Benchmarking guide](../development/benchmarks.md).
