# Horizontal viewport scroll bounds

## Scope

HorizontalViewport applies data-derived right-offset bounds after construction and after every state transition. This prevents panning or programmatic range changes from moving all loaded bars outside the plot.

The default policy matches v5.3.0 when fixLeftEdge and fixRightEdge are both false. Configurable fixed-edge modes are described in the [fixed-edge specification](horizontal-viewport-edge-constraints.md).

## Inputs

The shared logical time domain is dense and zero-based:
- base_index is the latest shared logical index
- point_count = base_index + 1
- visible_bar_slots = plot_width / bar_spacing

The minimum visible-bar requirement is two, reduced when the data domain or current visible slot count is smaller.

min_visible_bars = min(2, point_count, visible_bar_slots)

## Bounds

With the first logical index fixed at zero and both fixed-edge options disabled, the v5.3.0 formulas reduce to:

min_right_offset = -base_index - 1 + min_visible_bars

max_right_offset = visible_bar_slots - min_visible_bars

HorizontalScrollBounds exposes these inclusive limits. right_offset is clamped to the interval after viewport construction, visible-range replacement, fit-content, pan, anchored zoom, and resize.

## Behavior

- Positive pan deltas move toward newer logical indices; negative deltas move toward older indices.
- At either limit, further panning in that direction leaves the right offset unchanged.
- One-point domains require one visible bar rather than two.
- If fewer than two bar slots fit because of zoom, the visible-bar requirement is reduced to the current slot count.
- Programmatic ranges and fit-content requests may be adjusted by the same correction. Call visible_range to inspect the actual result.
- Anchored zoom preserves the logical coordinate under the cursor unless the new offset is corrected by a scroll bound.

## Explicitly deferred

An empty-data viewport and gesture/animation compensation remain deferred. Pixel-based right-offset modes are described in [their specification](horizontal-viewport-right-offset.md).

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, methods _correctOffset, _minRightOffset, _maxRightOffset, and _minVisibleBarsCount.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
