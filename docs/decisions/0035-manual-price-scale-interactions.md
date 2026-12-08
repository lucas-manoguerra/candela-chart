# ADR-0035: Renderer-independent manual price-scale interactions

- Status: Accepted
- Date: 2026-12-08

## Context

Candela already separates immutable price-coordinate mapping (`PriceScale`), logical price ranges (`PriceScaleRange`), and per-series transforms (`PriceTransform`). Manual vertical axis gestures require transient pointer state and repeatable range calculations, but that state must not be embedded in the immutable mapping object or coupled to GPUI.

Lightweight Charts v5.3.0 provides the behavioral reference for price-axis dragging: scroll shifts a snapshot range by logical units per pixel; scale adjusts the range around its center using a pointer-derived coefficient; percentage and indexed-to-100 modes reject manual scaling.

## Decision

- Introduce `PriceScaleInteraction` as a small stateful controller separate from `PriceScale`.
- Represent an active gesture with a private enum, ensuring scroll and scale snapshots are mutually exclusive.
- Capture the initial range and pointer coordinate at gesture start. Compute every frame from that snapshot.
- For scrolling, use the price scale's internal pixel height and reverse the delta for inverted scales. Require the caller to indicate whether autoscale is active.
- For scaling, use total scale height, the upstream 20% anchor padding, and a minimum scale coefficient of 0.1. Reject percentage and indexed-to-100 modes.
- Return validated immutable `PriceScaleRange` values. The chart model remains responsible for applying the range, disabling autoscale on manual scale, invalidation, and pointer lifecycle.
- Keep the controller independent of GPUI, input devices, rendering, and chart-model ownership.

## Consequences

- Vertical gestures can be unit-tested without a UI framework or renderer.
- The chart model retains ownership of autoscale policy and applying state transitions.
- Callers must rebuild or update the immutable `PriceScale` after applying a returned range.
- Gesture updates are deterministic relative to their start snapshot and allocate no per-frame buffers.

## References

- [Manual price-scale interaction specification](../specifications/price-scale-interactions.md).
- [Lightweight Charts v5.3.0 `price-scale.ts`](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts).
