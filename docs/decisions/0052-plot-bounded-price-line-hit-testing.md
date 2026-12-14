# 0052: Constrain price-line hit testing to the owning plot

## Status

Accepted.

## Context

The initial PriceLine::hit_test compares only plot-local vertical coordinates.
That is useful after a frontend has already established plot containment, but
it can report a hit when the pointer is over an adjacent axis or outside the
plot horizontally.

## Decision

Add PriceLine::hit_test_in_plot, which accepts the owning LayoutRect, the
plot-local line coordinate, and a chart-local pointer Point. It rejects
coordinates outside the plot rectangle, translates pointer y to plot-local
space, and applies the configured symmetric tolerance. The right and bottom
edges are exclusive.

Keep the vertical-only hit_test as a lower-level helper for callers that have
already performed plot containment.

## Consequences

- Pointer hits are scoped to the correct pane's plot.
- Adjacent price/time axes and neighboring panes cannot trigger a plot-line hit.
- PriceLine remains renderer- and platform-independent.
- No new dependency is introduced.
