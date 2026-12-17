# Benchmarks

The benchmark suite uses [Divan](https://github.com/nvzqz/divan) and keeps fixture
construction outside the timed section with `Bencher::with_inputs`.

Run all benchmarks in optimized mode:

```sh
cargo bench
```

Run only the chart data-layer scenarios:

```sh
cargo bench --bench chart_data_layer
```

The chart data-layer group measures one operation per independently prepared
fixture, with 1, 10, 50, and 100 scalar series and 1,024 observations per
series:

- `append_new_tail`: append a new shared-domain tail coordinate.
- `replace_latest`: replace the current tail observation.
- `insert_historical`: insert a coordinate between existing observations.
- `pop_tail`: remove the final observation from one series.

Fixture creation is excluded from operation timing. The allocation profiler is
enabled so allocation counts and bytes can be inspected alongside latency.
These are operation-level baselines, not claims about end-to-end rendering
throughput. Run on an otherwise idle machine and compare results on the same
hardware and toolchain.
