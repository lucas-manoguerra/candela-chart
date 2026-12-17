# Rust public associated API inventory (rustdoc snapshot)

Generated from `target/doc/candela_chart.json` against source baseline `245bc767374a2186151d64e9e2bb278a84e2eae4` using Rust 1.100.1; regenerated and verified on documentation head `5943c68ce75c077ddc80531053ea5218fc058f74`. Companion: [root-reachable re-export inventory](rust-public-api-inventory.md). This document enumerates public inherent associated items, public trait members, enum variants (public through their exported enum), and visible public fields reachable through exported root symbols. It is a Rust declaration inventory, not a claim of 1:1 Lightweight Charts API parity.

Standard-library trait implementation members are excluded; only inherent impl members and members declared by exported traits are listed. The parity disposition is inherited from the owning root module and must be reconciled against the behavior matrix/catalog.

## `annotations`

### `PriceLine`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\annotations\price_line.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_id` | function | `src\annotations\price_line.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_stroke` | function | `src\annotations\price_line.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_line_visible` | function | `src\annotations\price_line.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_axis_label_visible` | function | `src\annotations\price_line.rs:73` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_title` | function | `src\annotations\price_line.rs:79` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_axis_label_colors` | function | `src\annotations\price_line.rs:87` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_hit_test_tolerance` | function | `src\annotations\price_line.rs:98` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `id` | function | `src\annotations\price_line.rs:109` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\annotations\price_line.rs:117` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `to_marker` | function | `src\annotations\price_line.rs:130` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `to_title` | function | `src\annotations\price_line.rs:157` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `hit_test` | function | `src\annotations\price_line.rs:178` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `hit_test_in_plot` | function | `src\annotations\price_line.rs:193` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_price` | function | `src\annotations\price_line.rs:216` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price` | function | `src\annotations\price_line.rs:224` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `stroke` | function | `src\annotations\price_line.rs:228` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `line_visible` | function | `src\annotations\price_line.rs:232` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `axis_label_visible` | function | `src\annotations\price_line.rs:236` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `title` | function | `src\annotations\price_line.rs:240` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `axis_label_background` | function | `src\annotations\price_line.rs:244` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `axis_label_text_color` | function | `src\annotations\price_line.rs:248` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `hit_test_tolerance` | function | `src\annotations\price_line.rs:252` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFinitePrice` | variant | `src\annotations\price_line.rs:260` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteHitTestTolerance` | variant | `src\annotations\price_line.rs:262` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NegativeHitTestTolerance` | variant | `src\annotations\price_line.rs:264` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PriceScale` | variant | `src\annotations\price_line.rs:266` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineCollection`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\annotations\price_line_collection.rs:45` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `len` | function | `src\annotations\price_line_collection.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\annotations\price_line_collection.rs:53` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `insert` | function | `src\annotations\price_line_collection.rs:60` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\annotations\price_line_collection.rs:81` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get_by_id` | function | `src\annotations\price_line_collection.rs:87` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `replace` | function | `src\annotations\price_line_collection.rs:98` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `remove` | function | `src\annotations\price_line_collection.rs:125` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\annotations\price_line_collection.rs:134` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_price` | function | `src\annotations\price_line_collection.rs:141` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_price_from_coordinate` | function | `src\annotations\price_line_collection.rs:163` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `hit_test_in_plot` | function | `src\annotations\price_line_collection.rs:183` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `resolve` | function | `src\annotations\price_line_collection.rs:207` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `iter` | function | `src\annotations\price_line_collection.rs:225` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineCollectionError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DuplicateId` | variant | `src\annotations\price_line_collection.rs:260` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HandleExhausted` | variant | `src\annotations\price_line_collection.rs:262` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineHandle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `get` | function | `src\annotations\price_line_collection.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `ResolvedPriceLine`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `handle` | function | `src\annotations\price_line_collection.rs:243` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `line` | function | `src\annotations\price_line_collection.rs:247` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\annotations\price_line_collection.rs:251` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `data`

### `DataError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteValue` | variant | `src\data\error.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NegativeVolume` | variant | `src\data\error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidOhlc` | variant | `src\data\error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MixedTimeDomains` | variant | `src\data\error.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonIncreasingTime` | variant | `src\data\error.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `OutOfOrder` | variant | `src\data\error.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ObservationTimeNotInSharedDomain` | variant | `src\data\error.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Observation`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `value` | function | `src\data\observation.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `whitespace` | function | `src\data\observation.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time` | function | `src\data\observation.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `value_ref` | function | `src\data\observation.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `into_value` | function | `src\data\observation.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SeriesBuffer`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\data\series_buffer.rs:39` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `len` | function | `src\data\series_buffer.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\data\series_buffer.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `domain` | function | `src\data\series_buffer.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `observations` | function | `src\data\series_buffer.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `latest` | function | `src\data\series_buffer.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `replace_all` | function | `src\data\series_buffer.rs:60` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `update` | function | `src\data\series_buffer.rs:86` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `update_historical` | function | `src\data\series_buffer.rs:116` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\data\series_buffer.rs:154` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `UpdateOutcome`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Appended` | variant | `src\data\series_buffer.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ReplacedLatest` | variant | `src\data\series_buffer.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsertedHistorical` | variant | `src\data\series_buffer.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ReplacedHistorical` | variant | `src\data\series_buffer.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SeriesIndexMap`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\data\series_index_map.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_index_for_observation` | function | `src\data\series_index_map.rs:82` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `observation_index_at` | function | `src\data\series_index_map.rs:90` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `first_observation_at_or_after` | function | `src\data\series_index_map.rs:101` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `observation_range` | function | `src\data\series_index_map.rs:111` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `observation_count` | function | `src\data\series_index_map.rs:120` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `shared_domain_len` | function | `src\data\series_index_map.rs:125` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\data\series_index_map.rs:130` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `iter` | function | `src\data\series_index_map.rs:135` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `InsertTimeOutcome`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Appended` | variant | `src\data\shared_time_domain.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsertedHistorical` | variant | `src\data\shared_time_domain.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `AlreadyPresent` | variant | `src\data\shared_time_domain.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LogicalIndex`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\data\shared_time_domain.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\data\shared_time_domain.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SharedTimeDomain`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\data\shared_time_domain.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from_time_points` | function | `src\data\shared_time_domain.rs:50` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `replace_all` | function | `src\data\shared_time_domain.rs:75` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `extend` | function | `src\data\shared_time_domain.rs:87` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `insert` | function | `src\data\shared_time_domain.rs:98` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index_of` | function | `src\data\shared_time_domain.rs:121` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `last_index` | function | `src\data\shared_time_domain.rs:138` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index_at_or_after` | function | `src\data\shared_time_domain.rs:150` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_at` | function | `src\data\shared_time_domain.rs:171` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `iter` | function | `src\data\shared_time_domain.rs:178` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `len` | function | `src\data\shared_time_domain.rs:191` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\data\shared_time_domain.rs:195` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `domain` | function | `src\data\shared_time_domain.rs:199` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\data\shared_time_domain.rs:203` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `drawing`

### `DrawingEditController`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\editing.rs:68` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `is_pointer_captured` | function | `src\drawing\editing.rs:71` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `captured_pointer` | function | `src\drawing\editing.rs:74` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `preview` | function | `src\drawing\editing.rs:80` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `begin` | function | `src\drawing\editing.rs:87` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `pointer_move` | function | `src\drawing\editing.rs:113` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `pointer_up` | function | `src\drawing\editing.rs:128` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `cancel` | function | `src\drawing\editing.rs:146` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `focus_lost` | function | `src\drawing\editing.rs:157` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingEditDraft`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `drawing_id` | function | `src\drawing\editing.rs:16` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `original_anchors` | function | `src\drawing\editing.rs:19` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `proposed_anchors` | function | `src\drawing\editing.rs:22` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `changed_anchor_index` | function | `src\drawing\editing.rs:25` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingEditError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NotEditable` | variant | `src\drawing\editing.rs:48` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `AnchorIndexOutOfRange` | variant | `src\drawing\editing.rs:50` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerAlreadyCaptured` | variant | `src\drawing\editing.rs:52` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NoPointerCapture` | variant | `src\drawing\editing.rs:54` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerMismatch` | variant | `src\drawing\editing.rs:56` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingEditUpdate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PointerCaptured` | variant | `src\drawing\editing.rs:61` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerMoved` | variant | `src\drawing\editing.rs:62` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Completed` | variant | `src\drawing\editing.rs:63` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Cancelled` | variant | `src\drawing\editing.rs:64` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `HitTestOptions`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\geometry.rs:8` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `tolerance` | function | `src\drawing\geometry.rs:12` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingDraft`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `asset_id` | function | `src\drawing\interaction.rs:16` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `tool` | function | `src\drawing\interaction.rs:20` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `anchors` | function | `src\drawing\interaction.rs:24` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `style` | function | `src\drawing\interaction.rs:28` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingInteractionController`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\interaction.rs:81` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `activate_tool` | function | `src\drawing\interaction.rs:90` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `deactivate_tool` | function | `src\drawing\interaction.rs:112` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `has_active_tool` | function | `src\drawing\interaction.rs:118` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `is_pointer_captured` | function | `src\drawing\interaction.rs:122` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `captured_pointer` | function | `src\drawing\interaction.rs:126` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `preview` | function | `src\drawing\interaction.rs:134` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `pointer_down` | function | `src\drawing\interaction.rs:145` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `pointer_move` | function | `src\drawing\interaction.rs:171` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `pointer_up` | function | `src\drawing\interaction.rs:192` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `cancel` | function | `src\drawing\interaction.rs:233` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `focus_lost` | function | `src\drawing\interaction.rs:252` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingInteractionError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NoActiveTool` | variant | `src\drawing\interaction.rs:261` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `EmptyAssetId` | variant | `src\drawing\interaction.rs:263` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `InteractionInProgress` | variant | `src\drawing\interaction.rs:265` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerAlreadyCaptured` | variant | `src\drawing\interaction.rs:267` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NoPointerCapture` | variant | `src\drawing\interaction.rs:269` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerMismatch` | variant | `src\drawing\interaction.rs:271` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `MissingFirstAnchor` | variant | `src\drawing\interaction.rs:273` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingInteractionUpdate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `AwaitingSecondAnchor` | variant | `src\drawing\interaction.rs:37` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerCaptured` | variant | `src\drawing\interaction.rs:39` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PointerMoved` | variant | `src\drawing\interaction.rs:41` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Completed` | variant | `src\drawing\interaction.rs:43` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Cancelled` | variant | `src\drawing\interaction.rs:45` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `Drawing`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:103` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `id` | function | `src\drawing\model.rs:134` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `asset_id` | function | `src\drawing\model.rs:138` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `tool` | function | `src\drawing\model.rs:142` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `anchors` | function | `src\drawing\model.rs:146` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `style` | function | `src\drawing\model.rs:150` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `z_index` | function | `src\drawing\model.rs:154` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `is_visible` | function | `src\drawing\model.rs:158` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `is_locked` | function | `src\drawing\model.rs:162` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `group_id` | function | `src\drawing\model.rs:166` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_style` | function | `src\drawing\model.rs:170` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_z_index` | function | `src\drawing\model.rs:174` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_visible` | function | `src\drawing\model.rs:178` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_locked` | function | `src\drawing\model.rs:182` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_group_id` | function | `src\drawing\model.rs:186` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_anchor` | function | `src\drawing\model.rs:190` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingAnchor`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:30` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `time` | function | `src\drawing\model.rs:37` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `price` | function | `src\drawing\model.rs:41` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFinitePrice` | variant | `src\drawing\model.rs:202` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `EmptyAssetId` | variant | `src\drawing\model.rs:204` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `InvalidAnchorCount` | variant | `src\drawing\model.rs:206` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `AnchorIndexOutOfRange` | variant | `src\drawing\model.rs:208` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Scene` | variant | `src\drawing\model.rs:210` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingId`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:13` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `get` | function | `src\drawing\model.rs:17` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\model.rs:68` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `stroke` | function | `src\drawing\model.rs:74` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingTool`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `required_anchors` | function | `src\drawing\model.rs:54` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `TrendLine` | variant | `src\drawing\model.rs:50` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingToolDescriptor`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `tool` | struct_field | `src\drawing\registry.rs:25` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `name` | struct_field | `src\drawing\registry.rs:26` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `category` | struct_field | `src\drawing\registry.rs:27` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `required_anchors` | struct_field | `src\drawing\registry.rs:28` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `supports_vertex_editing` | struct_field | `src\drawing\registry.rs:29` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `supports_whole_object_move` | struct_field | `src\drawing\registry.rs:30` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingToolRegistry`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\registry.rs:39` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `descriptors` | function | `src\drawing\registry.rs:43` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `get` | function | `src\drawing\registry.rs:55` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `ToolCategory`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Lines` | variant | `src\drawing\registry.rs:6` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Channels` | variant | `src\drawing\registry.rs:7` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Fibonacci` | variant | `src\drawing\registry.rs:8` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Gann` | variant | `src\drawing\registry.rs:9` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Patterns` | variant | `src\drawing\registry.rs:10` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `ElliottWaves` | variant | `src\drawing\registry.rs:11` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Cycles` | variant | `src\drawing\registry.rs:12` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Forecast` | variant | `src\drawing\registry.rs:13` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Volume` | variant | `src\drawing\registry.rs:14` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Measurement` | variant | `src\drawing\registry.rs:15` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Brushes` | variant | `src\drawing\registry.rs:16` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Arrows` | variant | `src\drawing\registry.rs:17` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Shapes` | variant | `src\drawing\registry.rs:18` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Text` | variant | `src\drawing\registry.rs:19` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingRenderError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `AnchorTimeNotLoaded` | variant | `src\drawing\renderer.rs:65` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `TimeScale` | variant | `src\drawing\renderer.rs:67` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `PriceScale` | variant | `src\drawing\renderer.rs:69` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Scene` | variant | `src\drawing\renderer.rs:71` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingRenderer`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `render` | function | `src\drawing\renderer.rs:17` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingStateError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DuplicateId` | variant | `src\drawing\state.rs:222` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `UnknownId` | variant | `src\drawing\state.rs:224` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NotVisible` | variant | `src\drawing\state.rs:226` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NotSelectable` | variant | `src\drawing\state.rs:228` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `DrawingStateManager`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\drawing\state.rs:17` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `drawings` | function | `src\drawing\state.rs:25` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `get` | function | `src\drawing\state.rs:29` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `update` | function | `src\drawing\state.rs:37` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `hit_test_topmost` | function | `src\drawing\state.rs:76` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `hit_test_anchor_topmost` | function | `src\drawing\state.rs:108` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `selected` | function | `src\drawing\state.rs:152` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `hovered` | function | `src\drawing\state.rs:156` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `insert` | function | `src\drawing\state.rs:161` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `remove` | function | `src\drawing\state.rs:170` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `select` | function | `src\drawing\state.rs:185` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `set_hovered` | function | `src\drawing\state.rs:199` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `clear_transient_state` | function | `src\drawing\state.rs:213` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

## `formatting`

### `PriceFormatError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidMinMove` | variant | `src\formatting\error.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnsupportedMinMovePrecision` | variant | `src\formatting\error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPrecision` | variant | `src\formatting\error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PrecisionBelowMinMove` | variant | `src\formatting\error.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteValue` | variant | `src\formatting\error.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidGroupingSize` | variant | `src\formatting\error.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `AmbiguousSeparators` | variant | `src\formatting\error.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidSeparator` | variant | `src\formatting\error.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `RoundingOverflow` | variant | `src\formatting\error.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LocaleProfile`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `from_tag` | function | `src\formatting\locale_profile.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `tag` | function | `src\formatting\locale_profile.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `number_format` | function | `src\formatting\locale_profile.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EnUs` | variant | `src\formatting\locale_profile.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EsAr` | variant | `src\formatting\locale_profile.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EsEs` | variant | `src\formatting\locale_profile.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `DeDe` | variant | `src\formatting\locale_profile.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HiIn` | variant | `src\formatting\locale_profile.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `NumberFormat`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\formatting\number_format.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `new_with_grouping_sizes` | function | `src\formatting\number_format.rs:33` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `decimal_separator` | function | `src\formatting\number_format.rs:59` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `grouping_separator` | function | `src\formatting\number_format.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `grouping_size` | function | `src\formatting\number_format.rs:69` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `secondary_grouping_size` | function | `src\formatting\number_format.rs:74` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PercentageFormatter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\formatting\percentage_formatter.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_precision` | function | `src\formatting\percentage_formatter.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_number_format` | function | `src\formatting\percentage_formatter.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_locale` | function | `src\formatting\percentage_formatter.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `precision` | function | `src\formatting\percentage_formatter.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format` | function | `src\formatting\percentage_formatter.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format_tickmarks` | function | `src\formatting\percentage_formatter.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceFormatter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\formatting\price_formatter.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_precision` | function | `src\formatting\price_formatter.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_number_format` | function | `src\formatting\price_formatter.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_locale` | function | `src\formatting\price_formatter.rs:48` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min_move` | function | `src\formatting\price_formatter.rs:53` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `precision` | function | `src\formatting\price_formatter.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format_tickmarks` | function | `src\formatting\price_formatter.rs:66` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format` | function | `src\formatting\price_formatter.rs:71` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `VolumeFormatter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\formatting\volume_formatter.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_number_format` | function | `src\formatting\volume_formatter.rs:33` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_locale` | function | `src\formatting\volume_formatter.rs:39` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `precision` | function | `src\formatting\volume_formatter.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format` | function | `src\formatting\volume_formatter.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format_tickmarks` | function | `src\formatting\volume_formatter.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisLabelError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `MissingTimeZone` | variant | `src\formatting\time_axis_label_formatter.rs:92` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTimeZone` | variant | `src\formatting\time_axis_label_formatter.rs:94` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnsupportedDateGranularity` | variant | `src\formatting\time_axis_label_formatter.rs:96` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisLabelFormatter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\formatting\time_axis_label_formatter.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_time_zone` | function | `src\formatting\time_axis_label_formatter.rs:48` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_zone` | function | `src\formatting\time_axis_label_formatter.rs:53` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format` | function | `src\formatting\time_axis_label_formatter.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeLabelGranularity`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Year` | variant | `src\formatting\time_axis_label_formatter.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Month` | variant | `src\formatting\time_axis_label_formatter.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Week` | variant | `src\formatting\time_axis_label_formatter.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Day` | variant | `src\formatting\time_axis_label_formatter.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Intraday` | variant | `src\formatting\time_axis_label_formatter.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Minor` | variant | `src\formatting\time_axis_label_formatter.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `interaction`

### `CrosshairError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `SharedDomainMismatch` | variant | `src\interaction\crosshair.rs:70` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `StaleSeriesIndexMap` | variant | `src\interaction\crosshair.rs:72` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairPosition`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `at` | function | `src\interaction\crosshair.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_index` | function | `src\interaction\crosshair.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time` | function | `src\interaction\crosshair.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SeriesCrosshairData`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `observation` | function | `src\interaction\crosshair.rs:56` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Missing` | variant | `src\interaction\crosshair.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Whitespace` | variant | `src\interaction\crosshair.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Value` | variant | `src\interaction\crosshair.rs:48` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairIndexSnapCandidate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_index_snap.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_index` | function | `src\interaction\crosshair_index_snap.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\interaction\crosshair_index_snap.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `stable_order` | function | `src\interaction\crosshair_index_snap.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairIndexSnapError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteDistance` | variant | `src\interaction\crosshair_index_snap.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairMagnetCandidate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_magnet.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price` | function | `src\interaction\crosshair_magnet.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\interaction\crosshair_magnet.rs:56` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `kind` | function | `src\interaction\crosshair_magnet.rs:60` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `stable_order` | function | `src\interaction\crosshair_magnet.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairMagnetCandidateKind`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `SingleValue` | variant | `src\interaction\crosshair_magnet.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Open` | variant | `src\interaction\crosshair_magnet.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `High` | variant | `src\interaction\crosshair_magnet.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Low` | variant | `src\interaction\crosshair_magnet.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Close` | variant | `src\interaction\crosshair_magnet.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairMagnetError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteDistance` | variant | `src\interaction\crosshair_magnet.rs:73` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairMode`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Normal` | variant | `src\interaction\crosshair_mode.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Magnet` | variant | `src\interaction\crosshair_mode.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MagnetOhlc` | variant | `src\interaction\crosshair_mode.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Hidden` | variant | `src\interaction\crosshair_mode.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairLocation`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_state.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `horizontal` | function | `src\interaction\crosshair_state.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price` | function | `src\interaction\crosshair_state.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairState`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\interaction\crosshair_state.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `mode` | function | `src\interaction\crosshair_state.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `location` | function | `src\interaction\crosshair_state.rs:54` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_visible` | function | `src\interaction\crosshair_state.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_mode` | function | `src\interaction\crosshair_state.rs:65` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `update` | function | `src\interaction\crosshair_state.rs:79` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\interaction\crosshair_state.rs:88` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineInputEvent`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PointerDown` | variant | `src\interaction\price_line.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerDownOnAxisLabel` | variant | `src\interaction\price_line.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerDownAt` | variant | `src\interaction\price_line.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerMove` | variant | `src\interaction\price_line.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerUp` | variant | `src\interaction\price_line.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerCancel` | variant | `src\interaction\price_line.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineInputOutcome`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `is_consumed` | function | `src\interaction\price_line.rs:51` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `handle` | function | `src\interaction\price_line.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price` | function | `src\interaction\price_line.rs:60` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineInputRouter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\interaction\price_line.rs:105` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `has_pointer_capture` | function | `src\interaction\price_line.rs:109` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `route` | function | `src\interaction\price_line.rs:113` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `cancel` | function | `src\interaction\price_line.rs:155` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `layout`

### `ChartLayout`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `compute` | function | `src\layout\chart_layout.rs:149` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bounds` | function | `src\layout\chart_layout.rs:257` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `panes` | function | `src\layout\chart_layout.rs:261` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_axis` | function | `src\layout\chart_layout.rs:265` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price_axis_corner` | function | `src\layout\chart_layout.rs:270` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LayoutOptions`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\layout\chart_layout.rs:69` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price_axis_width` | function | `src\layout\chart_layout.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_axis_height` | function | `src\layout\chart_layout.rs:95` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `pane_gap` | function | `src\layout\chart_layout.rs:99` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LayoutRect`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `x` | function | `src\layout\chart_layout.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `y` | function | `src\layout\chart_layout.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `width` | function | `src\layout\chart_layout.rs:50` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `height` | function | `src\layout\chart_layout.rs:54` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PaneLayout`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `id` | function | `src\layout\chart_layout.rs:114` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bounds` | function | `src\layout\chart_layout.rs:119` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `plot` | function | `src\layout\chart_layout.rs:124` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price_axis` | function | `src\layout\chart_layout.rs:129` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LayoutError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidChartSize` | variant | `src\layout\error.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPriceAxisWidth` | variant | `src\layout\error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTimeAxisHeight` | variant | `src\layout\error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPaneGap` | variant | `src\layout\error.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NoPanes` | variant | `src\layout\error.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `DuplicatePaneId` | variant | `src\layout\error.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPaneWeight` | variant | `src\layout\error.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPaneMinimumHeight` | variant | `src\layout\error.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PaneMinimumsExceedAvailableHeight` | variant | `src\layout\error.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteGeometry` | variant | `src\layout\error.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PaneId`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\layout\pane_spec.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\layout\pane_spec.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PaneSpec`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\layout\pane_spec.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `id` | function | `src\layout\pane_spec.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `weight` | function | `src\layout\pane_spec.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min_height` | function | `src\layout\pane_spec.rs:50` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `render`

### `AreaSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\area_scene.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `AreaSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteBaseline` | variant | `src\render\area_scene.rs:243` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexMapMismatch` | variant | `src\render\area_scene.rs:245` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\area_scene.rs:247` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValuePlotHeightMismatch` | variant | `src\render\area_scene.rs:249` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\area_scene.rs:251` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValueScale` | variant | `src\render\area_scene.rs:253` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\area_scene.rs:255` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `AreaStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\area_scene.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BarSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\bar_scene.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BarSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidTickWidthRatio` | variant | `src\render\bar_scene.rs:220` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexMapMismatch` | variant | `src\render\bar_scene.rs:222` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\bar_scene.rs:224` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PricePlotHeightMismatch` | variant | `src\render\bar_scene.rs:226` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\bar_scene.rs:228` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PriceScale` | variant | `src\render\bar_scene.rs:230` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\bar_scene.rs:232` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BarStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\bar_scene.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BaselineSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\baseline_scene.rs:51` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BaselineSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteBaseline` | variant | `src\render\baseline_scene.rs:353` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexMapMismatch` | variant | `src\render\baseline_scene.rs:355` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\baseline_scene.rs:357` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValuePlotHeightMismatch` | variant | `src\render\baseline_scene.rs:359` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\baseline_scene.rs:361` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValueScale` | variant | `src\render\baseline_scene.rs:363` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\baseline_scene.rs:365` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `BaselineStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\baseline_scene.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CandlePaint`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\candlestick_scene.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CandlestickSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\candlestick_scene.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CandlestickSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidBodyWidthRatio` | variant | `src\render\candlestick_scene.rs:201` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinimumBodyHeight` | variant | `src\render\candlestick_scene.rs:203` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexMapMismatch` | variant | `src\render\candlestick_scene.rs:205` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\candlestick_scene.rs:207` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PricePlotHeightMismatch` | variant | `src\render\candlestick_scene.rs:209` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\candlestick_scene.rs:211` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PriceScale` | variant | `src\render\candlestick_scene.rs:213` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\candlestick_scene.rs:215` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CandlestickStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\candlestick_scene.rs:51` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\crosshair_scene.rs:56` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NoVisibleAxis` | variant | `src\render\crosshair_scene.rs:106` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\crosshair_scene.rs:108` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `CrosshairSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\crosshair_scene.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `vertical` | function | `src\render\crosshair_scene.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `horizontal` | function | `src\render\crosshair_scene.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `GridBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\grid.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `GridError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DuplicatePaneTicks` | variant | `src\render\grid.rs:134` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnknownPane` | variant | `src\render\grid.rs:136` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\grid.rs:138` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PaneGridTicks`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\grid.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `pane_id` | function | `src\render\grid.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price_ticks` | function | `src\render\grid.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_ticks` | function | `src\render\grid.rs:45` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HistogramSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\histogram_scene.rs:56` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HistogramSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidBarWidthRatio` | variant | `src\render\histogram_scene.rs:142` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteBaseline` | variant | `src\render\histogram_scene.rs:144` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexMapMismatch` | variant | `src\render\histogram_scene.rs:146` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\histogram_scene.rs:148` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValuePlotHeightMismatch` | variant | `src\render\histogram_scene.rs:150` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\histogram_scene.rs:152` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValueScale` | variant | `src\render\histogram_scene.rs:154` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\histogram_scene.rs:156` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HistogramStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\histogram_scene.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LineInterpolation`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Straight` | variant | `src\render\line_scene.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `StepAfter` | variant | `src\render\line_scene.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LineSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\line_scene.rs:54` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `append_with_interpolation` | function | `src\render\line_scene.rs:80` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LineSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `IndexMapMismatch` | variant | `src\render\line_scene.rs:247` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalPlotWidthMismatch` | variant | `src\render\line_scene.rs:249` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValuePlotHeightMismatch` | variant | `src\render\line_scene.rs:251` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `HorizontalScale` | variant | `src\render\line_scene.rs:253` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ValueScale` | variant | `src\render\line_scene.rs:255` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\line_scene.rs:257` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LineStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\line_scene.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `stroke` | function | `src\render\line_scene.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisMarker`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\price_axis_marker_scene.rs:77` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_label_visible` | function | `src\render\price_axis_marker_scene.rs:105` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `label_visible` | function | `src\render\price_axis_marker_scene.rs:110` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `label_bounds` | function | `src\render\price_axis_marker_scene.rs:118` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `hit_test_label` | function | `src\render\price_axis_marker_scene.rs:149` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\render\price_axis_marker_scene.rs:166` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `text` | function | `src\render\price_axis_marker_scene.rs:170` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisMarkerError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\price_axis_marker_scene.rs:245` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPadding` | variant | `src\render\price_axis_marker_scene.rs:247` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EmptyText` | variant | `src\render\price_axis_marker_scene.rs:249` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTextWidth` | variant | `src\render\price_axis_marker_scene.rs:251` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelHeight` | variant | `src\render\price_axis_marker_scene.rs:253` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelTooWide` | variant | `src\render\price_axis_marker_scene.rs:255` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelTooTall` | variant | `src\render\price_axis_marker_scene.rs:257` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\price_axis_marker_scene.rs:259` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisMarkerSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\price_axis_marker_scene.rs:183` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisMarkerStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `with_line` | function | `src\render\price_axis_marker_scene.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_label_fill` | function | `src\render\price_axis_marker_scene.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_text_color` | function | `src\render\price_axis_marker_scene.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `new` | function | `src\render\price_axis_marker_scene.rs:39` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\price_axis_scene.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\price_axis_scene.rs:221` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTickLength` | variant | `src\render\price_axis_scene.rs:223` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelPadding` | variant | `src\render\price_axis_scene.rs:225` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `AxisTooNarrow` | variant | `src\render\price_axis_scene.rs:227` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TextCountMismatch` | variant | `src\render\price_axis_scene.rs:229` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelWidth` | variant | `src\render\price_axis_scene.rs:231` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelTooWide` | variant | `src\render\price_axis_scene.rs:233` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedTicks` | variant | `src\render\price_axis_scene.rs:235` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelWithoutTick` | variant | `src\render\price_axis_scene.rs:237` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\price_axis_scene.rs:239` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisSceneInput`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\price_axis_scene.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\price_axis_scene.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineTitle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\price_line_title_scene.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineTitleError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `EmptyText` | variant | `src\render\price_line_title_scene.rs:133` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTextWidth` | variant | `src\render\price_line_title_scene.rs:135` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidHeight` | variant | `src\render\price_line_title_scene.rs:137` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidFontSize` | variant | `src\render\price_line_title_scene.rs:139` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPadding` | variant | `src\render\price_line_title_scene.rs:141` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TitleTooWide` | variant | `src\render\price_line_title_scene.rs:143` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TitleTooTall` | variant | `src\render\price_line_title_scene.rs:145` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\price_line_title_scene.rs:147` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineTitleSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\price_line_title_scene.rs:79` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceLineTitleStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\price_line_title_scene.rs:53` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Color`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `rgba` | function | `src\render\scene.rs:79` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `red` | function | `src\render\scene.rs:87` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `green` | function | `src\render\scene.rs:90` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `blue` | function | `src\render\scene.rs:93` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `alpha` | function | `src\render\scene.rs:96` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Point`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `x` | function | `src\render\scene.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `y` | function | `src\render\scene.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Primitive`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Rectangle` | variant | `src\render\scene.rs:181` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Line` | variant | `src\render\scene.rs:186` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Polyline` | variant | `src\render\scene.rs:191` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Polygon` | variant | `src\render\scene.rs:196` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Circle` | variant | `src\render\scene.rs:201` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Text` | variant | `src\render\scene.rs:207` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Rect`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `origin` | function | `src\render\scene.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `width` | function | `src\render\scene.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `height` | function | `src\render\scene.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `RenderScene`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:314` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `push` | function | `src\render\scene.rs:318` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `commands` | function | `src\render\scene.rs:332` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `len` | function | `src\render\scene.rs:335` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\render\scene.rs:338` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `sort_by_layer` | function | `src\render\scene.rs:343` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\render\scene.rs:348` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SceneCommand`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `layer` | function | `src\render\scene.rs:295` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `primitive` | function | `src\render\scene.rs:298` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `SceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteGeometry` | variant | `src\render\scene.rs:357` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NegativeExtent` | variant | `src\render\scene.rs:359` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteStyle` | variant | `src\render\scene.rs:361` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveStrokeWidth` | variant | `src\render\scene.rs:363` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveRadius` | variant | `src\render\scene.rs:365` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveTextSize` | variant | `src\render\scene.rs:367` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EmptyText` | variant | `src\render\scene.rs:369` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsufficientPolylinePoints` | variant | `src\render\scene.rs:371` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsufficientPolygonPoints` | variant | `src\render\scene.rs:373` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvisiblePrimitive` | variant | `src\render\scene.rs:375` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Stroke`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\scene.rs:127` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_pattern` | function | `src\render\scene.rs:132` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `color` | function | `src\render\scene.rs:150` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `width` | function | `src\render\scene.rs:154` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `pattern` | function | `src\render\scene.rs:158` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `dash_pattern` | function | `src\render\scene.rs:166` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `StrokePattern`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Solid` | variant | `src\render\scene.rs:106` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Dotted` | variant | `src\render\scene.rs:108` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Dashed` | variant | `src\render\scene.rs:110` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LargeDashed` | variant | `src\render\scene.rs:112` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `SparseDotted` | variant | `src\render\scene.rs:114` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisMarker`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\time_axis_marker_scene.rs:83` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_label_visible` | function | `src\render\time_axis_marker_scene.rs:111` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `label_visible` | function | `src\render\time_axis_marker_scene.rs:116` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\render\time_axis_marker_scene.rs:120` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `text` | function | `src\render\time_axis_marker_scene.rs:124` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `label_bounds` | function | `src\render\time_axis_marker_scene.rs:131` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisMarkerError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\time_axis_marker_scene.rs:237` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidHorizontalPadding` | variant | `src\render\time_axis_marker_scene.rs:239` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidVerticalPadding` | variant | `src\render\time_axis_marker_scene.rs:241` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EmptyText` | variant | `src\render\time_axis_marker_scene.rs:243` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTextWidth` | variant | `src\render\time_axis_marker_scene.rs:245` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelHeight` | variant | `src\render\time_axis_marker_scene.rs:247` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelTooWide` | variant | `src\render\time_axis_marker_scene.rs:249` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelTooTall` | variant | `src\render\time_axis_marker_scene.rs:251` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\time_axis_marker_scene.rs:253` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisMarkerSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\time_axis_marker_scene.rs:168` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisMarkerStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `with_line` | function | `src\render\time_axis_marker_scene.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_label_fill` | function | `src\render\time_axis_marker_scene.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_text_color` | function | `src\render\time_axis_marker_scene.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `new` | function | `src\render\time_axis_marker_scene.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisSceneBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `append` | function | `src\render\time_axis_scene.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisSceneError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidFontSize` | variant | `src\render\time_axis_scene.rs:218` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTickLength` | variant | `src\render\time_axis_scene.rs:220` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelPadding` | variant | `src\render\time_axis_scene.rs:222` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `AxisTooShort` | variant | `src\render\time_axis_scene.rs:224` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TextCountMismatch` | variant | `src\render\time_axis_scene.rs:226` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedTicks` | variant | `src\render\time_axis_scene.rs:228` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedLabels` | variant | `src\render\time_axis_scene.rs:230` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelWithoutTick` | variant | `src\render\time_axis_scene.rs:232` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LabelCoordinateMismatch` | variant | `src\render\time_axis_scene.rs:234` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scene` | variant | `src\render\time_axis_scene.rs:236` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisSceneStyle`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\render\time_axis_scene.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `baseline` | function | `src\render\time_axis_scene.rs:51` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `tick` | function | `src\render\time_axis_scene.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `text_color` | function | `src\render\time_axis_scene.rs:59` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `font_size` | function | `src\render\time_axis_scene.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `tick_length` | function | `src\render\time_axis_scene.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `label_top_padding` | function | `src\render\time_axis_scene.rs:71` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `scale`

### `BarSpacingConstraints`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\bar_spacing.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min` | function | `src\scale\bar_spacing.rs:66` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `max` | function | `src\scale\bar_spacing.rs:71` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalEdgeConstraints`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\edge_constraints.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `fix_left_edge` | function | `src\scale\edge_constraints.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `fix_right_edge` | function | `src\scale\edge_constraints.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalScaleTransform`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:90` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_to_screen` | function | `src\scale\horizontal.rs:127` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `screen_to_logical` | function | `src\scale\horizontal.rs:142` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `plot_width` | function | `src\scale\horizontal.rs:155` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bar_spacing` | function | `src\scale\horizontal.rs:159` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `right_offset` | function | `src\scale\horizontal.rs:163` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `base_index` | function | `src\scale\horizontal.rs:167` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LogicalCoordinate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from_index` | function | `src\scale\horizontal.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\scale\horizontal.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `ScaleError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFinitePlotWidth` | variant | `src\scale\horizontal.rs:53` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositivePlotWidth` | variant | `src\scale\horizontal.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteBarSpacing` | variant | `src\scale\horizontal.rs:57` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveBarSpacing` | variant | `src\scale\horizontal.rs:59` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteRightOffset` | variant | `src\scale\horizontal.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NegativeBaseIndex` | variant | `src\scale\horizontal.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `BaseIndexPrecisionLoss` | variant | `src\scale\horizontal.rs:65` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LogicalCoordinatePrecisionLoss` | variant | `src\scale\horizontal.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteLogicalCoordinate` | variant | `src\scale\horizontal.rs:69` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteScreenCoordinate` | variant | `src\scale\horizontal.rs:71` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteTransformResult` | variant | `src\scale\horizontal.rs:73` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `ScreenCoordinate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\horizontal.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\scale\horizontal.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisLabel`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_axis_label.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\price_axis_label.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `render_coordinate` | function | `src\scale\price_axis_label.rs:45` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `height` | function | `src\scale\price_axis_label.rs:50` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `height_with_second_line` | function | `src\scale\price_axis_label.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisLabelLayout`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_axis_label_layout.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `layout` | function | `src\scale\price_axis_label_layout.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceAxisLabelLayoutError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidLabelHeight` | variant | `src\scale\price_axis_label_layout_error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteRenderCoordinate` | variant | `src\scale\price_axis_label_layout_error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\price_axis_label_layout_error.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceCoordinate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_coordinate.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\scale\price_coordinate.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceRangeAccumulator`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `include_value` | function | `src\scale\price_range_accumulator.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `include_bounds` | function | `src\scale\price_range_accumulator.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `include_observations` | function | `src\scale\price_range_accumulator.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `finish` | function | `src\scale\price_range_accumulator.rs:56` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `clear` | function | `src\scale\price_range_accumulator.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\scale\price_range_accumulator.rs:66` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceRangeBounds`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_range_bounds.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min` | function | `src\scale\price_range_bounds.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `max` | function | `src\scale\price_range_bounds.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `span` | function | `src\scale\price_range_bounds.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_degenerate` | function | `src\scale\price_range_bounds.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `merge` | function | `src\scale\price_range_bounds.rs:51` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScale`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `price_to_coordinate` | function | `src\scale\price_scale.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate_to_price` | function | `src\scale\price_scale.rs:105` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `range` | function | `src\scale\price_scale.rs:134` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `mode` | function | `src\scale\price_scale.rs:139` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `height` | function | `src\scale\price_scale.rs:144` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `margins` | function | `src\scale\price_scale.rs:149` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `source_margins` | function | `src\scale\price_scale.rs:154` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `align_labels` | function | `src\scale\price_scale.rs:159` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_inverted` | function | `src\scale\price_scale.rs:163` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `calculate` | function | `src\scale\price_scale_auto_range.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeResult`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `default_for_mode` | function | `src\scale\price_scale_auto_range.rs:120` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `range` | function | `src\scale\price_scale_auto_range.rs:135` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `mode` | function | `src\scale\price_scale_auto_range.rs:140` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logarithmic_formula` | function | `src\scale\price_scale_auto_range.rs:145` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `source_margins` | function | `src\scale\price_scale_auto_range.rs:150` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_source_margins` | function | `src\scale\price_scale_auto_range.rs:155` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `transform_for_series` | function | `src\scale\price_scale_auto_range.rs:161` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scale_options` | function | `src\scale\price_scale_auto_range.rs:169` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeCoordinator`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_auto_range_coordinator.rs:60` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `recalculate` | function | `src\scale\price_scale_auto_range_coordinator.rs:73` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `current` | function | `src\scale\price_scale_auto_range_coordinator.rs:143` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `reset` | function | `src\scale\price_scale_auto_range_coordinator.rs:148` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `source_count` | function | `src\scale\price_scale_auto_range_coordinator.rs:154` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeCoordinatorError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `TimeScale` | variant | `src\scale\price_scale_auto_range_coordinator.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PriceScale` | variant | `src\scale\price_scale_auto_range_coordinator.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeStatus`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Recalculated` | variant | `src\scale\price_scale_auto_range_coordinator.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Retained` | variant | `src\scale\price_scale_auto_range_coordinator.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Initialized` | variant | `src\scale\price_scale_auto_range_coordinator.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeUpdate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `result` | function | `src\scale\price_scale_auto_range_coordinator.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `status` | function | `src\scale\price_scale_auto_range_coordinator.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleAutoRangeSource`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|

### `SeriesPriceScaleSource`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_auto_range_source.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_visibility` | function | `src\scale\price_scale_auto_range_source.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteHeight` | variant | `src\scale\price_scale_error.rs:8` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveHeight` | variant | `src\scale\price_scale_error.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteMargins` | variant | `src\scale\price_scale_error.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMargins` | variant | `src\scale\price_scale_error.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPixelMargins` | variant | `src\scale\price_scale_error.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinMove` | variant | `src\scale\price_scale_error.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidEdgeMarkPadding` | variant | `src\scale\price_scale_error.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFinitePrice` | variant | `src\scale\price_scale_error.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPriceRange` | variant | `src\scale\price_scale_error.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteRangeSpan` | variant | `src\scale\price_scale_error.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsufficientInternalHeight` | variant | `src\scale\price_scale_error.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MissingLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnexpectedLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MismatchedLogarithmicFormula` | variant | `src\scale\price_scale_error.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidBaseValue` | variant | `src\scale\price_scale_error.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TransformModeMismatch` | variant | `src\scale\price_scale_error.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidObservationRange` | variant | `src\scale\price_scale_error.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `SeriesIndexMapMismatch` | variant | `src\scale\price_scale_error.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `SeriesIndexMapDomainMismatch` | variant | `src\scale\price_scale_error.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `VisibleLogicalRangeOutOfBounds` | variant | `src\scale\price_scale_error.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `ChartValue` | variant | `src\scale\price_scale_error.rs:48` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteResult` | variant | `src\scale\price_scale_error.rs:50` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteCoordinate` | variant | `src\scale\price_scale_error.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteWheelDelta` | variant | `src\scale\price_scale_error.rs:54` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleInputEvent`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PointerDown` | variant | `src\scale\price_scale_input_event.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerMove` | variant | `src\scale\price_scale_input_event.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerUp` | variant | `src\scale\price_scale_input_event.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `PointerCancel` | variant | `src\scale\price_scale_input_event.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Wheel` | variant | `src\scale\price_scale_input_event.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleInputTarget`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Outside` | variant | `src\scale\price_scale_input_event.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Body` | variant | `src\scale\price_scale_input_event.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Axis` | variant | `src\scale\price_scale_input_event.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleInputOutcome`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `is_consumed` | function | `src\scale\price_scale_input_router.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `range` | function | `src\scale\price_scale_input_router.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleInputRouter`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_input_router.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `route` | function | `src\scale\price_scale_input_router.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `has_pointer_capture` | function | `src\scale\price_scale_input_router.rs:102` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `cancel` | function | `src\scale\price_scale_input_router.rs:110` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleInteraction`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_interaction.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `start_scroll` | function | `src\scale\price_scale_interaction.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scroll_to` | function | `src\scale\price_scale_interaction.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `end_scroll` | function | `src\scale\price_scale_interaction.rs:84` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `start_scale` | function | `src\scale\price_scale_interaction.rs:89` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scale_to` | function | `src\scale\price_scale_interaction.rs:107` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `zoom_by_wheel` | function | `src\scale\price_scale_interaction.rs:140` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `end_scale` | function | `src\scale\price_scale_interaction.rs:172` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `cancel` | function | `src\scale\price_scale_interaction.rs:177` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_active` | function | `src\scale\price_scale_interaction.rs:182` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleMargins`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_margins.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `top` | function | `src\scale\price_scale_margins.rs:33` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bottom` | function | `src\scale\price_scale_margins.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleMode`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Normal` | variant | `src\scale\price_scale_mode.rs:6` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Logarithmic` | variant | `src\scale\price_scale_mode.rs:8` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Percentage` | variant | `src\scale\price_scale_mode.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IndexedTo100` | variant | `src\scale\price_scale_mode.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleOptions`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_options.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_logarithmic_formula` | function | `src\scale\price_scale_options.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_source_margins` | function | `src\scale\price_scale_options.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_margins` | function | `src\scale\price_scale_options.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_inverted` | function | `src\scale\price_scale_options.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_align_labels` | function | `src\scale\price_scale_options.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `align_labels` | function | `src\scale\price_scale_options.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `mode` | function | `src\scale\price_scale_options.rs:62` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logarithmic_formula` | function | `src\scale\price_scale_options.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `source_margins` | function | `src\scale\price_scale_options.rs:72` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `margins` | function | `src\scale\price_scale_options.rs:77` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_inverted` | function | `src\scale\price_scale_options.rs:82` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScalePixelMargins`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_pixel_margins.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `above` | function | `src\scale\price_scale_pixel_margins.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `below` | function | `src\scale\price_scale_pixel_margins.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `merge` | function | `src\scale\price_scale_pixel_margins.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_range.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from_bounds` | function | `src\scale\price_scale_range.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min` | function | `src\scale\price_scale_range.rs:33` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `max` | function | `src\scale\price_scale_range.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `span` | function | `src\scale\price_scale_range.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleRangeBounds`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_range_bounds.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `min` | function | `src\scale\price_scale_range_bounds.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `max` | function | `src\scale\price_scale_range_bounds.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `span` | function | `src\scale\price_scale_range_bounds.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_degenerate` | function | `src\scale\price_scale_range_bounds.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `merge` | function | `src\scale\price_scale_range_bounds.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleSourceRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_source_range.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bounds` | function | `src\scale\price_scale_source_range.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `base_value` | function | `src\scale\price_scale_source_range.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `margins` | function | `src\scale\price_scale_source_range.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceScaleState`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_scale_state.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `recalculate_auto_range` | function | `src\scale\price_scale_state.rs:40` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `range` | function | `src\scale\price_scale_state.rs:58` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_auto_scale_enabled` | function | `src\scale\price_scale_state.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_manual_range` | function | `src\scale\price_scale_state.rs:69` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `reset_auto_scale` | function | `src\scale\price_scale_state.rs:80` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `start_scroll` | function | `src\scale\price_scale_state.rs:87` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scroll_to` | function | `src\scale\price_scale_state.rs:100` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `end_scroll` | function | `src\scale\price_scale_state.rs:116` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `start_scale` | function | `src\scale\price_scale_state.rs:121` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scale_to` | function | `src\scale\price_scale_state.rs:134` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `zoom_by_wheel` | function | `src\scale\price_scale_state.rs:153` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `end_scale` | function | `src\scale\price_scale_state.rs:170` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `cancel_interaction` | function | `src\scale\price_scale_state.rs:175` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_interacting` | function | `src\scale\price_scale_state.rs:180` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickMark`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `logical` | function | `src\scale\price_tick_mark.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\price_tick_mark.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickMarkBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_tick_mark.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `rebuild` | function | `src\scale\price_tick_mark.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `rebuild_with_options` | function | `src\scale\price_tick_mark.rs:84` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `marks` | function | `src\scale\price_tick_mark.rs:137` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `reset` | function | `src\scale\price_tick_mark.rs:142` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickMarkError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidEdgeMarkPadding` | variant | `src\scale\price_tick_mark_error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EdgeMarkPaddingExceedsScaleHeight` | variant | `src\scale\price_tick_mark_error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinimumPixelSpacing` | variant | `src\scale\price_tick_mark_error.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidCoordinateSpan` | variant | `src\scale\price_tick_mark_error.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TooManyMarks` | variant | `src\scale\price_tick_mark_error.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TickIndexPrecisionExhausted` | variant | `src\scale\price_tick_mark_error.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Span` | variant | `src\scale\price_tick_mark_error.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\price_tick_mark_error.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickMarkOptions`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\price_tick_mark_options.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_edge_mark_padding` | function | `src\scale\price_tick_mark_options.rs:21` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `edge_mark_padding` | function | `src\scale\price_tick_mark_options.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickSpanCalculator`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `calculate` | function | `src\scale\price_tick_span.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTickSpanError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidRangeSpan` | variant | `src\scale\price_tick_span_error.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinimumSpacing` | variant | `src\scale\price_tick_span_error.rs:9` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinMove` | variant | `src\scale\price_tick_span_error.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `LogarithmicFormula`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `for_range` | function | `src\scale\price_transform.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_offset` | function | `src\scale\price_transform.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate_offset` | function | `src\scale\price_transform.rs:39` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceTransform`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `normal` | function | `src\scale\price_transform.rs:82` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logarithmic` | function | `src\scale\price_transform.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `percentage` | function | `src\scale\price_transform.rs:100` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `indexed_to_100` | function | `src\scale\price_transform.rs:110` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `to_logical` | function | `src\scale\price_transform.rs:120` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from_logical` | function | `src\scale\price_transform.rs:149` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `transform_bounds` | function | `src\scale\price_transform.rs:181` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logarithmic_formula` | function | `src\scale\price_transform.rs:192` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `mode` | function | `src\scale\price_transform.rs:197` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `base_value` | function | `src\scale\price_transform.rs:202` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisLabel`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_axis_label_layout.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index` | function | `src\scale\time_axis_label_layout.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\time_axis_label_layout.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `render_coordinate` | function | `src\scale\time_axis_label_layout.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `width` | function | `src\scale\time_axis_label_layout.rs:57` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `weight` | function | `src\scale\time_axis_label_layout.rs:61` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_visible` | function | `src\scale\time_axis_label_layout.rs:65` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisLabelLayout`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_axis_label_layout.rs:90` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `layout` | function | `src\scale\time_axis_label_layout.rs:103` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeAxisLabelLayoutError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_axis_label_layout.rs:208` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidLabelWidth` | variant | `src\scale\time_axis_label_layout.rs:210` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedLogicalIndices` | variant | `src\scale\time_axis_label_layout.rs:212` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_axis_label_layout.rs:214` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidPlotWidth` | variant | `src\scale\time_axis_label_layout.rs:216` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinimumGap` | variant | `src\scale\time_axis_label_layout.rs:218` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TooManyLabels` | variant | `src\scale\time_axis_label_layout.rs:220` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\time_axis_label_layout.rs:222` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimePointRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `from` | function | `src\scale\time_scale.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `to` | function | `src\scale\time_scale.rs:25` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeScale`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_scale.rs:64` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `is_empty` | function | `src\scale\time_scale.rs:81` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `len` | function | `src\scale\time_scale.rs:86` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index_to_time` | function | `src\scale\time_scale.rs:91` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_to_index` | function | `src\scale\time_scale.rs:100` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index_to_coordinate` | function | `src\scale\time_scale.rs:122` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `logical_to_coordinate` | function | `src\scale\time_scale.rs:135` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate_to_logical_coordinate` | function | `src\scale\time_scale.rs:147` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate_to_logical` | function | `src\scale\time_scale.rs:164` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time_to_coordinate` | function | `src\scale\time_scale.rs:185` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate_to_time` | function | `src\scale\time_scale.rs:197` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `visible_logical_range` | function | `src\scale\time_scale.rs:209` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `visible_time_range` | function | `src\scale\time_scale.rs:221` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeScaleError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `DomainViewportMismatch` | variant | `src\scale\time_scale.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LogicalIndexOutOfRange` | variant | `src\scale\time_scale.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\time_scale.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Viewport` | variant | `src\scale\time_scale.rs:45` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickCandidateGenerationError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_tick_candidate.rs:195` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedLogicalIndices` | variant | `src\scale\time_tick_candidate.rs:197` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_tick_candidate.rs:199` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TooManyPoints` | variant | `src\scale\time_tick_candidate.rs:201` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidVisibleRange` | variant | `src\scale\time_tick_candidate.rs:203` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MixedTimeDomains` | variant | `src\scale\time_tick_candidate.rs:205` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `MissingTimeZone` | variant | `src\scale\time_tick_candidate.rs:207` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidTimeZone` | variant | `src\scale\time_tick_candidate.rs:209` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Candidate` | variant | `src\scale\time_tick_candidate.rs:211` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickCandidateGenerator`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_candidate.rs:63` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `rebuild` | function | `src\scale\time_tick_candidate.rs:73` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `candidates` | function | `src\scale\time_tick_candidate.rs:147` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `reset` | function | `src\scale\time_tick_candidate.rs:152` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickPoint`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_candidate.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index` | function | `src\scale\time_tick_candidate.rs:39` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time` | function | `src\scale\time_tick_candidate.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\time_tick_candidate.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickCandidate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_mark.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `index` | function | `src\scale\time_tick_mark.rs:46` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time` | function | `src\scale\time_tick_mark.rs:49` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\time_tick_mark.rs:52` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `weight` | function | `src\scale\time_tick_mark.rs:55` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickMark`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `index` | function | `src\scale\time_tick_mark.rs:79` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `time` | function | `src\scale\time_tick_mark.rs:82` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `coordinate` | function | `src\scale\time_tick_mark.rs:85` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `weight` | function | `src\scale\time_tick_mark.rs:88` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickMarkBuilder`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\time_tick_mark.rs:123` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `rebuild` | function | `src\scale\time_tick_mark.rs:132` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `marks` | function | `src\scale\time_tick_mark.rs:208` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `reset` | function | `src\scale\time_tick_mark.rs:213` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickMarkError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NegativeLogicalIndex` | variant | `src\scale\time_tick_mark.rs:96` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedLogicalIndices` | variant | `src\scale\time_tick_mark.rs:98` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UnorderedScreenCoordinates` | variant | `src\scale\time_tick_mark.rs:100` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidMinimumPixelSpacing` | variant | `src\scale\time_tick_mark.rs:102` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `TooManyCandidates` | variant | `src\scale\time_tick_mark.rs:104` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\time_tick_mark.rs:106` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeTickWeight`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Minor` | variant | `src\scale\time_tick_mark.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Intraday` | variant | `src\scale\time_tick_mark.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Day` | variant | `src\scale\time_tick_mark.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Week` | variant | `src\scale\time_tick_mark.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Month` | variant | `src\scale\time_tick_mark.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Year` | variant | `src\scale\time_tick_mark.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalDataDomainChange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `PointsAddedToRight` | variant | `src\scale\viewport\data_update.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `LeftEdgeShifted` | variant | `src\scale\viewport\data_update.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Reset` | variant | `src\scale\viewport\data_update.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalScrollBounds`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `min_right_offset` | function | `src\scale\viewport\scroll_bounds.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `max_right_offset` | function | `src\scale\viewport\scroll_bounds.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalViewport`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `set_shift_visible_range_on_new_bar` | function | `src\scale\viewport\data_update.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `shift_visible_range_on_new_bar` | function | `src\scale\viewport\data_update.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_allow_shift_visible_range_on_whitespace_replacement` | function | `src\scale\viewport\data_update.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `allow_shift_visible_range_on_whitespace_replacement` | function | `src\scale\viewport\data_update.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `update_data_domain` | function | `src\scale\viewport\data_update.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `update_data_domain_with_transition` | function | `src\scale\viewport\data_update.rs:66` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_edge_constraints` | function | `src\scale\viewport\edge_policy.rs:6` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `edge_constraints` | function | `src\scale\viewport\edge_policy.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_right_offset_bars` | function | `src\scale\viewport\right_offset.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_right_offset_pixels` | function | `src\scale\viewport\right_offset.rs:57` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `right_offset_mode` | function | `src\scale\viewport\right_offset.rs:78` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_bar_spacing` | function | `src\scale\viewport\right_offset.rs:84` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `scroll_bounds` | function | `src\scale\viewport\scroll_bounds.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `transition_snapshot` | function | `src\scale\viewport\transition_snapshot.rs:43` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_right_bar_stays_on_scroll` | function | `src\scale\viewport\zoom.rs:7` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `right_bar_stays_on_scroll` | function | `src\scale\viewport\zoom.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `zoom` | function | `src\scale\viewport\zoom.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `new` | function | `src\scale\viewport.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `with_constraints` | function | `src\scale\viewport.rs:59` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `visible_range` | function | `src\scale\viewport.rs:94` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `set_visible_range` | function | `src\scale\viewport.rs:116` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `fit_content` | function | `src\scale\viewport.rs:156` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `pan_by` | function | `src\scale\viewport.rs:193` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `zoom_about` | function | `src\scale\viewport.rs:222` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `resize` | function | `src\scale\viewport.rs:273` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `transform` | function | `src\scale\viewport.rs:315` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `plot_width` | function | `src\scale\viewport.rs:319` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bar_spacing` | function | `src\scale\viewport.rs:323` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `right_offset` | function | `src\scale\viewport.rs:327` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `base_index` | function | `src\scale\viewport.rs:331` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `spacing_constraints` | function | `src\scale\viewport.rs:336` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `HorizontalViewportTransitionSnapshot`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `right_offset` | function | `src\scale\viewport\transition_snapshot.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `bar_spacing` | function | `src\scale\viewport\transition_snapshot.rs:23` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `RightOffsetMode`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `Bars` | variant | `src\scale\viewport\right_offset.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Pixels` | variant | `src\scale\viewport\right_offset.rs:13` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `ViewportError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `NonFiniteRangeSpan` | variant | `src\scale\viewport_error.rs:8` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `EmptyOrReversedRange` | variant | `src\scale\viewport_error.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InsufficientVisibleRange` | variant | `src\scale\viewport_error.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidScrollBounds` | variant | `src\scale\viewport_error.rs:14` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteBarSpacingLimit` | variant | `src\scale\viewport_error.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveBarSpacingLimit` | variant | `src\scale\viewport_error.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidBarSpacingLimits` | variant | `src\scale\viewport_error.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `IncompatibleBarSpacingLimits` | variant | `src\scale\viewport_error.rs:22` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `InvalidDataDomainTransition` | variant | `src\scale\viewport_error.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteRightOffsetPixels` | variant | `src\scale\viewport_error.rs:26` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFinitePanDelta` | variant | `src\scale\viewport_error.rs:28` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteZoomScale` | variant | `src\scale\viewport_error.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteZoomFactor` | variant | `src\scale\viewport_error.rs:32` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonPositiveZoomFactor` | variant | `src\scale\viewport_error.rs:34` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `NonFiniteRangeResult` | variant | `src\scale\viewport_error.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `Scale` | variant | `src\scale\viewport_error.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `VisibleLogicalRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\scale\visible_range.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `pan_by` | function | `src\scale\visible_range.rs:30` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `zoom_about` | function | `src\scale\visible_range.rs:47` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from` | function | `src\scale\visible_range.rs:67` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `to` | function | `src\scale\visible_range.rs:71` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `span` | function | `src\scale\visible_range.rs:75` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `VisibleSeriesPriceRange`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `calculate` | function | `src\scale\visible_series_price_range.rs:27` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `time`

### `CalendarDate`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\time\calendar_date.rs:19` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `year` | function | `src\time\calendar_date.rs:29` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `month` | function | `src\time\calendar_date.rs:33` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `day` | function | `src\time\calendar_date.rs:37` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimeDomain`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `UtcTimestamp` | variant | `src\time\time_point.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `CalendarDate` | variant | `src\time\time_point.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `TimePoint`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `domain` | function | `src\time\time_point.rs:16` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `UtcTimestamp` | variant | `src\time\time_point.rs:11` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `CalendarDate` | variant | `src\time\time_point.rs:12` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `UtcTimestamp`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `from_unix_milliseconds` | function | `src\time\utc_timestamp.rs:17` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `from_unix_nanoseconds` | function | `src\time\utc_timestamp.rs:24` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `as_unix_nanoseconds` | function | `src\time\utc_timestamp.rs:31` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `as_unix_milliseconds` | function | `src\time\utc_timestamp.rs:36` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `format_in_time_zone` | function | `src\time\utc_timestamp.rs:42` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `values`

### `ChartValue`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|

### `FiniteValue`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\values\finite_value.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\values\finite_value.rs:18` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `Ohlc`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\values\ohlc.rs:15` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `open` | function | `src\values\ohlc.rs:35` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `high` | function | `src\values\ohlc.rs:38` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `low` | function | `src\values\ohlc.rs:41` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `close` | function | `src\values\ohlc.rs:44` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

### `PriceValue`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|

### `ScalarValue`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|

### `VolumeValue`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\values\volume_value.rs:10` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |
| `get` | function | `src\values\volume_value.rs:20` | no | Partial — Rust family primitive; exact upstream API semantics, chart ownership and lifecycle remain separately gated. |

## `indicators`

### `ExponentialMovingAverage`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\indicators\ema.rs:12` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `period` | function | `src\indicators\ema.rs:20` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `calculate` | function | `src\indicators\ema.rs:28` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `IndicatorError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidPeriod` | variant | `src\indicators\error.rs:9` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `InvalidMacdPeriods` | variant | `src\indicators\error.rs:12` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NonFiniteCalculation` | variant | `src\indicators\error.rs:15` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Data` | variant | `src\indicators\error.rs:18` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `MovingAverageConvergenceDivergence`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\indicators\macd.rs:37` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `fast_period` | function | `src\indicators\macd.rs:56` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `slow_period` | function | `src\indicators\macd.rs:60` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `signal_period` | function | `src\indicators\macd.rs:64` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `calculate` | function | `src\indicators\macd.rs:73` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `MovingAverageConvergenceDivergenceOutput`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `macd_line` | function | `src\indicators\macd.rs:22` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `signal_line` | function | `src\indicators\macd.rs:26` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `histogram` | function | `src\indicators\macd.rs:30` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `RelativeStrengthIndex`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\indicators\rsi.rs:19` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `period` | function | `src\indicators\rsi.rs:27` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `calculate` | function | `src\indicators\rsi.rs:37` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `RelativeStrengthIndexError`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `InvalidPeriod` | variant | `src\indicators\rsi.rs:147` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `NonFiniteCalculation` | variant | `src\indicators\rsi.rs:150` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `Data` | variant | `src\indicators\rsi.rs:153` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

### `SimpleMovingAverage`

| Public associated item | Kind | Source declaration | Deprecated | Direct Lightweight Charts disposition |
|---|---|---|---|
| `new` | function | `src\indicators\sma.rs:13` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `period` | function | `src\indicators\sma.rs:21` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |
| `calculate` | function | `src\indicators\sma.rs:29` | no | N/A — Candela-native extension; not a direct Lightweight Charts v5.3.0 API declaration. |

## Snapshot summary

- Public inherent associated items, exported-trait members, enum variants and public fields: **984**.
- Function items: **607**.
- Enum variants: **371**.
- Public fields: **6**.
- Deprecation metadata is recorded per declaration; no item in this snapshot was marked deprecated.

## Disposition boundary

This snapshot establishes which public Rust associated declarations are reachable. It does not yet reconcile every function signature, generic constraint, return/nullability behavior, callback/error contract, or every associated item against the pinned upstream declaration. Those are explicit remaining Phase 0 tasks; do not infer parity from a matching name.
