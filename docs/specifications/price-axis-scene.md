# Price-axis scene generation

## Purpose

PriceAxisSceneBuilder converts renderer-neutral price ticks and collision-laid-out
labels into RenderScene primitives for one pane's right-side price axis.

## Inputs

- A PaneLayout identifying the pane and its price-axis rectangle.
- Ordered PriceTickMark values in transformed logical-value order.
- PriceAxisLabel values produced by PriceAxisLabelLayout.
- One formatted string and one measured width per label, in the same order.
- PriceAxisSceneStyle with baseline/tick strokes, text color, font size, tick
  length, and label right padding.
- A caller-selected painter layer.

The frontend remains responsible for raw-price formatting and font metrics. The caller bundles the pane geometry, ticks, labels, formatted strings, and measured widths in PriceAxisSceneInput.
Measured widths are used to right-align text against the axis's right padding;
labels wider than the available content area are rejected. PriceAxisLabelLayout
receives actual label heights and preserves each source
coordinate while assigning a collision-adjusted render coordinate.

## Behavior

- Draw one vertical baseline at the left edge of the price-axis rectangle.
- Draw horizontal tick marks extending into the axis.
- Draw labels at the collision-adjusted vertical coordinate, centered by their
  measured height and right-aligned using their measured width.
- Require every label's source coordinate to match a supplied tick.
- Translate plot-local vertical coordinates into chart-local scene coordinates.
- Clip tick marks and labels whose source coordinates fall outside the axis.
- Build all primitives in a temporary scene before appending, so invalid input
  does not partially mutate the destination scene.

## Fixed markers

The input labels are the visible, non-fixed labels managed by
PriceAxisLabelLayout. Fixed current-price markers, last-value labels, and
other overlays have independent priority and collision policies. They must
not be folded into this builder's regular tick-label layout.

## Non-goals

Price formatting, font measurement/shaping, fixed price markers, grid lines,
additional axes, GPUI integration, clipping paths, and rasterization.
