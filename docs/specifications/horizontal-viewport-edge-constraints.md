# Horizontal viewport fixed-edge constraints

## Scope

HorizontalEdgeConstraints controls whether the viewport may scroll beyond the first or latest shared logical data point. Both flags default to false, matching the default v5.3.0 behavior.

The constraints are updated transactionally through HorizontalViewport.set_edge_constraints. Applying them may adjust bar spacing, right offset, or both.

## Fixed-left behavior

When fix_left_edge is enabled, the minimum right offset uses the complete visible slot count:

min_right_offset = -base_index - 1 + visible_bar_slots

This prevents the visible interval from moving entirely before the first shared logical index. When disabled, the default minimum-visible-bars formula is used.

## Fixed-right behavior

When fix_right_edge is enabled:

max_right_offset = 0

This prevents future blank space from being introduced beyond the latest data point. When disabled, the default maximum right offset preserves the minimum-visible-bars policy.

## Both edges fixed

When both flags are enabled, the minimum spacing is derived from the data count:

min_bar_spacing = plot_width / point_count

This allows the complete domain to fit when the maximum spacing option permits it. The right-offset bounds normally collapse to zero.

For a one-point domain, Candela uses half the plot width as the effective minimum spacing so the visible logical interval remains non-empty. This is consistent with the default maximum spacing and preserves the library's positive-range invariant.

If configured spacing limits make the raw edge bounds contradictory, the effective bounds collapse to the upper limit. This matches the upstream correction order, which applies the minimum offset and then the maximum offset.

## API and state transitions

- HorizontalEdgeConstraints::new(fix_left_edge, fix_right_edge) creates the policy.
- HorizontalViewport::set_edge_constraints applies it atomically.
- HorizontalViewport::edge_constraints returns the active policy.
- HorizontalViewport::scroll_bounds returns the effective limits after applying edge policies.
- Construction, fit-content, range replacement, pan, zoom, and resize continue to correct the offset using the active policy.

Anchored zoom preserves the cursor's logical coordinate unless a fixed-edge or data-derived offset bound takes precedence.

## Explicitly deferred

Empty-data viewport handling, data-append compensation, animations, and kinetic scrolling remain separate work. Pixel-based margins are described in [their specification](horizontal-viewport-right-offset.md).

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, methods _minBarSpacing, _minRightOffset, _maxRightOffset, _correctOffset, _doFixLeftEdge, and _doFixRightEdge.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
