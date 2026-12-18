# Decision 0071: Independent chart-axis visibility in layout

- Status: Accepted
- Date: 2026-12-18

## Context

The chart layout reserves a right-side price-axis column and a bottom time-axis row. Renderers need to support hiding either axis without retaining unused blank space or implementing a second geometry calculation outside the layout engine.

## Decision

Extend `LayoutOptions` with independent price-axis and time-axis visibility flags. Both default to visible for backwards compatibility. When hidden, the corresponding reserved dimension is zero before pane geometry is computed.

## Consequences

- Hiding the price axis gives the plot the full chart width.
- Hiding the time axis gives panes the full chart height, less inter-pane gaps.
- The axis and corner rectangles remain available as zero-sized geometry, preserving a stable layout result shape.
- Renderers remain responsible for omitting axis labels and marks when the corresponding option is hidden.
