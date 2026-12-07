# ADR-0010: Continuous visible logical range

- Status: Accepted
- Date: 2026-12-07

## Context

The horizontal scale transform introduced continuous logical coordinates, but the chart still needs an explicit representation for the portion of that logical axis currently visible. Reusing integer LogicalIndex would incorrectly imply that viewport edges always align with data points.

Lightweight Charts v5.3.0 exposes fractional logical range endpoints. Its zoom operation preserves the logical position beneath the zoom coordinate by changing bar spacing and correcting the right offset. Its scroll operation translates the right offset according to pointer displacement and bar spacing.

## Decision

Introduce VisibleLogicalRange as a small, renderer-neutral value type with finite, strictly increasing LogicalCoordinate endpoints.

Provide two pure transitions:
- pan_by(delta) translates both endpoints by a finite logical delta without changing the span.
- zoom_about(anchor, range_factor) scales the interval around a fixed logical anchor. Factors in (0, 1) zoom in; factors greater than 1 zoom out.

Do not clamp to loaded data or add bar-spacing, plot-size, fixed-edge, or gesture policies to this type. Those require a stateful viewport controller and explicit configuration. Return typed ViewportError values for invalid inputs and arithmetic results.

## Consequences

- Viewport edges remain fractional and independent of discrete data indices.
- Pan and cursor-anchored zoom can be tested without GPUI, rendering, or input events.
- The range is allowed outside loaded data bounds.
- The API is intentionally a pure mathematical primitive, not yet a complete viewport implementation.
- Fit-content, resize behavior, bar-spacing limits, right-offset modes, edge constraints, and scroll gesture lifecycle remain separate work.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 src/model/time-scale.ts (zoom, scrollTo, setLogicalRange, fitContent, _correctOffset).
- Lightweight Charts v5.3.0 src/api/time-scale-api.ts.
- [Visible logical range specification](../specifications/visible-logical-range.md).
