# ADR-0039: Typed renderer-neutral pane layout

- Status: Accepted
- Date: 2026-12-14

## Context

The chart core has explicit horizontal and vertical scale contracts and a renderer-neutral scene command buffer, but no shared contract for partitioning a chart surface into panes, plot regions, and axes. The desktop frontend must not independently invent this geometry, and the chart crate must remain independent of GPUI.

The dependency policy already identifies Euclid as the candidate for typed 2D geometry. Its typed points, sizes, and rectangles help prevent accidental mixing of coordinate spaces without requiring a general layout engine.

## Decision

1. Add Euclid 0.22.14 as the internal 2D geometry implementation for chart layout. Keep Euclid types private; expose Candela-owned value types so the dependency can be replaced without changing the public API.
2. Add a renderer-neutral layout module that computes chart bounds, vertically stacked pane bounds, each pane's plot and right price-axis rectangles, the shared bottom time-axis rectangle, and the price-axis/time-axis corner.
3. Allocate available pane height after reserving the time axis and inter-pane gaps. Preserve each pane's minimum height, then distribute remaining height by positive pane weights.
4. Require stable unique pane identifiers and finite, valid dimensions. Return typed errors for invalid requests rather than silently clamping or producing invalid geometry.
5. Express all rectangles in chart-local logical pixels. Renderers remain responsible for mapping chart-local geometry to window, display, or backend coordinates.
6. Do not add text measurement, axis tick generation, grid generation, pane resizing interactions, left axes, multiple right axes, or rendering integration in this slice.

## Alternatives considered

- Handwritten generic geometry: rejected because Euclid already provides mature typed points, sizes, and rectangles.
- Expose Euclid types publicly: rejected to preserve a Candela-owned API boundary.
- Adopt a full UI layout engine: rejected because this is deterministic chart geometry, not general widget layout.
- Add Kurbo: deferred until paths, curves, drawing tools, or annotations need its specialized geometry.

## Consequences

- Chart pane geometry has one deterministic implementation shared by all renderers.
- The frontend can consume stable rectangles without owning layout policy.
- Euclid is isolated behind LayoutRect and the layout module.
- Future pane resize and axis policies can build on a tested geometric contract.
