# Fixed time-axis marker scene generation

## Purpose

`TimeAxisMarkerSceneBuilder` converts fixed time markers into renderer-neutral
scene primitives for a shared time axis. A marker can draw a vertical line in
each pane's plot and a fixed label in the shared time axis.

## Inputs

- A `ChartLayout` containing pane plot rectangles and the shared time-axis rectangle.
- `TimeAxisMarker` values with a plot-local `ScreenCoordinate`, formatted text,
  measured text width, measured label height, and per-marker style.
- A caller-selected painter layer.

The caller owns time formatting, text measurement, marker priority, and input
ordering. The coordinate is already resolved into plot pixels; this builder
does not perform scale conversion.

## Behavior

- Draw an optional vertical line at the exact source coordinate in each pane's
  plot rectangle. Pane gaps and price axes are not painted into.
- Draw an optional filled label background and formatted text in the shared
  time axis.
- Center the label around the source coordinate and clamp only its label box
  horizontally to keep it inside the axis. The line remains at the exact source
  coordinate.
- Omit markers whose source coordinate is outside the plot/time-axis horizontal
  range.
- Preserve source coordinates and input order, even when markers overlap.
- Append all primitives transactionally; invalid visible labels do not partially
  mutate the destination scene.

## Collision and layering policy

Fixed markers are not passed through time-axis tick-label density filtering or
collision resolution. If a marker overlaps a tick label or another marker, this
builder does not shift or suppress either one. The caller decides priority,
visibility, and painter layers.

## Non-goals

Time-domain conversion, calendar/time formatting, font measurement/shaping,
collision resolution, crosshair state/input handling, GPUI integration, theme
systems, clipping paths, and rasterization.
