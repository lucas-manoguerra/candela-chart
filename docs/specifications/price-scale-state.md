# Price scale state

## Purpose

`PriceScaleState` is the renderer-independent state boundary for one shared vertical price scale. It coordinates automatic visible-source range calculation with manual range changes and pointer gestures without coupling the scale domain to GPUI or a renderer.

## State ownership

- `PriceScaleAutoRangeCoordinator` owns the last successful automatic result and reusable source scratch storage.
- `PriceScaleInteraction` owns only the active pointer gesture snapshot.
- `PriceScaleState` owns the manual range override and whether automatic updates are enabled.
- The caller owns source lifetimes, the current `TimeScale`, the immutable `PriceScale` geometry supplied to gestures, and applying the returned range to a newly constructed scale/render pass.

The automatic result is intentionally retained while manual mode is active. This avoids losing the last automatic range and lets reset restore it immediately before the next autoscale pass.

## State transitions

| Event | AutoScale | Manual range | Gesture |
|---|---|---|---|
| New/default state | Enabled | None | Idle |
| Successful auto-range pass | Enabled | None | Idle |
| Explicit manual range | Disabled | Set | Cancelled |
| Accepted scroll/scale start | Disabled | Initialized from current scale | Active |
| Gesture update | Disabled | Replaced with calculated range | Active |
| Gesture end | Disabled | Preserved | Idle |
| Gesture cancel | Disabled | Preserved | Idle |
| Reset autoscale | Enabled | None | Cancelled |

Automatic recalculation returns `None` while manual mode is active and does not traverse sources. The last automatic result is not overwritten by manual interaction.

## Gesture contract

A gesture can start only when the supplied immutable `PriceScale` range matches the state's current range. Updates also require a scale rebuilt from the latest applied range; stale geometry is ignored. This ensures the controller never silently applies pointer movement against a stale render snapshot.

Scroll and scale calculations remain in `PriceScaleInteraction`, including the upstream v5.3.0 formulas and mode restrictions. The state layer applies successful results as manual overrides. It does not perform pointer capture, event routing, invalidation, rendering, or autoscale scheduling.

## Reset behavior

`reset_auto_scale` cancels active pointer interaction, removes the manual override, and enables automatic updates. It preserves the coordinator's previous automatic result. The caller should schedule `recalculate_auto_range` using the latest time scale and visible sources; when there are no contributions, the coordinator's existing retention policy applies.

## Error handling

Autoscale calculation errors are propagated unchanged. Gesture calculations return `PriceScaleError` for invalid numerical results. A missing active gesture, stale geometry, or unsupported mode produces no update rather than mutating state.

## Non-goals

This state object does not own series data, time-domain indexes, UI events, wheel gestures, animation, pointer capture, or renderer invalidation. Those responsibilities remain with the chart model and UI adapter.
