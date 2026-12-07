# Visible logical range

## Scope

This specification defines a renderer-neutral, continuous horizontal viewport interval and its pure pan/zoom transitions. It does not own pixel geometry, loaded-data bounds, scroll limits, gesture state, animation, or rendering.

## Coordinate contract

- Both endpoints are finite LogicalCoordinate values.
- from must be strictly less than to; the range therefore has a finite positive span.
- Fractional endpoints are valid and represent partial visibility of bar slots.
- The range is not restricted to loaded data. Negative values and positions beyond the latest observation are valid.
- LogicalIndex remains a discrete data-domain index and is not reused as a viewport boundary.

This deliberately requires a non-empty interval. Lightweight Charts' public setVisibleLogicalRange assertion permits from == to, but its internal visible-range behavior subsequently applies spacing and minimum-visible-bars constraints. Candela's range value represents an already meaningful viewport interval, so zero-width ranges are rejected at construction.

## Pan

pan_by(delta) translates both endpoints by the same finite logical delta:

from' = from + delta

to' = to + delta

The span is preserved. Positive delta moves the visible window toward newer logical indices; negative delta moves it toward older indices. No data-bound clamping is performed here.

## Anchored zoom

zoom_about(anchor, range_factor) scales both endpoints around a fixed logical anchor:

from' = anchor + (from - anchor) * range_factor

to' = anchor + (to - anchor) * range_factor

The anchor is invariant under the operation (within floating-point precision). A factor in (0, 1) zooms in; a factor greater than 1 zooms out. A finite factor greater than zero is required.

This is the range-space equivalent of preserving the logical position beneath a cursor while changing bar spacing. Lightweight Charts v5.3.0's TimeScale.zoom samples the floating logical index at the zoom coordinate, changes bar spacing, then adjusts the right offset to return that index to the same coordinate when rightBarStaysOnScroll is disabled. Candela keeps this operation independent of gesture configuration and bar-spacing limits.

## Validation and boundaries

All operations return ViewportError when inputs or computed endpoints are invalid, non-finite, collapsed, or reversed. There is no implicit clipping, minimum/maximum zoom, fixed-edge behavior, or automatic correction.

Those policies require chart data, plot dimensions, and explicit scale options; they belong in a later viewport controller rather than this pure range type.

## References

- Lightweight Charts v5.3.0 pinned source: [time-scale.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts), particularly zoom, scrollTo, setLogicalRange, fitContent, _updateVisibleRange, and _correctOffset.
- Lightweight Charts v5.3.0 API: [time-scale-api.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/api/time-scale-api.ts).
- Lightweight Charts documentation: [Time scale](https://tradingview.github.io/lightweight-charts/docs/5.3/time-scale).
