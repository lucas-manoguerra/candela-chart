# ADR-0013: Data-derived horizontal scroll bounds

- Status: Accepted
- Date: 2026-12-07

## Context

An unconstrained right offset permits panning until all loaded observations are outside the plot. Lightweight Charts v5.3.0 corrects the offset using the current data count, visible bar-slot count, a minimum-visible-bars requirement, and fixed-edge options.

Candela's shared logical time domain is dense and zero-based, so the latest LogicalIndex determines the current data point count.

## Decision

Introduce HorizontalScrollBounds and derive the default unfixed-edge bounds from:
- point_count = base_index + 1
- visible_bar_slots = plot_width / bar_spacing
- min_visible_bars = min(2, point_count, visible_bar_slots)
- min_right_offset = -base_index - 1 + min_visible_bars
- max_right_offset = visible_bar_slots - min_visible_bars

Correct right_offset after construction, range replacement, fit-content, pan, zoom, and resize. Expose the computed limits through HorizontalViewport.scroll_bounds.

Keep fixLeftEdge/fixRightEdge modes, pixel offsets, and empty-data handling out of this increment.

## Consequences

- Panning cannot move all available observations outside the plot.
- One-point and narrow-view cases reduce the minimum-visible-bars requirement correctly.
- Range-setting, fit-content, and anchored zoom may be adjusted when a scroll bound is reached.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
