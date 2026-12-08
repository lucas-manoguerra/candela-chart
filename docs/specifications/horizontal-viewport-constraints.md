# Horizontal viewport: fit content and bar spacing limits

## Scope

This increment extends HorizontalViewport with configurable bar-spacing constraints and a fit-content transition. It remains renderer-neutral and independent of GPUI and rendering.

## Bar-spacing constraints

BarSpacingConstraints defines:
- a finite, positive minimum spacing
- an optional finite, positive maximum spacing that must not be below the minimum

The default minimum is 0.5 pixels. When no explicit maximum is configured, the maximum is half the plot width. Construction and all transitions clamp requested spacing to the effective limits. If the plot is too narrow for the default limits, the operation fails without changing viewport state.

Spacing limits apply to initial state, visible-range replacement, anchored zoom, fit-content, and resize. When a requested range cannot be represented at the clamped spacing, callers can query visible_range to obtain the actual resulting interval.

## Fit content

fit_content(last_index, right_offset_bars) treats the shared time domain as zero-based and fits the interval from index zero through the last index plus the requested right margin.

The transition:
1. validates the last logical index and finite right margin
2. constructs the requested logical range
3. derives bar spacing using the range count convention (to - from + 1)
4. clamps spacing to the configured limits
5. updates the viewport base index and right offset transactionally

A single-point range is expanded to two bar slots before applying spacing limits, matching the effective v5.3.0 result after its default maximum spacing correction. A large data set may not fit completely if the minimum spacing limit prevents further zooming out.

The returned range is the actual visible range after spacing limits have been applied.

## Explicitly deferred

This increment adds spacing limits and fit-content only. Data-derived right-offset limits and the default minimum-visible-bars policy are defined in the [scroll-bounds specification](horizontal-viewport-scroll-bounds.md). Fixed-left/right-edge constraints are covered by the [edge-constraints specification](horizontal-viewport-edge-constraints.md). gesture snapshot/animation compensation and kinetic scrolling remain separate work. Pixel-based margins are specified in [horizontal viewport right-offset modes](horizontal-viewport-right-offset.md).

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, methods fitContent, setVisibleRange, _correctBarSpacing, _minBarSpacing, _maxBarSpacing, _correctOffset, _minRightOffset, and _maxRightOffset.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation and API source at the same release.
