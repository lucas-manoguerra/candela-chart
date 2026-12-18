# ADR-0066: Per-scale visible-series autoscaling integration

- Status: Accepted
- Date: 2026-12-18

## Context

ADR-0065 introduced chart-owned price scales and series assignments. Each scale owns an independent `PriceScaleState`, but the chart model did not yet connect those assignments to visible data sources. The engine already provides `PriceScaleAutoRangeCoordinator`, `SeriesPriceScaleSource`, `SeriesIndexMap`, and the shared `TimeScale` contract.

## Decision

The chart model coordinates one autoscale pass per registered price scale:

- The renderer supplies a snapshot of currently visible series handles and a `TimeScale` describing the current viewport.
- The chart resolves each scale's assigned series and intersects that membership with the visible snapshot.
- Typed scalar, volume, and OHLC observations are adapted through the existing `SeriesPriceScaleSource` implementation and each series' current `SeriesIndexMap`.
- Each scale invokes its own `PriceScaleState::recalculate_auto_range`, preserving isolated manual ranges, retained automatic ranges, and gesture state.
- Scale mode and source pixel margins come from that scale's immutable `PriceScaleOptions`; numeric minimum movement and edge-mark padding are supplied by the chart integration.

## Invariants

1. A series contributes only to the scale to which it is currently assigned.
2. Invisible series are not queried by the coordinator.
3. Each scale retains its own automatic result when it has no visible contributors.
4. Manual scales skip source traversal and aggregation.
5. Index-map/domain validation remains in the existing source/coordinator pipeline.
6. No autoscale calculation is duplicated in the chart registry or renderer.

## Consequences

- Independent price axes can calculate distinct ranges even within one pane.
- Series movement and reassignment affect the next autoscale pass through registry membership.
- The renderer remains responsible for supplying current visibility and viewport state.
- The integration is renderer-neutral and does not construct price-scale geometry.
