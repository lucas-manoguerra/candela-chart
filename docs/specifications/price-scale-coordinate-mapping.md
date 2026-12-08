# Price-scale coordinate mapping

## Scope

PriceScale is a renderer-neutral, immutable mapping from raw price values to vertical plot-local pixel coordinates and back. It consumes an explicit raw price range, plot height, and validated options. It does not own series data, calculate autoscale ranges, generate ticks, format labels, publish events, or depend on GPUI.

The mapping is rebuilt when the visible price range, plot height, mode, margins, inversion, or relative-mode base value changes.

## Price range and geometry

PriceRange requires finite, strictly increasing endpoints and a finite span. The configured range represents the current scale range in raw price units, before any mode-specific transformation.

PriceScaleMargins reserve proportional empty space at the top and bottom. Defaults are 20% top and 10% bottom, matching Lightweight Charts v5.3.0. The sum must be less than 100%. The remaining internal height must exceed one pixel so the transform has a non-zero denominator.

The minimum and maximum transformed prices map to the lower and upper drawable boundaries. Normal orientation places larger prices higher on screen; inversion reverses this direction and swaps which proportional margin is applied at the lower edge. Values and coordinates outside the configured range extrapolate and are not clamped.

## Modes

- Normal: identity transformation.
- Logarithmic: signed base-10 logarithmic transformation using the v5.3.0 logical and coordinate offsets. Values with magnitude below 1e-15 map to zero. The logical offset adapts to the raw range span for narrow ranges.
- Percentage: 100 * (price - base) / abs(base). The base maps to zero. A finite, non-zero base is required.
- IndexedTo100: relative performance with the positive base mapping to 100. A finite, non-zero base is required. For negative bases Candela uses a signed, invertible convention: the reference maps to -100 and the inverse exactly recovers the raw price.

The pinned v5.3.0 source applies a sign adjustment to toIndexedTo100 for negative bases, but its fromIndexedTo100 implementation does not algebraically invert that adjustment. Candela intentionally preserves the forward signed convention while making the inverse mathematically consistent. This edge case is a documented compatibility deviation rather than a silent precision defect.

## API contract

- price_to_coordinate accepts finite raw prices and returns a finite plot-local coordinate.
- coordinate_to_price accepts a finite plot-local coordinate and returns the corresponding raw price.
- The two operations are inverse within floating-point precision for representable values, except for the documented logarithmic zero threshold.
- Non-finite inputs, invalid ranges, invalid geometry, missing/zero relative bases, and non-finite derived results return typed errors.
- The API does not clamp to plot bounds or visible price bounds.

## Complexity

All conversions are O(1). Construction computes the mode-specific endpoints and logarithmic formula once; the immutable scale stores the resulting transformed range for subsequent conversions.

## Deferred behavior

Visible-data autoscaling, series aggregation, custom autoscale providers, price-range margins contributed by data sources, tick-mark generation, price formatting, interactive vertical scaling, and multiple independent scale ownership remain separate components.

## References

- Lightweight Charts v5.3.0, pinned commit 0bad38a070220e6315aa779bb80483fe97cf6d1b:
  - src/model/price-scale-conversions.ts: percentage, indexed-to-100, logarithmic, and range-dependent log-offset conversions.
  - src/model/price-scale.ts: price/coordinate conversions, inversion, and margin geometry.
  - website/docs/price-scale.md: public price-scale ownership and overlay-scale behavior.
  - website/docs/price-scale-modes.md and the price-scale modes example: user-visible mode semantics.