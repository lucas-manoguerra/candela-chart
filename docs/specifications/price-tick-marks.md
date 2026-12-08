# Price tick marks

## Scope

`PriceTickMarkBuilder` turns a `PriceScale` logical range into ordered tick values and plot-local pixel coordinates. It supports normal, percentage, indexed-to-100, and logarithmic modes. Linear modes use a uniform logical interval; logarithmic mode adapts its interval as it traverses the transformed range.

```rust
use candela_chart::scale::{
    PriceScale, PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScaleRange,
    PriceTickMarkBuilder, PriceTransform,
};

let scale = PriceScale::new(
    101.0,
    PriceScaleRange::new(0.0, 100.0)?,
    PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_margins(PriceScaleMargins::new(0.0, 0.0)?),
)?;
let mut builder = PriceTickMarkBuilder::new();
let marks = builder.rebuild(&scale, &PriceTransform::normal(), 1.0, 20.0)?;
assert_eq!(marks.len(), 6);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Coordinate and value semantics

Marks are returned in ascending transformed logical-value order. Each mark carries its logical value and plot-local `PriceCoordinate`. Logical values are mapped directly through the shared `PriceScale` geometry, so margins and inversion are honored without converting logarithmic values back to raw prices and re-transforming them. The caller retains the relevant `PriceTransform` to convert a mark into a raw series price for formatting.

`min_move` is expressed in transformed logical units. For percentage and indexed-to-100 axes, callers generally use one logical point. For logarithmic axes, it is the minimum interval in log-transformed space; `0.01` matches the reference builder's base-100 minimum movement. `minimum_pixel_spacing` is a positive pixel distance derived from the actual coordinate span between the scale endpoints.

Linear modes align ticks to integer multiples of the selected interval. Logarithmic mode starts at the highest aligned tick and walks toward the lower bound. After each accepted mark it recalculates the interval from the remaining logical range and requested pixel density, using the `2, 2.5, 2` divider cycle. Candidate marks that are too close to the previous accepted mark in pixels are skipped. The resulting marks are reversed before publication so their logical values remain ascending.

The builder retains its output and scratch `Vec` allocations between rebuilds, committing the new marks only after a successful build. `reset` clears both buffers while retaining capacity. It limits output to 10,000 marks and logarithmic candidate evaluation to 100,000 iterations to bound pathological requests. Linear decimal boundaries are aligned with a small floating-point tolerance; tick indices beyond exact `f64` integer precision are rejected rather than silently skipped.

## Deliberate limitations

Edge marks, raw-price formatting, localization, font-aware density, label collision avoidance, rendering, and UI integration are separate responsibilities. The logarithmic interval strategy follows the reference's dynamic density and divider cycle while retaining Candela's configurable `min_move`; it does not claim identical interval output for every instrument configuration.

## Reference behavior

The value/coordinate iteration, density filtering, and nonlinear logarithmic re-spacing responsibilities were studied in Lightweight Charts v5.3.0 `price-tick-mark-builder.ts` and `price-tick-span-calculator.ts` at pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. This implementation is independently authored in Rust.
