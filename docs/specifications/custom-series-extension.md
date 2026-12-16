# Renderer-neutral custom-series extension contract

## Goal and boundary

A custom series is a consumer-defined mapping from typed observations to renderer-neutral scene primitives. The extension point belongs at scene generation; it is not a chart application framework, plugin registry, renderer backend, or input system.

The first public contract is a documented generic builder pattern using existing public types. Candela does not need a library-owned CustomSeries trait, dynamic-dispatch registry, lifecycle manager, or callback system for this boundary.

Consumers may implement a free function or their own stateful builder type. The crate supplies validated data, shared-time mapping, scales, pane geometry, and scene primitives; the consumer supplies series-specific geometry and styling.

## Existing building blocks

| Responsibility | Existing public API | Contract |
|---|---|---|
| Typed observations | SeriesBuffer<T>, Observation<T>, ChartValue | T must be cloneable and validate values before storage. A custom value implements ChartValue. |
| Shared time mapping | SharedTimeDomain, SeriesIndexMap, LogicalIndex | Every observation, including whitespace, maps to its shared logical coordinate. Rebuild the index map when either input changes. |
| Vertical autoscale semantics | PriceValue, SeriesPriceScaleSource, PriceScaleAutoRangeSource, PriceScaleAutoRangeCoordinator | Implement PriceValue for the standard typed-series adapter, or implement PriceScaleAutoRangeSource for custom range logic. The coordinator remains the owner of range aggregation. |
| Built-in scalar semantics | ScalarValue | Implement only when the value can be represented by one scalar and the built-in scalar builders are appropriate. It is not required for a custom builder. |
| Pane geometry | PaneLayout | Supplies plot and axis rectangles. Custom series geometry is pane-local and must be clipped to the plot rectangle. |
| Coordinate mapping | HorizontalScaleTransform, PriceScale, PriceTransform | Convert logical indices and raw values through the supplied transforms; do not duplicate scale formulas. |
| Drawing output | RenderScene, Primitive, Point, Rect, Stroke, Color | Append renderer-neutral commands using a caller-selected layer. |
| Composition | Existing Line/Area/Baseline/Histogram/Bar/Candlestick scene builders | Built-ins remain focused implementations; custom renderers do not modify or fork their internal algorithms. |

## Recommended consumer pattern

A consumer defines a function or type-specific builder with the same inputs used by built-in scene builders:

- mutable destination RenderScene;
- PaneLayout;
- typed SeriesBuffer<T>;
- matching SeriesIndexMap;
- HorizontalScaleTransform;
- PriceScale and PriceTransform (or the appropriate scale for the series);
- consumer-owned style/options;
- caller-selected scene layer.

The builder returns a consumer-defined Result with a count of appended primitives or another documented summary. It does not need to implement a crate-wide trait.

This pattern is generic over T: ChartValue and can add narrower bounds when required. For example, a renderer that needs only a scalar value may require T: ScalarValue; a custom renderer that reads several domain-specific fields can require its own data type directly.

A consumer that needs persistent rendering configuration can wrap the function in its own struct and expose an append method. The state remains owned by that consumer; candela-chart does not create, register, update, or destroy the object.

## Data and whitespace rules

- Store custom observations in SeriesBuffer<T>; do not create a parallel time-indexed storage abstraction.
- Implement ChartValue::validate so invalid/non-finite values are rejected before they reach scale or geometry calculations.
- Implement PriceValue when custom values contribute to autoscaling. price_bounds must return finite ordered bounds; reference_value must be finite and represent the current/reference value used by relative scales.
- Do not implement ScalarValue merely to satisfy a custom-renderer API. It is only a capability for existing scalar builders.
- Observation::whitespace has no value but still occupies a shared logical time coordinate and appears in SeriesIndexMap.
- A custom line/area renderer should normally break continuity at whitespace rather than bridge missing observations. Discrete renderers should emit no primitive for whitespace unless their own explicitly documented semantics require a marker.
- Do not infer missing data from numeric zero, NaN, or a special value. Whitespace is explicit.

## Coordinate and clipping contract

- Resolve each observation's shared LogicalIndex through SeriesIndexMap.
- Convert the logical index to LogicalCoordinate and then through HorizontalScaleTransform.
- Convert raw vertical values through PriceScale and PriceTransform. Do not write separate linear/log/percentage/indexed formulas in a custom renderer.
- Use PaneLayout::plot as the clipping rectangle. Every emitted point, segment, polygon, bar, or other primitive must be clipped or culled to this rectangle before it is appended.
- Check that horizontal plot width and vertical scale height match the supplied pane geometry, following the validation performed by built-in builders.
- Keep geometry in chart-local logical pixels. Do not apply device-pixel-ratio scaling, native canvas transforms, or window offsets inside candela-chart.
- Use the caller-supplied layer. RenderScene preserves insertion order within a layer; sort_by_layer is stable.

## Autoscale contract

Custom series do not own a second autoscale implementation.

When custom observations contribute to a scale, implement PriceValue and wrap the series with SeriesPriceScaleSource<T>, then pass that source to the existing PriceScaleAutoRangeCoordinator. For specialized aggregation that cannot be expressed as one PriceValue per observation, implement PriceScaleAutoRangeSource directly and still use the coordinator. The custom renderer owns conversion of its domain-specific fields into visible primitives, but it must use the same raw values/bounds and transform as autoscaling.

For custom data that cannot express a meaningful min/max/reference triple through PriceValue, provide a custom PriceScaleAutoRangeSource or explicitly exclude that series from automatic range calculation. Do not smuggle scale policy into RenderScene or the renderer.

Multiple independent scales (for example, price and volume) remain separate caller-owned scale/coordinator instances. A custom series does not choose or mutate the chart's scale ownership.

## Validation, errors, and transactional append

- Validate all input relationships before mutating the destination scene: index-map observation count, pane/transform dimensions, style values, and any series-specific invariants.
- Use the existing constructors for Point, Rect, Stroke, and other primitives so non-finite or invalid geometry is rejected consistently.
- Build generated commands in a temporary RenderScene. Append them to the destination only after all series-specific calculations succeed. This preserves the transactional behavior of built-in builders.
- Return a specific consumer-owned error type that identifies invalid data/geometry/style. Do not collapse all failures into an empty scene or silently skip malformed values.
- A valid empty series or a series with only whitespace may append zero primitives successfully.

## Responsibilities intentionally left to consumers

The first extension contract does not introduce:

- series identity, ordering, visibility, or a chart-level series registry;
- data ingestion, update scheduling, historical corrections, or index-map invalidation;
- chart-level options merging, persistence, or theme ownership;
- renderer backend resources, GPU/canvas contexts, text shaping, device-pixel-ratio conversion, or window lifecycle;
- hit testing, hover arbitration, cursor changes, pointer routing, or interaction events;
- asynchronous work, timers, animation state, or destroy callbacks;
- dynamic plugin loading or runtime registration.

A consumer may build these capabilities above the renderer-neutral scene builder contract. If a future requirement needs reusable hit-test metadata, define it as a separate interaction contract rather than coupling pointer lifecycle to series geometry.

## Object safety and heterogeneous series

A generic builder function is intentionally not object-safe and does not need to be. Its type parameter preserves access to the concrete custom data structure without boxing or erasing values.

Consumers that need heterogeneous series can own an enum over their supported custom renderer types, or introduce a local object-safe adapter that erases the data at their application boundary. candela-chart should not impose a global dyn CustomSeries registry until there is a demonstrated need for chart-owned heterogeneous dispatch.

This keeps the core crate statically typed, allocation-conscious, and free of a lifecycle abstraction that it does not otherwise own.

## Upstream v5.3.0 comparison

The pinned Lightweight Charts v5.3.0 custom-series API defines ICustomSeriesPaneView and ICustomSeriesPaneRenderer. It provides custom typed data and whitespace checks, renderer updates, priceValueBuilder for autoscaling/crosshair values, optional hitTest metadata, default options, destroy lifecycle, and an optional conflation reducer.

Candela intentionally adopts the transferable concepts—typed custom data, explicit whitespace, scale contributions, renderer-neutral geometry, and optional future hit-test metadata—but not the browser/canvas renderer interface or chart-owned lifecycle. In Candela, a consumer builds a RenderScene from existing data/scale/layout inputs, and the frontend translates that scene to its renderer.

The initial contract omits conflation, renderer update callbacks, hit testing, and destroy hooks. Each would introduce separate ownership and lifecycle decisions and must be specified only when a concrete consumer requires it.

## References

- Candela [ChartValue](../../src/values/chart_value.rs), [ScalarValue](../../src/values/scalar_value.rs), and [PriceValue](../../src/values/price_value.rs).
- Candela [SeriesBuffer](../../src/data/series_buffer.rs), [Observation](../../src/data/observation.rs), and [SeriesIndexMap](../../src/data/series_index_map.rs).
- Candela [autoscale source contract](../../src/scale/price_scale_auto_range_source.rs) and [autoscale coordinator](../../src/scale/price_scale_auto_range_coordinator.rs).
- Candela [RenderScene and primitives](../../src/render/scene.rs), [render module exports](../../src/render/mod.rs), and built-in [line](../../src/render/line_scene.rs), [area](../../src/render/area_scene.rs), and [candlestick](../../src/render/candlestick_scene.rs) builders.
- Upstream [custom-series guide](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/website/docs/plugins/custom_series.md).
- Upstream [ICustomSeriesPaneView and ICustomSeriesPaneRenderer](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/icustom-series.ts#L8-L291).
- Upstream [custom pane-view integration](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/series/custom-pane-view.ts#L85-L218).
