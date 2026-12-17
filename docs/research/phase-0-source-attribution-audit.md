# Phase 0 — source and attribution audit (working record)

This record captures repository facts verified against the `candela-chart` checkout and the pinned upstream tag. It is deliberately an audit log, not a claim that Phase 0 acceptance is complete.

## Repository baseline

- Audited branch: `docs/104-v5.3-behavior-conformance`.
- Audited head at inspection: `0febfceec20cf181be35a1381c8de74de9fa0dbd`.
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

## Outstanding audit work

- Reconcile every root-reachable public declaration, including signatures, generic bounds, public fields, associated items, aliases, deprecated members and visibility, against the pinned v5.3.0 package entrypoint and declarations.
- Build a scenario-to-Rust-test map using exact test names and reviewed assertions; identify uncovered normal, boundary, invalid-input and lifecycle cases.
- Revisit every matrix status against actual source and test evidence; downgrade claims that only have primitive/module existence as support.
- Verify the full upstream package metadata/build exports and documentation examples against the pinned tag.
- Decide the project's own licensing policy separately from upstream attribution. No legal conclusion is made here.
- Keep Phase 0 and parent #101 open until all acceptance criteria are evidenced.
