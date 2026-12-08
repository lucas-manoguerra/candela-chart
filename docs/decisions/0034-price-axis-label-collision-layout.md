# ADR-0034: Renderer-independent price-axis label collision layout

- Status: Accepted
- Date: 2026-12-08

## Context

The chart needs to position source labels on the vertical price axis without overlapping text. Lightweight Charts v5.3.0 performs this in `PriceAxisWidget` using source coordinates, renderer-measured label heights, a center anchor, upper/lower groups, and group shifts near viewport edges. Candela's chart crate must reproduce this behavior without taking a dependency on GPUI or a concrete text renderer.

## Decision

- Add `PriceAxisLabel` to hold an immutable source coordinate, normal/second-line pixel heights, and a separate render coordinate.
- Add `PriceAxisLabelLayout` as a reusable geometry solver. Callers provide only visible labels without fixed coordinates, their actual measured heights, the scale, and a center coordinate.
- Split labels around the center, sort indices rather than caller data, share the center-most upper label with the lower group, clamp labels near viewport edges, and recalculate overlaps outward from the center.
- When a displaced label would leave the viewport, shift its current group toward the center using the available space, following the upstream algorithm.
- Add `align_labels` to `PriceScaleOptions`, defaulting to `true` as in Lightweight Charts v5.3.0. Disabling it resets render coordinates to source coordinates.
- Preserve original coordinates for data mapping/hit testing. Only `render_coordinate` is adjusted.
- Keep font measurement, visibility selection, fixed-label filtering, text rendering, and horizontal collision handling outside the chart crate's layout algorithm.
- Reuse scratch vectors for indices and render positions; commit results transactionally only after all coordinates are finite.

## Consequences

- Axis label collision handling is testable without GPUI, canvas, or font libraries.
- Rendered positions can differ from source positions without corrupting data coordinates.
- Callers must supply correct pixel heights and filter invisible/fixed labels before layout.
- The solver follows the upstream vertical strategy but does not attempt to solve horizontal collisions or hide low-priority labels.

## References

- [Price-axis label layout specification](../specifications/price-axis-label-layout.md).
- [Lightweight Charts v5.3.0 price-axis widget](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/gui/price-axis-widget.ts).
- [Lightweight Charts v5.3.0 price-axis view contract](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/views/price-axis/iprice-axis-view.ts).
