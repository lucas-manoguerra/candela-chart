# Horizontal viewport state

## Scope

HorizontalViewport is the mutable, renderer-neutral state for the horizontal plot scale. It owns an immutable HorizontalScaleTransform snapshot and exposes validated transitions for visible-range replacement, panning, anchored zoom, and plot resizing.

The implementation is independent of GPUI, rendering backends, pointer-event lifecycles, and loaded-data mutation. Empty-domain ownership and operation semantics are defined in the [empty-domain specification](horizontal-viewport-empty-domain.md).

## State and visible-range derivation

The state contains:
- plot width in local pixels
- bar spacing in pixels between adjacent bar centers
- right offset in bar-width units
- latest shared LogicalIndex (base index)

The v5.3.0 visible logical range is derived as:

to = base_index + right_offset

from = to - plot_width / bar_spacing + 1

The plus-one term is intentional: the upstream range count is right - left + 1. Thus a range whose endpoint difference is 99 occupies 100 bar slots.

A viewport must expose more than one bar slot so its visible logical range has a strictly positive span.

## Replacing the visible range

set_visible_range derives the spacing and offset from a requested interval:

bar_slots = range.to - range.from + 1

bar_spacing = plot_width / bar_slots

right_offset = range.to - base_index

The transition is transactional: invalid derived geometry leaves the previous viewport unchanged.

## Pan

pan_by(delta) translates the visible interval by a logical delta and preserves bar spacing. Positive deltas move the window toward newer logical indices. The viewport applies data-derived scroll bounds after this translation; the pure VisibleLogicalRange operation itself remains unclamped. See the [scroll-bounds specification](horizontal-viewport-scroll-bounds.md).

## Anchored zoom

zoom_about(screen_anchor, bar_spacing_factor) changes bar spacing while preserving the logical coordinate under the supplied plot pixel.

- A factor greater than 1 increases bar spacing and zooms in.
- A factor between 0 and 1 decreases bar spacing and zooms out.
- The anchor is not clamped to plot bounds.

The anchor logical coordinate is sampled before changing spacing. The right offset is then recalculated so the same logical coordinate maps to the same screen coordinate after zoom. This follows the TimeScale.zoom strategy in the pinned v5.3.0 source. If the resulting offset crosses a data-derived or fixed-edge scroll bound, the bound correction takes precedence and may shift the anchor.

This screen-space operation is distinct from VisibleLogicalRange.zoom_about, which scales a mathematical interval around a logical anchor without owning pixel geometry.

## Resize

resize(new_width, lock_visible_range) keeps the requested bar spacing and right offset when the lock is false, subject to the new width-derived maximum spacing. The visible logical span changes with plot width. The right offset is corrected to the active data-derived and fixed-edge scroll bounds after resize. In pixel mode, resize does not reapply the configured pixel margin.

When the lock is true, bar spacing scales by new_width / old_width, preserving the visible logical range when the result remains within configured spacing limits. If a limit clamps the requested spacing, the actual range changes accordingly. Active fixed-edge constraints also correct the resulting offset.

See the [spacing constraints and fit-content specification](horizontal-viewport-constraints.md) for default and custom limits.

## Explicitly deferred

The viewport now implements fit-content, configurable spacing limits, data-derived scroll bounds, fixed-left/right-edge constraints, bar/pixel right-offset modes, the right-bar-stays-on-scroll zoom policy, and data-domain append compensation. SharedTimeDomain/TimeScale empty-domain mapping is implemented; viewport retention and frontend gesture gating across empty/populated transitions are defined in the [empty-domain specification](horizontal-viewport-empty-domain.md). Running animation compensation and kinetic scrolling remain separate work. Active scroll/scale transition snapshot compensation is defined in the [data-update specification](horizontal-viewport-data-updates.md); pointer lifecycle and event routing remain caller responsibilities.

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, methods _updateVisibleRange, setVisibleRange, zoom, and setWidth.
- Lightweight Charts v5.3.0 API: time-scale-api.ts at the same pinned commit.
- Upstream range count: range-impl.ts at the same pinned commit.
