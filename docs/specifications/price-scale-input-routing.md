# Price scale input routing

## Purpose

Provide a deterministic, renderer-independent router that translates normalized pointer and wheel events into the existing PriceScaleState interaction contract. The router owns pointer capture identity and gesture kind; it does not own layout, platform events, or rendering.

## Hit-test contract

The frontend supplies PriceScaleInputTarget with pointer-down and wheel events:

- Outside: the event is not part of the price-scale interaction region.
- Body: pointer-down begins vertical scrolling.
- Axis: pointer-down begins vertical scaling; wheel input performs anchored vertical zoom.

This is an explicit hit-test result, not a geometry calculation. The chart core does not know the pane layout or axis bounds and must not infer them from price-scale coordinates.

## Event contract

PriceScaleInputEvent represents pointer down/move/up/cancel and wheel input. Pointer events carry a stable pointer_id; only the pointer that successfully began a gesture may update or release it. A second pointer cannot replace an active capture.

- Pointer down on the body begins a scroll gesture.
- Pointer down on the axis begins a scale gesture.
- Pointer move updates the captured gesture using the current PriceScale geometry.
- Pointer up ends the matching gesture.
- Pointer cancel cancels the matching gesture while preserving the last applied manual range.
- Wheel input is routed only when the hit-test target is Axis.
- Events outside the hit region and events from unrelated pointers are ignored.
- If the state is externally reset or its gesture is otherwise cancelled, the router drops stale local capture on the next matching move.
- The router also exposes an explicit cancel method for lifecycle events such as focus loss or destruction.

## Outcome and caller responsibilities

PriceScaleInputOutcome reports whether the event was consumed and optionally exposes a changed range. The state already retains the manual range; the caller must apply/rebuild immutable PriceScale geometry before the next coordinate-dependent event and schedule rendering when appropriate.

The frontend remains responsible for:

- Computing the price-axis/body hit-test target.
- Normalizing line- and page-based wheel deltas to logical pixels.
- Mapping platform pointer identifiers and capture/lost-capture notifications.
- Applying the returned range to the rendered model, rebuilding geometry, and scheduling invalidation/rendering.

The router does not depend on GPUI, windowing systems, DOM events, or platform-specific types. It does not perform hit testing, capture OS pointers, schedule frames, or render.

## Error and allocation behavior

Wheel errors from PriceScaleState are propagated unchanged, including non-finite delta rejection. Events not routed to the axis are ignored before validating wheel delta. The router stores only one small pointer-capture record and performs no heap allocation during routing.

## Tests

tests/price_scale_input_router.rs covers body scrolling, axis scaling, pointer capture identity, multi-pointer rejection, hit-test filtering, wheel routing, cancellation, stale capture cleanup, and non-finite wheel input.
