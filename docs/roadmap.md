# Development roadmap

This roadmap tracks the native Rust implementation against a pinned functional reference. It is not a parity claim. The authoritative status snapshot is the [Lightweight Charts v5.3.0 parity matrix](research/lightweight-charts-v5.3-parity-matrix.md); the detailed upstream investigation remains in the [v5.3.0 research baseline](research/lightweight-charts-v5.3-baseline.md).

## Product objective

1. Complete observable functional parity with TradingView Lightweight Charts v5.3.0 in Rust.
2. Improve architecture, memory use, render preparation and performance where profiling demonstrates a benefit.
3. Extend the engine with built-in technical indicators, a safe custom-indicator contract, and renderer-neutral drawing/analysis semantics.
4. After the engine foundation, pursue a separate TradingView Supercharts chart-analysis parity program using a separately pinned product reference.

No 100% claim is permitted until every applicable upstream API/behavior has evidence of implementation and conformance, or an intentional deviation has been explicitly accepted.

## Ownership boundary

`candela-chart` owns reusable renderer-neutral behavior: data/time domains, chart/series/pane model, scales, viewport, layout, geometry, scene descriptions, indicator calculations/contracts, drawing objects, hit testing, and toolkit-independent interaction policies.

`candela` owns GPUI event adaptation, window/workspace composition, native rendering/backend resources, provider/market-data integration, app state, persistence, and native user workflows such as indicator browser/configuration, Draw toolbar, object tree and workspace controls. The engine must not depend on GPUI, a windowing system or a concrete graphics backend.

## Evidence-backed current foundation

| Area | Existing foundation | Current limitation |
|---|---|---|
| Data/time | Validated time/value types, ordered buffers, shared time domain and per-series index map; chart-owned `ChartModel`/`ChartDataLayer` with transactional single-series and batched multi-series replacement, atomic heterogeneous batch streaming updates and atomic historical correction batches, incremental updates and tail pop | Whitespace reconciliation across replacements, viewport compensation, renderer execution/cache integration for ChartRenderInvalidation, data conflation, complete public series API/options and full chart/series lifecycle remain incomplete |
| Horizontal scale | Coordinate transforms, visible ranges, viewport, fit/spacing, scroll bounds, edge constraints, right-offset modes, append compensation and chart-event-driven historical/tail anchoring | No complete chart API, event subscriptions, kinetic/animated lifecycle or custom horizontal scale |
| Price scale | Normal/log/percentage/indexed transforms, autoscale aggregation/coordinator, ticks, formatting, axis layout and interaction primitives | No chart-owned per-pane left/right/overlay scale registry or full public API |
| Layout/scenes | Pane geometry, grid, axes, labels, markers and renderer-neutral scenes | No runtime chart/pane lifecycle, unified invalidation or concrete renderer |
| Series | Scene builders for candlestick, OHLC bar, line, area, baseline and histogram | No complete chart-owned series API/options/data lifecycle |
| Interaction | Crosshair modes, magnet selection, data resolution, price-line and price-scale routers | Data-change journal exists; no unified interaction event bus, full pointer/touch lifecycle, chart synchronization or kinetic scroll |
| Extensions/drawing | Custom-series specification, price lines, drawing model/registry/editing and hit testing | Upstream primitive/custom-series lifecycle incomplete; drawing catalog belongs to separate product extension inventory |
| Indicators | Wilder RSI, SMA, EMA and MACD calculations | No catalog/configuration, custom-indicator extension or engine pane orchestration |
| Performance | Allocation-aware scene composition, visible-range/index primitives, Divan benchmark and property-test foundation | Only narrow benchmark coverage; no chart invalidation/conflation architecture or controlled baseline suite |

See the parity matrix for row-level status, references, test evidence and missing behavior. Existing module names are not evidence of complete API parity.

## Delivery strategy

Use **large cohesive subsystem PRs**. Each should include the implementation slice, specification, deterministic/unit/integration tests, docs and relevant benchmarks. Avoid one PR per trivial method, but keep independent ownership boundaries separate. A feature is not complete when only its geometry primitive exists: lifecycle, options, updates, errors, events, and observable behavior must be covered.

Dependency-ordered milestones:

1. Chart model, data layer and series lifecycle.
2. Complete built-in series data/options/defaults/markers/visibility/order.
3. Time-scale API, subscriptions, transitions and resize behavior.
4. Price-scale registry/API, per-pane overlays and series binding.
5. Pane runtime lifecycle, movement and resizing.
6. Unified events, crosshair, pointer/touch gestures and chart synchronization.
7. Custom series, series/pane primitives and extension lifecycle.
8. Complete options, formatting, localization, visual behavior and export snapshot.
9. Invalidation, visible-range preparation, upstream data conflation (G-018), resource lifecycle and representative performance benchmarks; resolve the pinned DPR-threshold discrepancy and native precompute priority policy first.
10. Built-in/custom indicator contracts and drawing-tool semantics.
11. Separately pinned Supercharts analysis-only matrix and application workflows.

The current Phase 0 task is [#102](https://github.com/lucas-manoguerra/candela-chart/issues/102). Parent program: [#101](https://github.com/lucas-manoguerra/candela-chart/issues/101).

## Dependency policy

Prefer mature Rust crates where they provide a real domain capability, but do not accumulate dependencies speculatively. For every addition, assess license, maintenance, Rust 1.100.1 MSRV, feature/dependency footprint, allocation/runtime behavior, ownership boundary and benchmarked benefit. Current dependencies are euclid, jiff and thiserror; dev dependencies are divan and proptest. Candidate evaluations are tracked in the parity matrix. No GUI, windowing, GPU or concrete rendering dependency belongs here.

## Product extensions and exclusions

The chart engine will eventually provide built-in technical indicators, a deterministic typed custom-indicator extension API, multiple outputs/panes/scales, and renderer-neutral drawing object semantics. Candela provides the native indicator browser/configuration UI, Draw toolbar, shortcuts, object management and workspace workflows.

Explicit product exclusions: order execution/routing, brokerage trading connectivity, positions/orders management, paper trading/simulation, Replay/Bar Replay, strategy execution and backtesting. Market-data ingestion remains a separate Candela subsystem.

## Validation gate

- Rust 1.100.1 workspace tests, Clippy `-D warnings`, fmt, docs and diff check.
- Property tests for transforms, ordering, updates, range boundaries and state transitions.
- Public API integration tests for lifecycle, subscriptions and error behavior.
- Golden-image tests in the consuming renderer repository when available.
- Lifecycle/resource tests for chart, series, pane, primitive and subscription teardown.
- Benchmarks for large histories, dense visible windows, frequent updates, many series/panes, crosshair, drawing hit tests and scene composition.
- No speculative optimization: establish representative workloads and profile before adding extra caches, parallelism or arenas. Upstream v5.3 data conflation is an explicit opt-in parity feature (default disabled), implemented only after the data layer, series API, horizontal scale and custom-series contracts are stable and covered by tests/benchmarks.


## Phase 0 conformance gate

The declaration/option matrix is paired with the [published API declaration inventory](research/lightweight-charts-v5.3-public-api-inventory.md), the [154-member method signature crosswalk](research/lightweight-charts-v5.3-method-signature-crosswalk.md), the [complete 221-declaration signature index](research/lightweight-charts-v5.3-published-signature-index.md), the [578-member interface field inventory](research/lightweight-charts-v5.3-interface-member-inventory.md), the [11-enum/36-variant crosswalk](research/lightweight-charts-v5.3-enum-crosswalk.md), the [Rust public-surface inventories](research/rust-public-api-inventory.md) and the [behavior conformance catalog](research/lightweight-charts-v5.3-conformance-catalog.md). Its [scenario test-target inventory](research/lightweight-charts-v5.3-scenario-test-evidence.md) lists test names present in cited target modules; scenario-specific assertion mapping remains open. The [upstream behavior evidence audit](research/lightweight-charts-v5.3-upstream-behavior-evidence.md) records pinned public tests, type checks, docs and examples. The [Phase 0 gap register](research/lightweight-charts-v5.3-phase-0-gap-register.md) tracks remaining blockers and product decisions. Phase 0 remains open until every public declaration has an explicit disposition, upstream public tests/docs/examples have been audited, and every applicable API family has normal, boundary, invalid-input and lifecycle scenarios tied to a concrete Rust public contract and test.

Do not start broad chart-model implementation by treating low-level primitives as completed API families. The first implementation increment should establish the chart-owned identity/lifecycle and transactional multi-series data model together, because series replacement, shared time-domain reconciliation, historical updates, event scope and pane ownership all depend on a coherent owner.

### Dependency-ordered implementation increments after Phase 0

1. Chart model foundation: typed chart/series/pane IDs, chart instance lifecycle, ownership and deterministic teardown.
2. Atomic data layer: transactional multi-series replacement, append/latest replacement, historical updates, whitespace reconciliation, pop/readback, time-scale compaction, crosshair cache invalidation and change scopes.
3. Series API and options: built-in type definitions, common/type-specific options, defaults, validation, readback and series-owned price lines.
4. Horizontal-scale behavior and viewport API: time/logical/pixel conversion, custom behavior contract, visible ranges, fit/scroll/zoom and append/prepend compensation during drag, kinetic and animated transitions.
5. Pane/price-scale composition: runtime pane collection, left/right/overlay scale registry, series assignment and autoscale ownership.
6. Crosshair/events/interactions: chart-wide series data snapshots, event payloads/subscriptions, pointer/touch policies, live-data gesture compensation and cancellation.
7. Extensions: custom series, series/pane primitives, markers, hit testing and destruction.
8. Formatting/visual/export: exact defaults, format callbacks, watermarks and renderer-host snapshot boundary.
9. Indicator and drawing product extensions, then a separately pinned Supercharts analysis baseline.

Each increment should be delivered as one cohesive, substantial PR with public API, implementation, unit/property/integration tests and relevant benchmarks together. Keep renderer-specific GPUI work in candela; do not introduce dependencies or generic frameworks without measured/product evidence.
