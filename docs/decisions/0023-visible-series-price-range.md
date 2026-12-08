# ADR-0023: Visible per-series price-range resolution

- Status: Accepted
- Date: 2026-12-07

## Context

Candela has an immutable shared time domain, per-series SeriesIndexMap snapshots, raw PriceRangeAccumulator aggregation, and a mode-aware PriceScaleAutoRange. The chart-model caller still needs to translate the fractional visible logical interval into each series' local observation slice and determine the per-series reference value.

The pinned Lightweight Charts v5.3.0 source establishes two separate rules:
- Series.firstBar() asks the series plot list for the nearest-right row at visibleStrictRange.left().
- Series.firstValue() reads PlotRowValueIndex.Close from that row. This is the reference value for OHLC bars; low/high remain the autoscale extrema.
- The data layer filters WhitespacePlotRow entries from the per-series plot list. The nearest-right search therefore skips whitespace and finds the next actual data point.
- Autoscale bounds are calculated only inside the strict visible interval. A source with no visible bounds does not contribute even if its first reference point exists farther to the right.

The strict visible interval floors the fractional left endpoint and ceils the fractional right endpoint, with both integer endpoints included.

## Decision

Add PriceValue::reference_value alongside raw price_bounds. Scalar values use their scalar value; Ohlc uses close while its autoscale bounds remain low/high.

Add lower-bound and upper-bound range lookup methods to SeriesIndexMap:
- Find the first series-local observation at or after a shared logical index.
- Resolve an inclusive logical interval to a half-open series-local observation range.

Add VisibleSeriesPriceRange::calculate, which:
1. Validates that the map observation count matches the supplied series.
2. Converts the fractional visible interval to strict inclusive logical endpoints.
3. Finds the first non-whitespace reference value at or after the strict left endpoint.
4. Aggregates raw price bounds only from observations inside the strict visible interval.
5. Returns a PriceScaleSourceRange only when both a reference value and visible price bounds exist.

The helper does not decide source visibility, chart-model state retention, default-range initialization, formatter minMove, or custom autoscale-provider behavior. Callers must rebuild SeriesIndexMap whenever the series or shared domain changes, even if the observation count remains the same; the helper can detect count mismatches but cannot prove snapshot identity from counts alone.

## Consequences

- Sparse series resolve visible observations without synthesizing missing values.
- Percentage and IndexedTo100 receive the same visible-first reference semantics as the pinned source.
- OHLC reference values use close while visible extrema continue to include candle wicks.
- Range lookup uses binary search and a linear scan over the visible slice, without allocating intermediate collections.
- SeriesIndexMap gains useful lower-bound and interval lookup APIs; exact coordinate lookup remains unchanged.
- The PriceValue trait gains an explicit reference contract for custom implementations.

## References

- Lightweight Charts v5.3.0 pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- [series.ts at pinned commit](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/series.ts): firstBar, firstValue, and _autoscaleInfoImpl.
- [data-layer.ts at pinned commit](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/data-layer.ts): whitespace filtering when constructing per-series plot rows.
- [plot-list.ts at pinned commit](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/plot-list.ts): nearest-right search behavior.
- [Price-scale autoscaling specification](../specifications/price-scale-autoscaling.md).
- [Per-series index mapping specification](../specifications/series-index-map.md).
