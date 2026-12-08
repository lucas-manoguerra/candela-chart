# ADR-0037: Anchored vertical price-scale wheel zoom

- Status: Accepted
- Date: 2026-12-08

## Context

The library already exposes immutable price-scale geometry, explicit manual pointer gestures, and `PriceScaleState` for automatic/manual range ownership. Vertical wheel zoom is the next interaction primitive, but platform event types and routing must remain outside the chart-domain crate.

## Decision

Add `PriceScaleInteraction::zoom_by_wheel` and `PriceScaleState::zoom_by_wheel` using a normalized logical-pixel delta and a plot-local price coordinate.

- Positive wheel delta zooms out; negative delta zooms in.
- Use an exponential response with sensitivity `0.002` and clamp one event's factor to `[0.1, 10.0]`.
- Convert the cursor coordinate to transformed logical price space and scale both endpoints around that anchor, preserving the logical value under the cursor.
- Support normal and logarithmic modes; retain the existing restriction for percentage and indexed-to-100 manual scaling.
- Ignore zero deltas, stale geometry, and wheel events during active pointer gestures. Reject non-finite deltas explicitly.
- On a successful state update, disable autoscale and retain the new manual range.
- Keep wheel event routing, platform delta-mode normalization, price-axis hit testing, scheduling, and rendering in the frontend adapter.

## Consequences

Positive:
- The operation is deterministic and independent of GPUI or OS event types.
- Cursor anchoring works in transformed logical space, including inverted scales and logarithmic scales.
- Trackpad input is smooth while extreme events remain bounded.
- Wheel input cannot race with an active pointer gesture or overwrite a newer range through stale geometry.

Trade-offs:
- Frontends must normalize line/page deltas to logical pixels and route only events intended for the price scale.
- The caller must apply the returned range and rebuild `PriceScale` before the next event.
- Sensitivity is initially a library constant; exposing user configuration should follow interaction-level UX evaluation rather than premature API expansion.

## Alternatives considered

1. Pass raw platform wheel events into the chart library: rejected because it couples core behavior to frontend event systems.
2. Apply a linear factor directly from delta: rejected because exponential response provides symmetric multiplicative zoom behavior and handles small trackpad deltas smoothly.
3. Zoom around the range center: rejected because it causes the value under the cursor to drift.
4. Allow wheel zoom during pointer gestures: rejected because two independent interaction streams would compete for range ownership.
