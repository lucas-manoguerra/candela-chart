# Rust public API inventory (rustdoc snapshot)

Generated from `target/doc/candela_chart.json` on the `docs/104-v5.3-behavior-conformance` branch using Rust 1.100.1. This is a source inventory of the root-reachable re-export surface, not a claim of Lightweight Charts API parity. The per-family disposition column states the scope boundary for each exported symbol; behavior parity remains governed by the linked matrix and conformance catalog.

The inventory follows rustdoc re-export targets, so private implementation declarations not reachable through the public root modules are excluded. Source locations refer to the target declaration when rustdoc provides a span.

## `annotations`

Candela annotation primitives; price-line behavior is only a building block for the upstream series-owned price-line API.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `PriceLine` | struct | `src\annotations\price_line.rs:18` | no |
| `PriceLineError` | enum | `src\annotations\price_line.rs:258` | no |
| `PriceLineCollection` | struct | `src\annotations\price_line_collection.rs:30` | no |
| `PriceLineCollectionError` | enum | `src\annotations\price_line_collection.rs:258` | no |
| `PriceLineHandle` | struct | `src\annotations\price_line_collection.rs:16` | no |
| `ResolvedPriceLine` | struct | `src\annotations\price_line_collection.rs:236` | no |

## `data`

Candela data-layer primitives; map to series data behavior but do not constitute chart-owned atomic data lifecycle.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `DataError` | enum | `src\data\error.rs:5` | no |
| `Observation` | struct | `src\data\observation.rs:6` | no |
| `SeriesBuffer` | struct | `src\data\series_buffer.rs:24` | no |
| `UpdateOutcome` | enum | `src\data\series_buffer.rs:11` | no |
| `SeriesIndexMap` | struct | `src\data\series_index_map.rs:21` | no |
| `InsertTimeOutcome` | enum | `src\data\shared_time_domain.rs:25` | no |
| `LogicalIndex` | struct | `src\data\shared_time_domain.rs:11` | no |
| `SharedTimeDomain` | struct | `src\data\shared_time_domain.rs:37` | no |

## `drawing`

Candela-native drawing model and interaction API; not a 1:1 export surface of Lightweight Charts v5.3.0.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `DrawingEditController` | struct | `src\drawing\editing.rs:32` | no |
| `DrawingEditDraft` | struct | `src\drawing\editing.rs:8` | no |
| `DrawingEditError` | enum | `src\drawing\editing.rs:46` | no |
| `DrawingEditUpdate` | enum | `src\drawing\editing.rs:60` | no |
| `HitTestOptions` | struct | `src\drawing\geometry.rs:3` | no |
| `hit_test_point` | function | `src\drawing\geometry.rs:53` | no |
| `hit_test_segment` | function | `src\drawing\geometry.rs:19` | no |
| `DrawingDraft` | struct | `src\drawing\interaction.rs:8` | no |
| `DrawingInteractionController` | struct | `src\drawing\interaction.rs:74` | no |
| `DrawingInteractionError` | enum | `src\drawing\interaction.rs:259` | no |
| `DrawingInteractionUpdate` | enum | `src\drawing\interaction.rs:35` | no |
| `Drawing` | struct | `src\drawing\model.rs:90` | no |
| `DrawingAnchor` | struct | `src\drawing\model.rs:24` | no |
| `DrawingError` | enum | `src\drawing\model.rs:200` | no |
| `DrawingId` | struct | `src\drawing\model.rs:10` | no |
| `DrawingStyle` | struct | `src\drawing\model.rs:63` | no |
| `DrawingTool` | enum | `src\drawing\model.rs:49` | no |
| `DrawingToolDescriptor` | struct | `src\drawing\registry.rs:24` | no |
| `DrawingToolRegistry` | struct | `src\drawing\registry.rs:36` | no |
| `ToolCategory` | enum | `src\drawing\registry.rs:5` | no |
| `DrawingRenderError` | enum | `src\drawing\renderer.rs:63` | no |
| `DrawingRenderer` | struct | `src\drawing\renderer.rs:12` | no |
| `DrawingStateError` | enum | `src\drawing\state.rs:220` | no |
| `DrawingStateManager` | struct | `src\drawing\state.rs:10` | no |

## `formatting`

Renderer-neutral formatting primitives; map to formatting behavior, not the full upstream formatter callback/options API.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `PriceFormatError` | enum | `src\formatting\error.rs:5` | no |
| `LocaleProfile` | enum | `src\formatting\locale_profile.rs:9` | no |
| `NumberFormat` | struct | `src\formatting\number_format.rs:10` | no |
| `PercentageFormatter` | struct | `src\formatting\percentage_formatter.rs:11` | no |
| `PriceFormatter` | struct | `src\formatting\price_formatter.rs:12` | no |
| `VolumeFormatter` | struct | `src\formatting\volume_formatter.rs:15` | no |
| `TimeAxisLabelError` | enum | `src\formatting\time_axis_label_formatter.rs:90` | no |
| `TimeAxisLabelFormatter` | struct | `src\formatting\time_axis_label_formatter.rs:37` | no |
| `TimeLabelGranularity` | enum | `src\formatting\time_axis_label_formatter.rs:10` | no |

## `interaction`

Crosshair and input primitives; map to crosshair/input behavior but do not constitute chart-wide event subscriptions.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `CrosshairError` | enum | `src\interaction\crosshair.rs:68` | no |
| `CrosshairPosition` | struct | `src\interaction\crosshair.rs:8` | no |
| `SeriesCrosshairData` | enum | `src\interaction\crosshair.rs:42` | no |
| `resolve_series_data` | function | `src\interaction\crosshair.rs:79` | no |
| `CrosshairIndexSnapCandidate` | struct | `src\interaction\crosshair_index_snap.rs:11` | no |
| `CrosshairIndexSnapError` | enum | `src\interaction\crosshair_index_snap.rs:42` | no |
| `snap_crosshair_to_visible_series_index` | function | `src\interaction\crosshair_index_snap.rs:56` | no |
| `CrosshairMagnetCandidate` | struct | `src\interaction\crosshair_magnet.rs:30` | no |
| `CrosshairMagnetCandidateKind` | enum | `src\interaction\crosshair_magnet.rs:9` | no |
| `CrosshairMagnetError` | enum | `src\interaction\crosshair_magnet.rs:71` | no |
| `select_crosshair_magnet_candidate` | function | `src\interaction\crosshair_magnet.rs:88` | no |
| `CrosshairMode` | enum | `src\interaction\crosshair_mode.rs:6` | no |
| `CrosshairLocation` | struct | `src\interaction\crosshair_state.rs:11` | no |
| `CrosshairState` | struct | `src\interaction\crosshair_state.rs:36` | no |
| `PriceLineInputEvent` | enum | `src\interaction\price_line.rs:14` | no |
| `PriceLineInputOutcome` | struct | `src\interaction\price_line.rs:44` | no |
| `PriceLineInputRouter` | struct | `src\interaction\price_line.rs:100` | no |

## `layout`

Renderer-neutral chart/pane layout primitives; not a stateful chart/pane lifecycle API.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `ChartLayout` | struct | `src\layout\chart_layout.rs:136` | no |
| `LayoutOptions` | struct | `src\layout\chart_layout.rs:61` | no |
| `LayoutRect` | struct | `src\layout\chart_layout.rs:13` | no |
| `PaneLayout` | struct | `src\layout\chart_layout.rs:106` | no |
| `LayoutError` | enum | `src\layout\error.rs:5` | no |
| `PaneId` | struct | `src\layout\pane_spec.rs:3` | no |
| `PaneSpec` | struct | `src\layout\pane_spec.rs:19` | no |

## `render`

Renderer-neutral scene builders and commands; map to rendering behavior, not a complete chart renderer or series API.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `AreaSceneBuilder` | struct | `src\render\area_scene.rs:36` | no |
| `AreaSceneError` | enum | `src\render\area_scene.rs:241` | no |
| `AreaStyle` | struct | `src\render\area_scene.rs:21` | no |
| `BarSceneBuilder` | struct | `src\render\bar_scene.rs:51` | no |
| `BarSceneError` | enum | `src\render\bar_scene.rs:218` | no |
| `BarStyle` | struct | `src\render\bar_scene.rs:21` | no |
| `BaselineSceneBuilder` | struct | `src\render\baseline_scene.rs:47` | no |
| `BaselineSceneError` | enum | `src\render\baseline_scene.rs:351` | no |
| `BaselineStyle` | struct | `src\render\baseline_scene.rs:29` | no |
| `CandlePaint` | struct | `src\render\candlestick_scene.rs:21` | no |
| `CandlestickSceneBuilder` | struct | `src\render\candlestick_scene.rs:87` | no |
| `CandlestickSceneError` | enum | `src\render\candlestick_scene.rs:199` | no |
| `CandlestickStyle` | struct | `src\render\candlestick_scene.rs:39` | no |
| `CrosshairSceneBuilder` | struct | `src\render\crosshair_scene.rs:48` | no |
| `CrosshairSceneError` | enum | `src\render\crosshair_scene.rs:104` | no |
| `CrosshairSceneStyle` | struct | `src\render\crosshair_scene.rs:14` | no |
| `GridBuilder` | struct | `src\render\grid.rs:55` | no |
| `GridError` | enum | `src\render\grid.rs:132` | no |
| `PaneGridTicks` | struct | `src\render\grid.rs:17` | no |
| `HistogramSceneBuilder` | struct | `src\render\histogram_scene.rs:52` | no |
| `HistogramSceneError` | enum | `src\render\histogram_scene.rs:140` | no |
| `HistogramStyle` | struct | `src\render\histogram_scene.rs:21` | no |
| `LineInterpolation` | enum | `src\render\line_scene.rs:37` | no |
| `LineSceneBuilder` | struct | `src\render\line_scene.rs:50` | no |
| `LineSceneError` | enum | `src\render\line_scene.rs:245` | no |
| `LineStyle` | struct | `src\render\line_scene.rs:21` | no |
| `PriceAxisMarker` | struct | `src\render\price_axis_marker_scene.rs:66` | no |
| `PriceAxisMarkerError` | enum | `src\render\price_axis_marker_scene.rs:243` | no |
| `PriceAxisMarkerSceneBuilder` | struct | `src\render\price_axis_marker_scene.rs:179` | no |
| `PriceAxisMarkerStyle` | struct | `src\render\price_axis_marker_scene.rs:11` | no |
| `PriceAxisSceneBuilder` | struct | `src\render\price_axis_scene.rs:85` | no |
| `PriceAxisSceneError` | enum | `src\render\price_axis_scene.rs:219` | no |
| `PriceAxisSceneInput` | struct | `src\render\price_axis_scene.rs:54` | no |
| `PriceAxisSceneStyle` | struct | `src\render\price_axis_scene.rs:14` | no |
| `PriceLineTitle` | struct | `src\render\price_line_title_scene.rs:11` | no |
| `PriceLineTitleError` | enum | `src\render\price_line_title_scene.rs:131` | no |
| `PriceLineTitleSceneBuilder` | struct | `src\render\price_line_title_scene.rs:76` | no |
| `PriceLineTitleStyle` | struct | `src\render\price_line_title_scene.rs:46` | no |
| `Color` | struct | `src\render\scene.rs:71` | no |
| `Point` | struct | `src\render\scene.rs:11` | no |
| `Primitive` | enum | `src\render\scene.rs:180` | no |
| `Rect` | struct | `src\render\scene.rs:34` | no |
| `RenderScene` | struct | `src\render\scene.rs:309` | no |
| `SceneCommand` | struct | `src\render\scene.rs:289` | no |
| `SceneError` | enum | `src\render\scene.rs:355` | no |
| `Stroke` | struct | `src\render\scene.rs:119` | no |
| `StrokePattern` | enum | `src\render\scene.rs:103` | no |
| `TimeAxisMarker` | struct | `src\render\time_axis_marker_scene.rs:72` | no |
| `TimeAxisMarkerError` | enum | `src\render\time_axis_marker_scene.rs:235` | no |
| `TimeAxisMarkerSceneBuilder` | struct | `src\render\time_axis_marker_scene.rs:164` | no |
| `TimeAxisMarkerStyle` | struct | `src\render\time_axis_marker_scene.rs:11` | no |
| `TimeAxisSceneBuilder` | struct | `src\render\time_axis_scene.rs:82` | no |
| `TimeAxisSceneError` | enum | `src\render\time_axis_scene.rs:216` | no |
| `TimeAxisSceneStyle` | struct | `src\render\time_axis_scene.rs:14` | no |

## `scale`

Scale/viewport primitives; map to scale behavior but do not constitute chart-owned scale handles/options/events.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `BarSpacingConstraints` | struct | `src\scale\bar_spacing.rs:8` | no |
| `HorizontalEdgeConstraints` | struct | `src\scale\edge_constraints.rs:4` | no |
| `HorizontalScaleTransform` | struct | `src\scale\horizontal.rs:82` | no |
| `LogicalCoordinate` | struct | `src\scale\horizontal.rs:8` | no |
| `ScaleError` | enum | `src\scale\horizontal.rs:51` | no |
| `ScreenCoordinate` | struct | `src\scale\horizontal.rs:33` | no |
| `PriceAxisLabel` | struct | `src\scale\price_axis_label.rs:9` | no |
| `PriceAxisLabelLayout` | struct | `src\scale\price_axis_label_layout.rs:9` | no |
| `PriceAxisLabelLayoutError` | enum | `src\scale\price_axis_label_layout_error.rs:7` | no |
| `PriceCoordinate` | struct | `src\scale\price_coordinate.rs:5` | no |
| `PriceRangeAccumulator` | struct | `src\scale\price_range_accumulator.rs:9` | no |
| `PriceRangeBounds` | struct | `src\scale\price_range_bounds.rs:9` | no |
| `PriceScale` | struct | `src\scale\price_scale.rs:11` | no |
| `PriceScaleAutoRange` | struct | `src\scale\price_scale_auto_range.rs:11` | no |
| `PriceScaleAutoRangeResult` | struct | `src\scale\price_scale_auto_range.rs:107` | no |
| `PriceScaleAutoRangeCoordinator` | struct | `src\scale\price_scale_auto_range_coordinator.rs:53` | no |
| `PriceScaleAutoRangeCoordinatorError` | enum | `src\scale\price_scale_auto_range_coordinator.rs:10` | no |
| `PriceScaleAutoRangeStatus` | enum | `src\scale\price_scale_auto_range_coordinator.rs:19` | no |
| `PriceScaleAutoRangeUpdate` | struct | `src\scale\price_scale_auto_range_coordinator.rs:30` | no |
| `PriceScaleAutoRangeSource` | trait | `src\scale\price_scale_auto_range_source.rs:15` | no |
| `SeriesPriceScaleSource` | struct | `src\scale\price_scale_auto_range_source.rs:38` | no |
| `PriceScaleError` | enum | `src\scale\price_scale_error.rs:6` | no |
| `PriceScaleInputEvent` | enum | `src\scale\price_scale_input_event.rs:16` | no |
| `PriceScaleInputTarget` | enum | `src\scale\price_scale_input_event.rs:5` | no |
| `PriceScaleInputOutcome` | struct | `src\scale\price_scale_input_router.rs:11` | no |
| `PriceScaleInputRouter` | struct | `src\scale\price_scale_input_router.rs:52` | no |
| `PriceScaleInteraction` | struct | `src\scale\price_scale_interaction.rs:14` | no |
| `PriceScaleMargins` | struct | `src\scale\price_scale_margins.rs:5` | no |
| `PriceScaleMode` | enum | `src\scale\price_scale_mode.rs:3` | no |
| `PriceScaleOptions` | struct | `src\scale\price_scale_options.rs:5` | no |
| `PriceScalePixelMargins` | struct | `src\scale\price_scale_pixel_margins.rs:5` | no |
| `PriceScaleRange` | struct | `src\scale\price_scale_range.rs:5` | no |
| `PriceScaleRangeBounds` | struct | `src\scale\price_scale_range_bounds.rs:5` | no |
| `PriceScaleSourceRange` | struct | `src\scale\price_scale_source_range.rs:5` | no |
| `PriceScaleState` | struct | `src\scale\price_scale_state.rs:13` | no |
| `PriceTickMark` | struct | `src\scale\price_tick_mark.rs:13` | no |
| `PriceTickMarkBuilder` | struct | `src\scale\price_tick_mark.rs:42` | no |
| `PriceTickMarkError` | enum | `src\scale\price_tick_mark_error.rs:7` | no |
| `PriceTickMarkOptions` | struct | `src\scale\price_tick_mark_options.rs:5` | no |
| `PriceTickSpanCalculator` | struct | `src\scale\price_tick_span.rs:12` | no |
| `PriceTickSpanError` | enum | `src\scale\price_tick_span_error.rs:5` | no |
| `LogarithmicFormula` | struct | `src\scale\price_transform.rs:9` | no |
| `PriceTransform` | struct | `src\scale\price_transform.rs:74` | no |
| `TimeAxisLabel` | struct | `src\scale\time_axis_label_layout.rs:10` | no |
| `TimeAxisLabelLayout` | struct | `src\scale\time_axis_label_layout.rs:82` | no |
| `TimeAxisLabelLayoutError` | enum | `src\scale\time_axis_label_layout.rs:206` | no |
| `TimePointRange` | struct | `src\scale\time_scale.rs:14` | no |
| `TimeScale` | struct | `src\scale\time_scale.rs:54` | no |
| `TimeScaleError` | enum | `src\scale\time_scale.rs:32` | no |
| `TimeTickCandidateGenerationError` | enum | `src\scale\time_tick_candidate.rs:193` | no |
| `TimeTickCandidateGenerator` | struct | `src\scale\time_tick_candidate.rs:57` | no |
| `TimeTickPoint` | struct | `src\scale\time_tick_candidate.rs:17` | no |
| `TimeTickCandidate` | struct | `src\scale\time_tick_mark.rs:21` | no |
| `TimeTickMark` | struct | `src\scale\time_tick_mark.rs:62` | no |
| `TimeTickMarkBuilder` | struct | `src\scale\time_tick_mark.rs:115` | no |
| `TimeTickMarkError` | enum | `src\scale\time_tick_mark.rs:94` | no |
| `TimeTickWeight` | enum | `src\scale\time_tick_mark.rs:10` | no |
| `HorizontalDataDomainChange` | enum | `src\scale\viewport\data_update.rs:8` | no |
| `HorizontalScrollBounds` | struct | `src\scale\viewport\scroll_bounds.rs:5` | no |
| `HorizontalViewport` | struct | `src\scale\viewport.rs:27` | no |
| `HorizontalViewportTransitionSnapshot` | struct | `src\scale\viewport\transition_snapshot.rs:11` | no |
| `RightOffsetMode` | enum | `src\scale\viewport\right_offset.rs:8` | no |
| `ViewportError` | enum | `src\scale\viewport_error.rs:6` | no |
| `VisibleLogicalRange` | struct | `src\scale\visible_range.rs:8` | no |
| `VisibleSeriesPriceRange` | struct | `src\scale\visible_series_price_range.rs:14` | no |

## `time`

Time-domain value types; map to upstream time values with input compatibility and normalization gaps tracked separately.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `CalendarDate` | struct | `src\time\calendar_date.rs:13` | no |
| `CalendarDateError` | struct | `src\time\calendar_date.rs:78` | no |
| `TimeDomain` | enum | `src\time\time_point.rs:34` | no |
| `TimePoint` | enum | `src\time\time_point.rs:10` | no |
| `TimeZoneError` | struct | `src\time\utc_timestamp.rs:103` | no |
| `TimestampError` | struct | `src\time\utc_timestamp.rs:94` | no |
| `TimestampParseError` | struct | `src\time\utc_timestamp.rs:98` | no |
| `UtcTimestamp` | struct | `src\time\utc_timestamp.rs:13` | no |

## `values`

Validated Rust series value types/traits; map to built-in data value semantics, not upstream series instances.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `ChartValue` | trait | `src\values\chart_value.rs:8` | no |
| `FiniteValue` | struct | `src\values\finite_value.rs:7` | no |
| `Ohlc` | struct | `src\values\ohlc.rs:7` | no |
| `PriceValue` | trait | `src\values\price_value.rs:8` | no |
| `ScalarValue` | trait | `src\values\scalar_value.rs:4` | no |
| `VolumeValue` | struct | `src\values\volume_value.rs:7` | no |

## `indicators`

Candela-native technical indicator calculations; not part of the Lightweight Charts v5.3.0 core public API.

| Public symbol | Kind | Target declaration | Deprecated |
|---|---|---|---|
| `ExponentialMovingAverage` | struct | `src\indicators\ema.rs:6` | no |
| `IndicatorError` | enum | `src\indicators\error.rs:6` | no |
| `MovingAverageConvergenceDivergence` | struct | `src\indicators\macd.rs:6` | no |
| `MovingAverageConvergenceDivergenceOutput` | struct | `src\indicators\macd.rs:14` | no |
| `RelativeStrengthIndex` | struct | `src\indicators\rsi.rs:13` | no |
| `RelativeStrengthIndexError` | enum | `src\indicators\rsi.rs:144` | no |
| `SimpleMovingAverage` | struct | `src\indicators\sma.rs:7` | no |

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
