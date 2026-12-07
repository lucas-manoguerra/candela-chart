# ADR-0011: Stateful horizontal viewport

- Status: Accepted
- Date: 2026-12-07

## Context

The continuous horizontal transform and visible logical range establish the geometry and interval contracts, but they do not own the mutable state required to coordinate bar spacing, right offset, plot width, and the latest shared logical index.

Lightweight Charts v5.3.0 derives its visible logical range from the plot width, bar spacing, base index, and right offset. Replacing a logical range recalculates spacing and offset. Zoom samples the logical coordinate under the cursor before changing spacing and adjusts the right offset to preserve that coordinate. Resize either preserves bar spacing or scales it proportionally when lockVisibleTimeRangeOnResize is enabled.

## Decision

Introduce HorizontalViewport as a renderer-neutral state value backed by HorizontalScaleTransform.

The viewport will:
- derive a fractional visible range using the pinned upstream formula
- replace a visible range by deriving bar spacing and right offset
- pan by changing the logical interval without changing spacing
- zoom around a ScreenCoordinate while preserving the logical coordinate under that pixel
- resize with optional preservation of the visible logical interval

Mutations are transactional: construct and validate a candidate transform and visible range before replacing the current state.

## Consequences

- The stateful viewport remains independent of GPUI, rendering, and pointer event handling.
- Screen-space anchored zoom is kept distinct from pure logical-range scaling.
- The current implementation deliberately omits data-bound clamps, fixed-edge correction, spacing limits, fit-content, pixel offsets, and animation.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 pinned API: src/api/time-scale-api.ts at the same commit.
