# Chart-body pointer pan routing

## Purpose

Coordinate horizontal time navigation and vertical price navigation as one renderer-independent gesture. A chart-body drag must preserve both pointer-axis deltas, including diagonal movement, without making the frontend arbitrate a dominant axis.

## Ownership and hit testing

The host performs hit testing and routes a pointer-down to `ChartPanInputRouter` only when the chart body owns the gesture. Axis-gutter interactions continue to use `PriceScaleInputRouter`; the two routers must not compete for the same pointer-down.

The chart-body router captures exactly one stable pointer identifier. Additional pointers and events from unrelated identifiers are ignored until the owner releases or cancels the gesture.

## Event and publication contract

- Pointer-down snapshots the horizontal viewport and starts a vertical scroll gesture using the same pointer origin.
- Pointer-move calculates horizontal pan from total X displacement and the original viewport snapshot. Vertical scrolling is calculated by `PriceScaleState` from the Y coordinate and its captured origin.
- One `ChartPanInputOutcome` returns both immutable snapshots. The host publishes the horizontal viewport and vertical price range as one chart update, then rebuilds price-scale geometry before routing the next move.
- Pointer-up ends the gesture. Pointer-cancel, lost pointer capture, focus loss, or host teardown calls `cancel`.
- If the horizontal viewport or price-scale geometry changes during the gesture, the router cancels ownership instead of applying deltas against stale geometry.
- If preparing the horizontal update fails, the vertical state is not advanced. The error is returned to the host.

## Host responsibilities

The host remains responsible for pointer capture at the platform level, hit testing, pointer-coordinate normalization to plot-local logical pixels, applying both returned snapshots atomically, rebuilding scale geometry, rendering, and scheduling frames.

A host must route subsequent pointer moves using the newly published viewport and rebuilt price-scale geometry. It must not independently apply the horizontal and vertical updates in separate gesture handlers.

## Scope

This API is renderer-independent. It does not depend on DOM, GPUI, winit, operating-system pointer APIs, or a particular rendering backend. Wheel zoom and price-axis scaling remain responsibilities of the price-scale input router.

## Tests

`tests/chart_pan_input_router.rs` verifies diagonal movement, axis-isolated movement, pointer identity, capture release, geometry invalidation, cancellation, and error atomicity.
