# ADR-0049: Coordinated chart-body panning

- Status: Accepted
- Date: 2026-12-17

## Context

Horizontal time navigation and vertical price navigation are implemented by independent state objects. The existing price-scale router captures pointer identity for vertical gestures, while the horizontal viewport exposes a separate pan operation. A host that routes these axes independently can accidentally select one dominant axis or apply only one delta, preventing natural diagonal chart movement.

The reusable core must coordinate the gesture without depending on a renderer, windowing system, or frontend event type.

## Decision

Add `ChartPanInputRouter` as a renderer-independent coordinator for chart-body pointer gestures.

- The host performs hit testing and sends pointer events only when the chart body owns the gesture.
- One pointer identifier owns the gesture until its matching pointer-up or pointer-cancel.
- Pointer-down snapshots the horizontal viewport and starts a vertical scroll gesture in `PriceScaleState`.
- Each pointer move computes horizontal movement from total X displacement and the captured viewport, and vertical movement from the Y coordinate through the existing price-scale state.
- Both resulting snapshots are returned in one outcome. The host publishes the horizontal viewport and price range together, then rebuilds price-scale geometry before routing the next move.
- A geometry change, external state cancellation, pointer cancellation, lost capture, or host lifecycle cancellation releases ownership safely.
- Horizontal viewport calculations are prepared before mutating price-scale state, avoiding a partial vertical update if horizontal pan fails.

## Consequences

Positive:
- Horizontal and vertical movement are coordinated by one pointer capture.
- Diagonal movement is preserved without axis-dominance heuristics.
- Existing viewport and price-scale math remains the single source of truth.
- Pointer identity, cancellation, and geometry invalidation are deterministic and testable without a frontend.

Trade-offs:
- The host must publish both returned snapshots and rebuild price-scale geometry between pointer moves.
- Hit testing, platform pointer capture, event normalization, rendering, and frame scheduling remain host responsibilities.
- Geometry changes cancel the gesture rather than attempting to reinterpret its original pointer origin.

## Alternatives considered

1. Route X and Y independently in the frontend: rejected because it duplicates pointer lifecycle and permits inconsistent axis arbitration.
2. Add a platform-specific chart event to the core: rejected because the core must remain renderer-independent.
3. Select the dominant pointer axis: rejected because it prevents diagonal panning.
4. Mutate both states directly inside the router: rejected because immutable viewport snapshots keep publication and rendering ownership with the host.

