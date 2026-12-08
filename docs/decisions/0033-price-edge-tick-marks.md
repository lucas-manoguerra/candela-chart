# ADR-0033: Optional price-axis edge tick marks

- Status: Accepted
- Date: 2026-12-08

## Context

The price tick builder generates regular marks inside the transformed logical range, but it cannot label the visible top and bottom boundaries. Lightweight Charts v5.3.0 exposes `ensureEdgeTickMarksVisible` and derives boundary marks from padded coordinates. Candela already supports absolute source pixel margins through `PriceScaleAutoRange` and `PriceScaleOptions`.

## Decision

- Add `PriceTickMarkOptions` with edge marks disabled by default and an explicit positive pixel padding to enable them.
- Preserve `PriceTickMarkBuilder::rebuild`; add `rebuild_with_options` for opt-in behavior.
- Add an inverse plot-coordinate-to-logical conversion on `PriceScale`, keeping it crate-private and sharing the same margin/inversion formula as price conversion.
- Generate top and bottom boundary marks by sampling an inset coordinate band, selecting a representable logical interval, and mapping the rounded logical value back to coordinates.
- Add edge marks only when both data-range ends are within one selected interval of the plot boundaries. Remove regular marks that would collide with the boundary marks, then insert or replace the two boundary marks in ascending logical order.
- Require padding to leave distinct top and bottom boundary regions. The caller must reserve matching scale pixel margins; autoscale callers can pass the same padding to `PriceScaleAutoRange::calculate`.
- Keep the algorithm independent of fonts and rendering. The caller supplies padding based on its label metrics.

## Consequences

- Axis boundaries can be labeled consistently for normal, inverted, and logarithmic scales.
- Existing callers retain byte-for-byte equivalent tick output unless they explicitly enable edge marks.
- Edge mark visibility remains a caller decision; the tick builder does not infer whether a scale is autoscaled.
- Text measurement, label collision avoidance, and rendering remain separate responsibilities.

## References

- [Price tick marks specification](../specifications/price-tick-marks.md).
- [Lightweight Charts v5.3.0 price tick mark builder](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-mark-builder.ts).
- [Lightweight Charts v5.3.0 price scale options](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts).
