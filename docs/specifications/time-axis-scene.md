# Time-axis scene generation

## Purpose

TimeAxisSceneBuilder converts renderer-neutral time ticks and laid-out labels
into RenderScene primitives inside the shared time-axis rectangle. It draws the
axis baseline, tick marks, and visible text labels. It does not draw plot grid
lines; GridBuilder owns those.

## Inputs

- A computed ChartLayout.
- Ordered TimeTickMark values in plot-local horizontal coordinates.
- Ordered TimeAxisLabel values produced by TimeAxisLabelLayout.
- One formatted string per label, in the same order.
- TimeAxisSceneStyle with baseline/tick strokes, text color, font size, tick
  length, and label top padding.
- A caller-selected painter layer.

The label width is measured by the frontend and used by TimeAxisLabelLayout.
The scene builder positions text at the resulting render coordinate minus half
the measured width. It does not measure or shape the text.

## Behavior

- Draw one baseline along the top edge of the shared time-axis rectangle.
- Draw tick marks for tick coordinates within the axis width.
- Draw text only for labels marked visible whose source tick is in range.
- Require each label to reference a supplied tick with the same logical index
  and source coordinate.
- Translate plot-local x coordinates into chart-local scene coordinates.
- Preserve the caller's painter layer.
- Build all primitives in a temporary scene before appending, so validation
  errors do not partially mutate the destination scene.

## Geometry

The axis rectangle shares its horizontal coordinate space with the plot area.
Tick marks extend down from the axis baseline. Text origins use the supplied
font size and top padding. The caller must choose a time-axis height large
enough for the tick length, label padding, and font size.

## Non-goals

Price-axis scene generation, grid lines, font measurement, text shaping,
baseline styling policy, clipping paths, GPUI integration, and rasterization.
