# ADR-0025: Renderer-independent price tick interval selection

- Status: Accepted
- Date: 2026-12-07

## Context

The shared price-scale mapping and autoscaling primitives are now available, but the core has no numeric primitive for selecting readable price-axis intervals. Tick selection must respect both the available vertical space and each series' minimum representable price movement. It must not depend on GPUI, font measurement, localization, or a concrete renderer.

The pinned Lightweight Charts v5.3.0 implementation uses a 1-2-2.5-5-style interval progression, adapts interval selection to available pixel density, and respects the formatter's minimum movement. Its full tick-mark builder additionally handles coordinate placement, logarithmic spacing, edge marks, and formatting.

## Decision

Introduce `PriceTickSpanCalculator::calculate(minimum_spacing, min_move)` as a small pure numeric API:

1. Reject non-finite or non-positive constraints with a typed error.
2. Return `min_move` unchanged when it is already larger than the requested spacing.
3. Otherwise select the first interval in the decimal 1-2-2.5-5 progression, expressed as an integer multiple of `min_move`, that satisfies the requested spacing.
4. Preserve a finite result at the upper `f64` boundary rather than returning infinity when the next conventional interval overflows.

Keep the calculator independent from `PriceScale`, price modes, formatting, coordinates, and rendering. The chart-model layer will derive `minimum_spacing` from usable pixel height and label density; a later tick-mark builder will map selected logical values to coordinates and invoke the appropriate formatter.

## Consequences

- Interval selection is deterministic and independently testable.
- Fractional and integer minimum movements are supported, and selected intervals remain on the instrument price grid when that grid is representable within `f64`.
- The primitive introduces no dependencies and performs no heap allocations.
- The initial implementation selects the conventional decimal interval family; exact upstream divider-cycle heuristics and logarithmic dynamic re-spacing remain concerns for a later mark-builder integration step.
- Pixel density, coordinate placement, edge marks, label formatting, locale, and collision avoidance are deliberately outside this API.

## References

- Lightweight Charts v5.3.0 pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- [price-tick-span-calculator.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-span-calculator.ts).
- [price-tick-mark-builder.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-mark-builder.ts).
- docs/specifications/price-tick-interval-selection.md.
