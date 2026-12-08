# ADR-0022: Mode-aware shared price-scale autoscaling

- Status: Accepted
- Date: 2026-12-07

## Context

Candela now has typed raw extrema aggregation, per-series price transforms, and a shared logical-to-pixel PriceScale. The remaining step is to combine multiple visible sources into one logical range while preserving each source's relative reference value and optional pixel margins.

The pinned Lightweight Charts v5.3.0 implementation:
- Skips invisible sources and sources without a first value.
- Requests each source's autoscale range over the visible bars.
- Transforms each source range according to the shared scale mode.
- Uses one logarithmic formula derived from the combined raw range.
- Uses each source's own first value for Percentage and IndexedTo100.
- Merges source-provided above/below margins by maximum and includes edge-mark padding.
- Expands a degenerate range using minMove and mode-dependent floating-point headroom.
- Recalculates the logarithmic formula after raw-range expansion.

## Decision

Introduce PriceScaleSourceRange, PriceScalePixelMargins, PriceScaleAutoRange, and PriceScaleAutoRangeResult.

PriceScaleAutoRange accepts a slice of already-visible source contributions, the shared PriceScaleMode, the formatter minMove, and edge-mark padding.

It merges raw ranges first, derives a shared logarithmic formula when needed, transforms each source with its own base value, merges logical bounds, aggregates pixel margins, expands a degenerate range, and returns a strict PriceScaleRange plus matching transform/scale-option factories.

PriceScaleOptions carries both proportional PriceScaleMargins and absolute source-provided PriceScalePixelMargins. PriceScale includes both in its internal height and swaps above/below placement when inverted.

No-source input returns None. Stateful previous-range retention and the initial default range remain the responsibility of the chart model.

## Consequences

- Multiple series share one autoscaled logical range without losing independent relative bases.
- Custom autoscale providers can contribute explicit raw bounds and margins.
- Single-point series produce a usable non-degenerate coordinate range.
- Pixel margins are distinct from proportional margins and are merged without summing every source's padding.
- The range calculator remains pure, O(s), allocation-free, and independent of GPUI.
- Visible-range resolution, source visibility filtering, custom data aggregation, tick generation, and formatter selection remain outside the component.

## References

- Lightweight Charts v5.3.0 pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- docs/specifications/price-scale-autoscaling.md.
- docs/research/lightweight-charts-v5.3-baseline.md.