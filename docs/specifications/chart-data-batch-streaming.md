# Atomic multi-series live updates

## Purpose

Provide one renderer-independent transaction for applying the latest observation to several chart-owned series. This is the streaming counterpart to `ChartModel::set_series_data`: full replacement remains a reconciliation operation, while `update_series` is the live path.

## API

- `SeriesUpdate::scalar(handle, observation)`
- `SeriesUpdate::volume(handle, observation)`
- `SeriesUpdate::ohlc(handle, observation)`
- `ChartModel::update_series(Vec<SeriesUpdate>) -> Result<Vec<(SeriesHandle, UpdateOutcome)>, ChartError>`

Results preserve request order and report `Appended` or `ReplacedLatest` for each accepted update.

## Transaction contract

1. Every handle must belong to the target chart and still be registered.
2. A series handle may occur only once in a batch.
3. The typed update must match the series storage kind.
4. Every observation is validated by its `SeriesBuffer` before publication.
5. All observations in the batch must use the same time domain as the chart and each other.
6. Per-series update ordering remains strict. Older observations are rejected; historical corrections use the explicit `update_*_historical` APIs.
7. If any validation fails, no series buffer, shared coordinate, or index map changes.
8. Only after all validation and index preflight succeeds are shared coordinates appended and observations applied. The publication phase contains no recoverable error path.

## Shared-domain behavior

- An update at the series' latest timestamp replaces that observation and leaves the domain/indexes unchanged.
- An append at a coordinate already present in the chart domain adds only the observation-to-logical mapping for the target series.
- New tail coordinates from all updates are sorted and deduplicated before publication. A whitespace observation still occupies its logical slot, and series omitted from the batch receive the extended shared-domain mapping with an empty value slot.
- Each distinct new coordinate is appended once to the shared domain and once to every series reverse map. Multiple series may therefore append at the same timestamp without creating duplicate logical coordinates.
- A batch may contain both latest replacements and appends.
- A timestamp that would require historical insertion into the shared domain is rejected; use the historical correction API instead.

## Resource and complexity policy

The live path does not clone or rebuild existing series buffers. It prepares typed update plans, sorts only the newly introduced coordinates, preflights affected series maps, then extends existing reverse maps in place. With `k` updates, `u` distinct new shared coordinates, `s` registered series, and `n` existing shared coordinates, the coordination cost is approximately `O(k(log s + log n + log u) + u*s)`, excluding each series' own append. The `u*s` term is the in-place extension of all reverse maps for newly introduced logical coordinates. The common feed case where all series update at one timestamp has `u = 1`.

This reduces repeated chart-wide preflight work compared with issuing one independent update call per series. The Divan benchmark `batch_streaming::{sequential_live_updates, atomic_live_updates}` compares both paths at 1, 10, 50 and 100 series. No speedup is claimed until measurements are collected on a controlled runner.

## Validation evidence

Integration coverage in `tests/chart_data_layer_streaming.rs` includes heterogeneous scalar/volume/OHLC appends, out-of-order input batches, shared-coordinate reuse, latest replacement, mixed-domain rollback, historical-coordinate rejection, duplicate/foreign handles, value-kind mismatch and empty batches.
