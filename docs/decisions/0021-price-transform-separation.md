# ADR-0021: Separate per-series price transforms from shared scale geometry

- Status: Accepted
- Date: 2026-12-07

## Context

The initial PriceScale implementation combined raw-price transforms, one reference value, logical range conversion, and pixel geometry. Auditing the official Lightweight Charts v5.3.0 distribution showed that one price scale can be shared by multiple series, while Percentage and IndexedTo100 conversions receive a distinct first/reference value for each series.

The v5.3.0 price-scale implementation transforms each source's autoscale range using that source's first value, merges the resulting logical ranges, and passes the source-specific base value into price-to-coordinate and coordinate-to-price conversions. Logarithmic mode instead uses one formula derived from the shared raw range.

A single base value stored on PriceScale cannot represent this contract correctly.

## Decision

Separate the concerns into two immutable types.

### PriceTransform

- Represents one series' conversion from raw prices to logical price-scale values.
- Supports Normal, Logarithmic, Percentage, and IndexedTo100 modes.
- Percentage and IndexedTo100 constructors require that series' finite, non-zero base value.
- Logarithmic transforms receive a shared LogarithmicFormula derived from the aggregate raw range.
- Exposes to_logical, from_logical, and transform_bounds.
- Preserves the signed negative-base IndexedTo100 forward convention while keeping the inverse algebraically consistent; the upstream asymmetry remains a documented deviation.

### PriceScale

- Owns shared transform mode, the shared logarithmic formula when applicable, logical range, plot height, proportional margins, and inversion.
- Receives a PriceTransform for each raw price conversion and rejects transforms with a different mode or logarithmic formula.
- Can map multiple series with different relative bases onto the same coordinate range and pixel geometry.
- Does not own source data, autoscaling, formatting, tick generation, or interaction state.

Introduce PriceRangeBounds for raw per-series extrema, PriceScaleRangeBounds for inclusive transformed extrema, and PriceScaleRange for strictly increasing logical bounds required by coordinate mapping.

## Consequences

- Multiple series can share one price scale without sharing a reference value.
- Percentage and IndexedTo100 ranges can be transformed independently before aggregation.
- Logarithmic formulas are explicit and shared across all series on an axis.
- Pixel geometry is independent of financial transform semantics.
- Autoscaling can evolve independently and produce the logical range required by PriceScale.
- The API changes from PR #19 are intentional; the crate is pre-1.0 and has no external compatibility commitment.

## References

- Lightweight Charts v5.3.0, pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b:
  - src/model/price-scale.ts
  - src/model/price-scale-conversions.ts
- docs/specifications/price-scale-coordinate-mapping.md.
- docs/research/lightweight-charts-v5.3-baseline.md.