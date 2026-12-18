# candela-chart

A native, reusable financial charting library implemented in Rust.

> **Status:** early development. The crate currently provides validated time coordinates and chart values, ordered series data, a shared time domain, per-series logical index maps, renderer-neutral exact crosshair data lookup, continuous horizontal coordinate transforms, and a stateful horizontal viewport with fit-content, spacing limits, data-derived scroll bounds, configurable fixed-edge constraints, pixel/bar right-offset modes, option-aware right-bar zoom, data-domain append compensation, exact time/logical/coordinate mapping, shared price-coordinate mapping with per-series normal/logarithmic/percentage/indexed transforms, inversion and margins, typed scalar/OHLC price-range aggregation, mode-aware shared price autoscaling with source margins, per-series visible-range resolution and first/reference values, TimeScale-driven heterogeneous price-autoscale coordination with visibility and index-map domain-length validation plus retained/default range state, visible-range, pan, screen-anchored zoom, and resize operations. Rendering and TradingView feature parity are not yet implemented.

## Goals

- Provide reusable financial charting capabilities without a JavaScript/TypeScript runtime.
- Keep the chart core independent from GPUI and application-specific code.
- Offer explicit, testable APIs for time-series data, scales, layout, rendering, and interaction as those capabilities are implemented.
- Prioritize correctness, predictable performance, and long-term API stability.

## Dependencies

- [Jiff](https://docs.rs/jiff/latest/jiff/): validated timestamps and Gregorian civil dates, isolated behind Candela-owned time wrappers.
- Decimal financial arithmetic is reserved for the Candela application domain; chart rendering uses validated floating-point values.
- Geometry and matrix libraries will be introduced when their owning modules are designed. See [dependency policy](docs/development/dependencies.md).

## Reference and licensing

TradingView Lightweight Charts v5.3.0 is a public functional reference for researching expected behavior and documented capabilities. This project does not copy its source code, tests, fixtures, assets, branding, or proprietary materials. Upstream licensing and attribution requirements must be reviewed before using the upstream library or incorporating any upstream material.

## Repository layout

~~~text
.
├── .github/workflows/
├── docs/
│   ├── architecture/
│   ├── decisions/
│   ├── development/
│   ├── research/
│   └── specifications/
├── src/
│   ├── data/
│   ├── interaction/
│   ├── scale/
│   ├── time/
│   └── values/
├── tests/
├── Cargo.toml
└── rust-toolchain.toml
~~~

The project starts as one crate. Modules and workspace crates will be introduced only when their responsibilities and contracts are established.

## Requirements

- Stable Rust (see rust-toolchain.toml).
- Git.

## Validate

~~~powershell
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-targets --all-features
cargo test --lib --tests --all-features
cargo test --doc
cargo doc --no-deps
cargo bench --no-run
~~~

## Public API quick start

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

let mut series = SeriesBuffer::new();
series.update(Observation::value(
    TimePoint::UtcTimestamp(
        UtcTimestamp::from_unix_milliseconds(1_735_689_600_000)?,
    ),
    FiniteValue::new(100.25)?,
)?)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

### Price coordinate mapping

~~~rust
use candela_chart::scale::{
    PriceScale, PriceScaleMode, PriceScaleOptions, PriceScaleRange, PriceTransform,
};

let transform = PriceTransform::normal();
let scale = PriceScale::new(
    240.0,
    PriceScaleRange::new(95.0, 105.0)?,
    PriceScaleOptions::new(PriceScaleMode::Normal),
)?;
let y = scale.price_to_coordinate(100.0, &transform)?;
let price = scale.coordinate_to_price(y, &transform)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

### Numeric label formatting

~~~rust
use candela_chart::formatting::{PercentageFormatter, PriceFormatter, VolumeFormatter};

let price = PriceFormatter::new(0.01)?;
let percentage = PercentageFormatter::new();
let volume = VolumeFormatter::new(3)?;
assert_eq!(price.format(100.25)?, "100.25");
assert_eq!(percentage.format(1.5)?, "1.50%");
assert_eq!(volume.format(5_500.0)?, "5.5K");
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

See the [price-formatting specification](docs/specifications/price-formatting.md) for precision, separator, compact-volume, and batch tick-mark behavior.

### Locale-aware numeric formatting

~~~rust
use candela_chart::formatting::{LocaleProfile, PriceFormatter};

let formatter = PriceFormatter::new(0.01)?.with_locale(LocaleProfile::EsAr);
assert_eq!(formatter.format(1_234_567.89)?, "1.234.567,89");
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

See the [numeric localization specification](docs/specifications/number-localization.md) for supported profiles, explicit fallback behavior, and non-Western grouping.

### Price-range aggregation

~~~rust
use candela_chart::{
    scale::PriceRangeAccumulator,
    values::FiniteValue,
};

let mut range = PriceRangeAccumulator::default();
range.include_value(&FiniteValue::new(42.0)?)?;
let visible_bounds = range.finish();
# Ok::<(), Box<dyn std::error::Error>>(())
~~~
### Visible per-series price range

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        LogicalCoordinate, PriceScalePixelMargins, VisibleLogicalRange,
        VisibleSeriesPriceRange,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

let first = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 1)?);
let second = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 2)?);
let mut series = SeriesBuffer::new();
series.update(Observation::value(first, FiniteValue::new(100.0)?)?)?;
series.update(Observation::value(second, FiniteValue::new(105.0)?)?)?;
let domain = SharedTimeDomain::from_time_points([first, second])?;
let index_map = SeriesIndexMap::new(&series, &domain)?;
let visible = VisibleLogicalRange::new(
    LogicalCoordinate::new(0.0)?,
    LogicalCoordinate::new(1.0)?,
)?;
let source = VisibleSeriesPriceRange::calculate(
    &series,
    &index_map,
    visible,
    PriceScalePixelMargins::default(),
)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

### Shared price autoscaling

~~~rust
use candela_chart::scale::{
    PriceRangeBounds, PriceScale, PriceScaleAutoRange, PriceScaleMargins,
    PriceScaleMode, PriceScalePixelMargins, PriceScaleSourceRange,
};

let source = PriceScaleSourceRange::new(
    PriceRangeBounds::new(80.0, 120.0)?,
    Some(100.0),
    PriceScalePixelMargins::default(),
);
let autoscale = PriceScaleAutoRange::calculate(
    PriceScaleMode::Percentage,
    &[source],
    0.01,
    0.0,
)?
.expect("one visible source");
let scale = PriceScale::new(
    240.0,
    autoscale.range(),
    autoscale.scale_options(PriceScaleMargins::default(), false),
)?;
let transform = autoscale.transform_for_series(Some(100.0))?;
let y = scale.price_to_coordinate(110.0, &transform)?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

### Coordinated visible price autoscaling

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        HorizontalViewport, PriceScaleAutoRangeCoordinator, PriceScaleAutoRangeSource,
        PriceScaleMode, PriceScalePixelMargins, SeriesPriceScaleSource, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

let first = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 1)?);
let second = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 2)?);
let mut series = SeriesBuffer::new();
series.update(Observation::value(first, FiniteValue::new(100.0)?)?)?;
series.update(Observation::value(second, FiniteValue::new(105.0)?)?)?;
let domain = SharedTimeDomain::from_time_points([first, second])?;
let index_map = SeriesIndexMap::new(&series, &domain)?;
let viewport = HorizontalViewport::new(240.0, 6.0, 0.0, domain.last_index().unwrap())?;
let time_scale = TimeScale::new(&domain, &viewport)?;
let source = SeriesPriceScaleSource::new(
    &series,
    &index_map,
    PriceScalePixelMargins::default(),
);
let sources: [&dyn PriceScaleAutoRangeSource; 1] = [&source];
let mut coordinator = PriceScaleAutoRangeCoordinator::default();
let update = coordinator.recalculate(
    &time_scale,
    &sources,
    PriceScaleMode::Normal,
    0.01,
    0.0,
)?;
let autoscale = update.result();
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

The coordinator skips invisible sources, calculates one shared range, and retains the previous compatible result (or initializes the upstream default range) when no visible source contributes. Custom data sources can implement PriceScaleAutoRangeSource.

See the [series data contract](docs/specifications/series-data-contract.md) for update semantics and validation rules.

### Price tick interval selection

`PriceTickSpanCalculator` is a renderer-independent primitive for selecting a readable price-axis interval. It chooses from a decimal 1-2-2.5-5 progression expressed in integer multiples of the caller's minimum representable price movement (`min_move`). The caller derives the minimum spacing from the plot's usable pixel height and desired label density.

```rust
use candela_chart::scale::PriceTickSpanCalculator;

let tick_span = PriceTickSpanCalculator::calculate(0.42, 0.01)?;
assert_eq!(tick_span, 0.5);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The selector validates both constraints and rejects non-finite or non-positive values. Tick coordinate generation and mode-aware formatting are separate responsibilities and are not part of this primitive.

### Price tick marks

`PriceTickMarkBuilder` generates ordered price-axis values and plot-local coordinates for normal, percentage, indexed-to-100, and logarithmic scales. It honors scale margins and inversion, adapts logarithmic intervals to the remaining range and pixel density, and reuses its output buffers. See [the price tick marks specification](docs/specifications/price-tick-marks.md).

## Documentation

- [Architecture overview](docs/architecture/overview.md)
- [Development setup](docs/development/setup.md)
- [Dependency policy](docs/development/dependencies.md)
- [Performance benchmarks](docs/development/benchmarks.md)
- [ADR-0027: Property-based numerical testing](docs/decisions/0027-property-based-scale-testing.md)
- [ADR-0028: Dynamic logarithmic price tick marks](docs/decisions/0028-logarithmic-price-tick-marks.md)
- [ADR-0029: Divan benchmarking](docs/decisions/0029-divan-benchmarking.md)
- [ADR-0035: Manual price-scale interactions](docs/decisions/0035-manual-price-scale-interactions.md)
- [Initial roadmap](docs/roadmap.md)
- [Lightweight Charts v5.3.0 research baseline](docs/research/lightweight-charts-v5.3-baseline.md)
- [Candela roadmap](docs/roadmap.md)
- [Series visibility specification](docs/specifications/series-visibility.md)
- [Series visibility invalidation](docs/specifications/series-visibility-invalidation.md)
- [Price scale state specification](docs/specifications/price-scale-state.md)
- [ADR-0036: Price scale state](docs/decisions/0036-price-scale-state.md)
- [Price scale wheel zoom specification](docs/specifications/price-scale-wheel-zoom.md)
- [ADR-0037: Price scale wheel zoom](docs/decisions/0037-price-scale-wheel-zoom.md)
- [Price scale input routing specification](docs/specifications/price-scale-input-routing.md)
- [ADR-0038: Price scale input routing](docs/decisions/0038-price-scale-input-routing.md)
- [ADR-0039: Baseline series scene contract](docs/decisions/0039-baseline-series-scene-contract.md)
- [Baseline series scene generation](docs/specifications/baseline-series.md)
- [Price tick marks](docs/specifications/price-tick-marks.md)
- [Manual price-scale interactions](docs/specifications/price-scale-interactions.md)
- [Series data contract](docs/specifications/series-data-contract.md)
- [Shared time domain contract](docs/specifications/shared-time-domain.md)
- [Per-series index mapping contract](docs/specifications/series-index-map.md)
- [Crosshair data-resolution contract](docs/specifications/crosshair-data-resolution.md)
- [Horizontal scale transform](docs/specifications/horizontal-scale-transform.md)
- [Visible logical range](docs/specifications/visible-logical-range.md)
- [Horizontal viewport state](docs/specifications/horizontal-viewport-state.md)
- [Viewport spacing and fit-content](docs/specifications/horizontal-viewport-constraints.md)
- [Horizontal viewport scroll bounds](docs/specifications/horizontal-viewport-scroll-bounds.md)
- [Horizontal viewport fixed-edge constraints](docs/specifications/horizontal-viewport-edge-constraints.md)
- [Horizontal viewport right-offset modes](docs/specifications/horizontal-viewport-right-offset.md)
- [Right-bar-stays-on-scroll zoom policy](docs/specifications/right-bar-stays-on-scroll.md)
- [Horizontal viewport data-domain updates](docs/specifications/horizontal-viewport-data-updates.md)
- [Time-scale coordinate mapping](docs/specifications/time-scale-coordinate-mapping.md)
- [Price-scale coordinate mapping](docs/specifications/price-scale-coordinate-mapping.md)
- [Price tick marks and edge marks](docs/specifications/price-tick-marks.md)
- [Price-axis label collision layout](docs/specifications/price-axis-label-layout.md)
- [Price formatting](docs/specifications/price-formatting.md)
- [ADR-0030: Renderer-independent price formatting](docs/decisions/0030-price-formatting.md)
- [ADR-0031: Percentage, volume, and batch tick formatting](docs/decisions/0031-percentage-volume-formatters.md)
- [ADR-0032: Deterministic numeric localization profiles](docs/decisions/0032-deterministic-number-localization.md)
- [ADR-0033: Optional price-axis edge tick marks](docs/decisions/0033-price-edge-tick-marks.md)
- [ADR-0034: Renderer-independent price-axis label collision layout](docs/decisions/0034-price-axis-label-collision-layout.md)
- [Price-range aggregation](docs/specifications/price-range-aggregation.md)
- [Price-scale autoscaling](docs/specifications/price-scale-autoscaling.md)
- [Visible per-series price-range resolution](docs/decisions/0023-visible-series-price-range.md)
- [Price autoscale coordination](docs/decisions/0024-price-autoscale-coordination.md)
- [ADR-0001: Single-crate start](docs/decisions/0001-single-crate-start.md)
- [ADR-0002: Functional reference policy](docs/decisions/0002-functional-reference-policy.md)
- [ADR-0003: Time and series data contracts](docs/decisions/0003-time-and-series-data-contracts.md)
- [ADR-0004: Specialized dependencies](docs/decisions/0004-specialized-dependencies.md)
- [ADR-0005: Shared time domain](docs/decisions/0005-shared-time-domain.md)
- [ADR-0006: Typed errors and diagnostics](docs/decisions/0006-typed-errors-and-diagnostics.md)
- [ADR-0007: Per-series logical index mapping](docs/decisions/0007-per-series-index-mapping.md)
- [ADR-0008: Exact crosshair data resolution](docs/decisions/0008-exact-crosshair-data-resolution.md)
- [ADR-0009: Continuous horizontal scale transform](docs/decisions/0009-continuous-horizontal-scale-transform.md)
- [ADR-0010: Continuous visible logical range](docs/decisions/0010-visible-logical-range.md)
- [ADR-0011: Stateful horizontal viewport](docs/decisions/0011-stateful-horizontal-viewport.md)
- [ADR-0012: Viewport spacing and fit-content](docs/decisions/0012-viewport-spacing-and-fit-content.md)
- [ADR-0013: Horizontal scroll bounds](docs/decisions/0013-horizontal-scroll-bounds.md)
- [ADR-0014: Horizontal fixed-edge constraints](docs/decisions/0014-horizontal-edge-constraints.md)
- [ADR-0015: Pixel-based horizontal right offset](docs/decisions/0015-horizontal-right-offset.md)
- [ADR-0016: Right-bar-stays-on-scroll zoom policy](docs/decisions/0016-right-bar-stays-on-scroll.md)
- [ADR-0017: Horizontal viewport data-domain updates](docs/decisions/0017-horizontal-viewport-data-updates.md)
- [ADR-0018: Renderer-neutral time-scale mapping](docs/decisions/0018-time-scale-coordinate-mapping.md)
- [ADR-0019: Initial price-scale mapping (superseded)](docs/decisions/0019-price-scale-coordinate-mapping.md)
- [ADR-0020: Typed price-range aggregation](docs/decisions/0020-typed-price-range-aggregation.md)
- [ADR-0021: Per-series transforms and shared price scale](docs/decisions/0021-price-transform-separation.md)
- [ADR-0022: Mode-aware shared price autoscaling](docs/decisions/0022-mode-aware-price-autoscaling.md)
- [ADR-0023: Visible per-series price-range resolution](docs/decisions/0023-visible-series-price-range.md)
- [ADR-0024: Price autoscale coordination](docs/decisions/0024-price-autoscale-coordination.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## Related project

The desktop trading application is maintained separately in [candela](https://github.com/lucas-manoguerra/candela).

## License

No license has been selected yet. Until a license is approved and added, all rights are reserved; public visibility does not grant permission to reuse this code.
