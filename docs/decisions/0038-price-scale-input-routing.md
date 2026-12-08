# ADR-0038: Renderer-independent price-scale input routing

- Status: Accepted
- Date: 2026-12-08

## Context

The price-scale core now supports automatic/manual range ownership, vertical scroll and scale gestures, cancellation, and anchored wheel zoom. Frontends still need a stable contract to map platform input into those operations. Putting GPUI or operating-system event types in the chart crate would couple reusable chart behavior to one desktop toolkit. Conversely, leaving every frontend to independently coordinate pointer identity, gesture lifecycle, and wheel routing risks inconsistent behavior.

The core cannot calculate the price-axis hit region because that depends on pane layout and frontend geometry.

## Decision

Add PriceScaleInputEvent, PriceScaleInputTarget, PriceScaleInputOutcome, and PriceScaleInputRouter as renderer-independent scale APIs.

- The frontend supplies hit-test results: Outside, Body, or Axis.
- Pointer-down on Body begins vertical scrolling; pointer-down on Axis begins vertical scaling.
- Wheel zoom is routed only for Axis.
- A single stable pointer identifier owns a gesture until matching pointer-up/cancel. Other pointers are ignored.
- Pointer cancellation preserves the latest range already applied by PriceScaleState.
- External state cancellation is detected on the next matching pointer move, which releases stale router capture. The router also exposes explicit cancellation for lifecycle events.
- Routing returns a consumed flag and an optional changed range; errors from the existing state APIs propagate unchanged.
- Wheel deltas must already be normalized to logical pixels by the frontend.
- The frontend remains responsible for hit testing, platform pointer capture, range application, geometry rebuild, invalidation, and rendering.

The router is part of candela-chart because it coordinates domain-level gesture lifecycle without introducing platform dependencies. The eventual GPUI adapter belongs in candela.

## Consequences

Positive:
- Pointer and wheel routing behavior is deterministic and testable without a windowing system.
- Multiple frontends can share one interaction contract.
- Pointer identity and gesture lifecycle are centralized.
- Hit testing and rendering remain in the layer that owns layout and frame scheduling.

Trade-offs:
- Each frontend must provide correct hit-test targets and normalized wheel deltas.
- Callers must rebuild immutable scale geometry after applying a returned range before the next coordinate-dependent event.
- This router covers mouse/pointer vertical price-scale interactions only; touch gestures, keyboard input, horizontal time-scale routing, and GPUI integration remain separate work.

## Alternatives considered

1. Pass raw GPUI or OS events into candela-chart: rejected because it introduces a platform dependency into the reusable core.
2. Perform hit testing inside the router: rejected because the core does not own pane layout or axis bounds.
3. Let each frontend coordinate pointer identity and gesture lifecycle: rejected because it duplicates behavior and increases integration risk.
4. Make the router schedule rendering: rejected because invalidation and frame scheduling belong to the host application.
