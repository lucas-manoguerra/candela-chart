# Changelog

All notable changes to this project will be documented here.

## Unreleased
- Add renderer-independent price-scale input routing for pointer scroll/scale gestures, pointer capture identity, cancellation, and axis-only wheel zoom.
- Add `PriceScaleState` to coordinate automatic visible-source ranges, manual range overrides, scroll/scale gestures, cancellation, and autoscale reset.
- Add anchored vertical wheel zoom with bounded exponential sensitivity, logical-price anchor preservation, inversion support, and manual-mode transition.

### Added
- Add renderer-independent manual price-scale scrolling and scaling with snapshot-based gestures, live geometry updates after resize, inversion handling, and mode restrictions.
- Add renderer-independent price formatting with min-move rounding, inferred/explicit decimal precision, and configurable decimal/grouping separators.
- Add percentage and compact volume formatters (K/M/B/T), plus ordered batch tick-mark formatting with shared precision.
- Add deterministic en-US, es-AR, es-ES, de-DE, and hi-IN numeric locale profiles with configurable primary/secondary grouping.
- Add opt-in price-axis edge tick marks for normal, inverted, and logarithmic scales, preserving existing defaults.
- Add renderer-independent price-axis label collision layout with measured heights, shared center anchors, and viewport-aware group shifts.
- Add Divan micro-benchmarks for price-scale tick generation and coordinate mapping, including allocation profiling.
- Add MSRV-compatible property-based tests for signed relative and logarithmic price transforms.
- Add reusable price tick-mark generation for normal, percentage, indexed-to-100, and logarithmic scales, with adaptive logarithmic intervals, direct logical coordinate mapping, and density constraints.
- Add renderer-independent price tick interval selection with minimum-movement validation and a decimal nice-number progression.
- Add TimeScale-driven price autoscale coordination with heterogeneous visible sources, source visibility filtering, shared-domain length validation, reusable contribution storage, and previous/default range fallback.
- Add a typed source adapter for SeriesBuffer values and a public extension trait for custom autoscale providers.
- Add the upstream-compatible default empty price range [-0.5, 0.5], including the default logarithmic formula.
- Add per-series visible price-range resolution with strict logical bounds, sparse-series mapping, whitespace skipping, and mode-specific first/reference values.
- Add binary-search visible observation-range lookup to SeriesIndexMap.
- Add explicit PriceValue reference semantics; OHLC uses close while autoscale bounds remain low/high.
- Add mode-aware shared price autoscaling with per-series bases, degenerate-range expansion, and source pixel margins.

- Separate shared logical price-scale geometry from per-series price transforms and reference values.

- Add typed scalar/OHLC price-range aggregation over visible observation slices, including whitespace skipping and transactional multi-series merging.
- Add shared logical-to-coordinate mapping and per-series normal, logarithmic, percentage, and indexed-to-100 price transforms.
- Add renderer-neutral time-scale mappings between time points, logical indices, fractional coordinates, and plot pixels.
- Add transactional viewport updates for right-side appends, left-edge shifts, and domain resets with configurable follow/whitespace behavior.
- Add the right-bar-stays-on-scroll option-aware zoom policy using the v5.3.0 scale convention.
- Add pixel-based right-offset mode, including pixel-preserving spacing changes and pixel-aware fit-content.
- Add configurable fixed-left and fixed-right edge constraints with edge-aware minimum spacing.
- Add default data-derived horizontal scroll bounds that keep the minimum available number of bars visible.
- Add configurable horizontal bar-spacing limits and fit-content behavior.
- Add a stateful horizontal viewport with visible-range replacement, pan, screen-anchored zoom, and resize transitions.
- Add a validated continuous visible logical range with pan and logical-anchor zoom transitions.
- Add a reversible, renderer-neutral horizontal scale transform with fractional logical coordinates.
- Add renderer-neutral crosshair positions and exact per-series data resolution, preserving whitespace versus missing observations.

- Added validated UTC timestamps with nanosecond precision and Jiff-backed Gregorian date handling.
- Added IANA timezone-aware timestamp formatting and timezone-qualified parsing behind Candela-owned wrappers.
- Added shared sorted time-domain union with deduplicated coordinates and logical-index lookup.
- Added bidirectional per-series index maps with explicit missing-coordinate handling.
- Documented dependency-selection policy and shared time-domain contracts.

The project has not published a released version yet.
