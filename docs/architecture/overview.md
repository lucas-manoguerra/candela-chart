# Architecture overview

## Goals

candela-chart is an independent, native Rust financial charting library. It must not depend on the Candela desktop application or on a JavaScript/TypeScript charting runtime.

The long-term functional reference is the public behavior and documented capabilities of TradingView Lightweight Charts. This is a compatibility and product-research target, not permission to copy its implementation, branding, or proprietary assets. Verify upstream licensing and attribution obligations before adapting any material.

## Functional reference

The current research baseline is TradingView Lightweight Charts v5.3.0, pinned to a release commit in docs/research/lightweight-charts-v5.3-baseline.md. It informs observable behavior and capability discovery only. It is not a code dependency, and its scope is not equivalent to the complete TradingView Supercharts product.

## Initial crate strategy

The repository starts as one Rust library crate. Internal modules will be introduced as cohesive responsibilities become concrete, such as time-series data, scales, layout, scene construction, rendering contracts, interaction, and indicators. Separate workspace crates will be considered only when independent compilation, dependency isolation, or ownership boundaries justify them.

## Dependency boundaries

- Jiff is used behind Candela-owned wrappers for absolute timestamps and Gregorian dates.
- Exact decimal financial arithmetic belongs to the desktop application's financial domain, not the chart-rendering value model.
- Euclid and Kurbo are candidates for typed layout geometry and curve/path construction once those modules are designed.
- nalgebra and faer remain workload-driven options for numerical algorithms; neither is required for basic chart coordinate transforms.
- See docs/development/dependencies.md and the corresponding ADRs for selection criteria and status.

## Architectural constraints

- Keep domain and chart-model logic independent of GPUI and other desktop UI frameworks.
- Keep rendering contracts separate from concrete backend adapters.
- Keep time, price, coordinate, and viewport transformations explicit and testable.
- Make invalid states difficult to represent; return typed errors for invalid inputs, derived with `thiserror`.
- Keep application error context (`anyhow`) and diagnostics subscriber configuration (`tracing-subscriber`) at executable boundaries.
- Avoid unsafe and unnecessary allocations until profiling demonstrates a need.
- Keep financial chart values separate from exact monetary, account, and order-domain arithmetic.
- Preserve explicit time-domain semantics; never infer exchange timezone or session boundaries from a date-only value.

## Layout and geometry

Chart pane allocation is renderer-neutral and implemented in `layout::ChartLayout`. Euclid 0.22.14 is isolated behind Candela-owned layout values; public geometry is expressed in chart-local logical pixels. Pane weights, minimum heights, the shared bottom time axis, and per-pane right price axes are resolved by the chart core. Backend coordinate conversion remains a renderer responsibility.

## Current status

The crate exposes Jiff-backed UTC timestamps with nanosecond precision behind a Candela-owned wrapper, validated Gregorian date-only coordinates, finite chart values, OHLC and whitespace observations, an ordered series buffer, a sorted shared time domain, immutable bidirectional per-series index maps, renderer-neutral exact crosshair data resolution, continuous horizontal coordinate transforms, fractional visible logical ranges, and a stateful horizontal viewport with visible-range replacement, bounded pan, screen-anchored zoom, resize behavior, fit-content, configurable bar-spacing limits, data-derived scroll bounds with configurable fixed-edge constraints and pixel/bar right-offset modes, the right-bar-stays-on-scroll zoom policy, transactional data-domain append compensation, a borrowed TimeScale view for exact time/logical/coordinate mapping, an immutable shared PriceScale for logical-to-pixel mapping, per-series PriceTransform values for normal/logarithmic/percentage/indexed conversion, typed PriceValue/PriceRangeAccumulator primitives for visible scalar and OHLC extrema, and PriceScaleAutoRange for mode-aware shared ranges and source pixel margins. VisibleSeriesPriceRange resolves per-series visible observation slices and first/reference values through SeriesIndexMap. PriceScaleAutoRangeCoordinator now combines the TimeScale visible interval with heterogeneous visible data sources, filters hidden sources, validates index-map domain lengths, reuses its contribution buffer, and retains or initializes a compatible range when no sources contribute. Price tick-mark generation maps normal, percentage, indexed-to-100, and logarithmic logical values into plot-local coordinates with density constraints and dynamic logarithmic interval selection; a renderer-independent price formatter now applies minimum-movement rounding, inferred or explicit precision, and configurable decimal/grouping separators; renderer-independent percentage and compact volume formatters now share the numeric formatting contract and support ordered batch tick-mark formatting; numeric locale profiles for en-US, es-AR, es-ES, de-DE, and hi-IN now share decimal symbols and primary/secondary grouping across all formatters; full CLDR localization and adaptive precision selection remain future work; price-axis tick generation supports opt-in edge marks, and a renderer-independent label layout resolves vertical collisions using caller-supplied text metrics; and `PriceScaleInteraction` models snapshot-based manual vertical scrolling and scaling independently of rendering and chart-model state.


## Native drawing foundation

The `drawing` module stores annotations in domain coordinates (`TimePoint` and raw price), independently of viewport pixels and UI frameworks. A stable caller-assigned `DrawingId`, asset identity, tool kind, common stroke style, z-order, visibility, lock state, and optional group identity form the initial drawing contract. `DrawingToolRegistry` advertises only implemented tools; it must not expose catalog placeholders as functional tools.

The initial functional vertical slice is a two-anchor trend line. `DrawingRenderer` projects its anchors through the current `TimeScale` and `PriceScale` snapshots into the renderer-neutral `RenderScene`. Drawings therefore need to be reprojected after viewport or scale changes; anchors remain in chart-domain coordinates rather than viewport pixels. `DrawingInteractionController` handles two-click creation, pointer capture, transient preview, cancellation, and focus loss without depending on a UI framework or mutating the drawing store. It emits a `DrawingDraft`; the caller assigns its stable ID and commits it, leaving persistence and undo/redo adapters outside pointer handling. Selection/drag editing and additional tools remain subsequent increments.
