# Renderer-neutral pane layout

candela_chart::layout::ChartLayout computes chart-local logical-pixel rectangles for a chart surface containing vertically stacked panes.

## Inputs

- Chart width and height, both finite and greater than zero.
- A non-empty list of PaneSpec values.
- PaneId, a stable caller-provided identifier unique within the layout.
- A positive finite pane allocation weight.
- A finite non-negative minimum pane height.
- LayoutOptions containing the reserved right price-axis width, bottom time-axis height, and vertical gap between panes. All are finite and non-negative. The price-axis width must be smaller than chart width; the time-axis height cannot exceed chart height.

## Allocation

The layout first reserves the bottom time-axis height and all inter-pane gaps. The remaining height is the pane allocation budget.

Each pane receives its minimum height. Remaining space is distributed proportionally to pane weights. The final pane receives the floating-point remainder so the pane stack ends exactly at the time-axis boundary. A request whose minimum heights exceed the available space returns PaneMinimumsExceedAvailableHeight.

## Output geometry

Each PaneLayout exposes:
- bounds: full-width pane rectangle, including the price-axis strip.
- plot: plot rectangle excluding the right price axis.
- price_axis: right-side price-axis rectangle.

ChartLayout also exposes:
- bounds: complete chart rectangle.
- time_axis: shared bottom axis, aligned to the plot width.
- price_axis_corner: the bottom-right corner where the time axis and price axis meet.
- panes: pane layouts in the same order as the input specifications.

Every output rectangle is expressed in chart-local logical pixels. The renderer is responsible for mapping it to its own coordinate system and applying device scale factors.

## Scope boundaries

This contract does not measure text, generate ticks or grid lines, render scene commands, manage pane resizing, or depend on GPUI. It does not yet model left-side axes, multiple price axes, or independently sized time axes.

## Determinism

Given the same dimensions, options, and ordered pane specifications, layout output is deterministic. Pane order is preserved. Minimum heights and gaps are never redistributed. Duplicate IDs, invalid dimensions, and infeasible minimum heights are rejected with typed errors.
