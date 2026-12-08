# ADR-0028: Dynamic logarithmic price tick marks

- Status: Accepted
- Date: 2026-12-07

## Context

ADR-0026 introduced linear tick generation and deliberately rejected logarithmic scales. A uniform interval in transformed logical space does not reproduce the reference's density behavior: the selected interval must adapt as marks are traversed toward the lower end of the range. The signed logarithmic transform also has a near-zero inverse threshold, so converting a logical tick to a raw price and transforming it again can lose coordinate precision.

## Decision

Extend `PriceTickMarkBuilder` to support logarithmic scales while preserving its renderer-independent API and transactional output behavior.

- Traverse from the upper logical bound toward the lower bound, aligning the first candidate to the active interval.
- Recalculate the interval after each accepted mark from the remaining logical span and requested pixel density.
- Use the reference `2, 2.5, 2` divider cycle, with the caller-provided `min_move` as the minimum movement in transformed logical units. `0.01` corresponds to the reference base-100 minimum movement.
- Skip candidates that do not satisfy the minimum pixel distance from the previous accepted mark.
- Map logical values directly through an internal `PriceScale` logical-to-coordinate path. Do not round-trip through raw prices for tick placement.
- Reverse the generated marks before publishing them, preserving ascending logical-value order for all scale orientations.
- Bound output to 10,000 marks and logarithmic candidate evaluation to 100,000 iterations. Keep the scratch-buffer swap so failed rebuilds preserve the previous successful output.

## Consequences

- Normal, percentage, indexed-to-100, and logarithmic scales now share one public tick-mark builder.
- Negative-only and zero-crossing logarithmic ranges are supported by the existing signed logarithmic transform.
- Direct logical coordinate mapping avoids precision loss caused by inverse-transforming values near zero.
- The interval progression follows the reference divider cycle, but the minimum movement is configurable rather than fixed to base 100. Exact raw-price formatting, edge marks, localization, font-aware density, and collision avoidance remain outside this component.
- ADR-0026 remains the record of the initial linear implementation; this decision supersedes its logarithmic rejection limitation.

## References

- Lightweight Charts v5.3.0 pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- [price-tick-mark-builder.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-mark-builder.ts).
- [price-tick-span-calculator.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-tick-span-calculator.ts).
- [Price tick marks specification](../specifications/price-tick-marks.md).
