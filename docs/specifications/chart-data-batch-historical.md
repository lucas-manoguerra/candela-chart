# Atomic multi-series historical corrections

## Purpose

Coordinate historical insertions and replacements across several chart-owned series as one publication. Historical corrections are a cold path: unlike live `update_series`, they may shift logical indexes and therefore require rebuilding the shared domain and affected reverse maps.

## API

- `SeriesHistoricalUpdate::scalar(handle, observation)`
- `SeriesHistoricalUpdate::volume(handle, observation)`
- `SeriesHistoricalUpdate::ohlc(handle, observation)`
- `ChartModel::update_series_historical(Vec<SeriesHistoricalUpdate>)`

The result preserves request order and returns the existing `UpdateOutcome` variants: `InsertedHistorical`, `ReplacedHistorical`, or `ReplacedLatest`.

## Transaction contract

1. Every handle must belong to the target chart and remain registered.
2. A series handle may occur only once per batch.
3. Typed payloads must match their target series storage kind.
4. Every observation is validated by its series buffer before publication.
5. The current chart domain and every batch timestamp must share one time domain.
6. All historical plans are prepared before any series buffer changes.
7. If any validation or index rebuild fails, all original series buffers, shared coordinates and reverse maps remain unchanged.
8. After successful preparation, the historical observations are applied using infallible plans and the prepared indexes/domain are published together.

## Shared-domain behavior

- Replacing an existing latest or historical observation does not change shared coordinates or rebuild indexes.
- Inserting a historical point at a coordinate already present in another series keeps the shared domain unchanged and rebuilds only the target series map.
- If any correction introduces a new shared coordinate, the coordinator builds one virtual domain from all existing observations plus every inserted timestamp, then builds all series maps against that domain. Multiple corrections sharing one timestamp contribute only one logical coordinate.
- Empty series can be initialized by a batch; all inserted times participate in the same sorted domain.
- Historical corrections may be supplied in any input order. Each individual series buffer remains sorted after its correction.

## Resource policy

Series buffers are never cloned. Preparation borrows the existing observations and supplies each target series' virtual inserted point to its index builder. If a new chart-wide coordinate is introduced, the shared domain and all maps are rebuilt once for the entire batch. If all inserted timestamps already exist in the shared domain, only the affected series maps are rebuilt. Replacements alone do not rebuild indexes.

For `k` corrections across `s` series with `n` total existing observations, the new-domain path is bounded by collecting/sorting the virtual time union and one index build per series; the existing-coordinate path is proportional to the affected series' observation counts. This is intentionally a historical/correction path, not a live-tick substitute.

## Validation evidence

`tests/chart_data_layer_historical_batch.rs` covers heterogeneous scalar/volume/OHLC insertions, out-of-order input batches, shared-time deduplication, insertion at an already shared coordinate, historical/latest replacement, mixed-domain rollback, duplicate and foreign handles, value-kind mismatch, empty-chart initialization and empty batches.

Divan compares sequential historical corrections with one atomic batch at 1/10/50/100 series. An exploratory Windows MSVC run (Rust 1.100.1, 10 samples × 2 iterations) measured medians of 38.44 µs vs 87.09 µs at 1 series, 4.856 ms vs 807.7 µs at 10, 139.1 ms vs 4.302 ms at 50, and 713 ms vs 9.103 ms at 100 (sequential vs atomic). The one-series batch overhead is expected; at 10/50/100 series the local run measured approximately 6×/32×/78× lower latency. Allocated bytes were approximately 2.72 MB vs 275 KB at 10, 63.96 MB vs 1.31 MB at 50, and 257.4 MB vs 2.68 MB at 100. These are machine-local exploratory measurements, not a controlled release baseline; repeat on stable runners before treating them as performance guarantees.
