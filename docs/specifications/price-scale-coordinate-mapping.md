# Price-scale coordinate mapping and per-series transforms

## Scope

PriceScale is an immutable, renderer-neutral vertical coordinate mapping shared by multiple series. It maps logical price-scale values to plot-local pixel coordinates and back. It owns geometry only: plot height, proportional scale margins, and inversion.

PriceTransform converts one series' raw prices into the logical values consumed by the shared scale. Its transform_bounds method returns PriceScaleRangeBounds, which can be merged across sources before a non-degenerate PriceScaleRange is created. Each series can therefore carry its own Percentage or IndexedTo100 reference while sharing the same pixel mapping.

Neither component owns series data, calculates autoscale ranges, generates ticks, formats labels, publishes events, or depends on GPUI.

## Price-scale range

PriceRangeBounds stores inclusive raw extrema. PriceScaleRangeBounds stores inclusive extrema after a PriceTransform. PriceScaleRange is a finite, strictly increasing range in transformed logical price space. Normal transforms use raw prices as logical values. Logarithmic, Percentage, and IndexedTo100 transforms produce logical values through PriceTransform::transform_bounds.

A degenerate single-point range is retained as PriceRangeBounds during aggregation and must be expanded by the autoscale policy before constructing PriceScaleRange.

## Price transforms

- Normal: identity transformation.
- Logarithmic: signed base-10 transformation using the v5.3.0 logical and coordinate offsets. The formula is derived from the shared raw range and must be reused by every series on that scale. Magnitudes below 1e-15 map to zero.
- Percentage: 100 * (price - base) / abs(base). Each series supplies its own finite, non-zero reference value; that value maps to zero.
- IndexedTo100: relative performance with a positive reference mapping to 100. Each series supplies its own finite, non-zero reference value. Negative references retain the signed origin of -100.

The pinned v5.3.0 source applies a sign adjustment to toIndexedTo100 for negative bases, but its fromIndexedTo100 implementation does not algebraically invert that adjustment. Candela preserves the signed forward convention while making the inverse mathematically consistent. This remains a deliberate compatibility deviation.

## Shared coordinate geometry

The scale applies proportional top and bottom margins plus absolute source-provided pixel margins. Defaults are 20% top and 10% bottom, with zero additional pixel padding. The sum must be less than 100%, and the remaining internal height must exceed one pixel.

Normal orientation places larger logical values higher on screen. Inversion reverses this direction and swaps both proportional margins and source-provided above/below pixel margins.

Values and coordinates outside the configured range extrapolate; they are not clamped. PriceScale methods receive a PriceTransform reference for each conversion, allowing multiple series with different relative bases to share one logical range and pixel geometry.

## API contract

- PriceScale::new accepts a logical PriceScaleRange and PriceScaleOptions containing the shared axis mode, logarithmic formula when applicable, proportional margins, source pixel margins, and inversion.
- PriceScale::price_to_coordinate and coordinate_to_price require a PriceTransform reference.
- PriceTransform constructors make the mode-specific requirements explicit: normal, logarithmic formula, percentage base, or indexed-to-100 base.
- PriceTransform::transform_bounds converts raw PriceRangeBounds into logical bounds for aggregation.
- All inputs and derived results are checked for finiteness. Relative transforms reject zero and non-finite bases. PriceScale rejects per-series transforms whose mode or logarithmic formula differs from its shared configuration.
- Coordinate conversion is O(1) and performs no allocation.

## Integration boundary

The current PriceRangeAccumulator returns raw bounds per series. A shared autoscaler must:
1. Determine the visible range for each source.
2. Obtain each source's first/reference value and raw bounds.
3. Derive one shared logarithmic formula when Logarithmic mode is active.
4. Transform each source's bounds using its own PriceTransform.
5. Merge transformed bounds and source pixel margins.
6. Expand degenerate ranges using source minMove and floating-point headroom.
7. Construct PriceScaleRange and the shared PriceScale.

These operations remain in the next autoscaling component, not inside the coordinate mapper.

## References

- Lightweight Charts v5.3.0 package source, pinned repository commit 0bad38a070220e6315aa779bb80483fe97cf6d1b:
  - src/model/price-scale-conversions.ts: per-series percentage/indexed transforms and logarithmic formula.
  - src/model/price-scale.ts: per-source autoscale range conversion, shared range merge, source margins, degenerate range expansion, and coordinate geometry.
  - API methods pass a base value to each series price/coordinate conversion.