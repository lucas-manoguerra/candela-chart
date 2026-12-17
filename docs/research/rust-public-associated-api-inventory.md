# Rust public associated API inventory (rustdoc snapshot)

Generated from `target/doc/candela_chart.json` on the audited `f2be5b2` source tree using Rust 1.100.1. Companion: [root-reachable re-export inventory](rust-public-api-inventory.md). This document enumerates public inherent associated items, public trait members, enum variants (public through their exported enum), and visible public fields reachable through exported root symbols. It is a Rust declaration inventory, not a claim of 1:1 Lightweight Charts API parity.

Standard-library trait implementation members are excluded; only inherent impl members and members declared by exported traits are listed. The parity disposition is inherited from the owning root module and must be reconciled against the behavior matrix/catalog.

## `annotations`

### `PriceLine`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\annotations\price_line.rs:35` | no |
| `with_id` | function | `src\annotations\price_line.rs:55` | no |
| `with_stroke` | function | `src\annotations\price_line.rs:61` | no |
| `with_line_visible` | function | `src\annotations\price_line.rs:67` | no |
| `with_axis_label_visible` | function | `src\annotations\price_line.rs:73` | no |
| `with_title` | function | `src\annotations\price_line.rs:79` | no |
| `with_axis_label_colors` | function | `src\annotations\price_line.rs:87` | no |
| `with_hit_test_tolerance` | function | `src\annotations\price_line.rs:98` | no |
| `id` | function | `src\annotations\price_line.rs:109` | no |
| `coordinate` | function | `src\annotations\price_line.rs:117` | no |
| `to_marker` | function | `src\annotations\price_line.rs:130` | no |
| `to_title` | function | `src\annotations\price_line.rs:157` | no |
| `hit_test` | function | `src\annotations\price_line.rs:178` | no |
| `hit_test_in_plot` | function | `src\annotations\price_line.rs:193` | no |
| `set_price` | function | `src\annotations\price_line.rs:216` | no |
| `price` | function | `src\annotations\price_line.rs:224` | no |
| `stroke` | function | `src\annotations\price_line.rs:228` | no |
| `line_visible` | function | `src\annotations\price_line.rs:232` | no |
| `axis_label_visible` | function | `src\annotations\price_line.rs:236` | no |
| `title` | function | `src\annotations\price_line.rs:240` | no |
| `axis_label_background` | function | `src\annotations\price_line.rs:244` | no |
| `axis_label_text_color` | function | `src\annotations\price_line.rs:248` | no |
| `hit_test_tolerance` | function | `src\annotations\price_line.rs:252` | no |

### `PriceLineError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFinitePrice` | variant | `src\annotations\price_line.rs:260` | no |
| `NonFiniteHitTestTolerance` | variant | `src\annotations\price_line.rs:262` | no |
| `NegativeHitTestTolerance` | variant | `src\annotations\price_line.rs:264` | no |
| `PriceScale` | variant | `src\annotations\price_line.rs:266` | no |

### `PriceLineCollection`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\annotations\price_line_collection.rs:45` | no |
| `len` | function | `src\annotations\price_line_collection.rs:49` | no |
| `is_empty` | function | `src\annotations\price_line_collection.rs:53` | no |
| `insert` | function | `src\annotations\price_line_collection.rs:60` | no |
| `get` | function | `src\annotations\price_line_collection.rs:81` | no |
| `get_by_id` | function | `src\annotations\price_line_collection.rs:87` | no |
| `replace` | function | `src\annotations\price_line_collection.rs:98` | no |
| `remove` | function | `src\annotations\price_line_collection.rs:125` | no |
| `clear` | function | `src\annotations\price_line_collection.rs:134` | no |
| `set_price` | function | `src\annotations\price_line_collection.rs:141` | no |
| `set_price_from_coordinate` | function | `src\annotations\price_line_collection.rs:163` | no |
| `hit_test_in_plot` | function | `src\annotations\price_line_collection.rs:183` | no |
| `resolve` | function | `src\annotations\price_line_collection.rs:207` | no |
| `iter` | function | `src\annotations\price_line_collection.rs:225` | no |

### `PriceLineCollectionError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `DuplicateId` | variant | `src\annotations\price_line_collection.rs:260` | no |
| `HandleExhausted` | variant | `src\annotations\price_line_collection.rs:262` | no |

### `PriceLineHandle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `get` | function | `src\annotations\price_line_collection.rs:19` | no |

### `ResolvedPriceLine`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `handle` | function | `src\annotations\price_line_collection.rs:243` | no |
| `line` | function | `src\annotations\price_line_collection.rs:247` | no |
| `coordinate` | function | `src\annotations\price_line_collection.rs:251` | no |

## `data`

### `DataError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteValue` | variant | `src\data\error.rs:7` | no |
| `NegativeVolume` | variant | `src\data\error.rs:9` | no |
| `InvalidOhlc` | variant | `src\data\error.rs:11` | no |
| `MixedTimeDomains` | variant | `src\data\error.rs:13` | no |
| `NonIncreasingTime` | variant | `src\data\error.rs:15` | no |
| `OutOfOrder` | variant | `src\data\error.rs:17` | no |
| `ObservationTimeNotInSharedDomain` | variant | `src\data\error.rs:19` | no |

### `Observation`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `value` | function | `src\data\observation.rs:12` | no |
| `whitespace` | function | `src\data\observation.rs:20` | no |
| `time` | function | `src\data\observation.rs:26` | no |
| `value_ref` | function | `src\data\observation.rs:29` | no |
| `into_value` | function | `src\data\observation.rs:32` | no |

### `SeriesBuffer`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\data\series_buffer.rs:39` | no |
| `len` | function | `src\data\series_buffer.rs:43` | no |
| `is_empty` | function | `src\data\series_buffer.rs:46` | no |
| `domain` | function | `src\data\series_buffer.rs:49` | no |
| `observations` | function | `src\data\series_buffer.rs:52` | no |
| `latest` | function | `src\data\series_buffer.rs:55` | no |
| `replace_all` | function | `src\data\series_buffer.rs:60` | no |
| `update` | function | `src\data\series_buffer.rs:86` | no |
| `update_historical` | function | `src\data\series_buffer.rs:116` | no |
| `clear` | function | `src\data\series_buffer.rs:154` | no |

### `UpdateOutcome`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Appended` | variant | `src\data\series_buffer.rs:12` | no |
| `ReplacedLatest` | variant | `src\data\series_buffer.rs:13` | no |
| `InsertedHistorical` | variant | `src\data\series_buffer.rs:14` | no |
| `ReplacedHistorical` | variant | `src\data\series_buffer.rs:15` | no |

### `SeriesIndexMap`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\data\series_index_map.rs:28` | no |
| `logical_index_for_observation` | function | `src\data\series_index_map.rs:82` | no |
| `observation_index_at` | function | `src\data\series_index_map.rs:90` | no |
| `first_observation_at_or_after` | function | `src\data\series_index_map.rs:101` | no |
| `observation_range` | function | `src\data\series_index_map.rs:111` | no |
| `observation_count` | function | `src\data\series_index_map.rs:120` | no |
| `shared_domain_len` | function | `src\data\series_index_map.rs:125` | no |
| `is_empty` | function | `src\data\series_index_map.rs:130` | no |
| `iter` | function | `src\data\series_index_map.rs:135` | no |

### `InsertTimeOutcome`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Appended` | variant | `src\data\shared_time_domain.rs:26` | no |
| `InsertedHistorical` | variant | `src\data\shared_time_domain.rs:27` | no |
| `AlreadyPresent` | variant | `src\data\shared_time_domain.rs:28` | no |

### `LogicalIndex`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\data\shared_time_domain.rs:14` | no |
| `get` | function | `src\data\shared_time_domain.rs:18` | no |

### `SharedTimeDomain`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\data\shared_time_domain.rs:43` | no |
| `from_time_points` | function | `src\data\shared_time_domain.rs:50` | no |
| `replace_all` | function | `src\data\shared_time_domain.rs:75` | no |
| `extend` | function | `src\data\shared_time_domain.rs:87` | no |
| `insert` | function | `src\data\shared_time_domain.rs:98` | no |
| `index_of` | function | `src\data\shared_time_domain.rs:121` | no |
| `last_index` | function | `src\data\shared_time_domain.rs:138` | no |
| `index_at_or_after` | function | `src\data\shared_time_domain.rs:150` | no |
| `time_at` | function | `src\data\shared_time_domain.rs:171` | no |
| `iter` | function | `src\data\shared_time_domain.rs:178` | no |
| `len` | function | `src\data\shared_time_domain.rs:191` | no |
| `is_empty` | function | `src\data\shared_time_domain.rs:195` | no |
| `domain` | function | `src\data\shared_time_domain.rs:199` | no |
| `clear` | function | `src\data\shared_time_domain.rs:203` | no |

## `drawing`

### `DrawingEditController`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\editing.rs:68` | no |
| `is_pointer_captured` | function | `src\drawing\editing.rs:71` | no |
| `captured_pointer` | function | `src\drawing\editing.rs:74` | no |
| `preview` | function | `src\drawing\editing.rs:80` | no |
| `begin` | function | `src\drawing\editing.rs:87` | no |
| `pointer_move` | function | `src\drawing\editing.rs:113` | no |
| `pointer_up` | function | `src\drawing\editing.rs:128` | no |
| `cancel` | function | `src\drawing\editing.rs:146` | no |
| `focus_lost` | function | `src\drawing\editing.rs:157` | no |

### `DrawingEditDraft`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `drawing_id` | function | `src\drawing\editing.rs:16` | no |
| `original_anchors` | function | `src\drawing\editing.rs:19` | no |
| `proposed_anchors` | function | `src\drawing\editing.rs:22` | no |
| `changed_anchor_index` | function | `src\drawing\editing.rs:25` | no |

### `DrawingEditError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NotEditable` | variant | `src\drawing\editing.rs:48` | no |
| `AnchorIndexOutOfRange` | variant | `src\drawing\editing.rs:50` | no |
| `PointerAlreadyCaptured` | variant | `src\drawing\editing.rs:52` | no |
| `NoPointerCapture` | variant | `src\drawing\editing.rs:54` | no |
| `PointerMismatch` | variant | `src\drawing\editing.rs:56` | no |

### `DrawingEditUpdate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `PointerCaptured` | variant | `src\drawing\editing.rs:61` | no |
| `PointerMoved` | variant | `src\drawing\editing.rs:62` | no |
| `Completed` | variant | `src\drawing\editing.rs:63` | no |
| `Cancelled` | variant | `src\drawing\editing.rs:64` | no |

### `HitTestOptions`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\geometry.rs:8` | no |
| `tolerance` | function | `src\drawing\geometry.rs:12` | no |

### `DrawingDraft`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `asset_id` | function | `src\drawing\interaction.rs:16` | no |
| `tool` | function | `src\drawing\interaction.rs:20` | no |
| `anchors` | function | `src\drawing\interaction.rs:24` | no |
| `style` | function | `src\drawing\interaction.rs:28` | no |

### `DrawingInteractionController`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\interaction.rs:81` | no |
| `activate_tool` | function | `src\drawing\interaction.rs:90` | no |
| `deactivate_tool` | function | `src\drawing\interaction.rs:112` | no |
| `has_active_tool` | function | `src\drawing\interaction.rs:118` | no |
| `is_pointer_captured` | function | `src\drawing\interaction.rs:122` | no |
| `captured_pointer` | function | `src\drawing\interaction.rs:126` | no |
| `preview` | function | `src\drawing\interaction.rs:134` | no |
| `pointer_down` | function | `src\drawing\interaction.rs:145` | no |
| `pointer_move` | function | `src\drawing\interaction.rs:171` | no |
| `pointer_up` | function | `src\drawing\interaction.rs:192` | no |
| `cancel` | function | `src\drawing\interaction.rs:233` | no |
| `focus_lost` | function | `src\drawing\interaction.rs:252` | no |

### `DrawingInteractionError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NoActiveTool` | variant | `src\drawing\interaction.rs:261` | no |
| `EmptyAssetId` | variant | `src\drawing\interaction.rs:263` | no |
| `InteractionInProgress` | variant | `src\drawing\interaction.rs:265` | no |
| `PointerAlreadyCaptured` | variant | `src\drawing\interaction.rs:267` | no |
| `NoPointerCapture` | variant | `src\drawing\interaction.rs:269` | no |
| `PointerMismatch` | variant | `src\drawing\interaction.rs:271` | no |
| `MissingFirstAnchor` | variant | `src\drawing\interaction.rs:273` | no |

### `DrawingInteractionUpdate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `AwaitingSecondAnchor` | variant | `src\drawing\interaction.rs:37` | no |
| `PointerCaptured` | variant | `src\drawing\interaction.rs:39` | no |
| `PointerMoved` | variant | `src\drawing\interaction.rs:41` | no |
| `Completed` | variant | `src\drawing\interaction.rs:43` | no |
| `Cancelled` | variant | `src\drawing\interaction.rs:45` | no |

### `Drawing`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:103` | no |
| `id` | function | `src\drawing\model.rs:134` | no |
| `asset_id` | function | `src\drawing\model.rs:138` | no |
| `tool` | function | `src\drawing\model.rs:142` | no |
| `anchors` | function | `src\drawing\model.rs:146` | no |
| `style` | function | `src\drawing\model.rs:150` | no |
| `z_index` | function | `src\drawing\model.rs:154` | no |
| `is_visible` | function | `src\drawing\model.rs:158` | no |
| `is_locked` | function | `src\drawing\model.rs:162` | no |
| `group_id` | function | `src\drawing\model.rs:166` | no |
| `set_style` | function | `src\drawing\model.rs:170` | no |
| `set_z_index` | function | `src\drawing\model.rs:174` | no |
| `set_visible` | function | `src\drawing\model.rs:178` | no |
| `set_locked` | function | `src\drawing\model.rs:182` | no |
| `set_group_id` | function | `src\drawing\model.rs:186` | no |
| `set_anchor` | function | `src\drawing\model.rs:190` | no |

### `DrawingAnchor`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:30` | no |
| `time` | function | `src\drawing\model.rs:37` | no |
| `price` | function | `src\drawing\model.rs:41` | no |

### `DrawingError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFinitePrice` | variant | `src\drawing\model.rs:202` | no |
| `EmptyAssetId` | variant | `src\drawing\model.rs:204` | no |
| `InvalidAnchorCount` | variant | `src\drawing\model.rs:206` | no |
| `AnchorIndexOutOfRange` | variant | `src\drawing\model.rs:208` | no |
| `Scene` | variant | `src\drawing\model.rs:210` | no |

### `DrawingId`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:13` | no |
| `get` | function | `src\drawing\model.rs:17` | no |

### `DrawingStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:68` | no |
| `stroke` | function | `src\drawing\model.rs:74` | no |

### `DrawingTool`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `required_anchors` | function | `src\drawing\model.rs:54` | no |
| `TrendLine` | variant | `src\drawing\model.rs:50` | no |

### `DrawingToolDescriptor`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `tool` | struct_field | `src\drawing\registry.rs:25` | no |
| `name` | struct_field | `src\drawing\registry.rs:26` | no |
| `category` | struct_field | `src\drawing\registry.rs:27` | no |
| `required_anchors` | struct_field | `src\drawing\registry.rs:28` | no |
| `supports_vertex_editing` | struct_field | `src\drawing\registry.rs:29` | no |
| `supports_whole_object_move` | struct_field | `src\drawing\registry.rs:30` | no |

### `DrawingToolRegistry`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\registry.rs:39` | no |
| `descriptors` | function | `src\drawing\registry.rs:43` | no |
| `get` | function | `src\drawing\registry.rs:55` | no |

### `ToolCategory`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Lines` | variant | `src\drawing\registry.rs:6` | no |
| `Channels` | variant | `src\drawing\registry.rs:7` | no |
| `Fibonacci` | variant | `src\drawing\registry.rs:8` | no |
| `Gann` | variant | `src\drawing\registry.rs:9` | no |
| `Patterns` | variant | `src\drawing\registry.rs:10` | no |
| `ElliottWaves` | variant | `src\drawing\registry.rs:11` | no |
| `Cycles` | variant | `src\drawing\registry.rs:12` | no |
| `Forecast` | variant | `src\drawing\registry.rs:13` | no |
| `Volume` | variant | `src\drawing\registry.rs:14` | no |
| `Measurement` | variant | `src\drawing\registry.rs:15` | no |
| `Brushes` | variant | `src\drawing\registry.rs:16` | no |
| `Arrows` | variant | `src\drawing\registry.rs:17` | no |
| `Shapes` | variant | `src\drawing\registry.rs:18` | no |
| `Text` | variant | `src\drawing\registry.rs:19` | no |

### `DrawingRenderError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `AnchorTimeNotLoaded` | variant | `src\drawing\renderer.rs:65` | no |
| `TimeScale` | variant | `src\drawing\renderer.rs:67` | no |
| `PriceScale` | variant | `src\drawing\renderer.rs:69` | no |
| `Scene` | variant | `src\drawing\renderer.rs:71` | no |

### `DrawingRenderer`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `render` | function | `src\drawing\renderer.rs:17` | no |

### `DrawingStateError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `DuplicateId` | variant | `src\drawing\state.rs:222` | no |
| `UnknownId` | variant | `src\drawing\state.rs:224` | no |
| `NotVisible` | variant | `src\drawing\state.rs:226` | no |
| `NotSelectable` | variant | `src\drawing\state.rs:228` | no |

### `DrawingStateManager`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\drawing\state.rs:17` | no |
| `drawings` | function | `src\drawing\state.rs:25` | no |
| `get` | function | `src\drawing\state.rs:29` | no |
| `update` | function | `src\drawing\state.rs:37` | no |
| `hit_test_topmost` | function | `src\drawing\state.rs:76` | no |
| `hit_test_anchor_topmost` | function | `src\drawing\state.rs:108` | no |
| `selected` | function | `src\drawing\state.rs:152` | no |
| `hovered` | function | `src\drawing\state.rs:156` | no |
| `insert` | function | `src\drawing\state.rs:161` | no |
| `remove` | function | `src\drawing\state.rs:170` | no |
| `select` | function | `src\drawing\state.rs:185` | no |
| `set_hovered` | function | `src\drawing\state.rs:199` | no |
| `clear_transient_state` | function | `src\drawing\state.rs:213` | no |

## `formatting`

### `PriceFormatError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidMinMove` | variant | `src\formatting\error.rs:7` | no |
| `UnsupportedMinMovePrecision` | variant | `src\formatting\error.rs:9` | no |
| `InvalidPrecision` | variant | `src\formatting\error.rs:11` | no |
| `PrecisionBelowMinMove` | variant | `src\formatting\error.rs:13` | no |
| `NonFiniteValue` | variant | `src\formatting\error.rs:15` | no |
| `InvalidGroupingSize` | variant | `src\formatting\error.rs:17` | no |
| `AmbiguousSeparators` | variant | `src\formatting\error.rs:19` | no |
| `InvalidSeparator` | variant | `src\formatting\error.rs:21` | no |
| `RoundingOverflow` | variant | `src\formatting\error.rs:23` | no |

### `LocaleProfile`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `from_tag` | function | `src\formatting\locale_profile.rs:28` | no |
| `tag` | function | `src\formatting\locale_profile.rs:41` | no |
| `number_format` | function | `src\formatting\locale_profile.rs:52` | no |
| `EnUs` | variant | `src\formatting\locale_profile.rs:12` | no |
| `EsAr` | variant | `src\formatting\locale_profile.rs:14` | no |
| `EsEs` | variant | `src\formatting\locale_profile.rs:16` | no |
| `DeDe` | variant | `src\formatting\locale_profile.rs:18` | no |
| `HiIn` | variant | `src\formatting\locale_profile.rs:20` | no |

### `NumberFormat`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\formatting\number_format.rs:19` | no |
| `new_with_grouping_sizes` | function | `src\formatting\number_format.rs:33` | no |
| `decimal_separator` | function | `src\formatting\number_format.rs:59` | no |
| `grouping_separator` | function | `src\formatting\number_format.rs:64` | no |
| `grouping_size` | function | `src\formatting\number_format.rs:69` | no |
| `secondary_grouping_size` | function | `src\formatting\number_format.rs:74` | no |

### `PercentageFormatter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\formatting\percentage_formatter.rs:17` | no |
| `with_precision` | function | `src\formatting\percentage_formatter.rs:25` | no |
| `with_number_format` | function | `src\formatting\percentage_formatter.rs:31` | no |
| `with_locale` | function | `src\formatting\percentage_formatter.rs:37` | no |
| `precision` | function | `src\formatting\percentage_formatter.rs:42` | no |
| `format` | function | `src\formatting\percentage_formatter.rs:47` | no |
| `format_tickmarks` | function | `src\formatting\percentage_formatter.rs:52` | no |

### `PriceFormatter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\formatting\price_formatter.rs:20` | no |
| `with_precision` | function | `src\formatting\price_formatter.rs:30` | no |
| `with_number_format` | function | `src\formatting\price_formatter.rs:42` | no |
| `with_locale` | function | `src\formatting\price_formatter.rs:48` | no |
| `min_move` | function | `src\formatting\price_formatter.rs:53` | no |
| `precision` | function | `src\formatting\price_formatter.rs:58` | no |
| `format_tickmarks` | function | `src\formatting\price_formatter.rs:66` | no |
| `format` | function | `src\formatting\price_formatter.rs:71` | no |

### `VolumeFormatter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\formatting\volume_formatter.rs:22` | no |
| `with_number_format` | function | `src\formatting\volume_formatter.rs:33` | no |
| `with_locale` | function | `src\formatting\volume_formatter.rs:39` | no |
| `precision` | function | `src\formatting\volume_formatter.rs:44` | no |
| `format` | function | `src\formatting\volume_formatter.rs:49` | no |
| `format_tickmarks` | function | `src\formatting\volume_formatter.rs:67` | no |

### `TimeAxisLabelError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `MissingTimeZone` | variant | `src\formatting\time_axis_label_formatter.rs:92` | no |
| `InvalidTimeZone` | variant | `src\formatting\time_axis_label_formatter.rs:94` | no |
| `UnsupportedDateGranularity` | variant | `src\formatting\time_axis_label_formatter.rs:96` | no |

### `TimeAxisLabelFormatter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\formatting\time_axis_label_formatter.rs:42` | no |
| `with_time_zone` | function | `src\formatting\time_axis_label_formatter.rs:48` | no |
| `time_zone` | function | `src\formatting\time_axis_label_formatter.rs:53` | no |
| `format` | function | `src\formatting\time_axis_label_formatter.rs:61` | no |

### `TimeLabelGranularity`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Year` | variant | `src\formatting\time_axis_label_formatter.rs:11` | no |
| `Month` | variant | `src\formatting\time_axis_label_formatter.rs:12` | no |
| `Week` | variant | `src\formatting\time_axis_label_formatter.rs:13` | no |
| `Day` | variant | `src\formatting\time_axis_label_formatter.rs:14` | no |
| `Intraday` | variant | `src\formatting\time_axis_label_formatter.rs:15` | no |
| `Minor` | variant | `src\formatting\time_axis_label_formatter.rs:16` | no |

## `interaction`

### `CrosshairError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `SharedDomainMismatch` | variant | `src\interaction\crosshair.rs:70` | no |
| `StaleSeriesIndexMap` | variant | `src\interaction\crosshair.rs:72` | no |

### `CrosshairPosition`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `at` | function | `src\interaction\crosshair.rs:19` | no |
| `logical_index` | function | `src\interaction\crosshair.rs:28` | no |
| `time` | function | `src\interaction\crosshair.rs:32` | no |

### `SeriesCrosshairData`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `observation` | function | `src\interaction\crosshair.rs:56` | no |
| `Missing` | variant | `src\interaction\crosshair.rs:43` | no |
| `Whitespace` | variant | `src\interaction\crosshair.rs:44` | no |
| `Value` | variant | `src\interaction\crosshair.rs:48` | no |

### `CrosshairIndexSnapCandidate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_index_snap.rs:18` | no |
| `logical_index` | function | `src\interaction\crosshair_index_snap.rs:29` | no |
| `coordinate` | function | `src\interaction\crosshair_index_snap.rs:32` | no |
| `stable_order` | function | `src\interaction\crosshair_index_snap.rs:35` | no |

### `CrosshairIndexSnapError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteDistance` | variant | `src\interaction\crosshair_index_snap.rs:44` | no |

### `CrosshairMagnetCandidate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_magnet.rs:38` | no |
| `price` | function | `src\interaction\crosshair_magnet.rs:52` | no |
| `coordinate` | function | `src\interaction\crosshair_magnet.rs:56` | no |
| `kind` | function | `src\interaction\crosshair_magnet.rs:60` | no |
| `stable_order` | function | `src\interaction\crosshair_magnet.rs:64` | no |

### `CrosshairMagnetCandidateKind`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `SingleValue` | variant | `src\interaction\crosshair_magnet.rs:11` | no |
| `Open` | variant | `src\interaction\crosshair_magnet.rs:13` | no |
| `High` | variant | `src\interaction\crosshair_magnet.rs:15` | no |
| `Low` | variant | `src\interaction\crosshair_magnet.rs:17` | no |
| `Close` | variant | `src\interaction\crosshair_magnet.rs:19` | no |

### `CrosshairMagnetError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteDistance` | variant | `src\interaction\crosshair_magnet.rs:73` | no |

### `CrosshairMode`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Normal` | variant | `src\interaction\crosshair_mode.rs:9` | no |
| `Magnet` | variant | `src\interaction\crosshair_mode.rs:11` | no |
| `MagnetOhlc` | variant | `src\interaction\crosshair_mode.rs:13` | no |
| `Hidden` | variant | `src\interaction\crosshair_mode.rs:15` | no |

### `CrosshairLocation`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_state.rs:17` | no |
| `horizontal` | function | `src\interaction\crosshair_state.rs:21` | no |
| `price` | function | `src\interaction\crosshair_state.rs:25` | no |

### `CrosshairState`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_state.rs:42` | no |
| `mode` | function | `src\interaction\crosshair_state.rs:49` | no |
| `location` | function | `src\interaction\crosshair_state.rs:54` | no |
| `is_visible` | function | `src\interaction\crosshair_state.rs:58` | no |
| `set_mode` | function | `src\interaction\crosshair_state.rs:65` | no |
| `update` | function | `src\interaction\crosshair_state.rs:79` | no |
| `clear` | function | `src\interaction\crosshair_state.rs:88` | no |

### `PriceLineInputEvent`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `PointerDown` | variant | `src\interaction\price_line.rs:15` | no |
| `PointerDownOnAxisLabel` | variant | `src\interaction\price_line.rs:20` | no |
| `PointerDownAt` | variant | `src\interaction\price_line.rs:25` | no |
| `PointerMove` | variant | `src\interaction\price_line.rs:30` | no |
| `PointerUp` | variant | `src\interaction\price_line.rs:34` | no |
| `PointerCancel` | variant | `src\interaction\price_line.rs:37` | no |

### `PriceLineInputOutcome`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `is_consumed` | function | `src\interaction\price_line.rs:51` | no |
| `handle` | function | `src\interaction\price_line.rs:55` | no |
| `price` | function | `src\interaction\price_line.rs:60` | no |

### `PriceLineInputRouter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\interaction\price_line.rs:105` | no |
| `has_pointer_capture` | function | `src\interaction\price_line.rs:109` | no |
| `route` | function | `src\interaction\price_line.rs:113` | no |
| `cancel` | function | `src\interaction\price_line.rs:155` | no |

## `layout`

### `ChartLayout`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `compute` | function | `src\layout\chart_layout.rs:149` | no |
| `bounds` | function | `src\layout\chart_layout.rs:257` | no |
| `panes` | function | `src\layout\chart_layout.rs:261` | no |
| `time_axis` | function | `src\layout\chart_layout.rs:265` | no |
| `price_axis_corner` | function | `src\layout\chart_layout.rs:270` | no |

### `LayoutOptions`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\layout\chart_layout.rs:69` | no |
| `price_axis_width` | function | `src\layout\chart_layout.rs:91` | no |
| `time_axis_height` | function | `src\layout\chart_layout.rs:95` | no |
| `pane_gap` | function | `src\layout\chart_layout.rs:99` | no |

### `LayoutRect`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `x` | function | `src\layout\chart_layout.rs:42` | no |
| `y` | function | `src\layout\chart_layout.rs:46` | no |
| `width` | function | `src\layout\chart_layout.rs:50` | no |
| `height` | function | `src\layout\chart_layout.rs:54` | no |

### `PaneLayout`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `id` | function | `src\layout\chart_layout.rs:114` | no |
| `bounds` | function | `src\layout\chart_layout.rs:119` | no |
| `plot` | function | `src\layout\chart_layout.rs:124` | no |
| `price_axis` | function | `src\layout\chart_layout.rs:129` | no |

### `LayoutError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidChartSize` | variant | `src\layout\error.rs:7` | no |
| `InvalidPriceAxisWidth` | variant | `src\layout\error.rs:9` | no |
| `InvalidTimeAxisHeight` | variant | `src\layout\error.rs:11` | no |
| `InvalidPaneGap` | variant | `src\layout\error.rs:13` | no |
| `NoPanes` | variant | `src\layout\error.rs:15` | no |
| `DuplicatePaneId` | variant | `src\layout\error.rs:17` | no |
| `InvalidPaneWeight` | variant | `src\layout\error.rs:19` | no |
| `InvalidPaneMinimumHeight` | variant | `src\layout\error.rs:21` | no |
| `PaneMinimumsExceedAvailableHeight` | variant | `src\layout\error.rs:23` | no |
| `NonFiniteGeometry` | variant | `src\layout\error.rs:25` | no |

### `PaneId`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\layout\pane_spec.rs:7` | no |
| `get` | function | `src\layout\pane_spec.rs:12` | no |

### `PaneSpec`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\layout\pane_spec.rs:27` | no |
| `id` | function | `src\layout\pane_spec.rs:42` | no |
| `weight` | function | `src\layout\pane_spec.rs:46` | no |
| `min_height` | function | `src\layout\pane_spec.rs:50` | no |

## `render`

### `AreaSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\area_scene.rs:40` | no |

### `AreaSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteBaseline` | variant | `src\render\area_scene.rs:243` | no |
| `IndexMapMismatch` | variant | `src\render\area_scene.rs:245` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\area_scene.rs:247` | no |
| `ValuePlotHeightMismatch` | variant | `src\render\area_scene.rs:249` | no |
| `HorizontalScale` | variant | `src\render\area_scene.rs:251` | no |
| `ValueScale` | variant | `src\render\area_scene.rs:253` | no |
| `Scene` | variant | `src\render\area_scene.rs:255` | no |

### `AreaStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\area_scene.rs:27` | no |

### `BarSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\bar_scene.rs:55` | no |

### `BarSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidTickWidthRatio` | variant | `src\render\bar_scene.rs:220` | no |
| `IndexMapMismatch` | variant | `src\render\bar_scene.rs:222` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\bar_scene.rs:224` | no |
| `PricePlotHeightMismatch` | variant | `src\render\bar_scene.rs:226` | no |
| `HorizontalScale` | variant | `src\render\bar_scene.rs:228` | no |
| `PriceScale` | variant | `src\render\bar_scene.rs:230` | no |
| `Scene` | variant | `src\render\bar_scene.rs:232` | no |

### `BarStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\bar_scene.rs:30` | no |

### `BaselineSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\baseline_scene.rs:51` | no |

### `BaselineSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteBaseline` | variant | `src\render\baseline_scene.rs:353` | no |
| `IndexMapMismatch` | variant | `src\render\baseline_scene.rs:355` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\baseline_scene.rs:357` | no |
| `ValuePlotHeightMismatch` | variant | `src\render\baseline_scene.rs:359` | no |
| `HorizontalScale` | variant | `src\render\baseline_scene.rs:361` | no |
| `ValueScale` | variant | `src\render\baseline_scene.rs:363` | no |
| `Scene` | variant | `src\render\baseline_scene.rs:365` | no |

### `BaselineStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\baseline_scene.rs:36` | no |

### `CandlePaint`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\candlestick_scene.rs:28` | no |

### `CandlestickSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\candlestick_scene.rs:91` | no |

### `CandlestickSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidBodyWidthRatio` | variant | `src\render\candlestick_scene.rs:201` | no |
| `InvalidMinimumBodyHeight` | variant | `src\render\candlestick_scene.rs:203` | no |
| `IndexMapMismatch` | variant | `src\render\candlestick_scene.rs:205` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\candlestick_scene.rs:207` | no |
| `PricePlotHeightMismatch` | variant | `src\render\candlestick_scene.rs:209` | no |
| `HorizontalScale` | variant | `src\render\candlestick_scene.rs:211` | no |
| `PriceScale` | variant | `src\render\candlestick_scene.rs:213` | no |
| `Scene` | variant | `src\render\candlestick_scene.rs:215` | no |

### `CandlestickStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\candlestick_scene.rs:51` | no |

### `CrosshairSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\crosshair_scene.rs:56` | no |

### `CrosshairSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NoVisibleAxis` | variant | `src\render\crosshair_scene.rs:106` | no |
| `Scene` | variant | `src\render\crosshair_scene.rs:108` | no |

### `CrosshairSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\crosshair_scene.rs:21` | no |
| `vertical` | function | `src\render\crosshair_scene.rs:34` | no |
| `horizontal` | function | `src\render\crosshair_scene.rs:38` | no |

### `GridBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\grid.rs:63` | no |

### `GridError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `DuplicatePaneTicks` | variant | `src\render\grid.rs:134` | no |
| `UnknownPane` | variant | `src\render\grid.rs:136` | no |
| `Scene` | variant | `src\render\grid.rs:138` | no |

### `PaneGridTicks`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\grid.rs:25` | no |
| `pane_id` | function | `src\render\grid.rs:37` | no |
| `price_ticks` | function | `src\render\grid.rs:41` | no |
| `time_ticks` | function | `src\render\grid.rs:45` | no |

### `HistogramSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\histogram_scene.rs:56` | no |

### `HistogramSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidBarWidthRatio` | variant | `src\render\histogram_scene.rs:142` | no |
| `NonFiniteBaseline` | variant | `src\render\histogram_scene.rs:144` | no |
| `IndexMapMismatch` | variant | `src\render\histogram_scene.rs:146` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\histogram_scene.rs:148` | no |
| `ValuePlotHeightMismatch` | variant | `src\render\histogram_scene.rs:150` | no |
| `HorizontalScale` | variant | `src\render\histogram_scene.rs:152` | no |
| `ValueScale` | variant | `src\render\histogram_scene.rs:154` | no |
| `Scene` | variant | `src\render\histogram_scene.rs:156` | no |

### `HistogramStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\histogram_scene.rs:30` | no |

### `LineInterpolation`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Straight` | variant | `src\render\line_scene.rs:40` | no |
| `StepAfter` | variant | `src\render\line_scene.rs:42` | no |

### `LineSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\line_scene.rs:54` | no |
| `append_with_interpolation` | function | `src\render\line_scene.rs:80` | no |

### `LineSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `IndexMapMismatch` | variant | `src\render\line_scene.rs:247` | no |
| `HorizontalPlotWidthMismatch` | variant | `src\render\line_scene.rs:249` | no |
| `ValuePlotHeightMismatch` | variant | `src\render\line_scene.rs:251` | no |
| `HorizontalScale` | variant | `src\render\line_scene.rs:253` | no |
| `ValueScale` | variant | `src\render\line_scene.rs:255` | no |
| `Scene` | variant | `src\render\line_scene.rs:257` | no |

### `LineStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\line_scene.rs:26` | no |
| `stroke` | function | `src\render\line_scene.rs:30` | no |

### `PriceAxisMarker`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\price_axis_marker_scene.rs:77` | no |
| `with_label_visible` | function | `src\render\price_axis_marker_scene.rs:105` | no |
| `label_visible` | function | `src\render\price_axis_marker_scene.rs:110` | no |
| `label_bounds` | function | `src\render\price_axis_marker_scene.rs:118` | no |
| `hit_test_label` | function | `src\render\price_axis_marker_scene.rs:149` | no |
| `coordinate` | function | `src\render\price_axis_marker_scene.rs:166` | no |
| `text` | function | `src\render\price_axis_marker_scene.rs:170` | no |

### `PriceAxisMarkerError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\price_axis_marker_scene.rs:245` | no |
| `InvalidPadding` | variant | `src\render\price_axis_marker_scene.rs:247` | no |
| `EmptyText` | variant | `src\render\price_axis_marker_scene.rs:249` | no |
| `InvalidTextWidth` | variant | `src\render\price_axis_marker_scene.rs:251` | no |
| `InvalidLabelHeight` | variant | `src\render\price_axis_marker_scene.rs:253` | no |
| `LabelTooWide` | variant | `src\render\price_axis_marker_scene.rs:255` | no |
| `LabelTooTall` | variant | `src\render\price_axis_marker_scene.rs:257` | no |
| `Scene` | variant | `src\render\price_axis_marker_scene.rs:259` | no |

### `PriceAxisMarkerSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\price_axis_marker_scene.rs:183` | no |

### `PriceAxisMarkerStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `with_line` | function | `src\render\price_axis_marker_scene.rs:22` | no |
| `with_label_fill` | function | `src\render\price_axis_marker_scene.rs:28` | no |
| `with_text_color` | function | `src\render\price_axis_marker_scene.rs:34` | no |
| `new` | function | `src\render\price_axis_marker_scene.rs:39` | no |

### `PriceAxisSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\price_axis_scene.rs:91` | no |

### `PriceAxisSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\price_axis_scene.rs:221` | no |
| `InvalidTickLength` | variant | `src\render\price_axis_scene.rs:223` | no |
| `InvalidLabelPadding` | variant | `src\render\price_axis_scene.rs:225` | no |
| `AxisTooNarrow` | variant | `src\render\price_axis_scene.rs:227` | no |
| `TextCountMismatch` | variant | `src\render\price_axis_scene.rs:229` | no |
| `InvalidLabelWidth` | variant | `src\render\price_axis_scene.rs:231` | no |
| `LabelTooWide` | variant | `src\render\price_axis_scene.rs:233` | no |
| `UnorderedTicks` | variant | `src\render\price_axis_scene.rs:235` | no |
| `LabelWithoutTick` | variant | `src\render\price_axis_scene.rs:237` | no |
| `Scene` | variant | `src\render\price_axis_scene.rs:239` | no |

### `PriceAxisSceneInput`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\price_axis_scene.rs:64` | no |

### `PriceAxisSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\price_axis_scene.rs:24` | no |

### `PriceLineTitle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\price_line_title_scene.rs:19` | no |

### `PriceLineTitleError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `EmptyText` | variant | `src\render\price_line_title_scene.rs:133` | no |
| `InvalidTextWidth` | variant | `src\render\price_line_title_scene.rs:135` | no |
| `InvalidHeight` | variant | `src\render\price_line_title_scene.rs:137` | no |
| `InvalidFontSize` | variant | `src\render\price_line_title_scene.rs:139` | no |
| `InvalidPadding` | variant | `src\render\price_line_title_scene.rs:141` | no |
| `TitleTooWide` | variant | `src\render\price_line_title_scene.rs:143` | no |
| `TitleTooTall` | variant | `src\render\price_line_title_scene.rs:145` | no |
| `Scene` | variant | `src\render\price_line_title_scene.rs:147` | no |

### `PriceLineTitleSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\price_line_title_scene.rs:79` | no |

### `PriceLineTitleStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\price_line_title_scene.rs:53` | no |

### `Color`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `rgba` | function | `src\render\scene.rs:79` | no |
| `red` | function | `src\render\scene.rs:87` | no |
| `green` | function | `src\render\scene.rs:90` | no |
| `blue` | function | `src\render\scene.rs:93` | no |
| `alpha` | function | `src\render\scene.rs:96` | no |

### `Point`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:17` | no |
| `x` | function | `src\render\scene.rs:24` | no |
| `y` | function | `src\render\scene.rs:27` | no |

### `Primitive`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Rectangle` | variant | `src\render\scene.rs:181` | no |
| `Line` | variant | `src\render\scene.rs:186` | no |
| `Polyline` | variant | `src\render\scene.rs:191` | no |
| `Polygon` | variant | `src\render\scene.rs:196` | no |
| `Circle` | variant | `src\render\scene.rs:201` | no |
| `Text` | variant | `src\render\scene.rs:207` | no |

### `Rect`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:41` | no |
| `origin` | function | `src\render\scene.rs:58` | no |
| `width` | function | `src\render\scene.rs:61` | no |
| `height` | function | `src\render\scene.rs:64` | no |

### `RenderScene`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:314` | no |
| `push` | function | `src\render\scene.rs:318` | no |
| `commands` | function | `src\render\scene.rs:332` | no |
| `len` | function | `src\render\scene.rs:335` | no |
| `is_empty` | function | `src\render\scene.rs:338` | no |
| `sort_by_layer` | function | `src\render\scene.rs:343` | no |
| `clear` | function | `src\render\scene.rs:348` | no |

### `SceneCommand`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `layer` | function | `src\render\scene.rs:295` | no |
| `primitive` | function | `src\render\scene.rs:298` | no |

### `SceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteGeometry` | variant | `src\render\scene.rs:357` | no |
| `NegativeExtent` | variant | `src\render\scene.rs:359` | no |
| `NonFiniteStyle` | variant | `src\render\scene.rs:361` | no |
| `NonPositiveStrokeWidth` | variant | `src\render\scene.rs:363` | no |
| `NonPositiveRadius` | variant | `src\render\scene.rs:365` | no |
| `NonPositiveTextSize` | variant | `src\render\scene.rs:367` | no |
| `EmptyText` | variant | `src\render\scene.rs:369` | no |
| `InsufficientPolylinePoints` | variant | `src\render\scene.rs:371` | no |
| `InsufficientPolygonPoints` | variant | `src\render\scene.rs:373` | no |
| `InvisiblePrimitive` | variant | `src\render\scene.rs:375` | no |

### `Stroke`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:127` | no |
| `with_pattern` | function | `src\render\scene.rs:132` | no |
| `color` | function | `src\render\scene.rs:150` | no |
| `width` | function | `src\render\scene.rs:154` | no |
| `pattern` | function | `src\render\scene.rs:158` | no |
| `dash_pattern` | function | `src\render\scene.rs:166` | no |

### `StrokePattern`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Solid` | variant | `src\render\scene.rs:106` | no |
| `Dotted` | variant | `src\render\scene.rs:108` | no |
| `Dashed` | variant | `src\render\scene.rs:110` | no |
| `LargeDashed` | variant | `src\render\scene.rs:112` | no |
| `SparseDotted` | variant | `src\render\scene.rs:114` | no |

### `TimeAxisMarker`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\time_axis_marker_scene.rs:83` | no |
| `with_label_visible` | function | `src\render\time_axis_marker_scene.rs:111` | no |
| `label_visible` | function | `src\render\time_axis_marker_scene.rs:116` | no |
| `coordinate` | function | `src\render\time_axis_marker_scene.rs:120` | no |
| `text` | function | `src\render\time_axis_marker_scene.rs:124` | no |
| `label_bounds` | function | `src\render\time_axis_marker_scene.rs:131` | no |

### `TimeAxisMarkerError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\time_axis_marker_scene.rs:237` | no |
| `InvalidHorizontalPadding` | variant | `src\render\time_axis_marker_scene.rs:239` | no |
| `InvalidVerticalPadding` | variant | `src\render\time_axis_marker_scene.rs:241` | no |
| `EmptyText` | variant | `src\render\time_axis_marker_scene.rs:243` | no |
| `InvalidTextWidth` | variant | `src\render\time_axis_marker_scene.rs:245` | no |
| `InvalidLabelHeight` | variant | `src\render\time_axis_marker_scene.rs:247` | no |
| `LabelTooWide` | variant | `src\render\time_axis_marker_scene.rs:249` | no |
| `LabelTooTall` | variant | `src\render\time_axis_marker_scene.rs:251` | no |
| `Scene` | variant | `src\render\time_axis_marker_scene.rs:253` | no |

### `TimeAxisMarkerSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\time_axis_marker_scene.rs:168` | no |

### `TimeAxisMarkerStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `with_line` | function | `src\render\time_axis_marker_scene.rs:23` | no |
| `with_label_fill` | function | `src\render\time_axis_marker_scene.rs:29` | no |
| `with_text_color` | function | `src\render\time_axis_marker_scene.rs:35` | no |
| `new` | function | `src\render\time_axis_marker_scene.rs:40` | no |

### `TimeAxisSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `append` | function | `src\render\time_axis_scene.rs:91` | no |

### `TimeAxisSceneError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\time_axis_scene.rs:218` | no |
| `InvalidTickLength` | variant | `src\render\time_axis_scene.rs:220` | no |
| `InvalidLabelPadding` | variant | `src\render\time_axis_scene.rs:222` | no |
| `AxisTooShort` | variant | `src\render\time_axis_scene.rs:224` | no |
| `TextCountMismatch` | variant | `src\render\time_axis_scene.rs:226` | no |
| `UnorderedTicks` | variant | `src\render\time_axis_scene.rs:228` | no |
| `UnorderedLabels` | variant | `src\render\time_axis_scene.rs:230` | no |
| `LabelWithoutTick` | variant | `src\render\time_axis_scene.rs:232` | no |
| `LabelCoordinateMismatch` | variant | `src\render\time_axis_scene.rs:234` | no |
| `Scene` | variant | `src\render\time_axis_scene.rs:236` | no |

### `TimeAxisSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\render\time_axis_scene.rs:24` | no |
| `baseline` | function | `src\render\time_axis_scene.rs:51` | no |
| `tick` | function | `src\render\time_axis_scene.rs:55` | no |
| `text_color` | function | `src\render\time_axis_scene.rs:59` | no |
| `font_size` | function | `src\render\time_axis_scene.rs:63` | no |
| `tick_length` | function | `src\render\time_axis_scene.rs:67` | no |
| `label_top_padding` | function | `src\render\time_axis_scene.rs:71` | no |

## `scale`

### `BarSpacingConstraints`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\bar_spacing.rs:24` | no |
| `min` | function | `src\scale\bar_spacing.rs:66` | no |
| `max` | function | `src\scale\bar_spacing.rs:71` | no |

### `HorizontalEdgeConstraints`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\edge_constraints.rs:11` | no |
| `fix_left_edge` | function | `src\scale\edge_constraints.rs:19` | no |
| `fix_right_edge` | function | `src\scale\edge_constraints.rs:24` | no |

### `HorizontalScaleTransform`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:90` | no |
| `logical_to_screen` | function | `src\scale\horizontal.rs:127` | no |
| `screen_to_logical` | function | `src\scale\horizontal.rs:142` | no |
| `plot_width` | function | `src\scale\horizontal.rs:155` | no |
| `bar_spacing` | function | `src\scale\horizontal.rs:159` | no |
| `right_offset` | function | `src\scale\horizontal.rs:163` | no |
| `base_index` | function | `src\scale\horizontal.rs:167` | no |

### `LogicalCoordinate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:11` | no |
| `from_index` | function | `src\scale\horizontal.rs:19` | no |
| `get` | function | `src\scale\horizontal.rs:26` | no |

### `ScaleError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFinitePlotWidth` | variant | `src\scale\horizontal.rs:53` | no |
| `NonPositivePlotWidth` | variant | `src\scale\horizontal.rs:55` | no |
| `NonFiniteBarSpacing` | variant | `src\scale\horizontal.rs:57` | no |
| `NonPositiveBarSpacing` | variant | `src\scale\horizontal.rs:59` | no |
| `NonFiniteRightOffset` | variant | `src\scale\horizontal.rs:61` | no |
| `NegativeBaseIndex` | variant | `src\scale\horizontal.rs:63` | no |
| `BaseIndexPrecisionLoss` | variant | `src\scale\horizontal.rs:65` | no |
| `LogicalCoordinatePrecisionLoss` | variant | `src\scale\horizontal.rs:67` | no |
| `NonFiniteLogicalCoordinate` | variant | `src\scale\horizontal.rs:69` | no |
| `NonFiniteScreenCoordinate` | variant | `src\scale\horizontal.rs:71` | no |
| `NonFiniteTransformResult` | variant | `src\scale\horizontal.rs:73` | no |

### `ScreenCoordinate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:36` | no |
| `get` | function | `src\scale\horizontal.rs:44` | no |

### `PriceAxisLabel`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_axis_label.rs:18` | no |
| `coordinate` | function | `src\scale\price_axis_label.rs:40` | no |
| `render_coordinate` | function | `src\scale\price_axis_label.rs:45` | no |
| `height` | function | `src\scale\price_axis_label.rs:50` | no |
| `height_with_second_line` | function | `src\scale\price_axis_label.rs:55` | no |

### `PriceAxisLabelLayout`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_axis_label_layout.rs:17` | no |
| `layout` | function | `src\scale\price_axis_label_layout.rs:28` | no |

### `PriceAxisLabelLayoutError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidLabelHeight` | variant | `src\scale\price_axis_label_layout_error.rs:9` | no |
| `NonFiniteRenderCoordinate` | variant | `src\scale\price_axis_label_layout_error.rs:11` | no |
| `Scale` | variant | `src\scale\price_axis_label_layout_error.rs:13` | no |

### `PriceCoordinate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_coordinate.rs:9` | no |
| `get` | function | `src\scale\price_coordinate.rs:18` | no |

### `PriceRangeAccumulator`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `include_value` | function | `src\scale\price_range_accumulator.rs:15` | no |
| `include_bounds` | function | `src\scale\price_range_accumulator.rs:22` | no |
| `include_observations` | function | `src\scale\price_range_accumulator.rs:35` | no |
| `finish` | function | `src\scale\price_range_accumulator.rs:56` | no |
| `clear` | function | `src\scale\price_range_accumulator.rs:61` | no |
| `is_empty` | function | `src\scale\price_range_accumulator.rs:66` | no |

### `PriceRangeBounds`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_range_bounds.rs:16` | no |
| `min` | function | `src\scale\price_range_bounds.rs:31` | no |
| `max` | function | `src\scale\price_range_bounds.rs:36` | no |
| `span` | function | `src\scale\price_range_bounds.rs:41` | no |
| `is_degenerate` | function | `src\scale\price_range_bounds.rs:46` | no |
| `merge` | function | `src\scale\price_range_bounds.rs:51` | no |

### `PriceScale`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale.rs:24` | no |
| `price_to_coordinate` | function | `src\scale\price_scale.rs:67` | no |
| `coordinate_to_price` | function | `src\scale\price_scale.rs:105` | no |
| `range` | function | `src\scale\price_scale.rs:134` | no |
| `mode` | function | `src\scale\price_scale.rs:139` | no |
| `height` | function | `src\scale\price_scale.rs:144` | no |
| `margins` | function | `src\scale\price_scale.rs:149` | no |
| `source_margins` | function | `src\scale\price_scale.rs:154` | no |
| `align_labels` | function | `src\scale\price_scale.rs:159` | no |
| `is_inverted` | function | `src\scale\price_scale.rs:163` | no |

### `PriceScaleAutoRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `calculate` | function | `src\scale\price_scale_auto_range.rs:31` | no |

### `PriceScaleAutoRangeResult`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `default_for_mode` | function | `src\scale\price_scale_auto_range.rs:120` | no |
| `range` | function | `src\scale\price_scale_auto_range.rs:135` | no |
| `mode` | function | `src\scale\price_scale_auto_range.rs:140` | no |
| `logarithmic_formula` | function | `src\scale\price_scale_auto_range.rs:145` | no |
| `source_margins` | function | `src\scale\price_scale_auto_range.rs:150` | no |
| `with_source_margins` | function | `src\scale\price_scale_auto_range.rs:155` | no |
| `transform_for_series` | function | `src\scale\price_scale_auto_range.rs:161` | no |
| `scale_options` | function | `src\scale\price_scale_auto_range.rs:169` | no |

### `PriceScaleAutoRangeCoordinator`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_auto_range_coordinator.rs:60` | no |
| `recalculate` | function | `src\scale\price_scale_auto_range_coordinator.rs:73` | no |
| `current` | function | `src\scale\price_scale_auto_range_coordinator.rs:143` | no |
| `reset` | function | `src\scale\price_scale_auto_range_coordinator.rs:148` | no |
| `source_count` | function | `src\scale\price_scale_auto_range_coordinator.rs:154` | no |

### `PriceScaleAutoRangeCoordinatorError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `TimeScale` | variant | `src\scale\price_scale_auto_range_coordinator.rs:12` | no |
| `PriceScale` | variant | `src\scale\price_scale_auto_range_coordinator.rs:14` | no |

### `PriceScaleAutoRangeStatus`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Recalculated` | variant | `src\scale\price_scale_auto_range_coordinator.rs:21` | no |
| `Retained` | variant | `src\scale\price_scale_auto_range_coordinator.rs:23` | no |
| `Initialized` | variant | `src\scale\price_scale_auto_range_coordinator.rs:25` | no |

### `PriceScaleAutoRangeUpdate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `result` | function | `src\scale\price_scale_auto_range_coordinator.rs:36` | no |
| `status` | function | `src\scale\price_scale_auto_range_coordinator.rs:40` | no |

### `PriceScaleAutoRangeSource`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|

### `SeriesPriceScaleSource`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_auto_range_source.rs:47` | no |
| `with_visibility` | function | `src\scale\price_scale_auto_range_source.rs:61` | no |

### `PriceScaleError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteHeight` | variant | `src\scale\price_scale_error.rs:8` | no |
| `NonPositiveHeight` | variant | `src\scale\price_scale_error.rs:10` | no |
| `NonFiniteMargins` | variant | `src\scale\price_scale_error.rs:12` | no |
| `InvalidMargins` | variant | `src\scale\price_scale_error.rs:14` | no |
| `InvalidPixelMargins` | variant | `src\scale\price_scale_error.rs:16` | no |
| `InvalidMinMove` | variant | `src\scale\price_scale_error.rs:18` | no |
| `InvalidEdgeMarkPadding` | variant | `src\scale\price_scale_error.rs:20` | no |
| `NonFinitePrice` | variant | `src\scale\price_scale_error.rs:22` | no |
| `InvalidPriceRange` | variant | `src\scale\price_scale_error.rs:24` | no |
| `NonFiniteRangeSpan` | variant | `src\scale\price_scale_error.rs:26` | no |
| `InsufficientInternalHeight` | variant | `src\scale\price_scale_error.rs:28` | no |
| `MissingLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:30` | no |
| `UnexpectedLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:32` | no |
| `MismatchedLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:34` | no |
| `InvalidBaseValue` | variant | `src\scale\price_scale_error.rs:36` | no |
| `TransformModeMismatch` | variant | `src\scale\price_scale_error.rs:38` | no |
| `InvalidObservationRange` | variant | `src\scale\price_scale_error.rs:40` | no |
| `SeriesIndexMapMismatch` | variant | `src\scale\price_scale_error.rs:42` | no |
| `SeriesIndexMapDomainMismatch` | variant | `src\scale\price_scale_error.rs:44` | no |
| `VisibleLogicalRangeOutOfBounds` | variant | `src\scale\price_scale_error.rs:46` | no |
| `ChartValue` | variant | `src\scale\price_scale_error.rs:48` | no |
| `NonFiniteResult` | variant | `src\scale\price_scale_error.rs:50` | no |
| `NonFiniteCoordinate` | variant | `src\scale\price_scale_error.rs:52` | no |
| `NonFiniteWheelDelta` | variant | `src\scale\price_scale_error.rs:54` | no |

### `PriceScaleInputEvent`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `PointerDown` | variant | `src\scale\price_scale_input_event.rs:18` | no |
| `PointerMove` | variant | `src\scale\price_scale_input_event.rs:24` | no |
| `PointerUp` | variant | `src\scale\price_scale_input_event.rs:29` | no |
| `PointerCancel` | variant | `src\scale\price_scale_input_event.rs:31` | no |
| `Wheel` | variant | `src\scale\price_scale_input_event.rs:35` | no |

### `PriceScaleInputTarget`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Outside` | variant | `src\scale\price_scale_input_event.rs:7` | no |
| `Body` | variant | `src\scale\price_scale_input_event.rs:9` | no |
| `Axis` | variant | `src\scale\price_scale_input_event.rs:11` | no |

### `PriceScaleInputOutcome`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `is_consumed` | function | `src\scale\price_scale_input_router.rs:18` | no |
| `range` | function | `src\scale\price_scale_input_router.rs:23` | no |

### `PriceScaleInputRouter`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_input_router.rs:58` | no |
| `route` | function | `src\scale\price_scale_input_router.rs:63` | no |
| `has_pointer_capture` | function | `src\scale\price_scale_input_router.rs:102` | no |
| `cancel` | function | `src\scale\price_scale_input_router.rs:110` | no |

### `PriceScaleInteraction`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_interaction.rs:32` | no |
| `start_scroll` | function | `src\scale\price_scale_interaction.rs:37` | no |
| `scroll_to` | function | `src\scale\price_scale_interaction.rs:55` | no |
| `end_scroll` | function | `src\scale\price_scale_interaction.rs:84` | no |
| `start_scale` | function | `src\scale\price_scale_interaction.rs:89` | no |
| `scale_to` | function | `src\scale\price_scale_interaction.rs:107` | no |
| `zoom_by_wheel` | function | `src\scale\price_scale_interaction.rs:140` | no |
| `end_scale` | function | `src\scale\price_scale_interaction.rs:172` | no |
| `cancel` | function | `src\scale\price_scale_interaction.rs:177` | no |
| `is_active` | function | `src\scale\price_scale_interaction.rs:182` | no |

### `PriceScaleMargins`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_margins.rs:21` | no |
| `top` | function | `src\scale\price_scale_margins.rs:33` | no |
| `bottom` | function | `src\scale\price_scale_margins.rs:38` | no |

### `PriceScaleMode`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Normal` | variant | `src\scale\price_scale_mode.rs:6` | no |
| `Logarithmic` | variant | `src\scale\price_scale_mode.rs:8` | no |
| `Percentage` | variant | `src\scale\price_scale_mode.rs:10` | no |
| `IndexedTo100` | variant | `src\scale\price_scale_mode.rs:12` | no |

### `PriceScaleOptions`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_options.rs:16` | no |
| `with_logarithmic_formula` | function | `src\scale\price_scale_options.rs:28` | no |
| `with_source_margins` | function | `src\scale\price_scale_options.rs:34` | no |
| `with_margins` | function | `src\scale\price_scale_options.rs:40` | no |
| `with_inverted` | function | `src\scale\price_scale_options.rs:46` | no |
| `with_align_labels` | function | `src\scale\price_scale_options.rs:52` | no |
| `align_labels` | function | `src\scale\price_scale_options.rs:58` | no |
| `mode` | function | `src\scale\price_scale_options.rs:62` | no |
| `logarithmic_formula` | function | `src\scale\price_scale_options.rs:67` | no |
| `source_margins` | function | `src\scale\price_scale_options.rs:72` | no |
| `margins` | function | `src\scale\price_scale_options.rs:77` | no |
| `is_inverted` | function | `src\scale\price_scale_options.rs:82` | no |

### `PriceScalePixelMargins`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_pixel_margins.rs:12` | no |
| `above` | function | `src\scale\price_scale_pixel_margins.rs:24` | no |
| `below` | function | `src\scale\price_scale_pixel_margins.rs:29` | no |
| `merge` | function | `src\scale\price_scale_pixel_margins.rs:34` | no |

### `PriceScaleRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_range.rs:12` | no |
| `from_bounds` | function | `src\scale\price_scale_range.rs:28` | no |
| `min` | function | `src\scale\price_scale_range.rs:33` | no |
| `max` | function | `src\scale\price_scale_range.rs:38` | no |
| `span` | function | `src\scale\price_scale_range.rs:43` | no |

### `PriceScaleRangeBounds`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_range_bounds.rs:12` | no |
| `min` | function | `src\scale\price_scale_range_bounds.rs:27` | no |
| `max` | function | `src\scale\price_scale_range_bounds.rs:32` | no |
| `span` | function | `src\scale\price_scale_range_bounds.rs:37` | no |
| `is_degenerate` | function | `src\scale\price_scale_range_bounds.rs:42` | no |
| `merge` | function | `src\scale\price_scale_range_bounds.rs:47` | no |

### `PriceScaleSourceRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_source_range.rs:13` | no |
| `bounds` | function | `src\scale\price_scale_source_range.rs:26` | no |
| `base_value` | function | `src\scale\price_scale_source_range.rs:31` | no |
| `margins` | function | `src\scale\price_scale_source_range.rs:36` | no |

### `PriceScaleState`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_state.rs:27` | no |
| `recalculate_auto_range` | function | `src\scale\price_scale_state.rs:40` | no |
| `range` | function | `src\scale\price_scale_state.rs:58` | no |
| `is_auto_scale_enabled` | function | `src\scale\price_scale_state.rs:64` | no |
| `set_manual_range` | function | `src\scale\price_scale_state.rs:69` | no |
| `reset_auto_scale` | function | `src\scale\price_scale_state.rs:80` | no |
| `start_scroll` | function | `src\scale\price_scale_state.rs:87` | no |
| `scroll_to` | function | `src\scale\price_scale_state.rs:100` | no |
| `end_scroll` | function | `src\scale\price_scale_state.rs:116` | no |
| `start_scale` | function | `src\scale\price_scale_state.rs:121` | no |
| `scale_to` | function | `src\scale\price_scale_state.rs:134` | no |
| `zoom_by_wheel` | function | `src\scale\price_scale_state.rs:153` | no |
| `end_scale` | function | `src\scale\price_scale_state.rs:170` | no |
| `cancel_interaction` | function | `src\scale\price_scale_state.rs:175` | no |
| `is_interacting` | function | `src\scale\price_scale_state.rs:180` | no |

### `PriceTickMark`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `logical` | function | `src\scale\price_tick_mark.rs:26` | no |
| `coordinate` | function | `src\scale\price_tick_mark.rs:31` | no |

### `PriceTickMarkBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_tick_mark.rs:49` | no |
| `rebuild` | function | `src\scale\price_tick_mark.rs:63` | no |
| `rebuild_with_options` | function | `src\scale\price_tick_mark.rs:84` | no |
| `marks` | function | `src\scale\price_tick_mark.rs:137` | no |
| `reset` | function | `src\scale\price_tick_mark.rs:142` | no |

### `PriceTickMarkError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidEdgeMarkPadding` | variant | `src\scale\price_tick_mark_error.rs:9` | no |
| `EdgeMarkPaddingExceedsScaleHeight` | variant | `src\scale\price_tick_mark_error.rs:11` | no |
| `InvalidMinimumPixelSpacing` | variant | `src\scale\price_tick_mark_error.rs:13` | no |
| `InvalidCoordinateSpan` | variant | `src\scale\price_tick_mark_error.rs:15` | no |
| `TooManyMarks` | variant | `src\scale\price_tick_mark_error.rs:17` | no |
| `TickIndexPrecisionExhausted` | variant | `src\scale\price_tick_mark_error.rs:19` | no |
| `Span` | variant | `src\scale\price_tick_mark_error.rs:21` | no |
| `Scale` | variant | `src\scale\price_tick_mark_error.rs:23` | no |

### `PriceTickMarkOptions`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\price_tick_mark_options.rs:11` | no |
| `with_edge_mark_padding` | function | `src\scale\price_tick_mark_options.rs:21` | no |
| `edge_mark_padding` | function | `src\scale\price_tick_mark_options.rs:30` | no |

### `PriceTickSpanCalculator`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `calculate` | function | `src\scale\price_tick_span.rs:30` | no |

### `PriceTickSpanError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidRangeSpan` | variant | `src\scale\price_tick_span_error.rs:7` | no |
| `InvalidMinimumSpacing` | variant | `src\scale\price_tick_span_error.rs:9` | no |
| `InvalidMinMove` | variant | `src\scale\price_tick_span_error.rs:11` | no |

### `LogarithmicFormula`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `for_range` | function | `src\scale\price_transform.rs:16` | no |
| `logical_offset` | function | `src\scale\price_transform.rs:34` | no |
| `coordinate_offset` | function | `src\scale\price_transform.rs:39` | no |

### `PriceTransform`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `normal` | function | `src\scale\price_transform.rs:82` | no |
| `logarithmic` | function | `src\scale\price_transform.rs:91` | no |
| `percentage` | function | `src\scale\price_transform.rs:100` | no |
| `indexed_to_100` | function | `src\scale\price_transform.rs:110` | no |
| `to_logical` | function | `src\scale\price_transform.rs:120` | no |
| `from_logical` | function | `src\scale\price_transform.rs:149` | no |
| `transform_bounds` | function | `src\scale\price_transform.rs:181` | no |
| `logarithmic_formula` | function | `src\scale\price_transform.rs:192` | no |
| `mode` | function | `src\scale\price_transform.rs:197` | no |
| `base_value` | function | `src\scale\price_transform.rs:202` | no |

### `TimeAxisLabel`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_axis_label_layout.rs:20` | no |
| `index` | function | `src\scale\time_axis_label_layout.rs:42` | no |
| `coordinate` | function | `src\scale\time_axis_label_layout.rs:47` | no |
| `render_coordinate` | function | `src\scale\time_axis_label_layout.rs:52` | no |
| `width` | function | `src\scale\time_axis_label_layout.rs:57` | no |
| `weight` | function | `src\scale\time_axis_label_layout.rs:61` | no |
| `is_visible` | function | `src\scale\time_axis_label_layout.rs:65` | no |

### `TimeAxisLabelLayout`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_axis_label_layout.rs:90` | no |
| `layout` | function | `src\scale\time_axis_label_layout.rs:103` | no |

### `TimeAxisLabelLayoutError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_axis_label_layout.rs:208` | no |
| `InvalidLabelWidth` | variant | `src\scale\time_axis_label_layout.rs:210` | no |
| `UnorderedLogicalIndices` | variant | `src\scale\time_axis_label_layout.rs:212` | no |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_axis_label_layout.rs:214` | no |
| `InvalidPlotWidth` | variant | `src\scale\time_axis_label_layout.rs:216` | no |
| `InvalidMinimumGap` | variant | `src\scale\time_axis_label_layout.rs:218` | no |
| `TooManyLabels` | variant | `src\scale\time_axis_label_layout.rs:220` | no |
| `Scale` | variant | `src\scale\time_axis_label_layout.rs:222` | no |

### `TimePointRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `from` | function | `src\scale\time_scale.rs:20` | no |
| `to` | function | `src\scale\time_scale.rs:25` | no |

### `TimeScale`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_scale.rs:64` | no |
| `is_empty` | function | `src\scale\time_scale.rs:81` | no |
| `len` | function | `src\scale\time_scale.rs:86` | no |
| `index_to_time` | function | `src\scale\time_scale.rs:91` | no |
| `time_to_index` | function | `src\scale\time_scale.rs:100` | no |
| `index_to_coordinate` | function | `src\scale\time_scale.rs:122` | no |
| `logical_to_coordinate` | function | `src\scale\time_scale.rs:135` | no |
| `coordinate_to_logical_coordinate` | function | `src\scale\time_scale.rs:147` | no |
| `coordinate_to_logical` | function | `src\scale\time_scale.rs:164` | no |
| `time_to_coordinate` | function | `src\scale\time_scale.rs:185` | no |
| `coordinate_to_time` | function | `src\scale\time_scale.rs:197` | no |
| `visible_logical_range` | function | `src\scale\time_scale.rs:209` | no |
| `visible_time_range` | function | `src\scale\time_scale.rs:221` | no |

### `TimeScaleError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `DomainViewportMismatch` | variant | `src\scale\time_scale.rs:36` | no |
| `LogicalIndexOutOfRange` | variant | `src\scale\time_scale.rs:41` | no |
| `Scale` | variant | `src\scale\time_scale.rs:43` | no |
| `Viewport` | variant | `src\scale\time_scale.rs:45` | no |

### `TimeTickCandidateGenerationError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_tick_candidate.rs:195` | no |
| `UnorderedLogicalIndices` | variant | `src\scale\time_tick_candidate.rs:197` | no |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_tick_candidate.rs:199` | no |
| `TooManyPoints` | variant | `src\scale\time_tick_candidate.rs:201` | no |
| `InvalidVisibleRange` | variant | `src\scale\time_tick_candidate.rs:203` | no |
| `MixedTimeDomains` | variant | `src\scale\time_tick_candidate.rs:205` | no |
| `MissingTimeZone` | variant | `src\scale\time_tick_candidate.rs:207` | no |
| `InvalidTimeZone` | variant | `src\scale\time_tick_candidate.rs:209` | no |
| `Candidate` | variant | `src\scale\time_tick_candidate.rs:211` | no |

### `TimeTickCandidateGenerator`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_candidate.rs:63` | no |
| `rebuild` | function | `src\scale\time_tick_candidate.rs:73` | no |
| `candidates` | function | `src\scale\time_tick_candidate.rs:147` | no |
| `reset` | function | `src\scale\time_tick_candidate.rs:152` | no |

### `TimeTickPoint`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_candidate.rs:24` | no |
| `index` | function | `src\scale\time_tick_candidate.rs:39` | no |
| `time` | function | `src\scale\time_tick_candidate.rs:43` | no |
| `coordinate` | function | `src\scale\time_tick_candidate.rs:47` | no |

### `TimeTickCandidate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_mark.rs:29` | no |
| `index` | function | `src\scale\time_tick_mark.rs:46` | no |
| `time` | function | `src\scale\time_tick_mark.rs:49` | no |
| `coordinate` | function | `src\scale\time_tick_mark.rs:52` | no |
| `weight` | function | `src\scale\time_tick_mark.rs:55` | no |

### `TimeTickMark`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `index` | function | `src\scale\time_tick_mark.rs:79` | no |
| `time` | function | `src\scale\time_tick_mark.rs:82` | no |
| `coordinate` | function | `src\scale\time_tick_mark.rs:85` | no |
| `weight` | function | `src\scale\time_tick_mark.rs:88` | no |

### `TimeTickMarkBuilder`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_mark.rs:123` | no |
| `rebuild` | function | `src\scale\time_tick_mark.rs:132` | no |
| `marks` | function | `src\scale\time_tick_mark.rs:208` | no |
| `reset` | function | `src\scale\time_tick_mark.rs:213` | no |

### `TimeTickMarkError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_tick_mark.rs:96` | no |
| `UnorderedLogicalIndices` | variant | `src\scale\time_tick_mark.rs:98` | no |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_tick_mark.rs:100` | no |
| `InvalidMinimumPixelSpacing` | variant | `src\scale\time_tick_mark.rs:102` | no |
| `TooManyCandidates` | variant | `src\scale\time_tick_mark.rs:104` | no |
| `Scale` | variant | `src\scale\time_tick_mark.rs:106` | no |

### `TimeTickWeight`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Minor` | variant | `src\scale\time_tick_mark.rs:11` | no |
| `Intraday` | variant | `src\scale\time_tick_mark.rs:12` | no |
| `Day` | variant | `src\scale\time_tick_mark.rs:13` | no |
| `Week` | variant | `src\scale\time_tick_mark.rs:14` | no |
| `Month` | variant | `src\scale\time_tick_mark.rs:15` | no |
| `Year` | variant | `src\scale\time_tick_mark.rs:16` | no |

### `HorizontalDataDomainChange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `PointsAddedToRight` | variant | `src\scale\viewport\data_update.rs:10` | no |
| `LeftEdgeShifted` | variant | `src\scale\viewport\data_update.rs:15` | no |
| `Reset` | variant | `src\scale\viewport\data_update.rs:17` | no |

### `HorizontalScrollBounds`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `min_right_offset` | function | `src\scale\viewport\scroll_bounds.rs:12` | no |
| `max_right_offset` | function | `src\scale\viewport\scroll_bounds.rs:17` | no |

### `HorizontalViewport`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `set_shift_visible_range_on_new_bar` | function | `src\scale\viewport\data_update.rs:22` | no |
| `shift_visible_range_on_new_bar` | function | `src\scale\viewport\data_update.rs:27` | no |
| `set_allow_shift_visible_range_on_whitespace_replacement` | function | `src\scale\viewport\data_update.rs:32` | no |
| `allow_shift_visible_range_on_whitespace_replacement` | function | `src\scale\viewport\data_update.rs:37` | no |
| `update_data_domain` | function | `src\scale\viewport\data_update.rs:47` | no |
| `update_data_domain_with_transition` | function | `src\scale\viewport\data_update.rs:66` | no |
| `set_edge_constraints` | function | `src\scale\viewport\edge_policy.rs:6` | no |
| `edge_constraints` | function | `src\scale\viewport\edge_policy.rs:20` | no |
| `set_right_offset_bars` | function | `src\scale\viewport\right_offset.rs:37` | no |
| `set_right_offset_pixels` | function | `src\scale\viewport\right_offset.rs:57` | no |
| `right_offset_mode` | function | `src\scale\viewport\right_offset.rs:78` | no |
| `set_bar_spacing` | function | `src\scale\viewport\right_offset.rs:84` | no |
| `scroll_bounds` | function | `src\scale\viewport\scroll_bounds.rs:31` | no |
| `transition_snapshot` | function | `src\scale\viewport\transition_snapshot.rs:43` | no |
| `set_right_bar_stays_on_scroll` | function | `src\scale\viewport\zoom.rs:7` | no |
| `right_bar_stays_on_scroll` | function | `src\scale\viewport\zoom.rs:12` | no |
| `zoom` | function | `src\scale\viewport\zoom.rs:22` | no |
| `new` | function | `src\scale\viewport.rs:42` | no |
| `with_constraints` | function | `src\scale\viewport.rs:59` | no |
| `visible_range` | function | `src\scale\viewport.rs:94` | no |
| `set_visible_range` | function | `src\scale\viewport.rs:116` | no |
| `fit_content` | function | `src\scale\viewport.rs:156` | no |
| `pan_by` | function | `src\scale\viewport.rs:193` | no |
| `zoom_about` | function | `src\scale\viewport.rs:222` | no |
| `resize` | function | `src\scale\viewport.rs:273` | no |
| `transform` | function | `src\scale\viewport.rs:315` | no |
| `plot_width` | function | `src\scale\viewport.rs:319` | no |
| `bar_spacing` | function | `src\scale\viewport.rs:323` | no |
| `right_offset` | function | `src\scale\viewport.rs:327` | no |
| `base_index` | function | `src\scale\viewport.rs:331` | no |
| `spacing_constraints` | function | `src\scale\viewport.rs:336` | no |

### `HorizontalViewportTransitionSnapshot`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `right_offset` | function | `src\scale\viewport\transition_snapshot.rs:18` | no |
| `bar_spacing` | function | `src\scale\viewport\transition_snapshot.rs:23` | no |

### `RightOffsetMode`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `Bars` | variant | `src\scale\viewport\right_offset.rs:10` | no |
| `Pixels` | variant | `src\scale\viewport\right_offset.rs:13` | no |

### `ViewportError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `NonFiniteRangeSpan` | variant | `src\scale\viewport_error.rs:8` | no |
| `EmptyOrReversedRange` | variant | `src\scale\viewport_error.rs:10` | no |
| `InsufficientVisibleRange` | variant | `src\scale\viewport_error.rs:12` | no |
| `InvalidScrollBounds` | variant | `src\scale\viewport_error.rs:14` | no |
| `NonFiniteBarSpacingLimit` | variant | `src\scale\viewport_error.rs:16` | no |
| `NonPositiveBarSpacingLimit` | variant | `src\scale\viewport_error.rs:18` | no |
| `InvalidBarSpacingLimits` | variant | `src\scale\viewport_error.rs:20` | no |
| `IncompatibleBarSpacingLimits` | variant | `src\scale\viewport_error.rs:22` | no |
| `InvalidDataDomainTransition` | variant | `src\scale\viewport_error.rs:24` | no |
| `NonFiniteRightOffsetPixels` | variant | `src\scale\viewport_error.rs:26` | no |
| `NonFinitePanDelta` | variant | `src\scale\viewport_error.rs:28` | no |
| `NonFiniteZoomScale` | variant | `src\scale\viewport_error.rs:30` | no |
| `NonFiniteZoomFactor` | variant | `src\scale\viewport_error.rs:32` | no |
| `NonPositiveZoomFactor` | variant | `src\scale\viewport_error.rs:34` | no |
| `NonFiniteRangeResult` | variant | `src\scale\viewport_error.rs:36` | no |
| `Scale` | variant | `src\scale\viewport_error.rs:38` | no |

### `VisibleLogicalRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\scale\visible_range.rs:15` | no |
| `pan_by` | function | `src\scale\visible_range.rs:30` | no |
| `zoom_about` | function | `src\scale\visible_range.rs:47` | no |
| `from` | function | `src\scale\visible_range.rs:67` | no |
| `to` | function | `src\scale\visible_range.rs:71` | no |
| `span` | function | `src\scale\visible_range.rs:75` | no |

### `VisibleSeriesPriceRange`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `calculate` | function | `src\scale\visible_series_price_range.rs:27` | no |

## `time`

### `CalendarDate`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\time\calendar_date.rs:19` | no |
| `year` | function | `src\time\calendar_date.rs:29` | no |
| `month` | function | `src\time\calendar_date.rs:33` | no |
| `day` | function | `src\time\calendar_date.rs:37` | no |

### `TimeDomain`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `UtcTimestamp` | variant | `src\time\time_point.rs:35` | no |
| `CalendarDate` | variant | `src\time\time_point.rs:36` | no |

### `TimePoint`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `domain` | function | `src\time\time_point.rs:16` | no |
| `UtcTimestamp` | variant | `src\time\time_point.rs:11` | no |
| `CalendarDate` | variant | `src\time\time_point.rs:12` | no |

### `UtcTimestamp`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `from_unix_milliseconds` | function | `src\time\utc_timestamp.rs:17` | no |
| `from_unix_nanoseconds` | function | `src\time\utc_timestamp.rs:24` | no |
| `as_unix_nanoseconds` | function | `src\time\utc_timestamp.rs:31` | no |
| `as_unix_milliseconds` | function | `src\time\utc_timestamp.rs:36` | no |
| `format_in_time_zone` | function | `src\time\utc_timestamp.rs:42` | no |

## `values`

### `ChartValue`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|

### `FiniteValue`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\values\finite_value.rs:10` | no |
| `get` | function | `src\values\finite_value.rs:18` | no |

### `Ohlc`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\values\ohlc.rs:15` | no |
| `open` | function | `src\values\ohlc.rs:35` | no |
| `high` | function | `src\values\ohlc.rs:38` | no |
| `low` | function | `src\values\ohlc.rs:41` | no |
| `close` | function | `src\values\ohlc.rs:44` | no |

### `PriceValue`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|

### `ScalarValue`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|

### `VolumeValue`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\values\volume_value.rs:10` | no |
| `get` | function | `src\values\volume_value.rs:20` | no |

## `indicators`

### `ExponentialMovingAverage`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\indicators\ema.rs:12` | no |
| `period` | function | `src\indicators\ema.rs:20` | no |
| `calculate` | function | `src\indicators\ema.rs:28` | no |

### `IndicatorError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidPeriod` | variant | `src\indicators\error.rs:9` | no |
| `InvalidMacdPeriods` | variant | `src\indicators\error.rs:12` | no |
| `NonFiniteCalculation` | variant | `src\indicators\error.rs:15` | no |
| `Data` | variant | `src\indicators\error.rs:18` | no |

### `MovingAverageConvergenceDivergence`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\indicators\macd.rs:37` | no |
| `fast_period` | function | `src\indicators\macd.rs:56` | no |
| `slow_period` | function | `src\indicators\macd.rs:60` | no |
| `signal_period` | function | `src\indicators\macd.rs:64` | no |
| `calculate` | function | `src\indicators\macd.rs:73` | no |

### `MovingAverageConvergenceDivergenceOutput`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `macd_line` | function | `src\indicators\macd.rs:22` | no |
| `signal_line` | function | `src\indicators\macd.rs:26` | no |
| `histogram` | function | `src\indicators\macd.rs:30` | no |

### `RelativeStrengthIndex`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\indicators\rsi.rs:19` | no |
| `period` | function | `src\indicators\rsi.rs:27` | no |
| `calculate` | function | `src\indicators\rsi.rs:37` | no |

### `RelativeStrengthIndexError`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `InvalidPeriod` | variant | `src\indicators\rsi.rs:147` | no |
| `NonFiniteCalculation` | variant | `src\indicators\rsi.rs:150` | no |
| `Data` | variant | `src\indicators\rsi.rs:153` | no |

### `SimpleMovingAverage`

| Public associated item | Kind | Source declaration | Deprecated |
|---|---|---|---|
| `new` | function | `src\indicators\sma.rs:13` | no |
| `period` | function | `src\indicators\sma.rs:21` | no |
| `calculate` | function | `src\indicators\sma.rs:29` | no |

## Snapshot summary

- Public inherent associated items, exported-trait members, enum variants and public fields: **984**.
- Function items: **607**.
- Enum variants: **371**.
- Public fields: **6**.
- Deprecation metadata is recorded per declaration; no item in this snapshot was marked deprecated.

## Disposition boundary

This snapshot establishes which public Rust associated declarations are reachable. It does not yet reconcile every function signature, generic constraint, return/nullability behavior, callback/error contract, or every associated item against the pinned upstream declaration. Those are explicit remaining Phase 0 tasks; do not infer parity from a matching name.
