# Phase 0 — source and attribution audit (working record)

This record captures repository facts verified against the `candela-chart` checkout and the pinned upstream tag. It is deliberately an audit log, not a claim that Phase 0 acceptance is complete.

## Repository baseline

- Audited branch: `docs/104-v5.3-behavior-conformance`.
- Audited head at inspection: `612f69982fb03d06d3eeef7c4e48e8fbec07dbeb`.
- Upstream reference: `tradingview/lightweight-charts@v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- Package: `candela-chart` 0.1.0, library target `candela_chart`, Rust edition 2024, declared MSRV 1.85.
- The project is a single Cargo package, not a multi-crate workspace.
- Cargo metadata reports `license = null`, `license_file = null`, no repository/homepage/documentation URL, and no feature flags.
- Runtime dependencies: `euclid = 0.22.14`, `jiff = 1.1.0`, `thiserror = 2.0`. Dev dependencies: `divan = 0.1.21`, `proptest = 1.9.0`.
- No source-controlled root `LICENSE`, `NOTICE`, or `COPYING` file was found. Generated files under `target/doc` are build artifacts and are not project license files.

## Root public module surface

`src/lib.rs` declares these 11 public root modules:

| Root module | Public surface entrypoint | Main source responsibility |
|---|---|---|
| `annotations` | `src/annotations/mod.rs` | Price-line model, collection, resolution |
| `data` | `src/data/mod.rs` | Observations, series buffers, shared time domain, index map |
| `drawing` | `src/drawing/mod.rs` | Drawing model, registry, geometry, editing and state |
| `formatting` | `src/formatting/mod.rs` | Locale and numeric/price/volume/time formatting |
| `indicators` | `src/indicators/mod.rs` | SMA, EMA, RSI, MACD calculations |
| `interaction` | `src/interaction/mod.rs` | Crosshair resolution/snap/magnet/state and price-line input |
| `layout` | `src/layout/mod.rs` | Chart and pane geometry/specification |
| `render` | `src/render/mod.rs` | Renderer-neutral scene primitives and series/axis scene builders |
| `scale` | `src/scale/mod.rs` | Horizontal/price scales, viewport, ranges, ticks and input routers |
| `time` | `src/time/mod.rs` | Calendar dates, time points and UTC timestamps |
| `values` | `src/values/mod.rs` | Chart, finite, OHLC, price, scalar and volume values |

The root modules are public; implementation files beneath them are generally private modules with explicit `pub use` re-exports. Consequently, the API audit must enumerate reachable public items through those re-exports and public declarations, not treat every `pub` token in a private implementation module as an externally reachable item.

## Reproducible Rust public-surface snapshot

The audited head was also rendered to rustdoc JSON using the pinned project toolchain:

```powershell
$env:RUSTC_BOOTSTRAP = '1'
cargo +1.100.1 rustdoc --lib -- -Z unstable-options --output-format json
```

The generated artifact is `target/doc/candela_chart.json` (~4.53 MB at inspection); it is a build artifact and is not committed. Its crate root resolves to exactly the same 11 public modules declared by `src/lib.rs`. The module entrypoints contain the following explicit `pub use` statement counts:

| Public module | Re-export statements | Entrypoint |
|---|---:|---|
| `annotations` | 2 | `src/annotations/mod.rs` |
| `data` | 5 | `src/data/mod.rs` |
| `drawing` | 7 | `src/drawing/mod.rs` |
| `formatting` | 7 | `src/formatting/mod.rs` |
| `indicators` | 5 | `src/indicators/mod.rs` |
| `interaction` | 6 | `src/interaction/mod.rs` |
| `layout` | 3 | `src/layout/mod.rs` |
| `render` | 14 | `src/render/mod.rs` |
| `scale` | 39 | `src/scale/mod.rs` |
| `time` | 3 | `src/time/mod.rs` |
| `values` | 6 | `src/values/mod.rs` |
| **Total** | **97** | |

These are statement counts, not symbol counts: grouped `pub use` declarations may export multiple names, and aliases must be resolved to their target declarations. They provide a reproducible module-level index, not a substitute for the required symbol-by-symbol disposition. The generated rustdoc JSON is the authoritative input because it resolves public paths and re-export targets without treating private implementation declarations as public API. A symbol-level inventory generated from that snapshot is committed at [rust-public-api-inventory.md](rust-public-api-inventory.md): it records all 211 root-reachable re-exported names, target declaration kind, source file/line, deprecation metadata, and a per-module parity-scope disposition. This is the root export disposition baseline. The companion [rust-public-associated-api-inventory.md](rust-public-associated-api-inventory.md) now enumerates **984** reachable associated declarations: 607 public function items (inherent and exported-trait members), 371 enum variants, and 6 public fields. Standard-library trait implementation members are excluded. This is a declaration index; signature-level upstream reconciliation remains open.

### Manifest facts rechecked at audited head

`cargo +1.100.1 metadata --no-deps --format-version 1` confirms `publish = []`, `license = null`, `license_file = null`, no feature flags, and no repository/homepage/documentation URL. `Cargo.toml` declares edition 2024 and MSRV 1.85; the lockfile resolves `euclid 0.22.14`, `jiff 1.1.0`, `thiserror 2.0.21`, `divan 0.1.21`, and `proptest 1.9.0`. The README's License section states that no project license has been selected and all rights are reserved. These facts are consistent; none authorizes reuse of project source or adoption of upstream licensing terms.

### Matrix status reconciliation — first conservative pass

The following matrix rows were downgraded from `Implemented` to `Partial` because their own gap column identified missing chart-level ownership, option integration, event composition, or lifecycle behavior. The underlying Rust primitives remain useful and their tests remain valid; the downgrade prevents primitive-level implementation from being mistaken for full Lightweight Charts behavior parity:

- Shared time domain/index maps and public logical/time/pixel conversion.
- Viewport spacing/offset/edge/update policies where chart-level option integration is absent.
- Price transforms, scale geometry, per-series ranges and autoscale coordination where chart/pane ownership or full source integration is absent.
- Scale margins/edge labels and pane geometry/stretch where stateful chart composition is absent.
- Crosshair modes, data resolution, index snapping and scene building where unified chart event/render integration is absent.

This is a conservative status correction, not completion of the full evidence reconciliation. The next pass must attach exact Rust test names and review the assertions for each retained `Implemented` status, including performance claims.

The two performance rows that remain `Implemented` are deliberately narrow primitive-level claims, not end-to-end chart parity:

| Matrix row | Source evidence | Concrete test evidence | Boundary of the claim |
|---|---|---|---|
| Binary-search visible slices | `src/data/series_index_map.rs`: `lower_bound`/`upper_bound` use `slice::partition_point`; `observation_range` composes those bounds. | `tests/series_index_map.rs`: `maps_sparse_series_in_both_directions`, `maps_each_series_independently_over_the_same_domain`, and `rebuilding_after_historical_insertion_updates_shifted_indices`. | The index lookup/slicing primitive is implemented. Chart-owned transactional data updates and end-to-end multi-series benchmarks remain open. |
| Allocation-aware scene composition | `src/render/scene.rs`: `RenderScene::append_scene` moves validated commands using `Vec::append`, without cloning commands. | Inline `append_scene_moves_validated_commands_in_order` in `src/render/scene.rs`; `tests/render_scene_composition.rs`: `distinct_series_builders_append_to_one_scene_and_keep_their_layers`, `sorting_composed_series_is_stable_within_each_layer`. | Scene append/move and ordering are implemented. Chart-wide scene caching and invalidation remain open. |

All other `Implemented` rows in the parity matrix were rechecked against their own gap descriptions in this pass. Primitive-only rows whose stated gap was chart ownership, runtime integration, or lifecycle were changed to `Partial`; the two rows above remain `Implemented` only for their explicitly bounded operations. This does not imply complete upstream API parity.
## Test topology observed

The checkout contains 37 integration-test source files under `tests/`, plus inline `#[cfg(test)]` modules across implementation files. Integration-test filenames include:

- Data/time: `series_buffer.rs`, `series_index_map.rs`, `shared_time_domain.rs`, `horizontal_data_domain_updates.rs`, `time_scale.rs`, `visible_logical_range.rs`.
- Horizontal viewport: `horizontal_scale.rs`, `horizontal_viewport.rs`, `horizontal_edge_constraints.rs`, `horizontal_pixel_right_offset.rs`, `right_bar_stays_on_scroll.rs`.
- Price scale: `price_scale.rs`, `price_transform.rs`, `price_transform_properties.rs`, `price_range_aggregation.rs`, `price_scale_auto_range.rs`, `price_scale_auto_range_coordinator.rs`, `price_scale_auto_range_state.rs`, `price_scale_state.rs`, `price_scale_interaction.rs`, `price_scale_input_router.rs`, `price_scale_input_lifecycle.rs`, `price_scale_wheel_zoom.rs`, `price_tick_mark.rs`, `price_tick_span.rs`, `logarithmic_price_tick_mark.rs`, `price_edge_tick_marks.rs`, `visible_series_price_range.rs`.
- Rendering/layout/interaction: `baseline_scene.rs`, `crosshair_data.rs`, `render_scene_composition.rs`, `price_axis_label_layout.rs`, `time_axis_label_layout.rs`.
- Extensions/formatting: `custom_series_extension.rs`, `formatting_extensions.rs`, `locale_formatting.rs`, `price_formatting.rs`.

These filenames are candidate evidence locations only. A test file name is not proof that every behavior or public API contract in its domain is covered. Each conformance scenario still needs a named test and an assertion-level review.

## Pinned upstream licensing and attribution facts

Files were fetched from the exact `v5.3.0` tag, not `master`:

- Upstream `LICENSE`: Apache License 2.0; file blob `174e92640b47a53b080f369188c83cced8cde52e`.
- Upstream `NOTICE`: contains `TradingView Lightweight Charts™` and `Copyright (с) 2025 TradingView, Inc. https://www.tradingview.com/`; file blob `37971d0b7b5ec7110b759e73301c8fede45db174`.

Relevant Apache-2.0 redistribution conditions include providing a copy of the license, retaining applicable copyright/patent/trademark/attribution notices, marking modified files when modifying covered source, and reproducing applicable NOTICE attributions in an allowed location when redistributing a derivative work. The license does not grant general trademark rights.

The v5.3 documentation states that the library's attribution requirements include the NOTICE attribution and a TradingView link on a public page of the website or mobile application; its attribution-logo option can satisfy the link requirement when using the library. This is a requirement of the upstream library distribution. It must not be silently treated as a legal conclusion that a clean-room Rust reimplementation inherits that library license or its NOTICE obligations.

Current project README states that no project license has been selected and that no permission to reuse this project's code is granted by public visibility. Cargo metadata independently confirms the missing package license field. Do not add an Apache license or TradingView NOTICE to this project merely because it is the behavioral reference. If upstream source, tests, assets, or other licensed material is ever incorporated, stop and perform a specific provenance and license review before distribution. This engineering note is not legal advice.

## Pinned upstream package, build and root-export audit

The package/build surface was rechecked from the exact `v5.3.0` tag. Blob identifiers are recorded so this audit is reproducible without copying upstream source:

| Upstream file | Blob SHA | Verified facts |
|---|---|---|
| `package.json` | `ae148f738987abf28ebd19682d991efb12d5692e` | Package `lightweight-charts` 5.3.0; repository manifest marks it private; Apache-2.0; Node engine `>=22.3`; runtime dependency `fancy-canvas 2.1.0`; ESM package; `main`/`module` point to production `.mjs`; types point to `dist/typings.d.ts`; `files` publishes `dist/**`. |
| `src/index.ts` | `ca209be835cfa0b866feee7d268c2420b77d923c` | Authoritative source root entrypoint; public constructors, enums/constants, built-in series definitions, custom-series types, plugin factories and `version()`. |
| `rollup.config.js` | `e7f535bf1c8b4fd2096824164ff1dd5f669ba803` | ESM development/production bundles, standalone ESM and standalone IIFE; non-standalone bundles externalize `fancy-canvas`; output retains an Apache license banner. |
| `tsconfig.prod.json` | `78de395468d30a9ca8415bc76e3c093fcbe21bf9` | Production TypeScript compilation, `stripInternal`, enum stripping and property-renaming transforms. |
| `dts-config.json` | `4a39c8aa45a19de5a86f08485d95d95c97caa791` | Bundles `lib/prod/src/index.d.ts` into `dist/typings.d.ts`. |
| `scripts/clean-package-json.js` | `ba5da25766b51ab611ff78e6a21129538656db61` | Release preparation removes `private`, `engines`, devDependencies, scripts and packageManager from the package manifest. |

### Explicit root entrypoint export families

`src/index.ts` exposes the following public groups (the source root is not equivalent to all internal declarations):

- **Chart constructors and horizontal behavior:** `createChart`, `createChartEx`, `defaultHorzScaleBehavior`, `createYieldCurveChart`, `createOptionsChart`.
- **Built-in series definitions:** `LineSeries`, `BaselineSeries`, `AreaSeries`, `BarSeries`, `CandlestickSeries`, `HistogramSeries`.
- **Core enums/constants/helpers:** `LineStyle`, `LineType`, `TrackingModeExitMode`, `CrosshairMode`, `MismatchDirection`, `PriceScaleMode`, `PriceLineSource`, `LastPriceAnimationMode`, `ColorType`, `isBusinessDay`, `isUTCTimestamp`, `TickMarkType`, `customSeriesDefaultOptions`.
- **Custom series types:** `ICustomSeriesPaneView`, `ICustomSeriesPaneRenderer`, `CustomBarItemData`, `CustomData`, `CustomSeriesHitTestResult`.
- **Plugin factories:** `createTextWatermark`, `createImageWatermark`, `createSeriesMarkers`, `createUpDownMarkers`.
- **Version:** `version()`.

The package `exports` map exposes the package manifest and one root entry (`.`) with development/production/default conditions. There are no separately declared public package subpaths in this manifest. The generated declaration bundle is the package's published type surface; internal source modules not reachable from `src/index.ts` must not be counted as root exports without evidence from the generated declarations.

### API families selected for signature reconciliation

The following source declarations were verified at the pinned tag and are the primary API roots for subsequent signature/behavior comparison:

- `src/api/ichart-api.ts` — chart base API, event payloads, chart lifecycle and chart options.
- `src/api/iseries-api.ts` — series data/readback, update/pop, options, price lines, markers and data-change events.
- `src/api/itime-scale-api.ts` — visible ranges, coordinate conversion, scrolling, zoom and range subscriptions.
- `src/api/iprice-scale-api.ts` — scale options, visible range, autoscale and width.
- `src/api/ipane-api.ts` — pane height/order/series, primitive lifecycle, price-scale lookup and empty-pane policy.
- `src/api/create-chart.ts`, `src/api/create-yield-curve-chart.ts`, `src/api/create-options-chart.ts` — standard, generic horizontal behavior, yield-curve and price-horizontal chart constructors.

The pinned API interface files were also indexed for their public method surfaces:

| Upstream interface | Blob SHA | Public methods / members | Principal behavior families |
|---|---|---:|---|
| `IChartApiBase` + `IChartApi` | `355032357499d6a6248afb33de81b43feeadb7ab` | 24 base methods + chart `applyOptions` | Remove/resize, series removal, click/double-click/crosshair subscriptions, scale handles, options, screenshot, panes, external crosshair, pane size, horizontal behavior. |
| `ISeriesApi` | `7d8ab11de2f21da8bc38e3c8277e89c8d2f1a2f3` | 25 methods | Format/coordinate conversion, logical-range bars, options, setData/update/historical update/pop, readback, data-change events, price lines, primitives, pane/order ownership. |
| `ITimeScaleApi` | `5d15d8e42298214fcfb44698baf292af5c961035` | 24 methods | Scroll/real-time, visible time/logical ranges, fit/reset, conversions, dimensions, range/size subscriptions, options. |
| `IPriceScaleApi` | `921fb9298ad7445a1f20a5df9b3a57f66b28ddcd` | 6 methods | Options, width, visible range, autoscale. |
| `IPaneApi` | `0bcd193d1013261304848b0da26f6cee51e2ee7f` | 13 methods | Height/order, series enumeration, DOM element, primitive attach/detach, scale lookup, preserve-empty and stretch factor. |
| `IPriceLine` | `5521d2b4da541dcedbe29ac63ab535f05ddb0719` | 2 methods | Apply/read price-line options. |
| `ISeriesPrimitiveBase` | `8e6914acd20a820474da41ae65bf7796be8be88c` | 10 optional hooks | View invalidation, pane/axis views, autoscale contribution, attached/detached lifecycle, hit testing. |
| `IPanePrimitiveBase` | `f6c6e72c78b751f22d9f3667494b77ea168bcfc5` | 5 optional hooks | View invalidation, pane views, attached/detached lifecycle, hit testing. |

The counts above are source interface member counts, not counts of all inherited generic members or generated declaration aliases. `IChartApi` adds one chart-specific `applyOptions` method to `IChartApiBase`. Primitive interfaces also depend on renderer/view contracts in the same source files; those contracts include axis labels, pane renderers, z-order and hit-test metadata. The Rust matrix currently marks chart ownership/lifecycle as Missing, while series, time/price scales, panes, price lines and primitive behavior are Partial where only lower-level reusable primitives exist.
This package/build audit is complete at the manifest and root-entrypoint level. Exhaustive `dist/typings.d.ts` symbol reconciliation, all overloads/generic constraints/callback nullability, and behavior-to-Rust test mapping remain open; do not treat the listed source API families as a completed signature audit.
## Conformance scenario coverage expansion

The behavior catalog now contains **184 unique stable scenario IDs** across 11 domains. The first 88 scenarios were retained and 96 additional scenarios were added by reconciling the public interface methods and extension hooks above. Each row now carries either an existing Rust source/test target or an explicit proposed test path for behavior that is not implemented yet. Proposed paths are not passing tests; they make the future conformance obligation concrete.

| Domain | IDs | Scenarios | Coverage focus |
|---|---|---:|---|
| Chart lifecycle | `CH-001..018` | 18 | Instance isolation, options, remove/resize, events, scale handles, panes, snapshots and host boundary. |
| Series/data | `SR-001..029` | 29 | Built-in data shapes, set/update/historical/pop/readback, formatting, ownership, order, visibility and primitive lifecycle. |
| Time scale | `TS-001..027` | 27 | Time/logical/pixel conversion, ranges, scroll/zoom, events, size and options. |
| Price scale | `PS-001..017` | 17 | Transforms, autoscale, ranges, options, width, manual/auto mode and scale registry. |
| Panes | `PN-001..015` | 15 | Create/remove/reorder/resize, series ownership, empty policy, primitives and stretch factors. |
| Crosshair/events | `CR-001..010` | 10 | Modes, magnet selection, per-series data, external position, hovered metadata and event payloads. |
| Input | `IN-001..009` | 9 | Drag, axis interactions, touch/pinch, wheel deltas and cancellation. |
| Extensions | `EX-001..016` | 16 | Markers, series/pane primitives, view caching, autoscale hooks, custom series and hit testing. |
| Drawing | `DR-001..009` | 9 | Anchoring, tool registry, hit testing, lock/visibility, edit cancellation and serialization. |
| Formatting/export | `FM-001..015` | 15 | Price/time/locale, label layout, visual defaults, watermarks, screenshot and attribution. |
| Performance/resources | `PF-001..019` | 19 | Large data, append/historical/pop, crosshair, invalidation, multi-pane, allocations and teardown. |

The count is derived from the actual scenario ID rows in `lightweight-charts-v5.3-conformance-catalog.md`; all 184 IDs are unique. This is a test plan, not a statement that the behaviors have already passed. Scenarios marked Missing/Partial remain implementation and conformance obligations.
## Outstanding audit work

- Reconcile every root-reachable public declaration, including signatures, generic bounds, public fields, associated items, aliases, deprecated members and visibility, against the pinned v5.3.0 package entrypoint and declarations.
- Build a scenario-to-Rust-test map using exact test names and reviewed assertions; identify uncovered normal, boundary, invalid-input and lifecycle cases.
- Revisit every matrix status against actual source and test evidence; downgrade claims that only have primitive/module existence as support.
- Verify the full upstream package metadata/build exports and documentation examples against the pinned tag.
- Decide the project's own licensing policy separately from upstream attribution. No legal conclusion is made here.
- Keep Phase 0 and parent #101 open until all acceptance criteria are evidenced.
