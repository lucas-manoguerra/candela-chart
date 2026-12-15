# Crosshair visible-series index snapping

## Scope

This specification defines the optional horizontal snapping policy corresponding to the pinned Lightweight Charts v5.3.0 `Crosshair.snapToVisibleSeriesIfNeeded` behavior. It is separate from vertical price magnet selection and from exact per-series data lookup.

## Candidate ownership

`CrosshairIndexSnapCandidate` represents one observation index already selected by the caller from a visible series in the active pane. It contains the shared `LogicalIndex`, its plot-local screen coordinate resolved through the active `TimeScale`, and a stable caller-defined tie-break key.

All candidates in one call must belong to the same shared time domain and coordinate space. The caller owns visibility and pane filtering, series traversal, index-map lookup, and logical-to-screen conversion. The selector performs no series discovery, scale conversion, allocation, or state mutation.

## Selection

`snap_crosshair_to_visible_series_index` receives the pointer-resolved logical index, its screen coordinate, the option state, and a caller-owned candidate slice.

- When disabled, the pointer-resolved index is returned unchanged.
- When enabled, an exact candidate at the pointer-resolved index preserves that index.
- Otherwise, the candidate with the smallest absolute screen-coordinate distance is selected, considering both earlier and later logical indices.
- An empty candidate set preserves the pointer-resolved index.
- Equal-distance candidates are ordered by the stable caller key, then by logical index as a deterministic fallback. Results do not depend on incidental slice order.

The policy only changes the horizontal logical index. Vertical price snapping remains an independent operation.

## Validation

`ScreenCoordinate` makes non-finite candidate and pointer coordinates unrepresentable through its public constructor. A finite coordinate pair whose subtraction overflows returns `CrosshairIndexSnapError::NonFiniteDistance`.

## Out of scope

- Pointer pixel-to-logical conversion.
- Visible-series discovery, pane filtering, and candidate construction.
- Exact series-data resolution at the selected index.
- Vertical Magnet/MagnetOhlc price selection and price-scale conversion.
- Cross-chart synchronization, pointer lifecycle, and rendering.
