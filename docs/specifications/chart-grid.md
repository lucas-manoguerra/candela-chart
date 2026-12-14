# Renderer-neutral chart grid

## Purpose

Generate plot-clipped grid lines from tick positions already selected by the
price and time scale subsystems. Grid generation does not choose tick intervals,
format labels, measure text, or render pixels.

## Inputs

- A computed `ChartLayout`.
- At most one `PaneGridTicks` per pane.
- Price tick marks whose coordinates are local to that pane's plot.
- Time tick coordinates in the plot's horizontal local pixel space.
- A validated scene stroke and caller-selected painter layer.

## Behavior

- Each price tick produces a horizontal line across that pane's plot.
- Each time tick produces a vertical line across that pane's plot.
- Coordinates on plot boundaries are included; coordinates outside are omitted.
- Lines never extend into price axes, time axes, pane gaps, or other panes.
- Pane tick sets are validated before the scene is mutated.
- The caller controls style and layer ordering.
- The operation appends to an existing scene and reports the number of lines.

## Non-goals

Tick generation, axis labels, grid styling policy, rasterization, clipping paths,
text shaping, GPUI integration, and renderer resource management remain outside
this contract.
