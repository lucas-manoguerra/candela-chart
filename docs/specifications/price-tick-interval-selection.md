# Price tick interval selection

## Scope

`PriceTickSpanCalculator` selects a readable numeric interval for a price axis without depending on a renderer, font system, locale, or chart model. The caller supplies:

- `minimum_spacing`: the smallest price interval allowed by the usable plot height and desired label density.
- `min_move`: the smallest representable price movement for the selected price format.

The selected interval follows a decimal 1-2-2.5-5 progression in integer multiples of `min_move`, so selected intervals remain representable on the instrument price grid. The result is never smaller than the requested spacing. When `min_move` already exceeds the requested spacing, it is returned unchanged.

## Validation

Both inputs must be finite and strictly positive. Invalid constraints return `PriceTickSpanError` rather than propagating NaN, infinity, or a zero interval into later tick generation.

At the upper representable edge of `f64`, if the next conventional nice interval would overflow, the finite requested spacing is retained. If the ratio between requested spacing and `min_move` exceeds finite `f64` precision, the grid cannot be reliably represented and the finite requested spacing is returned.

## Boundaries

This component does not calculate pixel density, generate tick coordinates, decide edge marks, format labels, or resolve label collisions. Those responsibilities remain separate so they can be integrated with `PriceScale`, localization, and the renderer without coupling this numeric primitive to UI concerns.

## Reference behavior

The interval family and minimum-movement constraint are informed by Lightweight Charts v5.3.0's `price-tick-span-calculator.ts` and `price-tick-mark-builder.ts` at pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. Candela uses an independently authored Rust implementation and does not copy upstream source code.
