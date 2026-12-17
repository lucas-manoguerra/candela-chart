# Atomic multi-series data replacement

## Ownership

`ChartModel` owns series handles and validates chart membership. `ChartDataLayer` owns typed buffers, the shared sorted time domain, and per-series logical-index maps. A batch replacement crosses both boundaries through `SeriesDataReplacement` without exposing internal storage.

## Contract

- One replacement entry contains one chart-owned `SeriesHandle` and one complete typed observation vector (scalar, volume, or OHLC).
- A handle may occur at most once in a batch.
- Foreign, removed, or unknown handles are rejected before any data is published.
- The replacement value kind must match the series' registered storage kind.
- Every observation buffer is validated before the chart-wide shared domain and all derived index maps are prepared.
- All replacement series participate in one shared-domain reconstruction. Series not mentioned in the batch retain their existing buffers and are re-indexed against the resulting domain.
- The new buffers, shared domain, and index maps are published only after every validation and index build succeeds.
- An empty batch is a no-op.
- Existing single-series `set_*_data` methods retain their public behavior.

## Transaction and error semantics

A failure in any replacement leaves every series buffer, the shared time domain, and all index maps unchanged. Errors remain typed: unknown/foreign handles, duplicate replacements, mismatched value kinds, invalid observation ordering, and incompatible time domains.

## Complexity

For a batch of K replacements across S registered series and N total observations, the shared time domain is collected and sorted once, and each series index is built once. Sequential single-series replacement calls rebuild the chart-wide domain and indexes after each replacement. The benchmark compares these paths across increasing series counts.

## Validation

The integration tests cover retained unmentioned series, shared-domain alignment, duplicate/foreign/removed handles, value-kind mismatch, invalid time-domain rollback, and empty-batch behavior.
