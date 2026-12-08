# ADR-0024: TimeScale-driven price autoscale coordination

- Status: Accepted
- Date: 2026-12-07

## Context

The chart core now has independent primitives for horizontal visibility, per-series visible range resolution, and shared price autoscaling:
- TimeScale exposes the fractional visible logical interval.
- SeriesIndexMap resolves that interval into each series' local observation slice.
- VisibleSeriesPriceRange resolves a series' visible raw bounds and first/reference value.
- PriceScaleAutoRange merges source contributions in the selected price mode.

The chart-model caller still needs to apply source visibility, orchestrate heterogeneous series values, and define stateful empty-range behavior. The chart model itself is not yet implemented; this step should provide a reusable coordination boundary without introducing application or renderer dependencies.

The pinned Lightweight Charts v5.3.0 source also defines empty-scale behavior: if no source range is available, it preserves the existing range; if no range has ever been set, it initializes [-0.5, 0.5]. Its default logarithmic formula uses the standard offsets derived from a null/default range.

## Decision

Introduce PriceScaleAutoRangeSource as a small object-safe contract:
- Report whether the source is visible.
- Resolve a PriceScaleSourceRange for a supplied VisibleLogicalRange.

Provide SeriesPriceScaleSource<T> as the standard adapter for SeriesBuffer<T>, SeriesIndexMap, and per-source pixel margins. It delegates strict interval and first/reference resolution to VisibleSeriesPriceRange. Custom data providers can implement the same contract without exposing their storage model.

Introduce PriceScaleAutoRangeCoordinator, which:
1. Reads the visible logical interval from TimeScale.
2. Skips invisible sources.
3. Validates each built-in series adapter's shared-domain length against TimeScale.
4. Resolves each visible source's raw contribution.
5. Reuses an internal Vec of contributions and passes the slice to PriceScaleAutoRange.
6. Replaces its current result when at least one source contributes.
7. Retains the previous result when no source contributes and its mode is still compatible.
8. Initializes the default [-0.5, 0.5] range when no compatible previous result exists.

A mode change with no source contributions initializes the default result for the new mode. The default logarithmic result uses LogarithmicFormula::for_range over [-0.5, 0.5]. When no source contributes, source-provided margins are discarded and current edge-mark padding is applied to both sides, even while the price range is retained.

The coordinator returns a typed status (Recalculated, Retained, or Initialized) alongside the selected result. Errors from TimeScale and price-range resolution remain typed and distinguishable.

## Consequences

- The visible range, series storage, and price-scale calculator remain independently testable.
- Heterogeneous scalar, OHLC, and custom series can participate through trait objects without boxing or cloning series values.
- Hidden sources are not queried.
- Temporary empty visibility/data gaps do not discard a previously valid price range, while source margins are refreshed independently from edge-mark padding.
- Scratch contribution capacity is reused across recalculations.
- The coordinator owns only the current range and scratch contributions; it does not own series, index maps, TimeScale, or chart-model state.
- The built-in adapter detects a map built against a shared domain with a different length. Equal-length domain replacement cannot be identified from the current snapshot contract, so callers must still rebuild SeriesIndexMap after every series or shared-domain update, including same-length replacements.
- Formatter minMove, edge-mark policy, and scale options remain explicit inputs/decisions of the chart-model caller.

## References

- Lightweight Charts v5.3.0 pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- [price-scale.ts at the pinned commit](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts): _recalculatePriceRangeImpl retains the current range when no source contributes and initializes [-0.5, 0.5] only when no range exists.
- docs/specifications/price-scale-autoscaling.md.
- ADR-0022: mode-aware shared price-scale autoscaling.
- ADR-0023: visible per-series price-range resolution.
