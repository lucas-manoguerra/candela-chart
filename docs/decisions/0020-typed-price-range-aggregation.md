# ADR-0020: Typed price-value bounds and visible-range aggregation

- Status: Accepted
- Date: 2026-12-07

## Context

PriceScale now provides deterministic coordinate conversion, but a price axis still needs extrema from the data currently visible in one or more series. Scalar values and OHLC candles contribute different bounds, whitespace observations must not affect the range, and custom series need an opt-in way to expose their price contribution.

Adding price-specific requirements to ChartValue would force every custom chart value to implement semantics that may not apply to it.

## Decision

Introduce a separate PriceValue trait extending ChartValue. It exposes inclusive raw-price bounds and is implemented for FiniteValue and Ohlc.

Introduce PriceRangeBounds to represent inclusive finite extrema while allowing a degenerate single-point range. Keep PriceScaleRange strictly increasing because coordinate mapping requires a non-zero span.

Introduce PriceRangeAccumulator with:
- O(1) value and bounds inclusion.
- O(k) aggregation over a half-open visible observation slice.
- Whitespace skipping.
- Multi-series merging.
- Validation of custom price bounds.
- Transactional updates when an observation range or value is invalid.
- No observation cloning or temporary heap allocation.

Do not add methods to ChartValue. Custom values opt into price aggregation by implementing PriceValue.

## Consequences

- Scalar and OHLC series share one aggregation path without losing candle wicks.
- Whitespace points retain horizontal positions but do not affect vertical bounds.
- A single-point dataset remains represented exactly; a later autoscale policy must expand it using a configured minimum movement.
- Raw bounds remain separate from mode-specific transforms. Percentage and IndexedTo100 aggregation uses each source's PriceTransform before logical ranges from multiple sources are merged.
- Autoscale margins, custom source ranges, visible time-index resolution, and tick generation remain separate follow-up work.

## References

- Lightweight Charts v5.3 AutoscaleInfo documentation.
- Lightweight Charts v5.3 price-scale documentation.
- docs/specifications/price-range-aggregation.md.