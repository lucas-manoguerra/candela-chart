# Fixed price-axis marker scene generation

## Purpose

PriceAxisMarkerSceneBuilder converts fixed price markers into renderer-neutral
scene primitives for one pane. A marker can draw a horizontal price line across
the plot and a fixed label in the pane's price axis.

## Inputs

- A PaneLayout containing the plot and price-axis rectangles.
- PriceAxisMarker values with a source PriceCoordinate, formatted text, measured
  text width, measured label height, and per-marker style.
- A caller-selected painter layer.

The frontend owns price formatting, font measurement, marker priority, and the
order in which markers are supplied.

## Behavior

- Draw an optional horizontal line at the exact source coordinate.
- Draw a filled price-axis label background and its text.
- Right-align text using the measured width and configured horizontal padding.
- Omit markers whose source coordinates are outside the plot.
- Keep label backgrounds inside the axis by clamping only their vertical box at pane edges; the price line remains at the exact source coordinate.
- Preserve source coordinates and input order, even when markers overlap.
- Append all primitives transactionally; invalid visible labels do not partially
  mutate the destination scene.

## Collision and layering policy

Fixed markers are intentionally not passed through PriceAxisLabelLayout.
Their source positions must remain exact. If two markers overlap, this builder
does not shift or suppress either one. The caller decides priority, visibility,
and painter layers. A marker without a horizontal line can still render its
axis label.

## Non-goals

Price line domain models, automatic marker selection, collision resolution,
price formatting, font measurement/shaping, GPUI integration, clipping paths,
and rasterization.
