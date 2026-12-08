# Price tick marks

## Scope

`PriceTickMarkBuilder` turns a `PriceScale` logical range into ordered tick values and plot-local pixel coordinates. The builder currently supports normal, percentage, and indexed-to-100 modes. It uses the existing `PriceTickSpanCalculator` to select an interval from the requested pixel density and the instrument's minimum representable movement.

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

Marks are returned in ascending transformed logical-value order. Each mark carries both its logical value and its plot-local `PriceCoordinate`. The coordinate mapping is delegated to `PriceScale`, so scale margins and inversion are honored. Percentage and indexed-to-100 logical values are converted back to raw series prices through the supplied `PriceTransform` before mapping to pixels.

`min_move` is expressed in transformed logical units. For percentage and indexed-to-100 axes, callers generally use one logical point. `minimum_pixel_spacing` is a positive pixel distance; it is converted into logical units using the actual coordinate span between the scale endpoints.

The builder retains its output and scratch `Vec` allocations between rebuilds, committing the new marks only after a successful build. `reset` clears both buffers while retaining their capacities. It refuses to generate more than 10,000 marks in one call, preventing accidental unbounded output from pathological density settings. Decimal range boundaries are aligned with a small floating-point tolerance. If the required integer tick indices cannot be incremented exactly by `f64`, the builder returns `TickIndexPrecisionExhausted` rather than silently skipping marks.

## Deliberate limitations

Logarithmic scales return `PriceTickMarkError::UnsupportedLogarithmicMode`. Their tick intervals must adapt nonlinearly as the builder traverses the raw-price domain; applying a uniform logical interval would not reproduce the reference behavior. Logarithmic dynamic re-spacing, edge marks, label formatting, font-aware density, and collision avoidance are separate follow-up work.

## Reference behavior

The value/coordinate iteration, density selection, and nonlinear logarithmic re-spacing responsibilities were studied in Lightweight Charts v5.3.0 `price-tick-mark-builder.ts` and `price-tick-span-calculator.ts` at pinned commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. This implementation is independently authored in Rust.
