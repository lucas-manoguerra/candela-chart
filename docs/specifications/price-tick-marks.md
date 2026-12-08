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

## Edge tick marks

The existing `rebuild` method keeps edge marks disabled. Call `rebuild_with_options` with `PriceTickMarkOptions::with_edge_mark_padding` to request explicit top and bottom boundary marks. The caller must reserve matching pixel margins on the `PriceScale`; `PriceScaleAutoRange::calculate` already accepts `edge_mark_padding` and includes it in the returned source margins.

```rust
use candela_chart::scale::{
    PriceScale, PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScalePixelMargins,
    PriceScaleRange, PriceTickMarkBuilder, PriceTickMarkOptions, PriceTransform,
};

let padding = 8.0;
let options = PriceScaleOptions::new(PriceScaleMode::Normal)
    .with_margins(PriceScaleMargins::new(0.0, 0.0)?)
    .with_source_margins(PriceScalePixelMargins::new(padding, padding)?);
let scale = PriceScale::new(201.0, PriceScaleRange::new(0.0, 100.0)?, options)?;
let edge_options = PriceTickMarkOptions::new().with_edge_mark_padding(padding)?;
let mut builder = PriceTickMarkBuilder::new();
let marks = builder.rebuild_with_options(
    &scale,
    &PriceTransform::normal(),
    1.0,
    20.0,
    edge_options,
)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Boundary marks are only added when both ends of the logical data range are within one selected tick interval of the plot boundaries. A regular tick that would overlap an edge mark is removed, then the two boundary marks are inserted or replaced in the ordered output by ascending logical value. This behavior supports normal, inverted, and logarithmic scales. Padding must be finite, positive, and small enough to leave room for both boundary regions. A failed rebuild leaves the previously published marks unchanged.

`PriceTickMarkOptions::default()` disables edge marks, so the original `rebuild` API and output remain unchanged. The chart caller owns the autoscale policy and should enable this option only for ranges where boundary marks are appropriate.

## Coordinate and value semantics

Marks are returned in ascending transformed logical-value order. Each mark carries its logical value and plot-local `PriceCoordinate`. Logical values are mapped directly through the shared `PriceScale` geometry, so margins and inversion are honored without converting logarithmic values back to raw prices and re-transforming them. The caller retains the relevant `PriceTransform` to convert a mark into a raw series price for formatting.

`min_move` is expressed in transformed logical units. For percentage and indexed-to-100 axes, callers generally use one logical point. For logarithmic axes, it is the minimum interval in log-transformed space; `0.01` matches the reference builder's base-100 minimum movement. `minimum_pixel_spacing` is a positive pixel distance derived from the actual coordinate span between the scale endpoints.

Linear modes align ticks to integer multiples of the selected interval. Logarithmic mode starts at the highest aligned tick and walks toward the lower bound. After each accepted mark it recalculates the interval from the remaining logical range and requested pixel density, using the `2, 2.5, 2` divider cycle. Candidate marks that are too close to the previous accepted mark in pixels are skipped. The resulting marks are reversed before publication so their logical values remain ascending.

The builder retains its output and scratch `Vec` allocations between rebuilds, committing the new marks only after a successful build. `reset` clears both buffers while retaining capacity. It limits output to 10,000 marks and logarithmic candidate evaluation to 100,000 iterations to bound pathological requests. Linear decimal boundaries are aligned with a small floating-point tolerance; tick indices beyond exact `f64` integer precision are rejected rather than silently skipped.

## Deliberate limitations

Raw-price formatting, localization, font-aware density, label collision avoidance, rendering, and UI integration are separate responsibilities. The logarithmic interval strategy follows the reference's dynamic density and divider cycle while retaining Candela's configurable `min_move`; it does not claim identical interval output for every instrument configuration.

## Reference behavior

The value/coordinate iteration, density filtering, and nonlinear logarithmic re-spacing responsibilities were studied in Lightweight Charts v5.3.0 `price-tick-mark-builder.ts` and `price-tick-span-calculator.ts` at pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. This implementation is independently authored in Rust.
