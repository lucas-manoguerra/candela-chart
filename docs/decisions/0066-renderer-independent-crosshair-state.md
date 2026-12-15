# ADR-0066: Renderer-independent crosshair state

- Status: Accepted
- Date: 2026-12-15

## Context

The chart engine already resolves exact per-series data for a discrete crosshair time anchor, but it does not expose a cohesive state contract for the active crosshair mode and its chart-domain location. Frontends need to share that behavior without introducing UI-framework dependencies into the reusable chart engine.

## Decision

Add `CrosshairMode`, `CrosshairLocation`, and `CrosshairState` to `candela-chart`'s interaction API.

The location keeps its horizontal exact logical/time anchor separate from its raw finite price. Pixel coordinates remain derived through the chart's time and price scales. The state owns only the selected mode and optional active location. Hidden mode clears and rejects active locations.

Magnet and MagnetOHLC are explicit policy values, but candidate discovery and tie-breaking remain responsibilities of a separate chart-model interaction layer. Crosshair rendering, platform event routing, and exact per-series data lookup remain separate components.

## Consequences

- Any frontend can drive crosshair state without depending on GPUI or desktop application code.
- The state cannot accidentally retain stale coordinates after hiding the crosshair.
- Horizontal data selection and vertical raw-price position remain independently represented.
- Magnet behavior and renderer-neutral crosshair scenes can evolve independently without making this state object a monolithic controller.
