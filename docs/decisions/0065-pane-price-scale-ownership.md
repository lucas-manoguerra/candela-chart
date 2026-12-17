# ADR-0065: Pane-scoped independent price-scale ownership

- Status: Accepted
- Date: 2026-12-17

## Context

The chart model now owns pane lifecycle and series placement, while price-scale primitives already provide independent immutable geometry, visible-source autoscaling, and manual interaction state. A chart needs more than one vertical scale per pane, including independent left/right axes and isolated manual/autoscale state. Keeping these concerns in renderer code would make ownership ambiguous and allow series moves to leave scale state behind.

## Decision

Introduce `PanePriceScaleRegistry` as a chart-scoped owner of price scales and series assignments.

- Each pane receives a default right-side scale.
- Additional left- or right-side scales may be attached to a pane.
- Every scale has a stable chart-local `PriceScaleId`, immutable `PriceScaleOptions`, and its own `PriceScaleState`.
- A series is assigned to exactly one scale in its owning pane.
- Moving a series between panes moves it to the destination pane's default scale as one operation; moving it to another scale within the same pane is explicit.
- A scale cannot be removed while it owns series, and a pane cannot lose its final scale.
- The chart model coordinates pane and scale registration/removal with series lifecycle.
- `PriceScale` remains an immutable coordinate mapper. The registry does not own rendering geometry, source adapters, time scales, or autoscale scheduling.

## Invariants

1. Series handles must belong to the registry's chart.
2. A series assignment references an existing pane and a scale owned by that pane.
3. Failed scale reassignment does not mutate the existing assignment.
4. Each scale owns independent manual range, autoscale retention, and gesture state.
5. Primary-pane removal cannot partially mutate scale ownership.

## Consequences

- Multiple independent price axes can coexist in one pane without sharing range or interaction state.
- Volume or indicator series can use a dedicated scale without contaminating the primary price range.
- Renderer integrations can resolve scale identity and state from the chart model while retaining control of layout and geometry.
- Per-scale visible-source aggregation can be connected in a subsequent increment using the existing `PriceScaleAutoRangeCoordinator`; the registry deliberately does not duplicate autoscale algorithms.
