# Lightweight Charts v5.3.0 — behavior conformance catalog

- Reference: `tradingview/lightweight-charts@v5.3.0`
- Commit: `0bad38a070220e6315aa779bb80483fe97cf6d1b`
- Parent parity program: [#101](https://github.com/lucas-manoguerra/candela-chart/issues/101)
- Research task: [#104](https://github.com/lucas-manoguerra/candela-chart/issues/104)
- Companion: [parity matrix](lightweight-charts-v5.3-parity-matrix.md)
- Upstream behavior evidence from public tests/docs/examples is summarized in [lightweight-charts-v5.3-upstream-behavior-evidence.md](lightweight-charts-v5.3-upstream-behavior-evidence.md).
- Scenario inventory: **210 unique stable IDs** across 11 domains (CH 18, SR 37, TS 29, PS 18, PN 18, CR 10, IN 11, EX 19, DR 9, FM 18, PF 24).
- Each scenario's final evidence cell includes an existing Rust test/source target or a proposed test target where the chart-level contract is not implemented yet.
- The target-module test inventory generated from the current Rust test listing is in [scenario-test-evidence.md](lightweight-charts-v5.3-scenario-test-evidence.md): 73 scenarios cite a target file/module containing executable tests and 137 have no executable tests in the cited target. This is discovery evidence only; assertion review remains open.

This catalog specifies observable behavior to reproduce. It is independently authored; it does not copy upstream implementation or tests. Scenario IDs are stable references for future Rust tests. A scenario is not passing merely because a lower-level primitive exists.

## Scenario format

Each scenario names the observable contract, normal path, boundary/invalid variants, lifecycle implications, and the current Rust evidence. The test target is a proposed location until a chart-level API exists. Missing chart/model APIs are explicitly recorded as blocked rather than represented by tests against unrelated primitives.

## A. Chart instance and lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| CH-001 | Create two chart instances | Defaults are independent; mutations in A do not affect B | No chart owner; Missing; test target: tests/chart_lifecycle.rs (planned; ChartModel missing)|
| CH-002 | Read chart options after creation | Full effective defaults, not merely supplied partial options | Focused option structs only; Missing; test target: tests/chart_lifecycle.rs (planned; chart options missing)|
| CH-003 | Apply nested partial options | Omitted nested fields retain prior values; supplied fields replace; validate atomically | No option tree/merge; Missing; test target: tests/chart_lifecycle.rs (planned; deep options merge missing)|
| CH-004 | Resize chart | Preserve valid visible-range policy; recalculate layout; zero/minimal dimensions are deterministic | `ChartLayout`; Partial; test target: src/layout/chart_layout.rs (inline layout tests)|
| CH-005 | Remove chart | Detach series, panes, primitives and subscriptions; repeated removal behavior is deterministic | No lifecycle owner; Missing; test target: tests/chart_lifecycle.rs (planned; chart teardown missing)|
| CH-006 | Call APIs after removal | Document and test rejected/no-op behavior without panic | No lifecycle owner; Missing; test target: tests/chart_lifecycle.rs (planned; post-remove contract missing)|
| CH-007 | Screenshot/snapshot | Snapshot state is coherent; renderer-specific pixels are delegated to host | Scene primitives only; Partial; test target: tests/chart_snapshot.rs (planned; screenshot API missing)|
| CH-008 | Browser/native sizing boundary | Auto-size host integration changes chart dimensions without engine DOM dependency | Host concern; N/A with native equivalent; test target: tests/chart_host_adapter.rs (planned; native host sizing adapter)|
| CH-009 | Remove an owned series through the chart | Reject foreign handles; detach owned resources; update pane/scale membership and shared time domain atomically | No chart owner; target `tests/chart_lifecycle.rs`; Missing |
| CH-010 | Subscribe/unsubscribe click handlers | Same handler identity removes only its subscription; repeated unsubscribe is safe; dispatch uses one coherent payload | No event bus; target `tests/chart_events.rs`; Missing |
| CH-011 | Subscribe/unsubscribe double-click handlers | Distinguish click from double-click; preserve event source/coordinates; unsubscribe during dispatch is deterministic | No event bus; target `tests/chart_events.rs`; Missing |
| CH-012 | Subscribe/unsubscribe crosshair-move handlers | Emit coherent crosshair payloads during movement; leaving data/plot produces documented empty/null fields; cleanup on chart removal | No event bus; target `tests/chart_events.rs`; Missing |
| CH-013 | Resolve a price scale by ID and pane index | Resolve left/right/overlay scales in the selected pane; unknown IDs and invalid pane indices return typed errors | No chart scale registry; target `tests/chart_model.rs`; Missing |
| CH-014 | Resolve the chart time-scale handle | Repeated lookups address the same chart-owned state; option updates and data changes are reflected by the handle | `TimeScale` primitive only; target `tests/chart_model.rs`; Partial |
| CH-015 | Query auto-size activation | Report whether host-driven sizing is active; resize events do not double-apply dimensions; native host adapter owns observation | Browser observer is N/A; native sizing adapter missing; target `tests/chart_host_adapter.rs`; Partial |
| CH-016 | Query pane dimensions by index | Default pane and explicit pane index return correct plot dimensions; invalid index behavior is stable | `ChartLayout`; target `tests/chart_model.rs`; Partial |
| CH-017 | Read horizontal behavior from chart | Returned behavior matches the strategy used for conversions, tick generation and options; custom strategy option synchronization is atomic | No behavior trait; target `tests/horizontal_behavior.rs`; Missing |
| CH-018 | Screenshot layer-selection flags | Include/exclude top layer and crosshair independently; snapshot is consistent during updates and resize | No screenshot API; target `tests/chart_snapshot.rs`; Missing |

## B. Series identity, data and update lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| SR-001 | Add each built-in series type | Stable identity, default options, owning pane/scale, deterministic order | Scene builders only; Partial; test target: tests/baseline_scene.rs; tests/custom_series_extension.rs; tests/render_scene_composition.rs|
| SR-002 | Remove series | Remove data from shared domain when no other series uses it; release annotations/primitives/subscriptions | Buffer/domain primitives; Missing lifecycle; test target: tests/series_lifecycle.rs (planned; series owner missing)|
| SR-003 | setData on empty series | Sorted data, empty input, whitespace rows, duplicate timestamps, invalid values | `SeriesBuffer`; Partial; test target: tests/series_buffer.rs|
| SR-004 | Replace existing data | Atomic replacement; stale shared timestamps removed only when no series retains them | Buffer/domain separate; Missing transaction; test target: tests/chart_data_layer.rs (planned; multi-series transaction missing)|
| SR-005 | update at latest timestamp | Replace latest observation, no extra logical index | `SeriesBuffer::update`; Partial; test target: tests/series_buffer.rs|
| SR-006 | update at newer timestamp | Append one point and update shared domain | Buffer/domain primitives; Partial; test target: tests/series_buffer.rs; tests/shared_time_domain.rs|
| SR-007 | historical update enabled | Insert/replace historical point, preserve ordering, remap logical indices | Historical buffer support; Partial integration; test target: tests/series_buffer.rs; tests/series_index_map.rs|
| SR-008 | historical update disabled | Reject out-of-order update with stable typed error and no partial mutation | Buffer validation; Partial; test target: tests/series_buffer.rs|
| SR-009 | pop tail observations | Remove requested count; reject/define count beyond length; reconcile shared domain | No public pop; Missing; test target: tests/series_lifecycle.rs (planned; pop API missing)|
| SR-010 | dataByIndex mismatch direction | Exact, nearest-left, nearest-right, none; before-first/after-last/whitespace | Index map primitives; Partial; test target: tests/series_index_map.rs|
| SR-011 | barsInLogicalRange | Exact barsBefore/barsAfter around fractional and out-of-range bounds | Visible range/index map; Partial; test target: tests/series_index_map.rs; tests/visible_logical_range.rs|
| SR-012 | data-change events | Full vs update scope; subscriber ordering; unsubscribe during dispatch; chart removal | No event bus; Missing; test target: tests/series_events.rs (planned; event bus missing)|
| SR-013 | whitespace lifecycle | Whitespace contributes to horizontal domain but has no price value; all-series whitespace cleanup | Shared domain primitives; Partial; test target: tests/shared_time_domain.rs; tests/series_buffer.rs|
| SR-014 | per-point style override | Overrides affect only specified point and reset on replacement as upstream specifies | Scene styles limited; Partial; test target: tests/custom_series_extension.rs; tests/baseline_scene.rs|
| SR-015 | Read the series price formatter | Formatter reflects series price format and current scale mode; changes after options updates are visible | Formatter primitives; target `tests/series_formatting.rs`; Partial |
| SR-016 | Convert price to coordinate and back | Round-trip within tolerance; return null outside representable/available scale state; respect percentage/log/indexed transforms | `PriceScale`/`PriceTransform`; `tests/price_scale.rs`, `tests/price_transform.rs`; Partial |
| SR-017 | Apply and read back series options | Deep partial merge preserves omitted nested fields; returned options include defaults; invalid options do not partially mutate state | No series option tree; target `tests/series_options.rs`; Missing |
| SR-018 | Resolve a series-owned price scale | Default and explicit scale IDs resolve to the owning pane registry; moving series changes ownership coherently | Scale primitives only; target `tests/series_price_scale_api.rs`; Partial |
| SR-019 | Query series type | Return the exact built-in/custom series definition; type remains stable for the lifetime of the series | No series identity/owner; target `tests/series_lifecycle.rs`; Missing |
| SR-020 | Query last-value data | Distinguish global last value from last visible value; whitespace/empty data and hidden series are deterministic | Price-axis marker primitives; target `tests/series_last_value.rs`; Partial |
| SR-021 | Attach a series primitive | Attach exactly once; provide chart/series/horizontal behavior context; requestUpdate schedules invalidation | Custom-series spec only; target `tests/series_primitive_lifecycle.rs`; Partial |
| SR-022 | Detach a series primitive | Detach exactly once; clear cached views/hit regions/autoscale contribution; repeated detach is safe | No complete primitive owner; target `tests/series_primitive_lifecycle.rs`; Partial |
| SR-023 | Move a series to another pane | Preserve identity/data/options; transfer price-scale/autoscale ownership; reject invalid pane index transactionally | No runtime series owner; target `tests/series_pane_ownership.rs`; Missing |
| SR-024 | Read and set series order | Stable order under insertion/removal/reorder; ties and invalid indices are deterministic | Scene insertion order only; target `tests/series_order.rs`; Partial |
| SR-025 | Resolve the series pane handle | Returned pane matches current ownership after move/reorder; handle invalidation after pane removal is deterministic | `PaneSpec` only; target `tests/series_pane_ownership.rs`; Partial |
| SR-026 | Validate every built-in series data shape | Candlestick/bar OHLC, line/area scalar, histogram values and whitespace rows preserve exact shape/validation rules | `SeriesBuffer`, `Ohlc`, scene builders; target `tests/series_data_contracts.rs`; Partial |
| SR-027 | Toggle series visibility | Hidden series effects on autoscale, crosshair, markers, time domain and hit testing match the documented policy | No series visibility model; target `tests/series_visibility.rs`; Missing |
| SR-028 | Read series data at logical index with mismatch direction | Exact/nearest-left/nearest-right/none and out-of-range results are stable across sparse series | `SeriesIndexMap`; target `tests/series_readback.rs`; Partial |
| SR-029 | Change common and type-specific series options | Per-type fields do not leak across series types; price format, visibility, last-value and price-line settings update dependent views | Focused scene styles only; target `tests/series_options.rs`; Partial |
| SR-030 | Create, enumerate and remove price lines | Stable handles and ordering; duplicate/foreign handles rejected; remove releases line/axis-label/hit-test state; repeated removal is deterministic | `src/annotations/price_line_collection.rs`: `inserts_in_stable_order_and_never_reuses_removed_handles`, `rejects_duplicate_user_ids_without_consuming_handles`, `replacement_preserves_identity_order_and_unique_ids`, `clear_preserves_monotonic_handle_allocation`; Partial (collection primitive, not series-owned API) |
| SR-031 | Apply and read back price-line options | Partial option update preserves omitted fields; readback includes effective defaults; invalid/non-finite price leaves prior state and scene unchanged | `src/annotations/price_line.rs`: `set_price_preserves_options_and_rejects_non_finite_values_transactionally`, `updates_price_without_replacing_identity_or_visual_options`, `defaults_match_the_established_custom_price_line_contract`, `builder_options_preserve_independent_line_and_axis_visibility`; Partial |

## C. Horizontal/time scale and viewport

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| TS-001 | timeToCoordinate / coordinateToTime | Exact point, between points, before/after data, whitespace and fractional coordinate | Horizontal transforms; Partial; test target: tests/time_scale.rs|
| TS-002 | logicalToCoordinate / coordinateToLogical | Fractional logical indices and inverse tolerance | Logical/scale primitives; Partial; test target: tests/horizontal_scale.rs; tests/time_scale.rs|
| TS-003 | timeToIndex | Exact, nearest-left, nearest-right, none; empty domain | Index map; Partial; test target: tests/time_scale.rs|
| TS-004 | getVisibleRange / getVisibleLogicalRange | Empty chart, fractional edges, right offset and partially visible bars | Visible range; Partial; test target: tests/time_scale.rs; tests/horizontal_viewport.rs|
| TS-005 | setVisibleRange | Clamp/edge policy, reversed/invalid ranges, empty data and range outside data | Viewport transitions; Partial; test target: tests/horizontal_viewport.rs|
| TS-006 | fitContent | Empty/single/many points; bar spacing and right offset after fit | Viewport primitives; Partial; test target: tests/horizontal_viewport.rs|
| TS-007 | scrollToPosition / scrollToRealTime | Right-offset semantics and edge constraints | Viewport primitives; Partial; test target: tests/horizontal_viewport.rs; tests/horizontal_pixel_right_offset.rs|
| TS-008 | scrollTo/scrollByPixels | Positive/negative deltas, fixed edges, no-op at bounds | Viewport primitives; Partial; test target: tests/horizontal_viewport.rs|
| TS-009 | zoom around coordinate | Anchor remains visually stable; min/max bar spacing; invalid scale factors | Viewport zoom; Partial; test target: tests/right_bar_stays_on_scroll.rs; tests/horizontal_viewport.rs|
| TS-010 | resize with fixed visible range | LockVisibleTimeRangeOnResize and edge constraints interact deterministically | Layout + viewport separate; Partial; test target: tests/horizontal_viewport.rs; src/layout/chart_layout.rs (inline layout tests)|
| TS-011 | append data while scrolled | Right-edge compensation follows configured policy; user browsing history is not unexpectedly pulled to real time | Data update policy primitives; Partial; test target: tests/horizontal_data_domain_updates.rs|
| TS-012 | whitespace replacement | Default disallows range shift on whitespace replacement; explicit option changes behavior | Policy incomplete; Missing/Partial; test target: tests/horizontal_data_domain_updates.rs|
| TS-013 | custom horizontal behavior | Custom key/order/time conversion/tick formatter and option synchronization | No behavior trait; Missing; test target: tests/horizontal_behavior.rs (planned; custom behavior trait missing)|
| TS-014 | yield curve/options scale | Specialized numeric coordinate, formatting and supported series restrictions | Missing; test target: tests/specialized_horizontal_scale.rs (planned; yield/options scales missing)|
| TS-015 | tick generation | Weight priority, locale, DST, seconds, uniform distribution, collision and hidden labels | Tick primitives; Partial; test target: src/scale/time_tick_candidate.rs; src/scale/time_tick_mark.rs; tests/time_axis_label_layout.rs|
| TS-016 | Read scroll position | Report distance from right edge to latest bar in bars; empty domain and pixel right-offset mode have defined conversion | `HorizontalViewport`; target `tests/time_scale_api.rs`; Partial |
| TS-017 | Apply and read back time-scale options | Deep partial merge preserves defaults; readback is complete and reflects corrected constraints | `HorizontalViewport` options only; target `tests/time_scale_api.rs`; Partial |
| TS-018 | Query time-scale width and height | Dimensions reflect current plot/axis layout after resize and pane changes; zero-sized layout is deterministic | `ChartLayout`; target `tests/time_scale_api.rs`; Partial |
| TS-019 | Subscribe to visible time-range changes | Emit only on observable range change; empty data emits null; append/resize transitions are coherent | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-020 | Unsubscribe from visible time-range changes | Handler identity is respected; repeated/unrelated unsubscribe has no side effects; chart teardown releases handlers | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-021 | Subscribe to visible logical-range changes | Fractional range changes are reported; empty chart emits null; no duplicate event for unchanged range | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-022 | Unsubscribe from visible logical-range changes | Unsubscribed handler receives no later events, including resize and data-update events | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-023 | Subscribe to time-scale size changes | Width/height callback ordering is deterministic across resize and pane layout changes | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-024 | Unsubscribe from size changes | Handler is released and receives no callback after unsubscribe or chart removal | No event bus; target `tests/time_scale_events.rs`; Missing |
| TS-025 | Set visible time range with partial overlap | Clamp to available time domain; preserve requested direction policy; empty and reversed ranges are rejected/no-op as specified | `TimeScale`/`HorizontalViewport`; `tests/time_scale.rs`; Partial |
| TS-026 | Convert coordinates outside loaded data | Logical extrapolation is supported where specified; time conversion returns null when no actual time point exists | `HorizontalScaleTransform`/`TimeScale`; `tests/time_scale.rs`; Partial |
| TS-027 | Scroll to a position with animation | Immediate and animated paths converge to the same final range; cancellation/teardown does not leave an active transition | No animation clock; target `tests/time_scale_animation.rs`; Missing |
| TS-028 | Distinguish business-day and UTC-timestamp values | Date-only and absolute-time variants are classified without timezone reinterpretation; wrong-domain values are rejected by time conversion | `src/time/time_point.rs`: `identifies_and_compares_time_domains`; `src/time/calendar_date.rs`: `parses_and_formats_iso_calendar_dates`, `rejects_invalid_month_day_and_year`; `src/time/utc_timestamp.rs`: `parses_and_formats_timezone_qualified_instants`, `orders_timestamps_by_exact_instant`; Partial (typed domain behavior exists; public guard functions are absent) |
| TS-029 | Reset time scale and lock visible range on resize | `resetTimeScale` restores default fit/scroll state; with `lockVisibleTimeRangeOnResize=true`, resize preserves the visible time interval; empty and zero-size layout transitions are deterministic | `HorizontalViewport` reset/fit primitives only; no chart-owned option/event contract; target `tests/time_scale_api.rs`; Partial |

## D. Price scales and series autoscale

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PS-001 | Normal/log/percentage/indexed transforms | Forward/inverse, reference value, zero/negative/invalid inputs | Transform primitives; Partial API; test target: tests/price_transform.rs; tests/price_transform_properties.rs|
| PS-002 | Invert scale | Coordinate direction and labels reverse consistently | Scale primitives; Partial; test target: tests/price_scale.rs|
| PS-003 | Autoscale visible data | Visible range only, whitespace, hidden series, multiple series and margins | Autoscale coordinator; Partial; test target: tests/price_scale_auto_range.rs; tests/price_scale_auto_range_coordinator.rs|
| PS-004 | Custom autoscale provider | Base result, extension margins, null result and invalid ranges | No public callback; Missing; test target: tests/price_scale_auto_range_coordinator.rs|
| PS-005 | Multiple left/right/overlay scales | Independent options/ranges, stable IDs, series assignment and cleanup | No chart registry; Missing; test target: tests/price_scale_registry.rs (planned; scale registry missing)|
| PS-006 | Price/value coordinate conversion | Attached series scale, out-of-range values and mode reference | Transform primitives; Partial; test target: tests/price_scale.rs; tests/visible_series_price_range.rs|
| PS-007 | Axis interaction | Drag, wheel, double click, lock and auto-scale transitions | Input primitives; Partial; test target: tests/price_scale_input_router.rs; tests/price_scale_interaction.rs|
| PS-008 | Tick generation/layout | Minimum width, density, edge ticks, label collision and formatter | Tick/layout primitives; Partial; test target: tests/price_tick_mark.rs; tests/price_axis_label_layout.rs; tests/price_edge_tick_marks.rs|
| PS-009 | Price line lifecycle | Create/update/remove/list; axis label visibility and hit test | PriceLine collection; Partial; test target: src/annotations/price_line.rs; src/annotations/price_line_collection.rs (inline unit tests)|
| PS-010 | Apply and read back price-scale options | Deep partial merge, defaults, overlay defaults and invalid option rollback are deterministic | `PriceScaleOptions`; target `tests/price_scale_api.rs`; Partial |
| PS-011 | Query price-scale width | Visible scale reports allocated width; hidden scale reports zero; resize/layout changes update the result | No chart-owned scale layout; target `tests/price_scale_api.rs`; Partial |
| PS-012 | Set and read visible price range | Manual range round-trips; null means no manual range; invalid/degenerate bounds are rejected transactionally | `PriceScaleRange`/`PriceScaleState`; `tests/price_scale_state.rs`; Partial |
| PS-013 | Toggle autoscale on and off | Manual interaction disables autoscale; re-enable recalculates compatible range; retained/default range policy is stable | `PriceScaleState`; `tests/price_scale_state.rs`; Partial |
| PS-014 | Create and remove overlay scales | Overlay IDs are stable; default options apply before series attach; removal releases series assignments and cached state | No overlay registry; target `tests/price_scale_registry.rs`; Missing |
| PS-015 | Assign series to left/right/overlay scales | Scale assignment changes coordinate mapping and autoscale source membership without losing series data | No series scale registry; target `tests/price_scale_registry.rs`; Missing |
| PS-016 | Resolve scale handles per pane | Identical IDs in separate panes remain isolated; unknown IDs fail without creating accidental scales | No pane scale registry; target `tests/price_scale_registry.rs`; Missing |
| PS-017 | Preserve manual/auto range across resize | Resize recalculates geometry without unintended mode changes or loss of manual range; reset restores autoscale | `PriceScaleState`; `tests/price_scale_state.rs`; Partial |
| PS-018 | Assign new series to the configured default visible price scale | `defaultVisiblePriceScaleId` defaults to right; implicit series follow the current default, explicit `priceScaleId` overrides it, and changing the chart default affects subsequently created implicit series only | No chart scale registry or series scale ownership; target `tests/price_scale_registry.rs`; Missing |

## E. Panes and layout

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PN-001 | Create/remove panes | Stable IDs, minimum pane count, empty pane behavior and cleanup | `ChartLayout`/PaneSpec; Partial; test target: src/layout/chart_layout.rs (inline layout tests)|
| PN-002 | Move series between panes | Data/series identity preserved; scale and autoscale ownership changes | No runtime owner; Missing; test target: tests/pane_lifecycle.rs (planned; runtime pane owner missing)|
| PN-003 | Reorder/swap panes | Series order, pane index and geometry remain coherent | Layout geometry only; Partial; test target: src/layout/chart_layout.rs (inline layout tests)|
| PN-004 | Resize pane | Min heights, separator drag, total-height conservation and rounding | Layout primitives; Partial; test target: src/layout/chart_layout.rs (inline layout tests)|
| PN-005 | Pane visibility/empty state | Hidden/empty pane behavior and axis allocation | Missing; test target: tests/pane_lifecycle.rs (planned; empty pane policy missing)|
| PN-006 | Shared horizontal domain | All panes remain synchronized under scroll/zoom/data update | Separate primitives; Partial; test target: tests/shared_time_domain.rs; tests/horizontal_viewport.rs|
| PN-007 | Layout invalidation | Only dependent geometry/scenes invalidated; no stale hit regions | No unified invalidation owner; Missing; test target: tests/chart_invalidation.rs (planned; invalidation owner missing)|
| PN-008 | Get and set pane height | Enforce minimum/maximum constraints; conserve available height; reject non-finite/negative values transactionally | `ChartLayout`; target `tests/pane_lifecycle.rs`; Partial |
| PN-009 | Move pane to an index | Reorder stable pane IDs; reject out-of-range indices; preserve series and scale ownership | No pane collection owner; target `tests/pane_lifecycle.rs`; Missing |
| PN-010 | Read pane index and series list | Index reflects current order; series enumeration is complete and stable after attach/move/remove | No series owner; target `tests/pane_lifecycle.rs`; Missing |
| PN-011 | Resolve pane host element | Browser HTMLElement access is N/A; native host exposes a stable pane handle with explicit lifetime | Browser API N/A; native handle not designed; target `tests/pane_host_adapter.rs`; N/A/decision |
| PN-012 | Attach and detach pane primitive | Provide chart context; update views; detach clears renderers/hit tests and is idempotent | No complete pane primitive lifecycle; target `tests/pane_primitive_lifecycle.rs`; Missing |
| PN-013 | Resolve pane price scale by ID | Lookup is pane-scoped; unknown ID returns typed error; overlay scales do not leak across panes | No scale registry; target `tests/pane_scale_registry.rs`; Missing |
| PN-014 | Preserve empty pane | Toggle preserve-empty policy; removing final series either retains or removes pane exactly as configured | No pane lifecycle owner; target `tests/pane_lifecycle.rs`; Missing |
| PN-015 | Read and set pane stretch factor | Positive finite weights only; layout reallocates proportionally while honoring minimum heights | `PaneSpec`/`ChartLayout`; target `tests/pane_layout.rs`; Partial |
| PN-016 | Disable the default pane and create the first pane explicitly | `addDefaultPane=false` creates no implicit pane; `addPane(true)` creates the first pane; series can be assigned by returned pane index without creating a hidden default | No chart-owned pane collection; target `tests/pane_lifecycle.rs`; Missing |
| PN-017 | Swap panes without losing series ownership | Swapping two pane indices changes visual order only; pane IDs, series data, scale assignments and stretch factors follow their pane; self-swap is a no-op and invalid indices fail transactionally | `ChartLayout` geometry primitives only; no chart-owned pane collection; target `tests/pane_lifecycle.rs`; Missing |
| PN-018 | Resize panes through configurable separators | `enableResize` defaults true; dragging the separator changes adjacent pane heights while respecting minimums; `separatorColor` and `separatorHoverColor` update visual state; when disabled, drag input is a no-op | `ChartLayout` supports pane geometry only; no separator input/hover policy; target `tests/pane_interaction.rs`; Missing |

## F. Crosshair, events and input

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| CR-001 | Crosshair modes | Normal, Magnet, Hidden, MagnetOHLC with missing/whitespace data | Crosshair primitives; Partial; test target: src/interaction/crosshair_mode.rs; src/interaction/crosshair_state.rs; src/interaction/crosshair_magnet.rs (inline unit tests)|
| CR-002 | Magnet selection | Nearest eligible series/point, tie-breaking and hidden-series policy | Magnet primitives; Partial; test target: src/interaction/crosshair_magnet.rs (inline unit tests)|
| CR-003 | Data at cursor | Map contains data for every series at resolved horizontal coordinate | Individual resolver only; Partial; test target: tests/crosshair_data.rs|
| CR-004 | External crosshair position | Set by series/time/price; clear; invalid series/time | No chart API; Missing; test target: src/interaction/crosshair_state.rs; tests/price_transform.rs|
| CR-005 | Crosshair event payload | Time, logical, point, pane, seriesData, hoveredInfo and deprecated aliases | No event payload; Missing; test target: tests/chart_events.rs (planned; event payload missing)|
| CR-006 | Click/double-click events | Ordering, coordinates, source event and subscription lifecycle | No event bus; Missing; test target: tests/chart_events.rs (planned; event bus missing)|
| CR-007 | Set external crosshair using series/time/price | Resolve the owning series scale and horizontal time; invalid series/time/price is rejected without stale state | `CrosshairState`/`PriceTransform`; target `tests/crosshair_api.rs`; Partial |
| CR-008 | Clear crosshair outside plot or over missing data | Clearing is idempotent; whitespace and absent series observations are distinguished; no stale axis marker remains | `CrosshairState`/`crosshair_data.rs`; target `tests/crosshair_api.rs`; Partial |
| CR-009 | Resolve hovered object metadata | Distinguish series, series primitive and pane primitive; include object ID, semantic type and pane index | Drawing hit tests only; target `tests/hovered_item.rs`; Partial |
| CR-010 | Preserve mouse event payload compatibility | Time/logical/point/seriesData/hoveredInfo and deprecated aliases agree; outside-data fields are omitted/null as specified | No chart event payload; target `tests/chart_events.rs`; Missing |
| IN-001 | Primary plot drag | Horizontal and vertical simultaneous pan; pointer capture and cancellation | Primitive router in app; engine policy Partial; test target: tests/chart_interaction_policy.rs (planned; chart gesture policy missing)|
| IN-002 | Axis drag/wheel/double click | Independent time/price gates and deterministic reset | Primitive input; Partial; test target: tests/price_scale_input_router.rs; tests/price_scale_interaction.rs|
| IN-003 | Touch/pinch | One/two finger transitions, cancellation, kinetic policy and edge constraints | Missing; test target: tests/touch_interaction.rs (planned; touch/pinch missing)|
| IN-004 | Wheel precise/non-precise | Platform event distinction, diagonal deltas and zoom/pan policy | App adapter; engine policy Partial; test target: tests/wheel_interaction.rs (planned; chart-level wheel adapter contract)|
| IN-005 | Pointer cancellation/resize/removal | No stuck capture or active gesture; idempotent cleanup | Partial input primitives; test target: tests/price_scale_input_lifecycle.rs|
| IN-006 | Apply independent interaction gates | Disable time scroll, price scroll, time scale and price scale independently; combined gestures honor all enabled axes | App router only; target `tests/chart_interaction_policy.rs`; Partial |
| IN-007 | Transition between touch and pinch | One-to-two-to-one pointer transitions preserve anchors; cancellation releases every capture; no stale gesture snapshot | Missing touch/pinch policy; target `tests/touch_interaction.rs`; Missing |
| IN-008 | Process simultaneous wheel deltas | Preserve diagonal X/Y deltas; distinguish pixel/line/page modes; combine pan/zoom without axis lock | App adapter partially supports diagonal deltas; target `tests/wheel_interaction.rs`; Partial |
| IN-009 | Cancel active gesture during chart teardown | Destroying chart releases pointer capture and subscriptions; subsequent pointer events are ignored safely | No chart lifecycle owner; target `tests/chart_interaction_policy.rs`; Missing |
| IN-010 | Exit touch tracking mode by configured policy | `OnTouchEnd` exits on touch end; `OnNextTap` remains active until the next tap; long press, diagonal swipe, pointer cancellation and chart teardown do not leave stale tracking state | No tracking-mode state/exit policy; target `tests/tracking_mode.rs`; Missing |
| IN-011 | Preserve viewport and gesture state while data is appended or prepended | During drag, left-edge clamp, kinetic fling or animated scroll, `update`/`setData` changes preserve the gesture anchor and intended right edge; release after append/prepend does not start a false fling; animation still reaches its target | No chart-owned gesture/data compensation coordinator; target `tests/live_update_during_gesture.rs`; Missing |

## G. Markers, primitives, custom series and drawing

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| EX-001 | Series markers | All shapes/positions, size/text, autoscale, z-order and update lifecycle | Marker scenes; Partial; test target: src/render/price_axis_marker_scene.rs; src/render/time_axis_marker_scene.rs (inline unit tests)|
| EX-002 | Up/down markers | `createUpDownMarkers` attaches to a series; `setData` initializes, `update` adds positive/neutral/negative events in time order, and marker visibility/cleanup are deterministic | Missing; target `tests/up_down_markers.rs` (planned) |
| EX-003 | Series primitive attach/detach | Attach params, update request, all view families, hit test and destruction | Spec only; Partial; test target: tests/series_primitive_lifecycle.rs (planned; primitive owner missing)|
| EX-004 | Pane primitive lifecycle | Background/pane draw order, hit test and detach | Spec only; Missing; test target: tests/pane_primitive_lifecycle.rs (planned; pane primitive owner missing)|
| EX-005 | Custom series | Default options, whitespace, price-value builder, visible data and renderer update | Spec only; Partial; test target: tests/custom_series_extension.rs|
| EX-006 | Primitive hit test | Priority, z-order, distance, cursor, object ID and deterministic tie-breaking | Drawing primitives; Partial; test target: src/drawing/state.rs; src/drawing/geometry.rs (inline unit tests)|
| EX-007 | Preserve primitive view-array identity | Return stable array references when unchanged and new references when the view set changes; cache invalidation is observable | No primitive view cache; target `tests/series_primitive_views.rs`; Missing |
| EX-008 | Request primitive redraw | `requestUpdate` schedules a frame without recursive synchronous rendering; repeated requests coalesce safely | No chart scheduler; target `tests/primitive_update.rs`; Missing |
| EX-009 | Build primitive price/time-axis views | Axis labels retain source coordinates, collision rules and visibility/tick flags; arrays are cached by identity | Price/time axis primitives only; target `tests/series_primitive_views.rs`; Partial |
| EX-010 | Build primitive pane views and renderer | Renderer may return null; draw/drawBackground and z-order are honored across pane and axis layers | Scene primitives only; target `tests/primitive_rendering.rs`; Partial |
| EX-011 | Merge primitive autoscale contribution | Expand series range only for visible logical range; null/invalid provider result is isolated and deterministic | Autoscale sources exist; no primitive integration; target `tests/primitive_autoscale.rs`; Partial |
| EX-012 | Enforce attached/detached lifecycle | Attach receives chart/series context once; detach clears all views and callbacks; reattach behavior is specified | No complete primitive owner; target `tests/series_primitive_lifecycle.rs`; Missing |
| EX-013 | Render pane primitive background and z-order | Bottom/normal/top ordering is stable; background draws before normal content; hit-test order matches visual order | Scene layers only; target `tests/pane_primitive_lifecycle.rs`; Partial |
| EX-014 | Custom series data and whitespace | Builder returns valid price value or whitespace; data remains time-aligned; invalid builder output is rejected | Custom-series spec only; `tests/custom_series_extension.rs`; Partial |
| EX-015 | Custom series renderer and hit testing | Renderer updates only on relevant data/viewport changes; hit-test metadata is stable and tied to custom object identity | Custom-series extension partial; target `tests/custom_series_rendering.rs`; Partial |
| EX-016 | Update series markers transactionally | Replace/update marker set; preserve ordering, shape/position, whitespace association and z-order; invalid marker leaves prior state | Marker scene builders only; target `tests/series_markers.rs`; Partial |
| EX-017 | Use the series-markers plugin API | Create plugin; set/read marker collection; empty set clears markers; detach is idempotent and releases primitive subscriptions/views | Scene-level tests only: `render::price_axis_marker_scene::tests::appends_fixed_line_label_background_and_text`, `render::time_axis_marker_scene::tests::appends_line_segments_for_each_pane_and_axis_label`; no series-owned plugin wrapper tests; Partial |
| EX-018 | Use the up/down-markers plugin API | Validate supported series; apply options; setData/update (including historical updates); derive marker transitions; read/set/clear markers; detach cleans subscriptions | No up/down plugin or automatic marker state machine; target `tests/up_down_markers.rs`; Missing |
| DR-001 | Drawing coordinate anchoring | Time/logical + price/pixel anchors; scale/pane ownership | Drawing subsystem exists; audit required; test target: src/drawing/model.rs; src/drawing/renderer.rs (inline unit tests)|
| DR-002 | Drawing edit lifecycle | Select, handles, move, resize, lock, hide, delete, cancel and undo policy | Drawing subsystem exists; audit required; test target: src/drawing/editing.rs; src/drawing/interaction.rs (inline unit tests)|
| DR-003 | Drawing serialization | Versioned stable representation; invalid/missing object handling | Audit required; test target: tests/drawing_serialization.rs (planned; persistence format missing)|
| DR-004 | Register and enumerate drawing tools | Registry advertises only implemented tools; descriptors expose category and stable identity; duplicate tool IDs are rejected | `DrawingToolRegistry`; `src/drawing/registry.rs` inline tests; Partial |
| DR-005 | Reproject domain-anchored drawings after scale changes | Time/price anchors remain stable while pixel geometry changes with viewport, price mode and pane ownership | Drawing anchors; target `tests/drawing_projection.rs`; Partial |
| DR-006 | Resolve drawing hit-test priority | Topmost z-index wins; nearest handle wins within drawing; hidden/unprojectable drawings are skipped | `DrawingStateManager`; `src/drawing/state.rs` inline tests; Partial |
| DR-007 | Apply drawing visibility and lock state | Hidden drawings do not render/hit; locked drawings remain selectable but cannot edit; delete semantics are deterministic | `DrawingStateManager`; `src/drawing/state.rs` inline tests; Partial |
| DR-008 | Cancel drawing edits on pointer/focus loss | Only captured pointer edits; cancel/focus loss restores original anchors; no partial model mutation | `DrawingEditController`; `src/drawing/editing.rs` and `src/drawing/interaction.rs` inline tests; Partial |
| DR-009 | Serialize and restore drawings | Stable versioned IDs/anchors/styles; malformed, unknown-version and missing-tool data return typed errors | No persistence format; target `tests/drawing_serialization.rs`; Missing |

## H. Formatting, visual options and export

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| FM-001 | Price/volume/percentage formatting | Precision, minMove, negative values, large values, locale separators | Formatter modules; Partial; test target: tests/price_formatting.rs; tests/formatting_extensions.rs; tests/locale_formatting.rs|
| FM-002 | Time/date formatting | UTC/business-day, locale, timezone/DST and custom callback | Formatter modules; Partial; test target: tests/locale_formatting.rs; src/formatting/time_axis_label_formatter.rs (inline unit tests)|
| FM-003 | Font/color/layout defaults | Exact defaults, gradients, theme changes and native font fallback | Scene styles only; Partial; test target: tests/series_visual_options.rs (planned; full visual options missing)|
| FM-004 | Label collision | Multiple labels, minimum spacing, edge ticks and resize | Label layout primitives; Partial; test target: tests/price_axis_label_layout.rs; tests/time_axis_label_layout.rs|
| FM-005 | Watermarks | Text lines, alignment, font fallback, alpha and image resource lifecycle | Missing; test target: tests/watermark_lifecycle.rs (planned; watermark API missing)|
| FM-006 | Screenshot/export | Layer selection, pixel ratio, background, crosshair and renderer host boundary | Missing API; test target: tests/chart_snapshot.rs (planned; screenshot API missing)|
| FM-007 | Attribution | Required visible attribution behavior and host integration | Product/legal review required; test target: docs/research/phase-0-source-attribution-audit.md (attribution/product decision)|
| FM-008 | Format prices against minimum movement | Precision derives from minMove; explicit precision adds trailing zeros; signed/large values remain finite and parseable | `PriceFormatter`; `tests/price_formatting.rs`; Partial |
| FM-009 | Resolve locale profiles and fallback | Supported tags resolve case-insensitively; unsupported tags do not silently choose an unrelated locale | `LocaleProfile`; `tests/locale_formatting.rs`; Partial |
| FM-010 | Format time with timezone and DST | Date-only ignores timezone; absolute timestamps honor IANA zone and DST transitions; invalid zones return typed errors | `UtcTimestamp`/formatter; `tests/locale_formatting.rs`; Partial |
| FM-011 | Layout time-axis labels under collision | Priority and minimum gaps are preserved; hidden/oversized labels are deterministic at resize boundaries | `TimeAxisLabelLayout`; `tests/time_axis_label_layout.rs`; Partial |
| FM-012 | Apply color/gradient defaults | Default colors and alpha are stable; per-point overrides do not leak across series; gradient endpoints interpolate correctly | Focused scene styles; target `tests/series_visual_options.rs`; Partial |
| FM-013 | Measure text and resolve native font fallback | Renderer supplies deterministic metrics; fallback font and missing glyph behavior do not corrupt axis layout | Host renderer concern; target `tests/text_metrics.rs`; N/A/decision |
| FM-014 | Manage text/image watermark resources | Text layout, alignment and alpha are deterministic; image loading failure and teardown release resources | No watermark API; target `tests/watermark_lifecycle.rs`; Missing |
| FM-015 | Export screenshot at device pixel ratio | Pixel ratio scales output dimensions; background/layer/crosshair flags are independent; renderer owns pixel encoding | No screenshot API; target `tests/chart_snapshot.rs`; Missing |
| FM-017 | Create, update and detach text/image watermark plugins | Factories attach to a pane; `getPane` resolves ownership; `applyOptions` updates text/image properties; detach releases subscriptions/image resources; failed image loading and pane/chart teardown are safe | No watermark plugin APIs or resource lifecycle; target `tests/watermark_lifecycle.rs`; Missing |
| FM-018 | Register custom color spaces and ordered color parsers | `colorSpace` defaults to `srgb` and accepts `display-p3`; `colorParsers` are tried in order until one returns `Rgba` or null; parsers are creation-time options; RGBA channels are 0-255 and alpha is 0-1 | `Color` supports sRGB RGBA only; no color-space selection, parser chain or public RGBA callback type; target `tests/color_space.rs`; Missing |

## I. Performance, invalidation and resource lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PF-001 | Large history ingestion | 10k/100k/1m points; bounded allocations and predictable asymptotic behavior | Buffers; benchmark suite needs chart workload; test target: benches/price_scale.rs (existing); benches/chart_data_layer.rs (planned)|
| PF-002 | Dense visible window | Work scales with visible range where possible, not total history | Scene builders; audit required; test target: tests/baseline_scene.rs; tests/render_scene_composition.rs; benches/visible_series_rendering.rs (planned)|
| PF-003 | Frequent latest updates | No avoidable full-history rebuild; benchmark append and replacement | Buffer primitives; no chart data layer; test target: benches/chart_data_layer.rs (planned; chart data layer missing)|
| PF-004 | Historical corrections | Correctness and cost measured separately from append path | O(n) insertion documented; test target: tests/series_buffer.rs; benches/chart_data_layer.rs (planned)|
| PF-005 | Pointer/crosshair movement | No full-series scan/allocation per event without evidence | No chart model; test target: tests/crosshair_data.rs|
| PF-006 | Multi-series/multi-pane | Scale/layout invalidation bounded to affected dependents | No invalidation graph; test target: benches/chart_invalidation.rs (planned; invalidation graph missing)|
| PF-007 | Repeated create/destroy | No retained handlers, stale IDs, resource leaks or unbounded caches | No chart lifecycle; test target: tests/chart_resource_lifecycle.rs (planned; chart lifecycle missing)|
| PF-008 | Scene allocation profile | Count allocations/bytes per primitive and per frame; compare baseline | Scene builders and Divan exist; test target: benches/price_scale.rs (existing; scene allocation benchmark pending)|
| PF-009 | Bulk setData replacement cost | Measure empty/ascending/invalid batches at 10k/100k/1m; validation failure preserves prior chart state | Buffer only; target `benches/chart_data_layer.rs`; Missing |
| PF-010 | Latest update and append cost | Separate append from latest replacement; no full-history rebuild; record allocations and viewport compensation | `SeriesBuffer`; target `benches/chart_data_layer.rs`; Partial |
| PF-011 | Historical correction cost | Measure insertion position and remap cost separately from append; maintain sorted data and logical indices | O(n) buffer insertion; target `benches/chart_data_layer.rs`; Partial |
| PF-012 | Tail pop and domain reconciliation cost | Pop one/many/all points; remove shared timestamps only when no remaining series references them | No public pop/data coordinator; target `benches/chart_data_layer.rs`; Missing |
| PF-013 | Crosshair lookup cost | Lookup cost follows sparse index structures; no full-series scan or per-event allocation for unchanged data | Individual resolver; target `benches/crosshair.rs`; Partial |
| PF-014 | Dependency-aware invalidation cost | Data/scale/layout changes invalidate only dependent scenes and hit regions; unrelated panes remain cached | No invalidation graph; target `benches/chart_invalidation.rs`; Missing |
| PF-015 | Primitive view-cache behavior under pointer movement | Stable view arrays avoid churn; changed views invalidate once; repeated requestUpdate is coalesced | No chart scheduler/cache; target `benches/primitive_lifecycle.rs`; Missing |
| PF-016 | Repeated chart create/destroy resource profile | Repeated lifecycle leaves no retained event handlers, IDs, scenes or host resources | No chart lifecycle; target `tests/chart_resource_lifecycle.rs`; Missing |
| PF-017 | Many panes and series scaling | Benchmark increasing panes/series; layout and autoscale work remains bounded to affected entities | No chart composition; target `benches/chart_layout.rs`; Missing |
| PF-018 | Dense visible-window rendering | Measure total history vs visible points; builder work and allocations track visible range where possible | Scene builders; target `benches/visible_series_rendering.rs`; Partial |
| PF-019 | Scene composition move/no-clone profile | Verify command order and allocations when appending many series scenes; compare move vs clone baseline | `src/render/scene.rs`: `append_scene_moves_validated_commands_in_order`; `tests/render_scene_composition.rs`: `distinct_series_builders_append_to_one_scene_and_keep_their_layers`, `sorting_composed_series_is_stable_within_each_layer`; Implemented primitive |
| PF-020 | Binary-search per-series visible slices | Locate first/last observations in a logical window for sparse series; half-open bounds; empty/out-of-range/single observation; historical insertion rebuilds shifted indices; implementation must avoid a full-history scan | `src/data/series_index_map.rs` uses `slice::partition_point`; `tests/series_index_map.rs`: `maps_sparse_series_in_both_directions`, `maps_each_series_independently_over_the_same_domain`, `rebuilding_after_historical_insertion_updates_shifted_indices`; Implemented primitive |
| SR-032 | Enable global data conflation | Default disabled; when enabled and bar spacing crosses the effective DPR/smoothing threshold, render aggregated points while preserving original source data and logical time identity | `HorzScaleOptions` conflation fields are present upstream; no Candela conflater/options; target `tests/conflation_options.rs`; Missing |
| SR-033 | Override conflation threshold per series | Per-series `conflationThresholdFactor` overrides global `HorzScaleOptions` value; `undefined` inherits global value; series may use different smoothing on one chart | No per-series conflation options; target `tests/series_options.rs`; Missing |
| SR-034 | Update data while conflation is active | Replacing the latest bar uses an efficient last-chunk path; appending uses normal chunk extension; historical updates with `historicalUpdate=true` are rejected for Line/Bar while conflation is enabled | No conflation state/cache; target `tests/conflation_integration.rs`; Missing |
| SR-035 | Provide a custom-series conflation reducer | Reducer receives exactly two typed contexts and returns one aggregated custom data item; custom reducer requires a valid `priceValueBuilder`; invalid builder state returns a typed error | No custom reducer/context API; target `tests/custom_series_conflation.rs`; Missing |
| SR-036 | Reset a custom autoscale provider to the default | After a custom provider changes the visible price range, applying `autoscaleInfoProvider: undefined` restores default autoscaling and the original price-to-coordinate mapping; null/undefined/omitted semantics remain distinct | `AutoScaleSource` primitives only; no series option/provider ownership; target `tests/series_options.rs`; Missing |
| SR-037 | Replace data after shared time-scale compaction while crosshair is hovered | Shorter `setData` replacements across multiple series compact logical indices atomically; pane-view caches are rebuilt before crosshair recomputation, with no stale-index reads or partial state | `SeriesBuffer`/`SharedTimeDomain` primitives; no chart-wide cache/event transaction; target `tests/data_compaction_crosshair.rs`; Partial |
| EX-019 | Render custom series with conflation metadata | Custom renderer receives `conflationFactor`; effective spacing is `conflationFactor * barSpacing`; reducer output remains aligned to original time/index and visible-range data | Custom series extension exists but no conflation context/reducer; target `tests/custom_series_conflation.rs`; Missing |
| PF-021 | Select conflation level from DPR and smoothing | Threshold accounts for device pixel ratio and smoothing factor; supported merge levels are powers of two and capped; empty, invalid and extreme inputs remain bounded | No conflation algorithm; target `tests/conflation.rs`; Missing |
| PF-022 | Merge chunks and preserve remainders | Exact multiples, single-item tails and partial chunks have deterministic behavior; streaming remainder merge matches a full rebuild; recursive and direct level construction agree | No chunk cache/remainder model; target `tests/conflation.rs`; Missing |
| PF-023 | Preserve OHLC and custom aggregation integrity | OHLC aggregation preserves first open, max high, min low and last close; custom reducers aggregate domain-specific fields without losing price-value/autoscale metadata | No conflation aggregation; target `tests/conflation.rs` and `tests/custom_series_conflation.rs`; Missing |
| PF-024 | Precompute conflation levels safely | Optional precompute is off by default; priority defaults to background; memory/load-time cost and zoom benefit are measurable; cancellation/teardown cannot retain stale caches | No precompute scheduler/cache; target `tests/conflation_precompute.rs` and `benches/conflation.rs`; Missing |

## J. Phase 0 gap register and implementation dependencies

| Priority | Gap | Why it blocks parity | Dependency |
|---|---|---|---|
| P0 | Exhaustive API/export/declaration reconciliation | Unknown public contracts cause rework | Package metadata + declarations |
| P0 | Effective option defaults/merge/validation contract | Every chart/series API depends on it | Option schemas |
| P0 | Atomic chart-owned data layer | Series lifecycle, shared time domain and event scope need one owner | Data primitives |
| P0 | Chart/series/pane identity and lifecycle | All higher-level APIs need stable ownership and teardown | Typed IDs + model |
| P1 | Unified invalidation/event ordering | Required for callbacks, rendering and efficient updates | Chart model |
| P1 | Horizontal behavior abstraction | Needed for custom/yield/options modes | Time/scale contracts |
| P1 | Price-scale registry and series assignment | Needed for multi-scale and autoscale parity | Chart/pane model |
| P1 | Conformance test harness | Prevents status inflation and regressions | Stable public API contracts |
| P2 | Indicator API and catalog | Product expansion after core data/series model | Multi-output series/panes |
| P2 | Drawing object lifecycle and toolbar integration | Product analysis feature, distinct from markers/primitives | Geometry, hit testing, pane/scale ownership |
| P3 | Renderer/app parity and Supercharts analysis | Separate product baseline and host implementation | Engine parity + app composition |

## K. Decisions and unresolved questions

These must remain explicit rather than silently choosing behavior:

1. Which upstream behaviors are truly host/browser-only, and what is the native Candela equivalent?
2. What compatibility policy should apply to mixed time representations across series?
3. What are exact event dispatch and subscription mutation semantics?
4. What is the public error policy after chart/series/pane removal?
5. How should custom renderer failures be isolated without panics or partially published scenes?
6. What screenshot contract belongs in the renderer-neutral engine versus native renderer?
7. What accessibility/keyboard interaction behavior is in scope for native parity?
8. Which upstream attribution requirements apply to the final product distribution? Review LICENSE/NOTICE with appropriate counsel; this engineering catalog is not legal advice.

## L. Evidence rules

- Upstream references must resolve to the pinned v5.3.0 tag/commit, not current `master`.
- Rust evidence must cite concrete source paths and named tests; module existence alone is insufficient.
- A proposed scenario is not a passing test. Keep status Partial/Missing until an executable test exercises the public contract.
- Benchmark claims require checked-in reproducible workloads and before/after measurements.
- Host-specific behavior is N/A only at the implementation-mechanism level; observable chart behavior still needs a native contract.
- Do not copy upstream source, tests, fixtures, fonts, logos or assets.
