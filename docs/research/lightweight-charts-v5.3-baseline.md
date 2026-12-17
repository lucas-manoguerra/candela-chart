# Lightweight Charts v5.3.0 — functional research baseline

- Audit date: 2026-12-07
- Upstream: <https://github.com/tradingview/lightweight-charts>
- Documentation: <https://tradingview.github.io/lightweight-charts/docs/5.3>
- Reference tag: `v5.3.0`
- Reference commit: `0bad38a070220e6315aa779bb80483fe97cf6d1b`
- License: Apache-2.0, with an additional TradingView attribution requirement described in the upstream `NOTICE`

This document records observable product capabilities and high-level architectural boundaries. It is a research specification, not source code to port. No upstream implementation, tests, fixtures, logos, fonts, images, or other assets are copied into this repository.

## Scope and limitation

Lightweight Charts is a compact charting library, not the complete TradingView Supercharts product. Its documented API and examples are a useful starting point for financial chart behavior, but they do not establish full Supercharts feature parity. Candela must maintain a separate product-level requirements inventory for capabilities outside this reference.

## Public functional surface

### Chart and horizontal-scale modes

- Standard time-based charts.
- Yield-curve charts with a specialized horizontal scale.
- Options charts with a numeric, price-based horizontal scale.
- Custom horizontal-scale behavior through a custom scale contract.
- Multiple independent chart instances, configurable layout, localization, and lifecycle management.

### Built-in series

- Candlestick.
- OHLC bar.
- Line.
- Area.
- Baseline.
- Histogram.
- Custom series for data structures and renderers not covered by built-in types.

Series have type-specific data and style options, common series options, visibility and ordering, price-scale assignment, data replacement and updates, and access to price-coordinate conversions. Whitespace data is a first-class concept for gaps in a series.

### Time and horizontal scale

- Time values and logical indices are distinct concepts.
- Visible ranges can be expressed in data-time or logical-index space.
- Conversion between time, logical index, and pixel coordinate is part of the API.
- Bar spacing, right offset, visible range, whitespace behavior, and range-change subscriptions control navigation and data loading.
- Time-zone and date formatting behavior is configurable.
- **Compatibility question:** the public Time type includes UTC timestamps and business-day dates, and each series must use one consistent format. Whether a chart may combine different formats across separate series requires a dedicated v5.3.0 conformance test; Candela currently rejects mixed time domains rather than silently coercing them.

### Price scales

- Visible left and right scales plus dynamically created overlay scales.
- Series can share or select scales independently.
- Normal, logarithmic, percentage, and indexed-to-100 modes.
- Inverted scales, custom visible ranges, autoscaling, scale margins, tick marks, price formatters, and price-to-coordinate conversions.
- Overlay scales allow a series such as volume to avoid distorting the primary price scale.

### Panes and layout

- A chart begins with one pane and can add more.
- Series can be moved between panes.
- Pane height/stretch factors and separators can be controlled.
- Empty-pane preservation and pane visibility are explicit lifecycle concerns.
- Price and time axes are layout participants, not decorations painted without geometry constraints.

### Interaction and overlays

- Crosshair modes, snapping/magnet behavior, crosshair movement events, and data-at-cursor queries.
- Mouse and touch input, scrolling, dragging, scaling, kinetic movement, and axis interactions.
- Series markers and price lines.
- Series primitives for annotations or tools tied to a series and its scales.
- Pane primitives for pane-wide content independent of a particular series.
- Custom series for data that needs its own plotting and autoscale behavior.
- Screenshot support and chart synchronization through public APIs.

The plugin documentation distinguishes extension points by ownership: a custom series owns a new data/rendering model; a series primitive decorates or reacts to a series and its scales; a pane primitive belongs to a pane independently of any one series.

## High-level internal architecture observed in the tagged source

The source is divided into cohesive areas rather than one monolithic renderer:

- `src/api`: public chart, pane, series, time-scale, price-scale, and price-line interfaces and adapters.
- `src/model`: chart model, data layer, series, panes, time and price scales, crosshair, validation, hit testing, invalidation, and data conflation.
- `src/model/series`: per-series data and pane-view implementations.
- `src/views`: pane and axis view construction.
- `src/renderers`: specialized renderers for candles, bars, lines, areas, histograms, axes, grids, crosshair, and hit-test geometry.
- `src/gui`: chart/pane/axis widgets, pane separators, sizing, event routing, and painting lifecycle.
- `src/plugins`: extension adapters and built-in plugin implementations.
- `src/formatters` and `src/helpers`: formatting and shared utilities.

This separation is an architectural observation only. Candela will design idiomatic Rust contracts and data structures rather than reproduce the upstream file layout or internal implementation.

## Data and update semantics worth specifying independently

1. Each series has ordered observations associated with a shared horizontal domain.
2. A data replacement operation and an incremental update operation have different contracts.
3. Incremental updates must define append, latest-point replacement, historical insertion, duplicate timestamps, and out-of-order behavior.
4. Whitespace observations represent a time coordinate without a concrete value for that series; they still affect the shared horizontal domain.
5. Removing a series must remove its contribution to shared time points, pane membership, price scales, and overlays.
6. Visible-range changes and data changes must invalidate the correct model/view state without forcing unrelated work.
7. Coordinate transforms must be explicit and reversible within documented precision limits.
8. Autoscaling must define which visible observations, markers, and custom-series values contribute to the range.

These are candidate behavioral requirements, not claims that every edge case has already been implemented in Candela.

## Performance mechanisms observed

- The data layer maintains shared, sorted time points and per-series mappings.
- Series expose visible plot data through model/view boundaries.
- The chart model distinguishes lighter updates from full invalidation.
- Renderers operate on series-specific render data and visible ranges.
- Data conflation is an opt-in optimization for dense datasets: multiple observations may be aggregated when bars occupy sub-pixel horizontal space. The reference supports caching, precomputation options, and custom reducers for custom series.

Candela must not implement conflation or other complexity speculatively. First establish correctness and representative workloads, then benchmark and profile before selecting an aggregation strategy.

## Upstream test strategy observed

The v5.3.0 repository separates:

- Unit tests for data, scales, model behavior, validation, formatting, and helpers.
- Type/API consumer tests for public declarations and plugin integration.
- End-to-end browser coverage tests that exercise API calls and user interactions.
- Graphics regression tests comparing rendered output against golden images.
- Memory-leak tests covering chart creation and destruction.
- Interaction tests for mouse scrolling, dragging, and touch input.

Candela should translate the intent into Rust-native tests: deterministic model tests, property tests for transforms/ranges, integration tests for public APIs, golden-image tests for renderer output, interaction-state tests, lifecycle/leak checks, and reproducible benchmarks. The upstream test source and fixtures must not be copied.

## Additional scope required for Supercharts parity

Before claiming parity, create a separate capability matrix covering the full target product, not just Lightweight Charts. It must include every user-visible chart mode, series/study, drawing tool, annotation, pane/layout behavior, scale mode, interaction, keyboard shortcut, context menu, data workflow, and persistence behavior that Candela intends to support. Each item needs an observable acceptance criterion and a test strategy.

## Licensing and attribution boundary

The upstream repository declares Apache-2.0 and includes a `NOTICE` naming TradingView. Its documentation states that use of the library requires identifying TradingView as product creator, including the notice, and linking to TradingView on a public product page. Those obligations must be reviewed before using the upstream library or incorporating any upstream code or assets. Candela's current policy is to use public documentation and observable behavior as research references only and to implement independently. This note is not a legal opinion.

## Primary references

- <https://github.com/tradingview/lightweight-charts/tree/v5.3.0>
- <https://github.com/tradingview/lightweight-charts/blob/v5.3.0/LICENSE>
- <https://github.com/tradingview/lightweight-charts/blob/v5.3.0/NOTICE>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/chart-types>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/series-types>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/time-scale>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/price-scale>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/panes>
- <https://tradingview.github.io/lightweight-charts/docs/5.3/plugins/intro>
- <https://github.com/tradingview/lightweight-charts/blob/v5.3.0/tests/README.md>
### Crosshair and data-at-cursor behavior (v5.3.0 source audit)

The tagged source confirms several separate behaviors:
- ChartModel.setAndSaveCurrentPosition converts the pointer's horizontal coordinate to a discrete time-scale index, optionally applies a visible-series index snap, then independently computes and magnet-aligns the price.
- Crosshair.snapToVisibleSeriesIfNeeded is an optional horizontal-index policy. It searches visible series on both sides and selects the closer candidate in pixel space when the exact index is absent.
- Magnet.align is a vertical price policy. Normal leaves the pointer-derived price unchanged; Magnet considers close values; MagnetOHLC considers open, high, low, and close values of eligible visible non-overlay series in the pane.
- ChartWidget.getMouseEventParams queries each series at the selected logical index using its default exact search. A series with no row at that index is omitted from seriesData; no nearest-left/right fallback is applied there.
- The public MouseEventParams exposes time and logical independently, plus a per-series data map.
- The data layer stores whitespace rows in the shared time-point mapping, but the public event conversion distinguishes fulfilled series data from whitespace. Candela keeps whitespace explicit in its internal resolution result so callers can make a deliberate presentation choice.

The initial Candela crosshair contract therefore resolves exact data per series and does not conflate missing observations, whitespace, horizontal snapping, or vertical magnet behavior. See docs/specifications/crosshair-data-resolution.md and ADR-0008.

Pinned source files:
- https://github.com/tradingview/lightweight-charts/blob/v5.3.0/src/gui/chart-widget.ts
- https://github.com/tradingview/lightweight-charts/blob/v5.3.0/src/model/chart-model.ts
- https://github.com/tradingview/lightweight-charts/blob/v5.3.0/src/model/crosshair.ts
- https://github.com/tradingview/lightweight-charts/blob/v5.3.0/src/model/magnet.ts
- https://github.com/tradingview/lightweight-charts/blob/v5.3.0/src/api/ichart-api.ts
### Horizontal scale coordinate behavior (v5.3.0 tagged source audit)

The tagged source at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b confirms:
- TimeScale.indexToCoordinate places an integer logical index at its bar-slot center using plot width, base index, right offset, and bar spacing: width - 1 - (baseIndex + rightOffset - index + 0.5) * barSpacing.
- rightOffset is measured in bar widths; a positive offset reserves space after the latest bar and moves existing bars left.
- barSpacing is the distance between adjacent bar centers. The v5.3.0 defaults are 6 px with a 0.5 px minimum.
- TimeScale._coordinateToFloatIndex computes an intermediate floating position; coordinateToIndex then applies ceil to select a discrete index. This discrete selection is not the mathematical inverse of the bar-center mapping.
- TimeScale.setLogicalRange accepts continuous range endpoints. The v5.3 documentation explicitly describes fractional logical ranges and partial-bar visibility.
- The public API exposes logicalToCoordinate and coordinateToLogical, while time and logical ranges remain distinct.

Candela's HorizontalScaleTransform implements the exact inverse of the bar-center mapping and preserves fractional positions. It deliberately does not apply the upstream discrete ceil selection, clamp to plot bounds, or resolve timestamps. Those are separate policies and contracts.

Pinned source:
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/time-scale-api.ts
- https://tradingview.github.io/lightweight-charts/docs/5.3/time-scale
- https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions
### Visible logical range and viewport transitions

The v5.3.0 audit also covered the logical viewport contract. The public API exposes fractional visible logical endpoints; internally, TimeScale.zoom samples the floating logical coordinate under the zoom point, changes bar spacing, and adjusts the right offset to preserve that coordinate unless rightBarStaysOnScroll is enabled. scrollTo converts pointer displacement into a logical offset using the current bar spacing. fitContent derives a range from the first and last shared time-scale points and the configured right margin. The model also applies offset correction for fixed edges and a minimum visible-bar count.

Candela's next increment introduces only the pure continuous range value and its pan/anchored-zoom mathematics. It intentionally does not yet reproduce the upstream model's edge correction, bar-spacing clamps, resize policy, pixel right-offset mode, animation, or gesture lifecycle.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [time-scale-api.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/time-scale-api.ts)

### Stateful horizontal viewport (v5.3.0 source audit)

The pinned source confirms the state and transition formulas now represented by Candela's HorizontalViewport:
- TimeScale._updateVisibleRange calculates the right endpoint as baseIndex + rightOffset and the left endpoint as right endpoint - width / barSpacing + 1.
- RangeImpl.count is right - left + 1. Consequently setVisibleRange derives barSpacing as width / (to - from + 1) and rightOffset as to - baseIndex.
- TimeScale.zoom samples the floating logical coordinate beneath the pointer before changing bar spacing, then adjusts rightOffset so that coordinate remains under the same pixel. The half-bar center term in Candela's inverse transform cancels when deriving the offset correction.
- TimeScale.setWidth preserves the visible logical range by scaling barSpacing in proportion to new width / old width when lockVisibleTimeRangeOnResize is enabled. Otherwise bar spacing and right offset remain unchanged. fixLeftEdge adds a separate edge-preservation correction.
- fitContent uses the first and last time-scale indices and the configured right margin, while spacing and right offset are corrected by the shared range-setting path.

Candela implements visible-range derivation, range replacement, logical pan, pixel-anchored zoom, and the basic resize lock. Fit-content, bar-spacing limits, fixed-edge correction, pixel-based offsets, minimum-visible-bar correction, animation, kinetic scrolling, and append compensation remain separate follow-up work.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [range-impl.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/range-impl.ts)
- [time-scale-api.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/time-scale-api.ts)

### Bar-spacing constraints and fit-content (v5.3.0 source audit)

The pinned source defines the effective maximum spacing as the explicit positive maxBarSpacing option, or half the plot width when no positive maximum is configured. The effective minimum is minBarSpacing unless both fixLeftEdge and fixRightEdge are enabled with data, in which case it becomes width / pointCount. The default minBarSpacing is 0.5 px.

The source clamps spacing after scale changes. fitContent uses the first shared index and last shared index plus the configured rightOffset in bars (unless rightOffsetPixels is active), then calls setVisibleRange with default-offset handling. setVisibleRange derives spacing from the inclusive range count and applies right-offset correction.

Offset correction is separate from spacing correction. The source derives minimum and maximum right offsets from data count, width / barSpacing, the minimum visible-bars count (2), and fixLeftEdge/fixRightEdge. Candela currently implements the default and explicit spacing limits plus fit-content; fixed-edge-specific minimum spacing and data-bound right-offset correction remain deferred.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [HorzScaleOptions v5.3.0](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions)

### Data-derived horizontal scroll bounds (v5.3.0 source audit)

The pinned v5.3.0 source uses a minimum-visible-bars count of two, reduced to the smallest of the data point count and visible bar-slot count. With the default unfixed-edge options and zero-based first index, its offset correction formulas are:
- minRightOffset = -baseIndex - 1 + minVisibleBars
- maxRightOffset = width / barSpacing - minVisibleBars

Candela derives point count from baseIndex + 1 and applies these bounds after viewport initialization, range replacement, fit-content, pan, anchored zoom, and resize. fixLeftEdge/fixRightEdge alter the upstream formulas and remain a separate follow-up.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [HorzScaleOptions v5.3.0](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions)

### Fixed-edge behavior (v5.3.0 source audit)

The pinned source uses visible_bar_slots instead of min_visible_bars in the minimum right-offset formula when fixLeftEdge is enabled. fixRightEdge sets the maximum right offset to zero. When both flags are enabled, _minBarSpacing returns width / pointCount, overriding the configured minimum. The upstream correction applies the minimum offset before the maximum; if the raw bounds conflict, the maximum wins.

Candela exposes these policies through HorizontalEdgeConstraints. To preserve its strictly positive VisibleLogicalRange invariant for a one-point domain, the effective minimum spacing is half the plot width rather than the upstream width / pointCount value when the default maximum would otherwise produce a zero-width logical interval.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [HorzScaleOptions v5.3.0](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions)

### Pixel-based right offset (v5.3.0 source audit)

The pinned source gives rightOffsetPixels priority over rightOffset when applying the default margin during fitContent/setVisibleRange. For fitContent, the requested spacing is (width - rightOffsetPixels) / pointCount and the right offset is rightOffsetPixels / barSpacing. When setBarSpacing changes spacing while pixel mode is configured, the current offset is rescaled by oldBarSpacing / newBarSpacing to preserve its current pixel distance. Explicit setVisibleRange does not apply the default pixel margin. Resize follows its separate lock-visible-range path.

Candela models this with RightOffsetMode::Pixels and RightOffsetMode::Bars. fit_content uses the configured pixel margin in Pixels mode; set_bar_spacing preserves the current actual pixel distance; explicit range replacement remains authoritative.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [HorzScaleOptions v5.3.0](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions)

### rightBarStaysOnScroll zoom policy (v5.3.0 source audit)

The pinned TimeScale.zoom implementation samples the floating logical index beneath zoomPoint, then changes bar spacing. If rightBarStaysOnScroll is false, it adjusts rightOffset so the sampled logical index returns to the same coordinate. If true, it skips that correction. setBarSpacing separately preserves the current pixel distance when rightOffsetPixels is configured; otherwise the bar-based right offset remains unchanged. The scale argument changes spacing by scale * (barSpacing / 10).

Candela exposes this through a false-by-default option-aware zoom operation. The explicit zoom_about primitive remains cursor-anchored regardless of the option.

Pinned source:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [HorzScaleOptions v5.3.0](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/HorzScaleOptions)

### Shared time-domain updates (v5.3.0 source audit)

The pinned ChartModel.updateTimeScale classifies right-side additions by comparing the old and new base indices and checking whether the first time point moved left. It considers the latest bar visible when visibleStrictRange contains the current base index; TimeScaleVisibleRange.strictRange floors the left endpoint and ceils the right endpoint.

For points added to the right, the model follows the new base only when the latest bar was visible, shiftVisibleRangeOnNewBar is true, and either the update did not replace existing whitespace or allowShiftVisibleRangeOnWhitespaceReplacement is true. Otherwise it updates the base first and shifts rightOffset by the negative base-index delta. A left-edge shift or reset does not use that compensation.

Pinned defaults: shiftVisibleRangeOnNewBar=true and allowShiftVisibleRangeOnWhitespaceReplacement=false.

Candela models the classification explicitly through HorizontalDataDomainChange and implements viewport offset compensation. Gesture snapshots, running animations, and kinetic-scroll append compensation remain deferred.

Pinned sources:
- [chart-model.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/chart-model.ts)
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [time-scale-options-defaults.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/options/time-scale-options-defaults.ts)

### Time-scale coordinate mapping (v5.3.0 source audit)

The public TimeScale API maps logical values to coordinates directly, maps coordinates to a bar index using coordinateToIndex, and maps times to coordinates only after an exact timeToIndex lookup. coordinateToTime uses coordinateToIndex and returns the original time point at that slot.

The internal timeToIndex uses lowerBound. With findNearest=false it returns only exact matches; with findNearest=true an in-between time maps to the next newer point, a time before the first point maps to the first point, and a time after the last point maps to the last point.

coordinateToIndex first converts the center-based logical coordinate to the bar-slot coordinate by subtracting 0.5, then rounds that value to six decimal places and applies ceil. The rounding avoids floating-point calculation noise. The public coordinateToLogical method uses this integer bar-slot mapping, not the raw fractional inverse.

The visible logical range is continuous. The strict range floors its left endpoint and ceils its right endpoint. The visible time range then maps those integer endpoints to actual time points, clamping them to the first and last available points.

Pinned sources:
- [time-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts)
- [time-scale-visible-range.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale-visible-range.ts)
- [time-scale-api.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/time-scale-api.ts)
### Price-scale coordinate mapping (v5.3.0 source audit)

The public price-scale API converts raw prices to vertical coordinates and back. priceToCoordinate applies percentage or indexed-to-100 conversion before the common logical-to-coordinate transform; logarithmic conversion is applied inside the logical transform. The inverse path performs the reverse operations.

The four modes are Normal (identity), Logarithmic (signed base-10 mapping), Percentage (relative to the first visible value, with that value at zero), and IndexedTo100 (relative to the first visible value, with that value at 100 for positive bases). Percentage and indexed modes are data-relative; scrolling can change the reference value.

The logarithmic helper uses abs(price), maps magnitudes below 1e-15 to zero, and adds a range-dependent coordinate offset before taking log10. The default logical and coordinate offsets are 4 and 0.0001. When the absolute range span is between 1e-15 and 1, the logical offset is increased by ceil(abs(log10(span))) and the coordinate offset becomes its reciprocal power of ten.

Vertical coordinates use the internal height after proportional top and bottom margins. The bottom margin is the origin for the increasing logical price direction; inversion swaps the top and bottom proportional margins. Normal orientation flips the result against height - 1, while inverted orientation does not. The transform extrapolates rather than clamping values outside the range.

Compatibility note: in the pinned source, toIndexedTo100 negates the forward result for a negative base, while fromIndexedTo100 subtracts 100 and negates that intermediate value. Those branches are not algebraic inverses for negative bases. Candela keeps a signed, invertible mapping for this edge case and records the deliberate deviation in ADR-0019.

Pinned source:
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale-conversions.ts
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts
- https://tradingview.github.io/lightweight-charts/docs/5.3/price-scale
- https://tradingview.github.io/lightweight-charts/examples/price-scales/price-scale-modes
### Autoscale data contract (v5.3.0 public API audit)

The public AutoscaleInfo contract returns a price range and optional margins. A price scale uses visible data to determine its range, and multiple series can share a scale or use independent overlay scales. This means raw per-series extrema must remain separable until mode-specific transforms and source margins have been applied.

Candela's PriceValue trait makes scalar and OHLC contributions explicit. Scalar observations contribute one price; OHLC observations contribute low/high so candle wicks remain visible. Whitespace contributes no price bounds. PriceRangeAccumulator aggregates only the requested half-open visible observation slice and can merge the results of independent series accumulators.

The current PR intentionally stops before mode-aware shared-scale autoscaling. Percentage and IndexedTo100 ranges must be transformed using each source's own first/reference value before their ranges are merged. A single-point range also needs a scale-specific expansion based on the source minMove. The v5.0.4 distribution uses a five-minMove extension on each side; this exact rule will be revalidated against the pinned v5.3.0 source during the mode-aware autoscaling task. These are follow-up responsibilities, not part of raw extrema aggregation.

References:
- https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/AutoscaleInfo
- https://tradingview.github.io/lightweight-charts/docs/5.3/price-scale
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts
### Shared price-scale and per-series transform audit (official v5.3.0 distribution)

The official lightweight-charts 5.3.0 distribution was inspected directly. Its price scale separates shared logical range and pixel geometry from the reference value passed into each series conversion.

During autoscale recalculation, the scale iterates visible data sources, skips invisible sources and sources without a first value, and requests each source's autoscale range for the visible bar interval. It transforms each source range according to the shared mode:
- Logarithmic: uses the scale's shared logarithmic formula.
- Percentage: converts the range using that source's first value.
- IndexedTo100: converts the range using that source's first value.

Transformed source ranges are merged into one logical price range. Source-provided pixel margins are aggregated independently using the maximum above and below values. The scale then applies its own proportional top/bottom margins, source-provided pixel margins, edge-mark padding, and inversion when converting logical values to coordinates. If there is no source range and no previous range, the pinned implementation initializes a default [-0.5, 0.5] range.

A degenerate range is expanded on both sides by max(5 * minMove, abs(minPrice) * relativeExtension). The relativeExtension is 1e-14 for non-logarithmic ranges and 1e-8 for logarithmic ranges, providing enough float64 headroom for conversion and range subtraction. In logarithmic mode it converts the merged range back to raw prices, recalculates the log formula from the combined range, then converts the range and any stored price-range snapshot using the new formula.

PriceScale in Candela now represents only shared logical-to-pixel geometry. PriceTransform represents one series' raw-to-logical conversion and reference value. PriceRangeAccumulator continues to return raw per-series bounds; the upcoming autoscaler will transform each source with its own PriceTransform, merge logical bounds and source margins, and apply the pinned degenerate-range policy.

The negative-base IndexedTo100 inverse remains a deliberate compatibility deviation: the pinned 5.3.0 distribution's forward sign adjustment and inverse sign adjustment are not algebraic inverses. Candela preserves the signed forward origin but uses a mathematically reversible inverse.

Pinned source:
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts
- https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale-conversions.ts
- https://unpkg.com/lightweight-charts@5.3.0/dist/lightweight-charts.standalone.development.mjs
### Shared price autoscaling implementation details (v5.3.0 source verification)

The pinned v5.3.0 distribution confirms that each visible source with a first value contributes an autoscale range over the visible bar interval. Source ranges are transformed and merged in logical space. Percentage and IndexedTo100 use each source's first value; logarithmic conversion uses one shared formula derived from the combined raw range.

Source-provided above/below pixel margins are merged independently with Math.max. Visible edge-mark padding is also applied as a minimum requirement on both sides. The shared price scale combines these absolute pixel margins with proportional scale margins; inversion swaps their top/bottom placement.

A degenerate logical range is expanded only when min equals max. For normal, percentage, and indexed modes, extension on each side is max(5 * minMove, abs(minLogicalPrice) * 1e-14). For logarithmic mode, the range is first converted back to raw prices, extended by max(5 * minMove, abs(minRawPrice) * 1e-8), and transformed again. The logarithmic formula is then recalculated from the expanded raw range; any stored price-range snapshot is converted with the new formula too.

Candela's PriceScaleAutoRange reproduces these range, margin, and expansion contracts. It returns None when there are no source contributions; the chart model owns previous-range retention and initial default-range behavior.
### Per-series visible first-value and range resolution (v5.3.0 source audit)

The pinned v5.3.0 implementation resolves a series' reference independently from its visible autoscale extrema:
- Series.firstBar() asks the series plot list for the nearest-right row at visibleStrictRange.left().
- Series.firstValue() reads PlotRowValueIndex.Close from that row. This is also the reference value for OHLC series; low/high remain the autoscale extrema.
- DataLayer._setRowsToSeries() filters WhitespacePlotRow entries from the per-series plot list. The nearest-right search therefore skips whitespace and finds the next actual data row.
- Series._autoscaleInfoImpl() computes the raw extrema only between the strict visible left and right indices. If no price rows exist in that interval, the source has no autoscale range even if a first reference row exists to its right.
- PriceScale._recalculatePriceRangeImpl() skips invisible sources and sources whose firstValue() is null, then transforms each source's visible range using its own first value for Percentage and IndexedTo100.

Candela implements these responsibilities in two layers. SeriesIndexMap resolves shared logical intervals to local observation slices with binary-search boundaries. VisibleSeriesPriceRange skips whitespace when resolving the reference value, uses PriceValue::reference_value() (scalar value or OHLC close), and aggregates raw bounds only inside the strict visible interval. It returns no contribution when either the reference value or visible price bounds are absent.

Pinned sources:
- [series.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/series.ts)
- [data-layer.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/data-layer.ts)
- [plot-list.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/plot-list.ts)
- [price-scale.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts)

### Stateful price autoscale fallback (v5.3.0 source audit)

The pinned PriceScale._recalculatePriceRangeImpl() distinguishes between a successful visible-source range and the absence of one:
- When one or more visible sources contribute a non-null autoscale range, the merged range replaces the current price range.
- When no source contributes, the current range is left untouched.
- Only when no range has ever been set does the scale initialize a default PriceRangeImpl(-0.5, 0.5).
- The default logarithmic formula is initialized with logFormulaForPriceRange(null), which uses the standard logical and coordinate offsets (4 and 0.0001).

Candela's PriceScaleAutoRange remains stateless and returns None for no contributions. PriceScaleAutoRangeCoordinator owns the stateful fallback: retain a compatible prior result, otherwise initialize [-0.5, 0.5] and the matching default logarithmic formula. A mode change without visible sources initializes a mode-compatible default rather than reusing a result from a different logical coordinate system.

Pinned source:
- [price-scale.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts)

### Manual vertical price-axis gestures (v5.3.0 source audit)

The pinned `PriceScale` source defines two mutually exclusive drag gestures around one captured price-range snapshot:

- `startScroll` is ignored while autoscale is enabled. `scrollTo` converts pointer movement into logical price units using `priceRange.length() / (internalHeight() - 1)`. Inverted scales reverse the pixel delta. The shifted range is always derived from the gesture's initial snapshot.
- `startScale` and `scaleTo` are disabled in Percentage and IndexedTo100 modes. The pointer coordinate is inverted against total scale height. The scale coefficient uses 20% of `(height - 1)` as anchor padding and is clamped to a minimum of `0.1`. The original range is scaled around its center.
- Applying a manual scale update disables autoscale. Scroll and scale share one range snapshot, preventing concurrent gestures from overwriting each other's state.
- `endScroll` and `endScale` release the pointer and range snapshots.

Candela represents these transitions in `PriceScaleInteraction`, separate from immutable `PriceScale` coordinate mapping. The controller returns validated `PriceScaleRange` values and leaves autoscale mutation, range application, pointer capture, invalidation, and rendering to the chart model and UI adapter.

Pinned source:
- [price-scale.ts at 0bad38a](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts)

## Exhaustive parity status matrix

The row-level comparison of the pinned public v5.3.0 API against the Rust crate is maintained separately in [lightweight-charts-v5.3-parity-matrix.md](lightweight-charts-v5.3-parity-matrix.md). It includes the chart/series/time-scale/price-scale/pane method inventories, options families, interaction/extension behavior, current Rust evidence and explicit gaps. It also maintains a separate post-Lightweight-Charts inventory for indicators and drawing tools so those product extensions are not incorrectly counted as upstream API parity.

The matrix audit is based on the tagged public declarations (including `ichart-api.ts`, `iseries-api.ts`, `itime-scale-api.ts`, `iprice-scale-api.ts`, `ipane-api.ts`, custom series and primitive contracts) and the current Rust module/specification/test surface. It is an evolving research artifact: the public package export graph, every option field, enum, alias, callback and deprecated API still require final reconciliation before Phase 0 can be closed.

## Rust dependency policy

The current dependency graph is intentionally small: `euclid` for typed geometry, `jiff` for calendar/time behavior, `thiserror` for typed errors, `divan` for benchmarks, and `proptest` for property tests. Candidate crates such as `smallvec`, `slotmap`, `rstar`, `rayon`, `rust_decimal`, and `serde` are evaluated in the parity matrix; none should be adopted without license, maintenance, MSRV, footprint, allocation and measured-benefit review. The workspace MSRV target is Rust 1.100.1.
