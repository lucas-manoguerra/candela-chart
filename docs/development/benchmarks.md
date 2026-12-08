# Performance benchmarks

Candela uses Divan for stable-Rust micro-benchmarks and allocation profiling. Benchmarks are separate executable targets; they are not part of the normal unit/integration test run.

## Run benchmarks

From the repository root:

```powershell
# Compile every benchmark target without running measurements.
cargo bench --no-run

# Run the price-scale benchmark suite.
cargo bench --bench price_scale
```

The `price_scale` suite currently covers:

- Normal and logarithmic `PriceTickMarkBuilder` rebuilds with retained buffers.
- A cold normal builder that includes initial allocation and buffer growth.
- Normal and logarithmic price-to-coordinate mapping over a fixed batch of 1,024 values.

The benchmark executable installs Divan's `AllocProfiler` as its global allocator. This is limited to the benchmark process and reports allocation count/bytes alongside timing. Reused-builder cases are prewarmed before measurement so the timed path measures steady-state rebuild behavior rather than initial capacity growth.

## Reproducibility

For comparisons, record the commit, `rustc -Vv`, operating system, CPU model, power profile/governor, and benchmark command. Run on an otherwise idle machine and compare results only across equivalent environments. Keep the synthetic inputs and scale geometry fixed when comparing revisions.

Do not introduce CI pass/fail performance thresholds from arbitrary developer machines. Establish a stable, dedicated baseline runner and quantify variance before adding regression gates. Pull-request CI compiles benchmark targets but deliberately does not execute timing runs. The manually dispatched Benchmarks workflow runs the suite on Linux and uploads its output as a 30-day artifact; treat those results as diagnostic, not as a stable regression baseline.

## Test and CI separation

- `cargo test --lib --tests --all-features` runs unit and integration tests without invoking benchmark executables.
- `cargo check --all-targets --all-features` checks every target, including benchmarks.
- `cargo bench --all-features --no-run` validates the optimized benchmark build.
