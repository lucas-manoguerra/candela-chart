# Price-range aggregation

## Scope

PriceRangeAccumulator collects inclusive raw-price extrema from one or more series. It is a renderer-neutral data aggregation primitive and does not decide the visible time range, transform values for a price-scale mode, expand a degenerate range, apply pixel margins, or calculate tick marks.

## Price-value contract

PriceValue is an opt-in extension of ChartValue. Implementations expose the minimum and maximum raw prices represented by one observation.

- FiniteValue contributes the same value as both minimum and maximum.
- Ohlc contributes low as the minimum and high as the maximum. Open and close are already constrained to lie inside that interval.
- Custom chart values can implement PriceValue when they should contribute to price autoscaling. ChartValue itself remains unchanged, so existing custom values are not forced to implement price semantics.

Implementations must return finite, ordered bounds. The accumulator validates ChartValue and validates the returned bounds before accepting them.

## Bounds and accumulation

PriceRangeBounds represents inclusive finite minimum and maximum values. Equal endpoints are valid and preserved because a single observed price is a legitimate autoscale result. The later autoscale policy is responsible for expanding a degenerate range before constructing a PriceScaleRange for coordinate mapping.

PriceRangeAccumulator supports:
- Including one PriceValue.
- Including precomputed bounds from another series accumulator.
- Including observations from a half-open visible index range, where the end index is exclusive.
- Skipping whitespace observations.
- Merging several series without losing extrema.
- Clearing and reading the current result.

Observation range validation happens before iteration. Aggregation is transactional: if the range is invalid, a value fails validation, or its bounds are invalid, the accumulator retains its previous state.

## Complexity and allocation behavior

Including one value or merging one bounds object is O(1). Including a visible slice is O(k), where k is the number of observations in the requested slice. The implementation does not allocate or clone observation values.

## Integration boundary

The accumulator returns raw per-series bounds. A later shared-scale autoscaler must transform each series range using that series' own reference value for Percentage and IndexedTo100 modes, then merge the transformed ranges. It must also combine source-provided margins and define the single-point expansion policy. Those behaviors are deliberately not hidden inside this raw-data accumulator.

## References

- Lightweight Charts v5.3 documentation: AutoscaleInfo exposes a price range and optional margins.
- Lightweight Charts v5.3 price-scale documentation: price scales depend on the visible data range and support multiple series on separate or shared overlay scales.
- docs/research/lightweight-charts-v5.3-baseline.md.