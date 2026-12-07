# ADR-0008: Exact crosshair data resolution

- Status: Accepted
- Date: 2026-12-07

## Context

The shared time domain and per-series index maps provide the primitives needed to query data at a chart-wide horizontal coordinate. Crosshair behavior is easy to conflate with nearest-point selection, price snapping, pointer geometry, and rendering. The pinned Lightweight Charts v5.3.0 reference keeps these concerns separate: its event parameters expose time and logical index, per-series event data is looked up at the selected index, and price magnet behavior is implemented independently.

The Rust chart core also represents explicit whitespace observations. Losing that distinction during lookup would make later gap rendering and data inspection ambiguous.

## Decision

Introduce a renderer-neutral CrosshairPosition anchored to an existing LogicalIndex and its exact TimePoint. Resolve each series independently using its SeriesIndexMap and return a typed SeriesCrosshairData state:
- Value for an exact observation with a value.
- Whitespace for an explicit observation without a value.
- Missing when the series has no observation at that coordinate.

The resolver performs no nearest-point fallback or interpolation. It validates shared-domain length and verifies the mapped observation time. Stale-map and incompatible-domain conditions are typed errors.

## Consequences

- Crosshair data resolution is deterministic and independent of GPUI, pointer events, price scales, and rendering.
- Sparse series remain independent; one series' observation is never substituted for another's.
- Whitespace remains distinguishable from absence internally.
- The immutable index map must be rebuilt after data/domain changes.
- Snapshot publication consistency remains the responsibility of the future chart model.
- Price magnet modes, optional horizontal snapping, fractional viewport coordinates, pane behavior, and synchronization remain separate future contracts.

## References

- Lightweight Charts v5.3.0 src/gui/chart-widget.ts
- Lightweight Charts v5.3.0 src/model/chart-model.ts
- Lightweight Charts v5.3.0 src/model/crosshair.ts
- Lightweight Charts v5.3.0 src/model/magnet.ts
- Lightweight Charts v5.3.0 src/api/ichart-api.ts