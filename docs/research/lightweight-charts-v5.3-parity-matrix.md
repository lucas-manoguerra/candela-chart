# Lightweight Charts v5.3.0 — exhaustive parity matrix

- Pinned reference: tag `v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- Candela baseline audited: `70976eb6267f6020243fc991e34449d5b2ed04f4`.
- Parent: [#101](https://github.com/lucas-manoguerra/candela-chart/issues/101). Research: [#102](https://github.com/lucas-manoguerra/candela-chart/issues/102).
- This is a status snapshot, not a parity claim. A primitive builder is not equivalent to a complete chart/series API.
- Repository source, public-root-module and upstream attribution findings are tracked in the [Phase 0 source and attribution audit](phase-0-source-attribution-audit.md). It is an evidence log, not completion of the declaration/test reconciliation gate.
- The 211-symbol root-reachable Rust re-export inventory is recorded in [rust-public-api-inventory.md](rust-public-api-inventory.md), with 984 associated declarations indexed in [rust-public-associated-api-inventory.md](rust-public-associated-api-inventory.md); signature-level upstream reconciliation remains open.
- The published v5.3.0 package declaration bundle is independently inventoried in [lightweight-charts-v5.3-public-api-inventory.md](lightweight-charts-v5.3-public-api-inventory.md): 221 top-level declarations with explicit Candela disposition and scenario crosswalk.
- Core published API member signatures are reconciled per method in [lightweight-charts-v5.3-method-signature-crosswalk.md](lightweight-charts-v5.3-method-signature-crosswalk.md).
- Full exact declaration syntax for all 221 published symbols is preserved in [lightweight-charts-v5.3-published-signature-index.md](lightweight-charts-v5.3-published-signature-index.md).
- Every top-level member of all 110 published interfaces is listed in [lightweight-charts-v5.3-interface-member-inventory.md](lightweight-charts-v5.3-interface-member-inventory.md) with inherited or member-specific disposition.
- All public enum variants are reconciled in [lightweight-charts-v5.3-enum-crosswalk.md](lightweight-charts-v5.3-enum-crosswalk.md).
- Existing Rust test names by cited target module are indexed in [lightweight-charts-v5.3-scenario-test-evidence.md](lightweight-charts-v5.3-scenario-test-evidence.md); this does not replace assertion-level conformance review.
- Pinned upstream test/docs/example observations are summarized in [lightweight-charts-v5.3-upstream-behavior-evidence.md](lightweight-charts-v5.3-upstream-behavior-evidence.md).

## Status vocabulary

- **Implemented**: the named behavior has a reusable Rust contract and specification/test evidence; this does not imply its whole upstream API family is complete.
- **Partial**: foundational behavior exists but lifecycle, options, integration, or edge semantics are absent.
- **Missing**: no equivalent reusable capability was found.
- **Incompatible**: intentional behavior difference requiring explicit compatibility decision.
- **N/A by boundary**: browser/DOM/Canvas mechanism; Candela must provide a native-host equivalent where observable behavior matters.

Current disposition tally: **3 Implemented**, **121 Partial**, **73 Missing**. The three Implemented claims are bounded reusable contracts (PF-019 scene composition, PF-020 indexed visible slices, and shared-domain/per-series index publication), not full chart API parity.

## A. Chart instance API and lifecycle

Upstream: `src/api/ichart-api.ts`, `src/model/chart-model.ts`, chart creation/options.

| API / observable behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Independent chart creation and state | No chart instance/model owner | Missing | Instance identity, defaults, isolated state |
| `remove()` and teardown | No chart lifecycle owner | Missing | Series/pane/primitive/subscription/resource cleanup; post-remove behavior |
| `resize(width,height,forceRepaint)` | `ChartLayout` computes geometry | Partial | Stateful resize, invalidation, range preservation, completion |
| `applyOptions()` / `options()` | Narrow scale/layout/style structs | Partial | Full chart option tree, defaults, deep partial merge, validation/readback |
| `takeScreenshot()` | Renderer-neutral scenes only | Partial | Snapshot contract/layer selection; pixels belong to native renderer |
| `addPane/panes/removePane/swapPanes` | Pane geometry/spec only | Partial | Chart-owned pane collection and lifecycle |
| `ChartOptionsBase.addDefaultPane` | `true`; false creates a chart with no implicit pane, and the first explicit `addPane` creates the first pane/index. | Missing |
| `ChartOptionsBase.defaultVisiblePriceScaleId` | `right`; implicit series use this scale unless their series options explicitly set `priceScaleId`; changing the default affects subsequently created implicit series. | Missing |
| `priceScale()` / `timeScale()` | Scale primitives | Partial | Chart-bound API handles and ownership |
| `setCrosshairPosition/clearCrosshairPosition` | Crosshair state/data resolution | Partial | External chart-level positioning via series/time/price |
| `paneSize()` | Pane layout rectangles | Partial | Chart-owned query semantics |
| `horzBehaviour()` | Fixed time domain types | Missing | Custom horizontal-scale behavior contract |
| Click/double-click/crosshair subscriptions | Crosshair and input primitives, no event bus | Partial | Event payloads, subscription identity, unsubscribe and teardown |
| Hovered item/event payload | Drawing/price-line hit tests | Partial | Unified series/primitive/object ownership and pane metadata |
| `autoSizeActive()`, `chartElement()` | Browser ResizeObserver/DOM | N/A by boundary | Native host sizing and surface handles |

## B. Series API, data lifecycle, and built-in series

Upstream: `src/api/iseries-api.ts`, `src/model/data-layer.ts`, `src/model/series.ts`, `src/model/series-options.ts`.

| API / behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Typed series identity, create/remove | `SeriesBuffer`, scene builders; no chart series owner | Partial | Stable IDs, ownership, attach/detach, transactional removal |
| setData() replacement | SeriesBuffer, ChartModel, ChartDataLayer; ChartModel::set_series_data atomically replaces multiple typed series and rebuilds one shared domain/index set | Partial | Upstream chart/series option semantics, logical-index compaction and pane-view cache invalidation before crosshair recomputation remain incomplete; revisioned full-replacement notifications now exist |
| SeriesOptionsCommon.autoscaleInfoProvider reset | AutoScaleSource primitives only | Missing | Custom provider changes autoscale; setting undefined must restore the default provider and prior price-coordinate mapping |
| Data mutation during active gesture | No chart-owned gesture/data compensation coordinator | Missing | Append/prepend during drag, left-edge clamp, kinetic fling or animated scroll preserves anchor, velocity and final target |
| `update()` append/latest replace and `historicalUpdate` corrections | `SeriesBuffer` preview/apply plans, `ChartModel::update_series` and `ChartModel::update_series_historical`; heterogeneous live batches append shared tail coordinates once, while historical correction batches prepare the virtual domain and all affected indexes once before publication | Partial | Viewport compensation, whitespace reconciliation across replacements, renderer invalidation and full upstream event lifecycle remain incomplete; typed revisioned scopes now distinguish incremental and historical changes |
| Historical update flag | SeriesBuffer historical preview/apply plans; ChartModel single-series and atomic multi-series historical correction APIs | Partial | Exact upstream historical-update option semantics, event callback parity and viewport compensation |
| `pop(count)` | ChartDataLayer typed scalar/volume/OHLC tail removal with shared-domain and index reconciliation; ChartModel exposes typed pop APIs | Partial | Exact public return/readback semantics and data-change callback parity |
| `data()` / `dataByIndex()` | Buffer/index map | Partial | Public readback, mismatch direction and whitespace semantics |
| `barsInLogicalRange()` | `SeriesIndexMap`, visible-range mapping | Partial | Exact before/after counts and empty boundaries |
| Data-change notifications (full/update/historical) | ChartModel::data_changes_since; bounded revisioned journal with typed scope, before/after domain lengths, affected series and inclusive logical range; ChartRenderInvalidation coalesces renderer work | Partial | Callback subscriptions, renderer execution/cache integration, viewport compensation and upstream event lifecycle |
| Series type/order and `setSeriesOrder` | Scene insertion order | Partial | Public series ordering and z-order |
| `moveToPane/getPane` | Pane geometry only | Partial | Runtime membership transfer and scale reassignment |
| Series `applyOptions/options` | Focused renderer styles | Partial | Full common/type-specific option maps, defaults, merge, readback |
| Visibility and hit-test tolerance | ChartModel-owned visibility, bounded independent visibility journal and renderer invalidation plan; `series-visibility-invalidation.md` | Partial | Frontend draw/hit-test, crosshair candidate filtering, marker lifecycle and hit-test tolerance options |
| Per-series price-scale assignment | Price transform primitives | Partial | Left/right/overlay registry and series ownership |
| Price formatter / price-coordinate conversion | Formatters and transforms | Partial | Attached series scale API semantics |
| Last-value data/labels | Price-axis marker scenes | Partial | Last-bar/last-visible modes and labels |
| Price-line create/remove/list | PriceLine and collection | Partial | Exact series-owned API and complete lifecycle |
| Series primitive attach/detach | Custom-series spec | Partial | Primitive attach params, views, hit tests, events, cleanup |
| Candlestick | OHLC + candlestick scene | Partial | Full options, per-point colors, wick/border, markers and lifecycle |
| OHLC Bar | OHLC + bar scene | Partial | Full options/data/series lifecycle |
| Line | Scalar + line scene (straight/step-after) | Partial | All line types/styles, markers, animation, per-point options |
| Area | Area scene | Partial | Gradient variants, inversion and baseline semantics |
| Baseline | Baseline scene | Partial | Full top/bottom gradients, base value and options |
| Histogram | Histogram scene, volume values | Partial | Per-point color, base, scale and series lifecycle |
| Whitespace data | Observation/shared time domain | Partial | Exact public data representation and all lifecycle semantics |
| Series markers | Time/price axis marker scene builders | Partial | Marker API, shape/position options, ownership and interaction |
| Custom series | `custom-series-extension.md` | Partial | Renderer lifecycle, custom data, whitespace, price-value builder, hit test |

The v5.3.0 common series options include title, visibility, price-scale ID, hit-test tolerance, last-value visibility, price-line visibility/source/style, price format, baseline options, autoscale provider and conflation controls. Type-specific groups cover candle colors/borders/wicks, bar open/thin bars, line/area/baseline line type and markers, baseline value/gradients, histogram base/color and custom-series color. Rust style structs are focused scene inputs, so complete options parity is **partial**.

## C. Time data, horizontal scale, and chart modes

Upstream: `src/api/itime-scale-api.ts`, `src/model/time-data.ts`, `src/model/time-scale.ts`, `src/model/horz-scale-behavior-time/*`.

| API / behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| UTC timestamp and business-day types | `UtcTimestamp`, `CalendarDate` | Partial | Upstream also accepts strict `YYYY-MM-DD` strings and has explicit type guards; verify conversion and public input compatibility |
| Intraday seconds/timezone semantics | Jiff-backed time formatting | Partial | Full normalization, timezone and DST behavior |
| Custom horizontal time type | No generic behavior trait | Missing | User-defined ordering/key/formatting |
| Mixed time formats across series | Shared domain rejects incompatible domains | Incompatible | Pin upstream behavior and document compatibility policy |
| Shared sorted time domain/per-series indices | SharedTimeDomain, SeriesIndexMap, ChartDataLayer; single and batched replacements publish buffers/domain/indexes transactionally | Implemented | Full chart event/lifecycle integration and public API parity remain open |
| `scrollPosition/scrollToPosition/scrollToRealTime` | Viewport/right-offset primitives | Partial | Public query, animated transition and cancellation |
| Visible time/logical range get/set | `TimeScale`, `VisibleLogicalRange` | Partial / Implemented for logical primitive | Time clamping and chart API/event semantics |
| `resetTimeScale/fitContent` | Viewport fit/reset | Partial | Chart-wide series extent and option defaults |
| Logical/time/pixel conversion | `HorizontalScaleTransform`, `TimeScale` | Partial | Public chart API and exact rounding edges |
| `timeToIndex(findNearest)` | Shared domain lookup | Partial | Exact next-newer and before/after clamping semantics |
| Scale width/height and size subscriptions | Layout primitives, no event bus | Partial | Chart-owned query and size-change notifications |
| Visible time/logical range subscriptions | No event bus | Missing | Null transitions and unsubscribe behavior |
| Bar spacing, min/max spacing | `BarSpacingConstraints` | Partial | Full options merge/defaults |
| Right offset bars/pixels | `RightOffsetMode`, viewport | Partial | Chart-level integration |
| Fixed left/right edges | `HorizontalEdgeConstraints` | Partial | Full option precedence and degenerate domains |
| rightBarStaysOnScroll | Viewport zoom policy | Partial | Chart-level option integration |
| New-bar/whitespace range shift | Viewport data-update policy | Partial | End-to-end data-layer integration |
| Lock visible range on resize | No complete chart resize model | Partial | Exact resize preservation |
| Kinetic scroll/animated scale transitions | None | Missing | Clock, interpolation, cancellation and tests |
| Time ticks and axis formatting | Candidate/mark builders and formatter | Partial | Full options, locale and renderer integration |
| Time-scale data conflation | None | Missing | Density thresholds, caches and reducer semantics |
| Standard time chart | Time primitives | Partial | Chart instance and series composition |
| Yield-curve chart mode | No numeric/yield horizontal scale | Missing | Yield scale behavior and formatting |
| Options chart mode | No price-based horizontal scale | Missing | Numeric horizontal domain/conversions |
| Custom horizontal scale | None | Missing | Extension contract |

## D. Price scales and autoscaling

Upstream: `src/api/iprice-scale-api.ts`, `src/model/price-scale.ts`, `src/model/price-scale-conversions.ts`.

| API / behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Normal/log/percentage/indexed transforms | `PriceTransform`, `PriceScaleMode` | Partial | Public chart/series integration |
| Inverted scales and shared logical/pixel geometry | `PriceScale`, `PriceCoordinate` | Partial | Chart/pane ownership |
| Per-series reference values | `VisibleSeriesPriceRange` | Partial | Attached series-scale lifecycle |
| Visible-range autoscale aggregation | `PriceRangeAccumulator`, `PriceScaleAutoRange` | Partial | Include all markers/custom-series sources |
| Source pixel margins/degenerate ranges | `PriceScaleAutoRange` | Partial | Chart invalidation integration |
| Autoscale fallback/retention | `PriceScaleAutoRangeCoordinator` | Partial | Per-pane/per-scale owner |
| `applyOptions/options` | `PriceScaleOptions` | Partial | All option fields/defaults/merge |
| `setVisibleRange/getVisibleRange/setAutoScale` | Price range/state | Partial | Public manual-range and autoscale transitions |
| Left/right/overlay scale registry | Reusable transforms; no registry | Partial | Per-pane IDs, creation and assignment |
| Overlay scale defaults/lifecycle | None | Missing | Create/query/remove overlay scales |
| Manual axis scroll/scale/wheel | Interaction/router/state primitives | Partial | Chart event capture and mode-specific rules |
| Price format/ticks/custom formatter | Formatter/tick builders | Partial | Custom callback and batch formatter |
| Autoscale info provider | None | Missing | User callback composition and error isolation |
| Scale margins, edge marks, label collision | Scale margins/edge marks/layout | Partial | Full option and runtime integration |

## E. Panes and layout

Upstream: `src/api/ipane-api.ts`, `src/model/pane.ts`, `src/model/chart-model.ts`.

| API / behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Weighted pane geometry/minimum height | `ChartLayout`, `PaneSpec` | Partial | Stateful runtime collection |
| add/list/remove/swap panes | No chart model | Missing | Stable pane IDs, lifecycle and order |
| Height set/get and move/index | Layout rectangles/IDs | Partial | Mutable runtime API and index semantics |
| Get pane series | No series collection | Missing | Series ownership/enumeration |
| Preserve empty pane | No lifecycle owner | Missing | Empty pane policy |
| Stretch factor | Weighted `PaneSpec` | Partial | Mutable API and exact allocation semantics |
| Pane price scale lookup | Scale primitives | Partial | Per-pane scale registry |
| Pane primitive attach/detach | No complete primitive lifecycle | Missing | Attached context, render/update/hit test/cleanup |
| Pane DOM element | Browser-only | N/A by boundary | Native pane handle if required |
| Separator drag/resize | Layout geometry only | Partial | Interaction state and adjacent pane resize |
| Pane separator option API | No chart layout options model | Missing | LayoutPanesOptions.enableResize default true; separatorColor and separatorHoverColor defaults; hover feedback and disabled-drag semantics |
| Shared horizontal domain, independent vertical scales | Shared time/scale primitives | Partial | Chart-owned composition |

## F. Crosshair, pointer events, and interaction

Upstream: `src/model/crosshair.ts`, `src/model/magnet.ts`, `src/model/chart-model.ts`, `src/gui/*widget.ts`.

| API / behavior | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Normal/Magnet/MagnetOHLC/Hidden | `CrosshairMode`, state and magnet selection | Partial | Chart event integration |
| Exact per-series data at cursor | `resolve_series_data` | Partial | Immutable chart-wide event payload |
| Visible-series index snapping | Crosshair index snap | Partial | Hidden-series option/filter semantics |
| Crosshair scene | `CrosshairSceneBuilder` | Partial | Renderer integration/options |
| External set/clear crosshair | Crosshair state primitives | Partial | Chart-level API and series conversion |
| Click/double-click and pointer enter/leave | No unified event bus | Missing | Pointer event model and subscriptions |
| Hover hit-test taxonomy | Drawing/price-line hit tests | Partial | Unified priority/z-order/owner metadata |
| Drag/pan/wheel/axis scaling | Viewport/price-scale routers | Partial | Engine-level arbitration and option gates |
| Touch pan/pinch | None | Missing | Multi-pointer state and cancellation |
| Kinetic scrolling | None | Missing | Velocity model and deterministic animation |
| Cross-chart time/crosshair synchronization | No coordinator | Missing | Sync contract and feedback-loop prevention |
| Pointer capture/cancel lifecycle | Individual routers | Partial | Unified tool/chart teardown lifecycle |
| Keyboard/accessibility policies | No engine command model | Missing | Engine-independent commands; native accessibility in host |
| Scroll/scale options | No chart options model | Missing | Mouse wheel, drag, touch and pinch option matrix |

## G. Markers, primitives, custom series, and extensions

Upstream: `src/api/iseries-primitive-api.ts`, `src/api/ipane-primitive-api.ts`, `src/model/iseries-primitive.ts`, `src/model/ipane-primitive.ts`, `src/api/iprice-line.ts`, marker plugin.

| Capability | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Custom price lines/collections | PriceLine, collection, coordinate resolution, hit tests | Partial | Exact series-owned API/options/lifecycle |
| Series markers | Axis marker scene builders | Partial | Marker model/API/shapes/position/interaction |
| Series primitive lifecycle | Custom series spec only | Missing | Attach params, views, axis views, update, events, hit test, detach |
| Pane primitive lifecycle | None | Missing | Pane context, renderer, hit-test, hover, z-order and detach |
| Primitive z-order/background/hover metadata | Scene order | Partial | Full upstream priority and metadata |
| Custom series renderer/data/autoscale | `custom-series-extension.md` | Partial | Public custom view lifecycle, data and price-value hooks |
| Custom horizontal-scale plugin | None | Missing | Key, ordering, formatting and conversion behavior |
| Primitive axis views | Axis marker scenes | Partial | User-provided axis view and invalidation |
| Drawing tool registry | `DrawingToolRegistry`, drawing state/model | N/A to LWC API; product extension | Separate Supercharts analysis matrix; not counted as LWC parity |

## H. Formatting, localization, visual options, export

Upstream: localization/layout/grid/scale options, formatters and renderer option contracts.

| Capability | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Price/volume/percentage formatting | Price, volume, percentage formatters | Partial | Exact minMove/base/precision and custom callback |
| Locale profiles/grouping | LocaleProfile, NumberFormat | Partial | Full locale catalog/CLDR semantics |
| Time/date/timezone formatting | Jiff-backed axis formatter | Partial | Full localization/timezone/custom callback |
| Chart localization options | Formatter primitives | Partial | Complete chart-level localization contract |
| Background/font/text layout | No full chart options | Missing | Solid/gradient backgrounds and font options |
| Grid visibility/colors/styles | Grid scene builder | Partial | Full option defaults and axis-specific settings |
| Crosshair/axis visual options | Scene styles and axis layout | Partial | Full option fields/defaults |
| Watermarks | None | Missing | Watermark model and scene |
| Last-price animation | No animation system | Missing | Disabled/continuous/on-update behavior |
| Full series visual options | Focused renderer styles | Partial | All option maps and per-point styling |
| Screenshot/export | No concrete renderer in this crate | Partial | Engine snapshot contract; pixel encoding in candela |
| Device pixel ratio/canvas | Backend/host specific | N/A by boundary | Native renderer owns DPI and pixel sizing |
| Font measurement | Time-axis layout accepts measured widths | Partial | Unified renderer metrics for all text/layout |

| Layout color space selection | sRGB default; optional Display-P3 at chart creation | Missing | LayoutOptions.colorSpace and host renderer color-space contract |
| Ordered custom color parser chain | No custom parser API | Missing | LayoutOptions.colorParsers tries parsers in order; null means continue; creation-time option |
| ColorSpace public type | No Rust enum | Missing | srgb and display-p3 values |
| CustomColorParser callback | No parser callback trait | Missing | color String to Option<Rgba> semantics and ordered fallback |
| Rgba callback result | Color RGBA primitive | Partial | Exact [r,g,b,a] channel ranges (RGB 0-255, alpha 0-1) and conversion semantics |
## I. Performance, memory, invalidation, correctness

Upstream: chart model/data layer/series/time scale/renderers and tests.

| Capability | Rust evidence | Status | Gap / conformance work |
|---|---|---|---|
| Shared sorted domain/index maps | SharedTimeDomain, SeriesIndexMap | Partial | Full chart data layer transactions |
| Binary-search visible slices | Scenario `PF-020`; `src/data/series_index_map.rs` (`lower_bound`, `upper_bound`, `observation_range` use `slice::partition_point`); `tests/series_index_map.rs`: `maps_sparse_series_in_both_directions`, `maps_each_series_independently_over_the_same_domain`, `rebuilding_after_historical_insertion_updates_shifted_indices` | Implemented | End-to-end multi-series benchmarks and chart-owned data coordinator |
| Allocation-aware scene composition | Scenario `PF-019`; `src/render/scene.rs` (`RenderScene::append_scene` moves commands via `Vec::append`); inline `append_scene_moves_validated_commands_in_order`; `tests/render_scene_composition.rs`: `distinct_series_builders_append_to_one_scene_and_keep_their_layers`, `sorting_composed_series_is_stable_within_each_layer` | Implemented | Chart-wide scene cache/invalidation |
| Selective invalidation levels | No chart invalidation model | Missing | Data/scale/layout/overlay/interaction levels |
| Visible-range geometry preparation | Selected builders accept visible slices | Partial | Uniform all-series adapter |
| Data conflation | None | Missing | Threshold/cache/reducer and semantic tests |
| Incremental chart-wide updates | Buffer/viewport primitives | Partial | Atomic series/domain/scale/pane transaction |
| Renderer resource reuse | Renderer in candela | N/A by boundary | Backend cache/resource lifecycle in candela |
| Chart/series/primitive teardown safety | No chart owner | Partial | Lifecycle/leak tests |
| Benchmarks | `benches/price_scale.rs`, Divan guide | Partial | Data/time/scene/crosshair/drawing/panes/update benchmarks |
| Property testing | Scale properties | Partial | Time/data/update/pane/interaction invariants |
| Golden images | No concrete renderer | N/A by boundary | Renderer regression tests in candela |
| Update/event conflation | No scheduler | Missing | Runtime-owned coalescing/backpressure |

## J. Public method inventory from pinned v5.3.0 declarations

This checklist must be reconciled with the tagged package export graph, including option types, enums, aliases, callbacks and deprecated exports.

### `IChartApiBase`
- [ ] `remove`, `resize`
- [ ] `addCustomSeries`, `addSeries`, `removeSeries`
- [ ] `subscribeClick/unsubscribeClick`
- [ ] `subscribeDblClick/unsubscribeDblClick`
- [ ] `subscribeCrosshairMove/unsubscribeCrosshairMove`
- [ ] `priceScale`, `timeScale`, `applyOptions`, `options`
- [ ] `takeScreenshot`
- [ ] `addPane`, `panes`, `removePane`, `swapPanes`
- [ ] `autoSizeActive`, `chartElement`
- [ ] `setCrosshairPosition`, `clearCrosshairPosition`, `paneSize`, `horzBehaviour`

### `ISeriesApi`
- [ ] `priceFormatter`, `priceToCoordinate`, `coordinateToPrice`, `barsInLogicalRange`
- [ ] `applyOptions`, `options`, `priceScale`
- [ ] `setData`, `update`, `pop`, `dataByIndex`, `data`
- [ ] `subscribeDataChanged/unsubscribeDataChanged`
- [ ] `createPriceLine`, `removePriceLine`, `priceLines`
- [ ] `seriesType`, `lastValueData`, `attachPrimitive`, `detachPrimitive`
- [ ] `moveToPane`, `seriesOrder`, `setSeriesOrder`, `getPane`

### `ITimeScaleApi`
- [ ] `scrollPosition`, `scrollToPosition`, `scrollToRealTime`
- [ ] `getVisibleRange`, `setVisibleRange`, `getVisibleLogicalRange`, `setVisibleLogicalRange`
- [ ] `resetTimeScale`, `fitContent`
- [ ] `logicalToCoordinate`, `coordinateToLogical`, `timeToIndex`, `timeToCoordinate`, `coordinateToTime`
- [ ] `width`, `height`
- [ ] Visible time/logical range and size subscribe/unsubscribe pairs
- [ ] `applyOptions`, `options`

### `IPriceScaleApi`
- [ ] `applyOptions`, `options`, `width`, `setVisibleRange`, `getVisibleRange`, `setAutoScale`

### `IPaneApi`
- [ ] `getHeight`, `setHeight`, `moveTo`, `paneIndex`, `getSeries`, `getHTMLElement`
- [ ] `attachPrimitive`, `detachPrimitive`, `priceScale`
- [ ] `setPreserveEmptyPane`, `preserveEmptyPane`, `getStretchFactor`, `setStretchFactor`
- [ ] `addCustomSeries`, `addSeries`

### Other interfaces
- [ ] `IPriceLine.applyOptions/options`
- [ ] Custom series: custom data/whitespace, default options, renderer creation/update, price-value builder, visible range, hit-test metadata and lifecycle
- [ ] Series primitive: attached params, update request, pane/axis views, hit testing, hover/click, z-order, detach
- [ ] Pane primitive: attached params, renderer/view lifecycle, hit testing, hover metadata, z-order, detach
- [ ] Marker plugin: data model, collection updates, shapes/positions, axis views, lifecycle
- [ ] Full chart/series/time/price/pane/crosshair/localization/grid option field inventory, enums, custom callbacks and deprecated aliases

## K. Post-Lightweight-Charts analysis extension inventory

These are Candela product features beyond the Lightweight Charts API and must never be counted as upstream parity. Pin a separate dated/versioned Supercharts analysis reference before claiming parity.

| Capability | Rust evidence | Status | Next work / owner |
|---|---|---|---|
| Built-in technical indicators | RSI, SMA, EMA, MACD | Partial | Expand trend/momentum/volatility/volume catalog; validate formulas |
| Typed parameters/defaults/multi-output | Individual periods; MACD output bundle | Partial | Generic typed study configuration/output contract |
| Overlay/separate pane orchestration | Pane geometry primitives | Partial | Engine-level series/pane/scale composition |
| Custom native Rust indicators | No stable extension contract | Missing | Deterministic typed extension API, incremental updates/revisions/error isolation |
| User script indicators | None | Deferred | Separate security decision; no arbitrary code execution initially |
| Indicator catalog/search/settings | None | Missing | Engine metadata in candela-chart; GPUI UI in candela |
| Drawing object model | Drawing model/registry/state manager | Partial | Compare pinned tool catalog and behavior |
| Trend/horizontal/vertical lines/rays | Generic DrawingTool | Partial | Exact geometry, anchors, handles, snap and render |
| Channels/parallel tools | Generic geometry | Partial | Multi-anchor constraints and hit testing |
| Fibonacci families | No complete catalog | Missing | Levels, labels, anchors and editing |
| Text/notes/shapes/measurements | Generic drawing model | Partial | Tool catalog, text layout and measurement semantics |
| Select/move/resize/lock/hide/delete | Drawing edit/state primitives | Partial | Full per-tool interaction state machine |
| Magnet/snap and anchors | Crosshair magnet and DrawingAnchor | Partial | Drawing-specific snap sources and time/logical/price/pane/scale anchors |
| Z-order/groups/object tree | Drawing registry/state manager | Partial | Stable identity, groups and object management |
| Native Draw toolbar/shortcuts | None | Missing | GPUI toolbar, commands, shortcuts and settings in candela |
| Layouts/templates/persistence | No chart workspace model | Missing | App/storage requirements after engine contracts |
| Alerts/analysis annotations | Price-line primitives | Missing | Separate analysis-only scope |

### Explicit product exclusions

- Order execution, order routing, brokerage trading connectivity and positions/orders management.
- Paper trading/simulation.
- Replay / Bar Replay.
- Strategy execution and backtesting.

Market-data ingestion is a separate Candela subsystem. The chart engine consumes validated series data and does not own exchange order APIs.

## L. Rust dependency assessment

Current dependency graph at the audit baseline:

| Crate | Current role | Decision |
|---|---|---|
| `euclid 0.22.14` | Typed 2D geometry/coordinate units | Keep; directly reduces coordinate-space mistakes |
| `jiff 1.1.0` | Calendar/timezone/time formatting | Keep pending timezone/DST conformance; avoid duplicate time stacks |
| `thiserror 2.0.21` | Typed errors | Keep; low-cost clear error contracts |
| `divan 0.1.21` | Benchmarks | Keep; already used |
| `proptest 1.9.0` | Property tests | Keep; useful for transforms/invariants |

Candidates are evaluation targets, not adoption decisions. Before adoption verify exact version, license/SPDX, maintenance signal, MSRV (workspace target Rust 1.100.1), features, transitive graph, allocation behavior and measured benefit.

| Candidate | Potential value | Trade-offs / gate |
|---|---|---|
| `smallvec` | Inline common small collections | Larger inline structs; benchmark hot-path cardinalities |
| `slotmap` / `generational-arena` | Stable IDs and stale-handle detection | Compare against typed IDs + Vec/map; avoid unneeded storage policy |
| `rstar` | Spatial index for many drawings/markers | Index update and memory costs; adopt only after hit-test profiling |
| `rayon` | Parallel independent visible-series preparation | Scheduling/contension/determinism; likely not useful for small frames |
| `rust_decimal` | Exact decimal input/financial formatting | Chart geometry remains float; conversion/API cost |
| `serde` | Drawing/config snapshot serialization | Public schema stability and feature footprint |
| `criterion` | Statistical benchmarks | Divan already exists; avoid duplicate harness without clear gap |
| `chrono` / `time` | Alternative date/time interop | Duplicate time stack; Jiff already owns current use |
| `indexmap` | Stable insertion-order maps | Vec + map may be simpler/faster for narrow needs |
| `parking_lot` / concurrent containers | Shared concurrent state | Prefer single-writer/immutable snapshots; no speculative locks |

No GUI, windowing, GPU, or concrete rendering dependency belongs in candela-chart. Every production dependency must have a clear owner and measurable benefit.

## M. Dependency-ordered implementation backlog

Deliver broad cohesive subsystem PRs containing implementation, specs, tests, docs and relevant benchmarks. Avoid trivial PR fragmentation, but do not mix unrelated ownership boundaries.

1. **Chart model + data layer + series lifecycle:** atomic chart-owned series/time-domain ownership; replace/update/historical update/pop/readback; validation and event snapshots.
2. **Built-in series completion:** all six types, full options/defaults, markers, visibility/order, scale binding and last-value semantics.
3. **Time-scale API and transition lifecycle:** public queries/mutations, subscriptions, animations/kinetic scrolling, resize preservation and clamping.
4. **Price-scale registry/public API:** per-pane left/right/overlay lifecycle, options, series assignment, autoscale and formatters.
5. **Pane runtime:** add/remove/reorder/move/resize, preserve-empty, scale collections and shared horizontal domain.
6. **Unified events/interactions:** crosshair events, click/double-click, pointer/touch/pinch, cancellation, hover and chart synchronization.
7. **Extension lifecycle:** series/pane primitives, custom series, custom horizontal scale and autoscale extension.
8. **Options/formatting/presentation:** complete chart/series/scale/crosshair/localization/grid/watermark/animation options.
9. **Performance architecture:** invalidation, visible-range preparation, conflation, caches, lifecycle and representative benchmarks.
10. **Analysis extensions:** built-in/custom indicator contracts and drawing-tool semantics; native app workflows remain in candela.
11. **Supercharts analysis-only parity:** pin a separate product baseline; retain trading exclusions.

## N. Conformance gate

- [ ] Reconcile the complete tagged package export graph, including option fields, enums, aliases, callbacks, plugin interfaces and deprecated exports.
- [ ] Every behavior row cites a pinned upstream source/doc and an observable test.
- [ ] Every Implemented row cites Rust API/module and spec/test evidence.
- [ ] Partial rows enumerate missing semantics; incompatible rows have ADR and explicit acceptance.
- [ ] Browser-only APIs map to native host equivalents or explicit N/A boundary.
- [ ] Property tests cover transforms, ordering, updates, ranges and state transitions.
- [ ] Public API integration tests cover lifecycle and subscriptions.
- [ ] Renderer golden tests belong in candela once a backend exists.
- [ ] Lifecycle tests cover chart/series/pane/primitive/subscription teardown.
- [ ] Benchmarks cover large histories, dense visible ranges, frequent updates, many series/panes, crosshair, drawing hit tests and scene composition.
- [ ] Rust 1.100.1 tests, Clippy `-D warnings`, fmt, docs and diff check pass.

A 100% parity claim is prohibited while any applicable API or behavior remains missing, partial, incompatible without accepted deviation, or unevaluated.


## O. Package entrypoint exports and additional public option families

Pinned upstream entrypoint: `src/index.ts`. This is a separate check against interface methods: public package exports also include chart constructors, type guards, enums, built-in definitions and plugins.

| Export family | v5.3.0 public exports / behavior | Rust evidence | Status / work |
|---|---|---|---|
| Standard chart constructor | `createChart`, `createChartEx`, `defaultHorzScaleBehavior`, `IChartApi`, `ChartOptions` | No chart instance API | Missing; implement native chart model/constructor contract without DOM container argument |
| Specialized chart constructors | `createYieldCurveChart`, `createOptionsChart` | No equivalent scale modes | Missing; depends on custom/numeric horizontal-scale design |
| Version | `version()` | Crate package version | Partial; define public engine version contract only if compatibility requires it |
| Built-in series definitions | `LineSeries`, `BaselineSeries`, `AreaSeries`, `BarSeries`, `CandlestickSeries`, `HistogramSeries` | Scene builders for same six visual families | Partial; definitions/options/data lifecycle absent |
| Custom-series defaults and types | `customSeriesDefaultOptions`, `ICustomSeriesPaneView`, `ICustomSeriesPaneRenderer`, `CustomBarItemData`, `CustomData`, `CustomSeriesHitTestResult` | Custom-series extension specification | Partial; typed Rust equivalent and runtime lifecycle needed |
| Time helpers/types | `Time`, `UTCTimestamp`, `BusinessDay`, `isBusinessDay`, `isUTCTimestamp`, `TickMarkType`, `TickMarkWeight` | UtcTimestamp, CalendarDate, TimePoint | Partial; public type/guard equivalence and tick classification |
| Public enums | `LineStyle`, `LineType`, `TrackingModeExitMode`, `CrosshairMode`, `MismatchDirection`, `PriceScaleMode`, `PriceLineSource`, `LastPriceAnimationMode`, `ColorType` | CrosshairMode, PriceScaleMode, StrokePattern and other narrow enums | Partial; enumerate values and behavior; missing line types/track mode/mismatch etc |
| Watermark plugins | `createTextWatermark`, `createImageWatermark`, `getPane`, `applyOptions`, `detach` | No watermark model, plugin lifecycle or image resource owner | Missing; native scene primitive contract and image resource loading/teardown are host responsibilities |
| Marker plugins | `createSeriesMarkers`, `createUpDownMarkers` | Axis marker scene builders | Partial; complete marker collections, plugin lifecycle and options |
| Price-line public interface | `IPriceLine.applyOptions/options` | PriceLine and collection | Partial; API parity and series ownership |

### Chart option family inventory

The public `ChartOptionsImpl` composes several independent option groups. Current Rust has focused options for layout, scales and scene builders, but no complete chart options aggregate or deep-partial merge contract.

- [ ] Width/height and auto-size behavior.
- [ ] Layout: solid/gradient background, text color, font family/size, attribution logo, color space, custom color parsers, pane separator options.
- [ ] Grid: horizontal/vertical line visibility, color and style.
- [ ] Crosshair: mode, vertical/horizontal line styles, labels, snapping to hidden series indices.
- [ ] Time scale: spacing/offset, edge locks, resize lock, visibility/borders/ticks, seconds/time visibility, range-shift policies, uniform distribution, label limits, conflation options.
- [ ] Left/right price scales: visibility, mode, inversion, alignment, margins, borders, ticks, minimum width, edge tick marks, density and label policy.
- [ ] Overlay price-scale defaults.
- [ ] Localization: locale, date format, price/percentage/time formatters and tickmark formatters.
- [ ] Interaction gates: mouse wheel, pressed mouse move, horizontal/vertical touch, pinch, axis scaling and tracking-mode exit.
- [ ] Kinetic scroll and animation settings where exposed by the public API.

### Series and extension option inventory

- [ ] Full common series options and every per-type field from `SeriesOptionsMap`.
- [ ] Price format built-ins/custom callbacks, precision, minMove/base, batch tickmark formatting.
- [ ] Autoscale provider callback and source margins.
- [ ] Conflation threshold/custom series reducer behavior.
- [ ] Primitive pane-view z-order, renderer hit-test result, cursor metadata and hovered object IDs.
- [ ] Watermark text/image options and lifecycle.
- [ ] Marker plugin position/shape/size/color/text/visibility and update semantics.

This section was added after inspecting the pinned package entrypoint and option declaration files. Phase 0 remains open until every exported declaration and every nested option field has a reconciled status and conformance test strategy.


## P. Nested option fields and pinned defaults — field-level pass

The following inventories are transcribed from the pinned v5.3.0 declaration/default modules. They are reference data, not Candela defaults. Where the upstream default is conditional or comes from a runtime environment, that is called out. Rust parity requires both the field and its merge/validation behavior.

### Chart-level options

Reference: `src/model/chart-model.ts`, `src/api/options/chart-options-defaults.ts`.

| Option path | Fields / v5.3.0 default | Rust status |
|---|---|---|
| Chart dimensions | `width=0`, `height=0`, `autoSize=false` | Missing chart-level aggregate |
| Layout | See layout table below; default layout object | Partial primitives |
| Left price scale | Default `visible=false`; other fields inherit price-scale defaults | Partial |
| Right price scale | Default `visible=true`; other fields inherit price-scale defaults | Partial |
| Default visible price-scale ID | `right` | Missing |
| Overlay price scales | Overlay options inherit scale defaults, excluding visible/autoscale control | Missing registry |
| Time scale | See time-scale table; default time-scale object | Partial |
| Crosshair | `mode=Magnet`; vertical/horizontal lines each `color=#9598A1,width=1,style=LargeDashed,visible=true,labelVisible=true,labelBackgroundColor=#131722`; `doNotSnapToHiddenSeriesIndices=false` | Partial |
| Grid | Vertical and horizontal lines each `color=#D6DCDE,style=Solid,visible=true` | Partial |
| Handle scroll | `mouseWheel=true,pressedMouseMove=true,horzTouchDrag=true,vertTouchDrag=true` | Missing chart option gates |
| Handle scale | `mouseWheel=true,pinch=true,axisPressedMouseMove.time=true,axisPressedMouseMove.price=true,axisDoubleClickReset.time=true,axisDoubleClickReset.price=true` | Partial input primitives |
| Kinetic scroll | `mouse=false,touch=true` | Missing |
| Tracking mode | `exitMode=OnNextTap` | Missing |
| Localization | Locale defaults to browser language client-side (empty in non-browser); `dateFormat='dd MMM yy'`; formatter callbacks default absent | Partial |
| Add default pane | `true` | Missing |
| Hovered series on top | `true` | Missing |

### Time-scale option fields and defaults

Reference: `src/model/time-scale.ts`, `src/api/options/time-scale-options-defaults.ts`.

| Field | v5.3.0 default | Rust status |
|---|---:|---|
| `rightOffset` | 0 | Implemented primitive |
| `rightOffsetPixels` | unset | Implemented primitive |
| `barSpacing` | 6 | Implemented primitive |
| `minBarSpacing` | 0.5 | Implemented primitive |
| `maxBarSpacing` | 0 (no explicit max) | Implemented primitive |
| `fixLeftEdge` / `fixRightEdge` | false / false | Implemented primitive |
| `lockVisibleTimeRangeOnResize` | false | Partial |
| `rightBarStaysOnScroll` | false | Implemented policy |
| `borderVisible` / `borderColor` | true / `#2B2B43` | Partial scene integration |
| `visible` | true | Partial |
| `timeVisible` / `secondsVisible` | false / true | Partial |
| `shiftVisibleRangeOnNewBar` | true | Implemented update policy |
| `allowShiftVisibleRangeOnWhitespaceReplacement` | false | Implemented update policy |
| `ticksVisible` | false | Partial |
| `tickMarkMaxCharacterLength` | unset | Missing |
| `uniformDistribution` | false | Partial tick selection |
| `minimumHeight` | 0 | Missing option integration |
| `allowBoldLabels` | true | Missing |
| `ignoreWhitespaceIndices` | false | Partial; domain currently counts whitespace coordinates |
| `enableConflation` | false | Missing |
| `conflationThresholdFactor` | 1 | Missing |
| `precomputeConflationOnInit` | false | Missing |
| `precomputeConflationPriority` | `background` | Missing |

### Price-scale option fields and defaults

Reference: `src/model/price-scale.ts`, `src/api/options/price-scale-options-defaults.ts`.

| Field | v5.3.0 default | Rust status |
|---|---:|---|
| `autoScale` | true | Implemented primitive |
| `mode` | Normal | Implemented primitive |
| `invertScale` | false | Implemented primitive |
| `alignLabels` | true | Partial/implemented layout primitive |
| `scaleMargins.top/bottom` | 0.2 / 0.1 | Implemented primitive |
| `borderVisible` / `borderColor` | true / `#2B2B43` | Partial |
| `textColor` | unset | Partial |
| `entireTextOnly` | false | Missing |
| `visible` | false for base scale defaults; right scale overrides to true | Partial |
| `ticksVisible` | false | Partial |
| `minimumWidth` | 0 | Missing |
| `ensureEdgeTickMarksVisible` | false | Implemented primitive |
| `tickMarkDensity` | 2.5 | Partial |

Overlay price-scale options omit `visible` and `autoScale`; do not model them as the full visible left/right scale options.

### Layout, grid and localization fields/defaults

References: `layout-options.ts`, `layout-options-defaults.ts`, `grid.ts`, `grid-options-defaults.ts`, `localization-options.ts`, `chart-options-defaults.ts`.

| Family | Fields | v5.3.0 defaults |
|---|---|---|
| Layout background | Solid `type/color` or vertical gradient `type/topColor/bottomColor` | Solid white `#FFFFFF` |
| Layout text/font | `textColor,fontSize,fontFamily` | `#191919,12,defaultFontFamily` |
| Pane separators | `panes.enableResize,separatorColor,separatorHoverColor` | `true,#E0E3EB,rgba(178,181,189,0.2)` |
| Attribution/color | `attributionLogo,colorSpace,colorParsers` | `true,srgb,[]` |
| Grid vertical/horizontal | Each has `color,style,visible` | Both `#D6DCDE,Solid,true` |
| Localization | `locale,priceFormatter,tickmarksPriceFormatter,percentageFormatter,tickmarksPercentageFormatter,timeFormatter,dateFormat` | Browser locale client-side; formatter callbacks absent; `dd MMM yy` date format |

### Common and built-in series fields/defaults

References: `src/model/series-options.ts`, `src/api/options/series-options-defaults.ts`, and each `src/model/series/*-series.ts`.

Common series fields:
`lastValueVisible,title,priceScaleId,seriesLastValueMode,visible,hitTestTolerance,priceLineVisible,priceLineSource,priceLineWidth,priceLineColor,priceLineStyle,priceFormat,baseLineVisible,baseLineColor,baseLineWidth,baseLineStyle,autoscaleInfoProvider,conflationThresholdFactor`.

Common defaults include: `title=''`, `visible=true`, `hitTestTolerance=3`, `lastValueVisible=true`, `priceLineVisible=true`, `priceLineSource=LastBar`, `priceLineWidth=1`, `priceLineColor=''`, `priceLineStyle=Dashed`, `baseLineVisible=true`, `baseLineWidth=1`, `baseLineColor=#B2B5BE`, `baseLineStyle=Solid`, price format `{type:price,precision:2,minMove:0.01}`. The default price-scale ID is selected from visible left/right scale configuration; it is not a fixed universal string.

| Series | Fields | v5.3.0 style defaults |
|---|---|---|
| Candlestick | `upColor,downColor,wickVisible,borderVisible,borderColor,borderUpColor,borderDownColor,wickColor,wickUpColor,wickDownColor` | `#26a69a,#ef5350,true,true,#378658,#26a69a,#ef5350,#737375,#26a69a,#ef5350` |
| Bar | `upColor,downColor,openVisible,thinBars` | `#26a69a,#ef5350,true,true` |
| Line | `color,lineStyle,lineWidth,lineType,lineVisible,pointMarkersVisible,pointMarkersRadius,crosshairMarkerVisible,crosshairMarkerRadius,crosshairMarkerBorderColor,crosshairMarkerBackgroundColor,crosshairMarkerBorderWidth,lastPriceAnimation` | `#2196f3,Solid,3,Simple,true,false,unset,true,4,'','',2,Disabled` |
| Area | `topColor,bottomColor,relativeGradient,invertFilledArea,lineColor,lineStyle,lineWidth,lineType,lineVisible,pointMarkersVisible,pointMarkersRadius,crosshairMarkerVisible,crosshairMarkerRadius,crosshairMarkerBorderColor,crosshairMarkerBackgroundColor,crosshairMarkerBorderWidth,lastPriceAnimation` | `rgba(46,220,135,.4),rgba(40,221,100,0),false,false,#33D778,Solid,3,Simple,true,false,unset,true,4,'','',2,Disabled` |
| Baseline | `baseValue,relativeGradient,topFillColor1,topFillColor2,topLineColor,bottomFillColor1,bottomFillColor2,bottomLineColor,lineWidth,lineStyle,lineType,lineVisible,pointMarkersVisible,pointMarkersRadius,crosshairMarkerVisible,crosshairMarkerRadius,crosshairMarkerBorderColor,crosshairMarkerBackgroundColor,crosshairMarkerBorderWidth,lastPriceAnimation` | Base price 0; top fills `rgba(38,166,154,.28/.05)`, top line `rgba(38,166,154,1)`; bottom fills `rgba(239,83,80,.05/.28)`, bottom line `rgba(239,83,80,1)`; line `3,Solid,Simple,true`; markers false/unset; crosshair true/4/empty/empty/2; animation Disabled |
| Histogram | `color,base` | `#26a69a,0` |
| Custom | `color` | `#2196f3` |

### Price format and price-line options

- Built-in `PriceFormatBuiltIn`: `type=price|volume|percent`, `precision`, `minMove`, optional `base`; default price format is precision 2/minMove 0.01.
- Custom `PriceFormatCustom`: `type=custom`, `formatter`, optional `tickmarksFormatter`, `minMove`, optional `base`.
- Price-line fields: optional `id`, `price`, `color`, `lineWidth`, `lineStyle`, `lineVisible`, `axisLabelVisible`, `title`, `axisLabelColor`, `axisLabelTextColor`, `hitTestTolerance`. Create requires `price`; other fields are partial options.
- Autoscale callback receives a base implementation and can return `AutoscaleInfo | null`; info includes `priceRange | null` and optional margins `above/below`.

### Interaction and tracking option fields

- `HandleScrollOptions`: `mouseWheel,pressedMouseMove,horzTouchDrag,vertTouchDrag`; all default true.
- `HandleScaleOptions`: `mouseWheel,pinch,axisPressedMouseMove,axisDoubleClickReset`; mouseWheel/pinch true; time/price pressed-axis movement true; time/price double-click reset true. Axis option groups may also be set as a boolean.
- `KineticScrollOptions`: `touch=true,mouse=false`.
- `TrackingModeOptions.exitMode`: default `OnNextTap`.
- `AxisPressedMouseMoveOptions` and `AxisDoubleClickOptions`: independent `time` and `price` booleans.

### Marker and watermark option fields/defaults

References: `src/plugins/series-markers/{types,options}.ts`, `src/plugins/text-watermark/options.ts`, `src/plugins/image-watermark/options.ts`.

- Series marker base fields: `time,position,shape,color,id?,text?,size?`; price-position markers add `price`. Positions are `aboveBar|belowBar|inBar|atPriceTop|atPriceBottom|atPriceMiddle`; shapes are `circle|square|arrowUp|arrowDown`. Plugin options: `autoScale=true,zOrder='normal'`; z-order values `top|aboveSeries|normal`.
- Text watermark options: `visible=true,horzAlign=center,vertAlign=center,lines=[]`. Each line: `color='rgba(0,0,0,0.5)',fontSize=48,fontFamily=defaultFontFamily,fontStyle='',text=''`; optional `lineHeight`.
- Image watermark options: optional `maxWidth,maxHeight`, `alpha=1`, `padding=0`. Image URL/resource loading is browser-specific; Candela must define an equivalent host resource lifecycle.
- Marker plugin API: `setMarkers`, `markers`, `detach`; update subscribes to series data changes and recalculates marker positions.

### Data conflation options and custom reducer contract

Pinned declarations: `HorzScaleOptions`, `SeriesOptionsCommon`, `ICustomSeriesPaneView`, `CustomConflationContext`, `PaneRendererCustomData`.

| Public member | v5.3.0 contract/default | Rust status |
|---|---|---|
| `HorzScaleOptions.enableConflation` | `false`; combine dense points only for rendering when enabled. | Missing |
| `HorzScaleOptions.conflationThresholdFactor` | `1.0`; global smoothing/threshold multiplier. Upstream JSDoc describes a 0.5 CSS-pixel threshold, while the pinned source constant is `1 / devicePixelRatio`; this documentation/implementation discrepancy must be resolved against graphics tests before porting. | Missing |
| `HorzScaleOptions.precomputeConflationOnInit` | `false`; optionally precompute common levels after initial data load, trading startup time/memory for zoom performance. | Missing |
| `HorzScaleOptions.precomputeConflationPriority` | `'background'`; browser task priorities are `background`, `user-visible`, `user-blocking`. Native scheduler mapping is a product/host decision. | Missing |
| `SeriesOptionsCommon.conflationThresholdFactor` | `undefined`; per-series override, otherwise inherit global time-scale factor. | Missing |
| `ICustomSeriesPaneView.conflationReducer` | Optional reducer receives exactly two `CustomConflationContext` values and returns one custom data item; custom reducer requires `priceValueBuilder`. | Missing |
| `CustomConflationContext` | Read-only `data`, `index`, `originalTime`, internal `time`, and computed `priceValues`. | Missing |
| `PaneRendererCustomData.conflationFactor` | Number of original points represented by a conflated point; non-continuous custom renderers use `effectiveBarSpacing = conflationFactor * barSpacing`. | Missing |

Conflation is a derived rendering representation; it must not destructively rewrite canonical series data, timestamps, readback or event identity. Supported merge levels in the pinned source are powers of two from 2 through 512. Remainder handling, recursive cache parity, last-chunk streaming updates, OHLC integrity and custom reducers are separate conformance contracts (SR-032..035, EX-019, PF-021..024).
### Data item shapes

Reference: `src/model/data-consumer.ts`.

- Whitespace: `time`, optional custom values for custom series.
- Single-value data: `time,value`; Line adds optional `color`; Histogram adds optional `color`; Area adds optional `lineColor,topColor,bottomColor`; Baseline adds optional `topFillColor1,topFillColor2,topLineColor,bottomFillColor1,bottomFillColor2,bottomLineColor`.
- OHLC: `time,open,high,low,close`; Bar adds optional `color`; Candlestick adds optional `color,borderColor,wickColor`.
- All six built-in data types also accept whitespace rows.

## Q. Extension lifecycle and specialized horizontal scale

Pinned contracts: `src/model/icustom-series.ts`, `src/model/iseries-primitive.ts`, `src/model/ipane-primitive.ts`, `src/model/ihorz-scale-behavior.ts`.

| Extension | Public lifecycle/contract | Rust status |
|---|---|---|
| Custom series view | `renderer()`, `update(data,seriesOptions)`, `data()`, `priceValueBuilder(plotRow)`, `isWhitespace(data)`, `defaultOptions()`, optional `destroy()`, optional `conflationReducer()` | Partial specification only |
| Custom series renderer | `draw(target,priceConverter,isHovered,hitTestData?)`, optional hit test; renderer gets visible bars with x/time/originalData/barColor, bar spacing, visible range and conflation factor | Partial |
| Series primitive | `updateAllViews`, `paneViews`, `priceAxisViews`, `timeAxisViews`, `priceAxisPaneViews`, `timeAxisPaneViews`, `autoscaleInfo`, `attached`, `detached`, `hitTest` | Missing full lifecycle |
| Pane primitive | `updateAllViews`, `paneViews`, `attached`, `detached`, `hitTest`; pane views expose z-order and renderer; renderer has draw/background draw | Missing full lifecycle |
| Primitive hit result | distance, hit-test priority, cursor style, external ID, z-order, background flag, marker/primitive item kind | Partial hit-test primitives |
| Horizontal behavior | Convert user time to internal item; key/order items; convert internal back to user data; format tick marks; build tick marks; format time-scale points; set options | Missing generic behavior trait |

Specialized chart constructors:
- `createChart`: time-based chart using default time behavior.
- `createChartEx`: generic horizontal-scale behavior supplied by caller.
- `createYieldCurveChart`: yield-curve-specific horizontal scale.
- `createOptionsChart`: options/price-based horizontal scale.

The exact public option/type declarations for the specialized modes must be followed to their exported option interfaces before Phase 0 closes.


## R. Specialized chart modes, public enum values and secondary marker plugin

### Specialized chart modes

| Constructor | Horizontal domain and options | Series restrictions / behavior |
|---|---|---|
| `createChart` | Time domain; `TimeChartOptions` extends chart options with `timeScale.tickMarkFormatter?` | All built-in series and custom series |
| `createChartEx` | Caller-supplied `IHorzScaleBehavior<T>`; behavior owns conversion, key/order, formatting, tick generation, weights and option synchronization | Generic series data time type follows the custom horizontal item |
| `createYieldCurveChart` | Numeric horizontal scale in month/base-resolution units; options include `yieldCurve.baseResolution=1`, `minimumTimeRange=120`, `startTimeRange=0`, optional `formatTime(months)` | Only Area and Line series; whitespace ignored for crosshair and grid lines |
| `createOptionsChart` | Numeric price-based horizontal scale; `PriceChartOptions.localization.precision` controls x-axis decimal precision | Generic chart API with numeric horizontal values |

Yield curve API uses `IYieldCurveChartApi`, which omits the base chart `addSeries` and restricts the replacement to Area/Line. The options chart uses `HorzScaleBehaviorPrice`; its horizontal values are price numbers, not time points.

### Exported enum/type values

| Export | v5.3.0 values | Rust status |
|---|---|---|
| `LineWidth` | 1, 2, 3, 4 | Partial; style inputs accept widths but type-level API parity not defined |
| `LineType` | `Simple`, `WithSteps`, `Curved` | Partial; current line scene supports straight and step-after, not full Curved |
| `LineStyle` | `Solid`, `Dotted`, `Dashed`, `LargeDashed`, `SparseDotted` | Partial; StrokePattern supports patterns but not public enum/API mapping |
| `CrosshairMode` | `Normal`, `Magnet`, `Hidden`, `MagnetOHLC` | Implemented domain enum/behavior |
| `PriceScaleMode` | `Normal`, `Logarithmic`, `Percentage`, `IndexedTo100` | Implemented domain enum/transform |
| `MismatchDirection` | `NearestLeft=-1`, `None=0`, `NearestRight=1` | Missing public data lookup API |
| `TrackingModeExitMode` | `OnTouchEnd`, `OnNextTap` | Missing |
| `PriceLineSource` | `LastBar`, `LastVisible` | Partial; source policy not integrated into chart model |
| `LastPriceAnimationMode` | `Disabled`, `Continuous`, `OnDataUpdate` | Missing animation behavior |
| `ColorType` | `Solid`, `VerticalGradient` | Partial scene color model |
| `TickMarkType` | `Year`, `Month`, `DayOfMonth`, `Time`, `TimeWithSeconds` | Partial time tick model |
| `TickMarkWeight` | `LessThanSecond=0`, `Second=10`, `Minute1=20`, `Minute5=21`, `Minute30=22`, `Hour1=30`, `Hour3=31`, `Hour6=32`, `Hour12=33`, `Day=50`, `Month=60`, `Year=70` | Partial tick priority model |
| `SeriesMarkerPosition` | `aboveBar`, `belowBar`, `inBar`, `atPriceTop`, `atPriceBottom`, `atPriceMiddle` | Partial |
| `SeriesMarkerShape` | `circle`, `square`, `arrowUp`, `arrowDown` | Missing marker geometry |
| `SeriesMarkerZOrder` | `top`, `aboveSeries`, `normal` | Partial scene layering |
| `MarkerSign` | `Negative=-1`, `Neutral=0`, `Positive=1` | Missing |
| `UpDownMarkersSupportedSeriesTypes` | `Line`, `Area` | Missing plugin contract |

### Up/down marker plugin

Pinned exports: `createUpDownMarkers`, `ISeriesUpDownMarkerPluginApi`, `SeriesUpDownMarker`, `MarkerSign`, `UpDownMarkersPluginOptions`.

- Options: `positiveColor='#22AB94'`, `negativeColor='#F7525F'`, `updateVisibilityDuration=5000ms` (0 means persistent until next update).
- Marker data: `time,value,sign`.
- API: `applyOptions`, `setData`, `update(data,historicalUpdate?)`, `markers`, `setMarkers`, `clearMarkers`, `detach`.
- Supports Line and Area only. It can own data set/update calls to derive markers from price changes; this is distinct from static series markers.
- Candela has no equivalent plugin contract yet.

### Watermark font defaults correction

Text watermark line `fontFamily` defaults to the upstream default font family string `-apple-system, BlinkMacSystemFont, 'Trebuchet MS', Roboto, Ubuntu, sans-serif`; `lineHeight` defaults to `1.2 * fontSize` (not an independent fixed value). Browser font resolution is host-specific; Candela must resolve an equivalent native font family/fallback chain.


## S. Dependency candidates — version, license and MSRV evidence (2026-12-17)

This is a point-in-time ecosystem check, not an instruction to add every crate. Published crate metadata and project documentation are the source of truth at the time of adoption. MSRV compatibility alone is insufficient: the feature must justify dependency weight and runtime/allocation behavior.

| Candidate / reviewed release | License | Published MSRV evidence | Footprint / maintenance evidence | Decision for Candela |
|---|---|---|---|---|
| `smallvec 1.16.2` | MIT OR Apache-2.0 | Verify exact `rust-version` in normalized manifest before adoption | Inline storage reduces heap traffic for bounded small collections; 1.16.2 docs describe stack-inline/heap fallback. Adds a small focused crate | Defer until allocation profile identifies recurring small heap vectors; compare with fixed arrays and current move-based scene composition |
| `slotmap 1.1.1` | Zlib | Rust 1.58 | O(1) stable generational keys; optional Serde; minimal runtime dependency set; release 2025-12-06 | Candidate for chart/series/pane/drawing stable handles if ownership graph requires it. First compare typed monotonic IDs + Vec/HashMap and stale-handle requirements |
| `rstar 0.14.0` | MIT OR Apache-2.0 | No explicit MSRV surfaced in reviewed docs; verify Cargo manifest and compile under 1.100.1 | Active georust project; supports nearest-neighbor, point/rectangle queries, bulk loading and removal; dependencies include heapless, num-traits, ordered-float, smallvec; Serde optional | Strong candidate for large drawing/annotation hit-test index, but defer until realistic object-count benchmarks show linear hit testing is insufficient |
| `rayon 1.12.0` | MIT OR Apache-2.0 | Rust 1.80+ | Mature work-stealing parallel iterators; dependencies include rayon-core and either; optional wasm sync | Technically compatible with MSRV. Defer until profiling demonstrates large independent preparation workloads; avoid parallelizing small visible slices or state mutation |
| `rust_decimal 1.43.0` | MIT | Rust 1.67.1 reported by reviewed release analysis; verify upstream manifest before adoption | Pure Rust decimal type; transitive set includes arrayvec/num-traits and optional integrations | Do not use for pixel/scale geometry or indicator hot paths. Consider only at external financial-input/formatting boundaries if exact decimal representation is a domain requirement |
| `serde 1.0.230` | MIT OR Apache-2.0 | Docs.rs reports current stable build; confirm manifest MSRV when pinning | Core framework with serde_core; derive is optional; broadly maintained | Adopt only when stable drawing/config snapshot serialization becomes an actual API requirement; avoid forcing serialization onto internal runtime state |
| `criterion 0.8.2` | MIT OR Apache-2.0 | Compatibility policy: Rust 1.88+ | Statistical microbenchmark harness; relatively broad dependency graph including clap, plotters/criterion-plot, itertools, serde and optional rayon/tokio | Do not add now: Divan 0.1.21 already exists. Reconsider only if statistical regression analysis/reporting becomes a demonstrated gap |
| `indexmap 2.14.2` | MIT OR Apache-2.0 | Rust 1.85+ | Hashbrown-backed ordered map; compact iteration, optional features add dependencies | Defer unless insertion order is a public semantic requirement. Prefer Vec for ordered iteration plus map for lookup when cardinalities and ownership make that simpler |

Evidence:
- [smallvec docs.rs source](https://docs.rs/crate/smallvec/1.16.2/source/src/lib.rs)
- [slotmap docs.rs metadata and MSRV/license](https://docs.rs/crate/slotmap/1.1.1)
- [rstar docs.rs feature, dependency and license information](https://docs.rs/crate/rstar/0.14.0)
- [rayon docs.rs MSRV, feature and license policy](https://docs.rs/crate/rayon/1.12.0)
- [rust_decimal release metadata](https://docs.rs/crate/rust_decimal/1.43.0)
- [serde docs.rs package metadata](https://docs.rs/crate/serde/1.0.230)
- [criterion docs.rs compatibility, dependency and license policy](https://docs.rs/crate/criterion/0.8.2)
- [indexmap docs.rs MSRV, license and feature metadata](https://docs.rs/crate/indexmap/2.14.2)

Current direct dependencies remain `euclid`, `jiff`, `thiserror`; dev dependencies remain `divan`, `proptest`. No production dependency was added by this audit. Exact candidate versions and metadata must be rechecked against crates.io and the lockfile immediately before adoption.


## T. Event payloads, callback contracts and API lifecycle details

### Chart pointer/crosshair event payload

Pinned declaration: `MouseEventParams<HorzScaleItem>`, `HoveredInfo<HorzScaleItem>` in `src/api/ichart-api.ts`.

| Field | Upstream semantics | Rust evidence / gap |
|---|---|---|
| `time?` | Horizontal item at pointer; absent outside available data | TimePoint and crosshair resolution exist; no chart event snapshot |
| `logical?` | Logical time-scale index | Logical coordinate types exist |
| `point?` | Chart-relative point; absent on leave/outside chart | Geometry point exists; no event contract |
| `paneIndex?` | Pane index where event occurred | Pane IDs/layout exist; no chart event contract |
| `seriesData` | Map of every series to its original data item at that horizontal coordinate; includes built-in/custom data, not just hovered series | `resolve_series_data` resolves individual series; no chart-wide map snapshot |
| `hoveredInfo?` | Semantic item type, source kind, object kind, owning series, object ID and pane index | Individual drawing/price-line hit results exist; no unified taxonomy |
| `hoveredSeries?` | Deprecated alias for `hoveredInfo.series` | Missing compatibility alias |
| `hoveredObjectId?` | Deprecated alias for `hoveredInfo.objectId` | Missing compatibility alias |
| `sourceEvent?` | Original mouse/touch event data if available | Host input event abstraction is outside engine; define normalized optional source metadata |

Event families are click, double click and crosshair move. Each has explicit subscribe/unsubscribe methods. Correctness requirements include stable handler identity, duplicate registration behavior, safe unsubscribe of unknown handlers, dispatch snapshot behavior if handlers unsubscribe during callbacks, chart removal cleanup, and event ordering relative to state/render invalidation.

### Series data-change callback

- `DataChangedScope = 'full' | 'update'`.
- `subscribeDataChanged(handler)` / `unsubscribeDataChanged(handler)`.
- `full` represents replacement/full data changes; `update` represents incremental update.
- Marker plugins subscribe to this callback and recalculate their time-to-index mapping. A Rust equivalent must specify whether notifications occur before or after transactional publication and whether historical updates are classified as update or full.

### Primitive attachment parameters and lifecycle

- Series primitive attachment receives `chart`, owning `series`, `requestUpdate()`, and `horzScaleBehavior`.
- Pane primitive attachment receives `chart` and `requestUpdate()`.
- Both primitive base contracts expose `updateAllViews()`, `attached(params)`, `detached()`, and `hitTest(x,y)` (series primitives additionally expose axis/pane views, autoscale info, start/end time points).
- Series axis views expose coordinate, optional fixed coordinate, text/text color/background, visibility and tick visibility.
- Pane renderer exposes `draw` and optional `drawBackground`; pane view exposes renderer and z-order.
- Primitive hovered item can expose distance, hit-test priority, cursor style, external ID, z-order, background flag and item type.
- Attachment is not a one-time registration only: data/scale/layout invalidation triggers update requests and view recomputation. Detach must stop subscriptions and release host resources.

### Custom series renderer contract details

- `ICustomSeriesPaneView`: renderer access, update with data/options, visible-range data projection, price-value builder, whitespace predicate, default options, optional destroy, optional conflation reducer.
- `ICustomSeriesPaneRenderer`: draw against target with price-coordinate converter, hover state and hit-test metadata; may return custom hit-test result.
- Visible renderer data includes bars with x/time/original data/bar color, bar spacing, visible range and conflation factor.
- Custom hit-test result includes distance and optional object ID/type/cursor style/hit-test data.
- A Rust extension contract must avoid exposing GPUI/Canvas types and must define failure isolation, update invalidation, visible-range lifetime and destruction semantics.


## U. Exact root package export graph and remaining public type aliases

The root `src/index.ts` exports the following named symbols (reconciled against the pinned tag):

| Export kind | Root exports |
|---|---|
| Enums/constants | `LineStyle`, `LineType`, `TrackingModeExitMode`, `CrosshairMode`, `MismatchDirection`, `PriceScaleMode`, `PriceLineSource`, `LastPriceAnimationMode`, `ColorType`, `TickMarkType` |
| Type guards | `isBusinessDay`, `isUTCTimestamp` |
| Series defaults/types | `customSeriesDefaultOptions`; `ICustomSeriesPaneView`, `ICustomSeriesPaneRenderer`, `CustomBarItemData`, `CustomData`, `CustomSeriesHitTestResult` |
| Constructors/behavior | `createChart`, `createChartEx`, `defaultHorzScaleBehavior`, `createYieldCurveChart`, `createOptionsChart` |
| Built-in definitions | `LineSeries`, `BaselineSeries`, `AreaSeries`, `BarSeries`, `CandlestickSeries`, `HistogramSeries` |
| Plugin factories | `createTextWatermark`, `createImageWatermark`, `createSeriesMarkers`, `createUpDownMarkers` |
| Version | `version()` |

The following types are referenced by public API return/parameter signatures and plugin contracts, even where they are not named root exports. Their contracts must still be represented in the Rust public API or deliberately adapted:
`IChartApi`, `IChartApiBase`, `ISeriesApi`, `ITimeScaleApi`, `IPriceScaleApi`, `IPaneApi`, `IPriceLine`, `MouseEventParams`, `MouseEventHandler`, `HoveredInfo`, `PaneSize`, `DataChangedScope`, `DataChangedHandler`, `BarsInfo`, `SeriesAttachedParameter`, `PaneAttachedParameter`, `ISeriesPrimitive`, `IPanePrimitive`, `SeriesDefinition`, `SeriesOptionsMap`, `SeriesPartialOptionsMap`, `SeriesDataItemTypeMap`, `Time`, `UTCTimestamp`, `BusinessDay`, `TickMarkWeight`, and `IHorzScaleBehavior`.

Root export semantics:
- `createChart(container,options?)` is the time-based constructor using `defaultHorzScaleBehavior`.
- `createChartEx(container,horzScaleBehavior,options?)` is the generic constructor and synchronizes behavior options after chart creation.
- `defaultHorzScaleBehavior` is the reusable time-scale behavior instance.
- `version()` returns the package build version string.
- The browser container argument and DOM return values are host-specific; chart model semantics and lifecycle remain applicable to a native implementation.

### Export completeness checklist

- [x] Named root values/types from `src/index.ts` listed above.
- [x] Chart/series/time-scale/price-scale/pane method families inventoried in section J.
- [ ] Follow all referenced declarations to every nested option, callback and deprecated alias.
- [ ] Reconcile all declaration-level nullability and generic constraints.
- [ ] Confirm no additional package-level generated exports are introduced by the release build/package metadata.


## V. Behavior-level conformance catalog

The declaration and option inventory above is complemented by the scenario catalog in [lightweight-charts-v5.3-conformance-catalog.md](lightweight-charts-v5.3-conformance-catalog.md). It defines stable scenario IDs across chart/series lifecycle, data updates, horizontal and price scales, panes, crosshair/input, extension lifecycle, formatting, export and performance.
The prioritized engineering gaps, dependencies, exit evidence and unresolved product decisions are tracked in the [Phase 0 gap register](lightweight-charts-v5.3-phase-0-gap-register.md).

A scenario definition is not passing evidence. Status remains Partial/Missing until a test exercises the corresponding public Rust contract. The catalog also records unresolved product decisions and dependency-ordered Phase 0 gaps.