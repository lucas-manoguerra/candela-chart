# ADR-0026: Linear price tick mark generation

- Status: Accepted
- Date: 2026-12-07

## Context

Price-scale coordinate mapping and interval selection are available, but no API combines them into actual axis marks. The builder must honor scale margins, inversion, per-series percentage/indexed transforms, minimum price movement, and caller-selected pixel density without introducing renderer or font dependencies.

The pinned Lightweight Charts v5.3.0 tick-mark builder traverses raw logical price values, maps them to coordinates, filters by pixel density, and dynamically changes spans for logarithmic scales. Edge marks and labels are additional responsibilities.

## Decision

Add a reusable `PriceTickMarkBuilder` for normal, percentage, and indexed-to-100 modes:

1. Convert the scale's logical endpoints to raw series prices using the supplied `PriceTransform`.
2. Map both endpoints through `PriceScale` to determine the actual drawable coordinate span, including margins and inversion.
3. Convert the requested minimum pixel spacing to logical units and select a nice interval using `PriceTickSpanCalculator` and the supplied `min_move`.
4. Generate zero-anchored interval multiples inside the inclusive logical range, convert each through the series transform, and map to a `PriceCoordinate`.
5. Return marks ordered by ascending logical value and build into a reusable scratch vector and swap it into the visible output only after a successful rebuild.
6. Reject requests exceeding 10,000 marks, reject indices beyond exact `f64` integer precision, and reject logarithmic mode until its nonlinear dynamic interval algorithm is implemented.

## Consequences

- Tick generation is independent of GPUI, fonts, localization, and rendering.
- Percentage and indexed-to-100 marks share the same logical-space algorithm while respecting distinct series bases.
- Inverted scales preserve logical ordering while their pixel coordinates reverse naturally.
- The 10,000-mark bound prevents pathological caller inputs from causing unbounded allocation.
- Logarithmic spacing, edge marks, formatting, and label collision remain explicitly unsupported rather than approximated incorrectly.

The logarithmic rejection recorded above was superseded by [ADR-0028](0028-logarithmic-price-tick-marks.md), which adds adaptive logarithmic tick generation. The original decision remains unchanged as a historical record of the initial linear implementation.

## References

- Lightweight Charts v5.3.0 pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- [price-tick-mark-builder.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-mark-builder.ts).
- [price-tick-span-calculator.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-span-calculator.ts).
- docs/specifications/price-tick-marks.md.
