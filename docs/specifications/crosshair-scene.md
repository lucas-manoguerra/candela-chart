# Crosshair pane scene

`CrosshairSceneBuilder` turns validated plot-local coordinates into renderer-neutral line primitives. It does not own crosshair state, convert data values through scales, perform pointer hit testing, or generate axis labels.

## Coordinate contract

- The horizontal position is a `ScreenCoordinate` measured from the left edge of the pane plot.
- The vertical position is a `PriceCoordinate` measured from the top edge of the pane plot.
- The builder translates these local coordinates into chart-local scene coordinates using the pane plot rectangle.
- Coordinates on the plot boundary are visible. An out-of-range coordinate omits only its corresponding axis; the other axis may still be emitted.
- Lines end exactly at the plot rectangle edges and never extend into the price or time axes or another pane.

## Styling and scene composition

Vertical and horizontal strokes are independently optional. At least one must be enabled. Existing `Stroke` patterns are passed through unchanged. The caller selects the painter layer so crosshair lines can be composed above series and below any foreground labels.

Scene generation is transactional: all primitives are built in a temporary scene and appended only after successful validation. Scale conversion remains in the chart model/composition layer; frontend renderers consume only `RenderScene` primitives.
