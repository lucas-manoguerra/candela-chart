# Rust public API inventory (rustdoc snapshot)

Generated from `target/doc/candela_chart.json` against source baseline `245bc767374a2186151d64e9e2bb278a84e2eae4` using Rust 1.100.1; regenerated and verified on documentation head `5943c68ce75c077ddc80531053ea5218fc058f74`. This is a source inventory of the root-reachable re-export surface, not a claim of Lightweight Charts API parity. The per-family disposition column states the scope boundary for each exported symbol; behavior parity remains governed by the linked matrix and conformance catalog.

The inventory follows rustdoc re-export targets, so private implementation declarations not reachable through the public root modules are excluded. Source locations refer to the target declaration when rustdoc provides a span.

## `annotations`

Candela annotation primitives; price-line behavior is only a building block for the upstream series-owned price-line API.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PriceLine` | struct | `src\annotations\price_line.rs:18` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineError` | enum | `src\annotations\price_line.rs:258` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineCollection` | struct | `src\annotations\price_line_collection.rs:30` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineCollectionError` | enum | `src\annotations\price_line_collection.rs:258` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineHandle` | struct | `src\annotations\price_line_collection.rs:16` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `ResolvedPriceLine` | struct | `src\annotations\price_line_collection.rs:236` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `data`

Candela data-layer primitives; map to series data behavior but do not constitute chart-owned atomic data lifecycle.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DataError` | enum | `src\data\error.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Observation` | struct | `src\data\observation.rs:6` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SeriesBuffer` | struct | `src\data\series_buffer.rs:24` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `UpdateOutcome` | enum | `src\data\series_buffer.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SeriesIndexMap` | struct | `src\data\series_index_map.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `InsertTimeOutcome` | enum | `src\data\shared_time_domain.rs:25` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LogicalIndex` | struct | `src\data\shared_time_domain.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SharedTimeDomain` | struct | `src\data\shared_time_domain.rs:37` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `drawing`

Candela-native drawing model and interaction API; not a 1:1 export surface of Lightweight Charts v5.3.0.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DrawingEditController` | struct | `src\drawing\editing.rs:32` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingEditDraft` | struct | `src\drawing\editing.rs:8` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingEditError` | enum | `src\drawing\editing.rs:46` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingEditUpdate` | enum | `src\drawing\editing.rs:60` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `HitTestOptions` | struct | `src\drawing\geometry.rs:3` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `hit_test_point` | function | `src\drawing\geometry.rs:53` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `hit_test_segment` | function | `src\drawing\geometry.rs:19` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingDraft` | struct | `src\drawing\interaction.rs:8` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingInteractionController` | struct | `src\drawing\interaction.rs:74` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingInteractionError` | enum | `src\drawing\interaction.rs:259` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingInteractionUpdate` | enum | `src\drawing\interaction.rs:35` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `Drawing` | struct | `src\drawing\model.rs:90` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingAnchor` | struct | `src\drawing\model.rs:24` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingError` | enum | `src\drawing\model.rs:200` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingId` | struct | `src\drawing\model.rs:10` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingStyle` | struct | `src\drawing\model.rs:63` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingTool` | enum | `src\drawing\model.rs:49` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingToolDescriptor` | struct | `src\drawing\registry.rs:24` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingToolRegistry` | struct | `src\drawing\registry.rs:36` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `ToolCategory` | enum | `src\drawing\registry.rs:5` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingRenderError` | enum | `src\drawing\renderer.rs:63` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingRenderer` | struct | `src\drawing\renderer.rs:12` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingStateError` | enum | `src\drawing\state.rs:220` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `DrawingStateManager` | struct | `src\drawing\state.rs:10` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |

## `formatting`

Renderer-neutral formatting primitives; map to formatting behavior, not the full upstream formatter callback/options API.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PriceFormatError` | enum | `src\formatting\error.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LocaleProfile` | enum | `src\formatting\locale_profile.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `NumberFormat` | struct | `src\formatting\number_format.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PercentageFormatter` | struct | `src\formatting\percentage_formatter.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceFormatter` | struct | `src\formatting\price_formatter.rs:12` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `VolumeFormatter` | struct | `src\formatting\volume_formatter.rs:15` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisLabelError` | enum | `src\formatting\time_axis_label_formatter.rs:90` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisLabelFormatter` | struct | `src\formatting\time_axis_label_formatter.rs:37` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeLabelGranularity` | enum | `src\formatting\time_axis_label_formatter.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `interaction`

Crosshair and input primitives; map to crosshair/input behavior but do not constitute chart-wide event subscriptions.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `CrosshairError` | enum | `src\interaction\crosshair.rs:68` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairPosition` | struct | `src\interaction\crosshair.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SeriesCrosshairData` | enum | `src\interaction\crosshair.rs:42` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `resolve_series_data` | function | `src\interaction\crosshair.rs:79` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairIndexSnapCandidate` | struct | `src\interaction\crosshair_index_snap.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairIndexSnapError` | enum | `src\interaction\crosshair_index_snap.rs:42` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `snap_crosshair_to_visible_series_index` | function | `src\interaction\crosshair_index_snap.rs:56` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairMagnetCandidate` | struct | `src\interaction\crosshair_magnet.rs:30` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairMagnetCandidateKind` | enum | `src\interaction\crosshair_magnet.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairMagnetError` | enum | `src\interaction\crosshair_magnet.rs:71` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `select_crosshair_magnet_candidate` | function | `src\interaction\crosshair_magnet.rs:88` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairMode` | enum | `src\interaction\crosshair_mode.rs:6` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairLocation` | struct | `src\interaction\crosshair_state.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairState` | struct | `src\interaction\crosshair_state.rs:36` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineInputEvent` | enum | `src\interaction\price_line.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineInputOutcome` | struct | `src\interaction\price_line.rs:44` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineInputRouter` | struct | `src\interaction\price_line.rs:100` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `layout`

Renderer-neutral chart/pane layout primitives; not a stateful chart/pane lifecycle API.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `ChartLayout` | struct | `src\layout\chart_layout.rs:136` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LayoutOptions` | struct | `src\layout\chart_layout.rs:61` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LayoutRect` | struct | `src\layout\chart_layout.rs:13` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PaneLayout` | struct | `src\layout\chart_layout.rs:106` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LayoutError` | enum | `src\layout\error.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PaneId` | struct | `src\layout\pane_spec.rs:3` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PaneSpec` | struct | `src\layout\pane_spec.rs:19` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `render`

Renderer-neutral scene builders and commands; map to rendering behavior, not a complete chart renderer or series API.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `AreaSceneBuilder` | struct | `src\render\area_scene.rs:36` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `AreaSceneError` | enum | `src\render\area_scene.rs:241` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `AreaStyle` | struct | `src\render\area_scene.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BarSceneBuilder` | struct | `src\render\bar_scene.rs:51` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BarSceneError` | enum | `src\render\bar_scene.rs:218` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BarStyle` | struct | `src\render\bar_scene.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BaselineSceneBuilder` | struct | `src\render\baseline_scene.rs:47` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BaselineSceneError` | enum | `src\render\baseline_scene.rs:351` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `BaselineStyle` | struct | `src\render\baseline_scene.rs:29` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CandlePaint` | struct | `src\render\candlestick_scene.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CandlestickSceneBuilder` | struct | `src\render\candlestick_scene.rs:87` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CandlestickSceneError` | enum | `src\render\candlestick_scene.rs:199` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CandlestickStyle` | struct | `src\render\candlestick_scene.rs:39` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairSceneBuilder` | struct | `src\render\crosshair_scene.rs:48` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairSceneError` | enum | `src\render\crosshair_scene.rs:104` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CrosshairSceneStyle` | struct | `src\render\crosshair_scene.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `GridBuilder` | struct | `src\render\grid.rs:55` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `GridError` | enum | `src\render\grid.rs:132` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PaneGridTicks` | struct | `src\render\grid.rs:17` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HistogramSceneBuilder` | struct | `src\render\histogram_scene.rs:52` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HistogramSceneError` | enum | `src\render\histogram_scene.rs:140` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HistogramStyle` | struct | `src\render\histogram_scene.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LineInterpolation` | enum | `src\render\line_scene.rs:37` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LineSceneBuilder` | struct | `src\render\line_scene.rs:50` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LineSceneError` | enum | `src\render\line_scene.rs:245` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LineStyle` | struct | `src\render\line_scene.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisMarker` | struct | `src\render\price_axis_marker_scene.rs:66` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisMarkerError` | enum | `src\render\price_axis_marker_scene.rs:243` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisMarkerSceneBuilder` | struct | `src\render\price_axis_marker_scene.rs:179` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisMarkerStyle` | struct | `src\render\price_axis_marker_scene.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisSceneBuilder` | struct | `src\render\price_axis_scene.rs:85` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisSceneError` | enum | `src\render\price_axis_scene.rs:219` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisSceneInput` | struct | `src\render\price_axis_scene.rs:54` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisSceneStyle` | struct | `src\render\price_axis_scene.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineTitle` | struct | `src\render\price_line_title_scene.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineTitleError` | enum | `src\render\price_line_title_scene.rs:131` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineTitleSceneBuilder` | struct | `src\render\price_line_title_scene.rs:76` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceLineTitleStyle` | struct | `src\render\price_line_title_scene.rs:46` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Color` | struct | `src\render\scene.rs:71` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Point` | struct | `src\render\scene.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Primitive` | enum | `src\render\scene.rs:180` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Rect` | struct | `src\render\scene.rs:34` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `RenderScene` | struct | `src\render\scene.rs:309` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SceneCommand` | struct | `src\render\scene.rs:289` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SceneError` | enum | `src\render\scene.rs:355` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Stroke` | struct | `src\render\scene.rs:119` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `StrokePattern` | enum | `src\render\scene.rs:103` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisMarker` | struct | `src\render\time_axis_marker_scene.rs:72` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisMarkerError` | enum | `src\render\time_axis_marker_scene.rs:235` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisMarkerSceneBuilder` | struct | `src\render\time_axis_marker_scene.rs:164` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisMarkerStyle` | struct | `src\render\time_axis_marker_scene.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisSceneBuilder` | struct | `src\render\time_axis_scene.rs:82` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisSceneError` | enum | `src\render\time_axis_scene.rs:216` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisSceneStyle` | struct | `src\render\time_axis_scene.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `scale`

Scale/viewport primitives; map to scale behavior but do not constitute chart-owned scale handles/options/events.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `BarSpacingConstraints` | struct | `src\scale\bar_spacing.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalEdgeConstraints` | struct | `src\scale\edge_constraints.rs:4` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalScaleTransform` | struct | `src\scale\horizontal.rs:82` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LogicalCoordinate` | struct | `src\scale\horizontal.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `ScaleError` | enum | `src\scale\horizontal.rs:51` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `ScreenCoordinate` | struct | `src\scale\horizontal.rs:33` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisLabel` | struct | `src\scale\price_axis_label.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisLabelLayout` | struct | `src\scale\price_axis_label_layout.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceAxisLabelLayoutError` | enum | `src\scale\price_axis_label_layout_error.rs:7` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceCoordinate` | struct | `src\scale\price_coordinate.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceRangeAccumulator` | struct | `src\scale\price_range_accumulator.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceRangeBounds` | struct | `src\scale\price_range_bounds.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScale` | struct | `src\scale\price_scale.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRange` | struct | `src\scale\price_scale_auto_range.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeResult` | struct | `src\scale\price_scale_auto_range.rs:107` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeCoordinator` | struct | `src\scale\price_scale_auto_range_coordinator.rs:53` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeCoordinatorError` | enum | `src\scale\price_scale_auto_range_coordinator.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeStatus` | enum | `src\scale\price_scale_auto_range_coordinator.rs:19` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeUpdate` | struct | `src\scale\price_scale_auto_range_coordinator.rs:30` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleAutoRangeSource` | trait | `src\scale\price_scale_auto_range_source.rs:15` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `SeriesPriceScaleSource` | struct | `src\scale\price_scale_auto_range_source.rs:38` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleError` | enum | `src\scale\price_scale_error.rs:6` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleInputEvent` | enum | `src\scale\price_scale_input_event.rs:16` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleInputTarget` | enum | `src\scale\price_scale_input_event.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleInputOutcome` | struct | `src\scale\price_scale_input_router.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleInputRouter` | struct | `src\scale\price_scale_input_router.rs:52` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleInteraction` | struct | `src\scale\price_scale_interaction.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleMargins` | struct | `src\scale\price_scale_margins.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleMode` | enum | `src\scale\price_scale_mode.rs:3` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleOptions` | struct | `src\scale\price_scale_options.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScalePixelMargins` | struct | `src\scale\price_scale_pixel_margins.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleRange` | struct | `src\scale\price_scale_range.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleRangeBounds` | struct | `src\scale\price_scale_range_bounds.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleSourceRange` | struct | `src\scale\price_scale_source_range.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceScaleState` | struct | `src\scale\price_scale_state.rs:13` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickMark` | struct | `src\scale\price_tick_mark.rs:13` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickMarkBuilder` | struct | `src\scale\price_tick_mark.rs:42` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickMarkError` | enum | `src\scale\price_tick_mark_error.rs:7` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickMarkOptions` | struct | `src\scale\price_tick_mark_options.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickSpanCalculator` | struct | `src\scale\price_tick_span.rs:12` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTickSpanError` | enum | `src\scale\price_tick_span_error.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `LogarithmicFormula` | struct | `src\scale\price_transform.rs:9` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceTransform` | struct | `src\scale\price_transform.rs:74` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisLabel` | struct | `src\scale\time_axis_label_layout.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisLabelLayout` | struct | `src\scale\time_axis_label_layout.rs:82` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeAxisLabelLayoutError` | enum | `src\scale\time_axis_label_layout.rs:206` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimePointRange` | struct | `src\scale\time_scale.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeScale` | struct | `src\scale\time_scale.rs:54` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeScaleError` | enum | `src\scale\time_scale.rs:32` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickCandidateGenerationError` | enum | `src\scale\time_tick_candidate.rs:193` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickCandidateGenerator` | struct | `src\scale\time_tick_candidate.rs:57` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickPoint` | struct | `src\scale\time_tick_candidate.rs:17` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickCandidate` | struct | `src\scale\time_tick_mark.rs:21` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickMark` | struct | `src\scale\time_tick_mark.rs:62` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickMarkBuilder` | struct | `src\scale\time_tick_mark.rs:115` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickMarkError` | enum | `src\scale\time_tick_mark.rs:94` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeTickWeight` | enum | `src\scale\time_tick_mark.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalDataDomainChange` | enum | `src\scale\viewport\data_update.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalScrollBounds` | struct | `src\scale\viewport\scroll_bounds.rs:5` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalViewport` | struct | `src\scale\viewport.rs:27` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `HorizontalViewportTransitionSnapshot` | struct | `src\scale\viewport\transition_snapshot.rs:11` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `RightOffsetMode` | enum | `src\scale\viewport\right_offset.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `ViewportError` | enum | `src\scale\viewport_error.rs:6` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `VisibleLogicalRange` | struct | `src\scale\visible_range.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `VisibleSeriesPriceRange` | struct | `src\scale\visible_series_price_range.rs:14` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `time`

Time-domain value types; map to upstream time values with input compatibility and normalization gaps tracked separately.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `CalendarDate` | struct | `src\time\calendar_date.rs:13` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `CalendarDateError` | struct | `src\time\calendar_date.rs:78` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeDomain` | enum | `src\time\time_point.rs:34` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimePoint` | enum | `src\time\time_point.rs:10` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimeZoneError` | struct | `src\time\utc_timestamp.rs:103` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimestampError` | struct | `src\time\utc_timestamp.rs:94` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `TimestampParseError` | struct | `src\time\utc_timestamp.rs:98` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `UtcTimestamp` | struct | `src\time\utc_timestamp.rs:13` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `values`

Validated Rust series value types/traits; map to built-in data value semantics, not upstream series instances.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `ChartValue` | trait | `src\values\chart_value.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `FiniteValue` | struct | `src\values\finite_value.rs:7` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `Ohlc` | struct | `src\values\ohlc.rs:7` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `PriceValue` | trait | `src\values\price_value.rs:8` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `ScalarValue` | trait | `src\values\scalar_value.rs:4` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |
| `VolumeValue` | struct | `src\values\volume_value.rs:7` | no | Partial — reusable Rust primitive/value/renderer contract; chart-owned public API integration, complete options/events or lifecycle is not implied. |

## `indicators`

Candela-native technical indicator calculations; not part of the Lightweight Charts v5.3.0 core public API.

| Public symbol | Kind | Target declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `ExponentialMovingAverage` | struct | `src\indicators\ema.rs:6` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `IndicatorError` | enum | `src\indicators\error.rs:6` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `MovingAverageConvergenceDivergence` | struct | `src\indicators\macd.rs:6` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `MovingAverageConvergenceDivergenceOutput` | struct | `src\indicators\macd.rs:14` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `RelativeStrengthIndex` | struct | `src\indicators\rsi.rs:13` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `RelativeStrengthIndexError` | enum | `src\indicators\rsi.rs:144` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |
| `SimpleMovingAverage` | struct | `src\indicators\sma.rs:7` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API export. |

## Snapshot summary

- Public root modules: **11**.
- Explicit root-module re-export statements: **97** (grouped statements may expose multiple symbols).
- Reachable re-exported symbols inventoried: **211**.
- Deprecation metadata: resolved from rustdoc for each re-export target; no symbol in this snapshot was marked deprecated.

## Disposition rules

- A Rust-native primitive is not automatically equivalent to an upstream public API wrapper.
- `annotations`, `data`, `formatting`, `interaction`, `layout`, `render`, `scale`, `time`, and `values` contribute to corresponding behavior families; the matrix records whether each family is missing, partial, or implemented at the explicitly named level.
- `drawing` and `indicators` are Candela-native extensions and are not counted as direct Lightweight Charts core API parity.
- This inventory covers root-reachable re-exported declarations. Public associated items (methods, fields, trait members, generic bounds and callback contracts) still require declaration-level signature reconciliation and remain open in issue #104.
