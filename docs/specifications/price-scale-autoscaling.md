# Mode-aware shared price-scale autoscaling

## Scope

PriceScaleAutoRange calculates one shared logical range from visible raw-price bounds contributed by multiple series. It applies each source's PriceTransform, merges transformed ranges, aggregates source pixel margins, applies edge-mark padding, and expands a degenerate range.

PriceScaleAutoRangeCoordinator composes the TimeScale visible interval, source visibility, per-source visible bounds, and PriceScaleAutoRange. SeriesPriceScaleSource adapts a typed SeriesBuffer and SeriesIndexMap; custom providers can implement PriceScaleAutoRangeSource. The built-in adapter validates that the map's shared-domain length matches TimeScale, but equal-length domain replacement cannot be identified from the current snapshot contract. Callers must rebuild index maps after every series/domain mutation, including same-length replacements. The chart-model caller remains responsible for selecting the formatter minMove. The coordinator retains the last compatible result when no visible source contributes and initializes the default range when no compatible result exists.

## Source contract

PriceScaleSourceRange contains:
- Inclusive raw PriceRangeBounds for one visible source.
- The source's optional base value for Percentage or IndexedTo100 mode.
- Source-provided above/below pixel margins.

Sources must already be filtered to visible series. VisibleSeriesPriceRange converts the fractional VisibleLogicalRange to an inclusive strict logical interval by flooring its left endpoint and ceiling its right endpoint, then resolves the corresponding half-open series-local observation slice through SeriesIndexMap. Whitespace points do not contribute bounds.

PriceValue exposes both inclusive raw bounds and a relative-price reference value. FiniteValue uses its scalar value for both. Ohlc contributes low/high bounds and uses close as its reference, matching the pinned upstream first-value convention.

The reference value is the first non-whitespace observation at or after the strict visible left endpoint. It is not necessarily the first historical observation. The search may find a point to the right of the visible interval, but the source contributes only when its visible interval also contains price bounds. Custom autoscale providers can supply their own PriceRangeBounds and margins.

## Mode-aware aggregation

- Normal: merge raw source bounds directly.
- Logarithmic: first merge all raw bounds, derive one LogarithmicFormula from the combined range, then transform every source with that same formula.
- Percentage: transform each source range using that source's own non-zero reference value before merging.
- IndexedTo100: transform each source range using that source's own non-zero reference value before merging.

The result contains one strict PriceScaleRange, the shared mode and logarithmic formula, and the merged source pixel margins. It can create matching PriceScaleOptions and a PriceTransform for each source.

## Margins

PriceScaleMargins remain proportional fractions of plot height. PriceScalePixelMargins are additional absolute pixels supplied by sources and edge marks.

Above and below source margins are merged independently by taking the maximum across visible sources. Edge-mark padding is applied as a minimum requirement on both sides.

PriceScale applies proportional and source margins together. Inverted scales swap both proportional margin placement and source above/below pixel placement. The remaining internal height must exceed one pixel.

## Degenerate ranges

If the merged logical range has equal endpoints, the autoscaler expands both sides.

- Normal, Percentage, and IndexedTo100 use max(5 * minMove, abs(minLogicalPrice) * 1e-14).
- Logarithmic converts the logical point back to raw price, uses max(5 * minMove, abs(minRawPrice) * 1e-8), expands in raw space, derives a new logarithmic formula from the expanded raw range, and transforms the expanded range with that formula.

minMove is expressed in raw-price units for Logarithmic mode and transformed logical units for all other modes. It must be finite and positive.

## Empty input

PriceScaleAutoRange remains a pure range calculator: no source contributions returns None. PriceScaleAutoRangeCoordinator owns the stateful policy around that calculator:
- If at least one visible source contributes bounds and a first reference, replace the current result with the newly calculated range.
- If no source contributes and the current result uses the requested mode, retain it unchanged. This avoids collapsing the scale when a visible series temporarily has no data, becomes hidden, or the viewport moves over a data gap.
- If no compatible result exists, initialize the upstream-compatible default logical range [-0.5, 0.5]. In logarithmic mode the default logarithmic formula is initialized from those bounds.
- If the requested mode changes while there are no contributions, initialize the default result for the new mode rather than reusing an incompatible result.

When no source contributes, source-provided margins are discarded and the current edge-mark padding is applied independently on both sides. The price range itself is retained, or initialized to [-0.5, 0.5] if no compatible result exists. Source-resolution and aggregation errors leave the current result unchanged and clear partial scratch contributions.

## Complexity

VisibleSeriesPriceRange performs O(log n + k + r) work: two binary-search boundaries, a forward scan of r observations to locate the first non-whitespace reference, and a bounds scan of the k observations in the strict visible slice. The reference scan can extend beyond the visible right endpoint and is O(n) in the worst case when the remaining series contains only whitespace. The helper performs no heap allocation and does not clone series data. PriceScaleAutoRange remains O(s) for s visible source contributions. PriceScaleAutoRangeCoordinator performs O(s) source dispatch plus the same aggregation cost, and reuses its internal Vec capacity between recalculations. It does not own or clone series data.

## References

- Lightweight Charts v5.3.0, pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b:
  - src/model/price-scale.ts: source range merging, per-source transforms, source margins, edge marks, degenerate expansion, and log-formula recalculation.
  - src/model/series.ts: firstBar selects the nearest-right data row from the strict visible left endpoint; firstValue reads PlotRowValueIndex.Close.
  - src/model/data-layer.ts: whitespace rows are filtered from each series' plotted data rows before SeriesPlotList construction.
  - src/model/price-scale-conversions.ts: mode transforms and logarithmic formula.
  - src/model/price-range-impl.ts: inclusive range merge and degeneracy semantics.