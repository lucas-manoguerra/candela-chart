# ADR-0019: Renderer-neutral price-scale coordinate mapping

- Status: Accepted
- Date: 2026-12-07

## Context

Candela has a renderer-neutral horizontal scale and time-scale mapping, but lacks the vertical mathematical contract needed by series rendering, crosshair readback, and annotations. Price conversion must remain independent of GPUI and must define normal, logarithmic, percentage, and indexed-to-100 behavior, margins, inversion, and numerical failure modes.

The pinned Lightweight Charts v5.3.0 reference exposes four price modes and applies proportional scale margins around an internal drawable height. Its logarithmic mode uses a range-dependent offset to support small and signed values.

## Decision

Introduce an immutable PriceScale value object constructed from a raw PriceRange, plot height, and PriceScaleOptions.

- Use validated FiniteValue endpoints and require a finite, positive range span.
- Expose a dedicated finite PriceCoordinate rather than reusing the horizontal ScreenCoordinate.
- Support Normal, Logarithmic, Percentage, and IndexedTo100 transformations.
- Preserve the pinned logarithmic offset formula and near-zero threshold.
- Require a finite, non-zero base for relative modes.
- Apply validated proportional top/bottom margins and optional inversion.
- Extrapolate outside the visible range; do not silently clamp data or pointer coordinates.
- Return typed errors for invalid inputs and non-finite derived results.
- Keep autoscaling, tick marks, formatting, data-source aggregation, and interaction state outside this component.

For negative indexed-to-100 base values, preserve a signed forward convention but use an algebraically consistent inverse. The pinned upstream helper's negative-base forward and inverse sign adjustments are asymmetric; this intentional deviation is recorded in the price-scale specification and research baseline.

## Consequences

- Series renderers and crosshair logic can share one deterministic price/pixel mapping.
- A scale instance is a snapshot; rebuild it after the range, geometry, mode, margins, inversion, or base changes.
- Coordinate conversion is O(1) and adds no dependencies.
- Autoscale calculation and label/tick generation can evolve independently.
- The public API uses a distinct vertical coordinate type and does not couple to a rendering backend.

## References

- Lightweight Charts v5.3.0 pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- docs/specifications/price-scale-coordinate-mapping.md.
- docs/research/lightweight-charts-v5.3-baseline.md.