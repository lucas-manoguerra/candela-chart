# Lightweight Charts v5.3.0 — Phase 0 gap register and product decisions

- Reference: `tradingview/lightweight-charts@v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- Rust source baseline: `245bc767374a2186151d64e9e2bb278a84e2eae4`.
- Parent: [#101](https://github.com/lucas-manoguerra/candela-chart/issues/101); Phase 0 PR: [#104](https://github.com/lucas-manoguerra/candela-chart/pull/104).
- This is a live engineering gap register. `Open` means the acceptance evidence or product decision is not complete; it does not mean the whole subsystem has no reusable Rust foundation.

## Evidence baseline

| Inventory | Verified count | Meaning |
|---|---:|---|
| Published package declarations | 221 unique | Consumer-facing v5.3.0 `dist/typings.d.ts` declarations; each has a Candela disposition and scenario crosswalk. |
| Candela root-reachable exports | 211 unique | Public Rust symbols reachable through the 11 root modules. |
| Candela associated declarations | 984 | Public functions, exported-trait members, enum variants and fields. |
| Behavior scenarios | 190 unique | Stable IDs across 11 domains; each has an existing or proposed source/test target. |
| Upstream behavior evidence | 36 pinned files | Public tests, type-checks, docs and examples across data, scales, interactions, extensions, timezone and indicators. |
| Matrix status corrections | 21 | Primitive-only claims downgraded to `Partial` during the conservative source audit. |

The inventories establish scope and traceability, not behavioral conformance. Proposed test paths are not passing tests. Remaining work is semantic comparison of the captured signatures/fields against Rust behavior, exact scenario-to-test/assertion mapping, and complete upstream public test/docs/example coverage.

## Severity and exit policy

- **P0 — foundation blocker:** must be resolved before broad chart-model implementation is declared ready or Phase 0 is accepted.
- **P1 — core parity blocker:** required before the corresponding API family can be called conformant; implementation follows the P0 ownership/data foundation.
- **P2 — product extension / measured quality:** scheduled after core API ownership and conformance harness exist.
- **P3 — separate product program:** explicitly out of the current Lightweight Charts parity scope.

## Engineering gaps

| ID | Priority | Gap and current state | Required exit evidence | Dependencies |
|---|---|---|---|---|
| G-001 | P0 | **Signature-level API reconciliation — Open.** Exact published declaration blocks for all 221 top-level symbols are now preserved in the complete signature index; 154 central method/function-property signatures across 18 interfaces also have per-method scenario and Rust-disposition crosswalks. All 578 members across the 110 published interfaces are now inventoried; 154 core members have member-specific scenario/status mapping, while 424 non-core fields/members inherit parent disposition. All 11 enums and 36 variants also have an explicit Rust mapping or missing/partial disposition. Remaining work is field-by-field semantic reconciliation of those option/data contracts and type aliases/enum variants against Rust equivalents, including deprecated aliases, callback nullability, overload behavior and error/default contracts. | A declaration crosswalk for every public symbol/member with exact signature or deliberate native adaptation; all overloads, type guards, optional/null values and errors accounted for; no unexplained declaration remains. | Published declaration inventory; pinned source; Rust root and associated inventories. |
| G-002 | P0 | **Scenario-to-test evidence — Open.** The 190 scenarios describe observable operations and edge variants. A [scenario test-target inventory](lightweight-charts-v5.3-scenario-test-evidence.md) parsed 631 unit/integration test names: 73 scenarios cite a target file/module containing tests and 117 have no executable tests in the cited target. The inventory does not map individual tests to scenario assertions; G-002 remains open. | Every applicable scenario maps to exact Rust test name(s), with reviewed assertions for normal, boundary, invalid-input and lifecycle behavior. Missing capabilities stay explicitly blocked; no proposed path is represented as a passing test. | Stable public API contracts; test harness; G-001. |
| G-003 | P0 | **Chart/series/pane model and lifecycle — Missing.** No chart-owned identity/registry composes the current independent primitives. | Typed IDs; instance isolation; create/remove; ownership; stable handles; deterministic teardown; foreign/stale handle errors; resource lifecycle tests. | Establish ownership model before dependent API wrappers. |
| G-004 | P0 | **Transactional chart data layer — Missing.** Buffers, shared time domain and index maps exist separately; there is no atomic chart-wide set/append/update/pop coordinator. | Atomic multi-series replacement; append/latest replacement; historical update; whitespace reconciliation; pop/readback; rollback on invalid input; stable logical indices; viewport compensation; precise full/update change scopes. Respect the distinct upstream roles of `setData` (initial/full replacement), `update` (latest point) and historical correction; do not rebuild the full series per live tick. | G-003; existing `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`. |
| G-005 | P0 | **Options/defaults/validation/readback — Partial.** Focused option structs exist, but not the complete chart/series/time/price/pane option graph. | Typed option schemas; exact v5.3.0 defaults; nested partial merge; cross-field validation; transactional apply; readback; tests for each public options family. | G-003; declaration reconciliation G-001. |
| G-006 | P0 | **Matrix evidence audit — Open.** The initial conservative pass corrected 21 primitive-only `Implemented` rows. Only two `Implemented` rows remain (PF-019 and PF-020), each now cites exact source and named tests; the 120 `Partial` and 56 `Missing` rows still require full source/test assertion review. | Every remaining `Implemented` row cites the exact Rust source and named test(s), with the assertion reviewed against the stated contract; otherwise downgrade to `Partial`/`Missing`. | G-002; public inventories. |
| G-007 | P1 | **Horizontal-scale API and behavior strategies — Partial/Missing.** Time viewport/conversion primitives exist; custom `IHorzScaleBehavior`, yield-curve and price-horizontal modes do not. | Full time/logical/pixel conversions, visible range subscriptions, options/readback, animation cancellation and a generic horizontal behavior contract; decide host adaptation for specialized chart modes. | G-003, G-004, G-005. |
| G-008 | P1 | **Price-scale registry and series assignment — Partial/Missing.** Price transforms/autoscale exist without a pane-scoped left/right/overlay registry and public handles. | Stable per-pane scale IDs; series assignment; manual/auto range; autoscale ownership; width/options/readback; stale-handle behavior. | G-003, G-005. |
| G-009 | P1 | **Pane runtime lifecycle — Partial/Missing.** Pane geometry exists without chart-owned add/remove/reorder/move ownership. | Pane IDs/handles; create/remove/reorder/resize; empty-pane policy; stretch factor; series transfer; pane primitive teardown. | G-003, G-008. |
| G-010 | P1 | **Events, crosshair and input policy — Partial/Missing.** Crosshair and input primitives exist without a unified chart event bus or chart-wide data snapshot. | Click/double-click/crosshair/data/scale-size subscriptions; stable handler identity; reentrant unsubscribe semantics; coherent `MouseEventParams`; touch/pinch/wheel/pan/zoom/cancel policies; teardown. | G-003, G-004, G-007, G-008. |
| G-011 | P1 | **Series/primitive/custom-series/marker lifecycle — Partial/Missing.** Scene builders, custom-series specification and marker primitives exist; chart-owned attachment, scheduling and destruction are incomplete. | Complete series options/data/defaults/visibility/order; price lines; custom renderer and primitive attach/detach; update scheduling; view caching; autoscale hooks; hit testing; marker plugin lifecycle; resource cleanup. | G-003, G-004, G-008, G-009, G-010. |
| G-012 | P1 | **Formatting, visual options and export — Partial/Missing.** Price/time formatting and label-layout primitives exist; complete localization, watermark and snapshot APIs do not. | Exact defaults and callback contracts; UTC canonical semantics and explicit timezone/DST policy; text metrics host contract; watermark resource lifecycle; snapshot flags and host pixel encoding. | G-005, G-009, native renderer contract. |
| G-013 | P2 | **Representative performance baselines — Open.** Divan and narrow primitive benchmarks exist; chart-level append, historical update, crosshair, invalidation and multi-pane baselines do not. | Reproducible workloads at representative sizes; allocations/bytes and latency distributions; before/after evidence; no speculative cache/parallelism dependency. | G-003, G-004, G-010, G-011. |
| G-014 | P2 | **Indicator catalog and custom-indicator API — Not started as chart integration.** SMA/EMA/RSI/MACD calculation types are already exported from `candela-chart::indicators`; `candela-app` currently projects RSI into a pane. Upstream docs confirm indicators are standalone examples, not a built-in chart API/package; helper examples subscribe to source data changes via a primitive and update a derived series. The registry/configuration, custom-algorithm contract and general incremental derived-series lifecycle remain incomplete. | Typed indicator definitions/configuration, multi-output alignment, pane/scale ownership, incremental updates and native browser/configuration workflow. | G-003, G-004, G-008, G-009, G-011. |
| G-015 | P2 | **Drawing object lifecycle and serialization — Partial.** Drawing model, registry, geometry and editing primitives exist; persistence and complete chart/pane ownership are open. Lightweight Charts itself exposes primitive extension points, not a built-in drawing toolbar; toolbar/tool registry belongs in the desktop application layer. | Versioned serialization; chart/pane attachment; undo/redo policy; selection/object tree; projection after scale changes; tool lifecycle and tests. | G-003, G-007, G-008, G-009, G-010. |
| G-016 | P3 | **TradingView Supercharts analysis parity — Deferred.** This is a separate product surface, not part of Lightweight Charts v5.3.0. | Pin a separate Supercharts reference and build its own matrix after the LWC baseline; exclude execution, orders, paper trading and replay. | G-001 through G-012 and native app integration. |
| G-017 | P0 | **Upstream behavior evidence coverage - Partial.** A [behavior evidence audit](lightweight-charts-v5.3-upstream-behavior-evidence.md) covers 36 pinned public test/type-check/docs/example files, but remaining relevant test/example families and scenario-to-local-assertion links are not exhaustive. | Inventory all relevant upstream public tests/docs/examples; map each distinct observable contract to scenario IDs; record boundary/invalid/lifecycle behaviors; do not copy upstream test or example implementation. | G-001, G-002. |

## Product and compatibility decisions

These decisions must be recorded explicitly. Engineering may propose a default, but must not silently turn an unresolved product choice into an accidental incompatibility.

| ID | Decision required | Recommended decision framing | Blocking scope |
|---|---|---|---|
| D-001 | Mixed time domains across series | Choose strict rejection vs explicit conversion/normalization. Current Rust shared domain rejects mixed date/timestamp domains; keep that behavior until a compatibility decision is made. | G-001, G-004, G-007 |
| D-002 | Accepted time input forms | Decide whether native API accepts only typed `CalendarDate`/`UtcTimestamp` or also exact `YYYY-MM-DD` strings and type-guard equivalents. | G-001, G-004, G-007 |
| D-003 | Calls after chart/series/pane removal | Specify typed error vs no-op vs invalid-handle contract; favor typed errors in Rust and deterministic idempotent teardown. | G-001, G-003, G-009, G-011 |
| D-004 | Event subscription mutation/reentrancy | Specify duplicate handler registration, unsubscribe of unknown handler, callback-triggered unsubscribe, dispatch snapshot and callback ordering relative to state publication. | G-001, G-010 |
| D-005 | Custom renderer failure isolation | Decide whether renderer errors are surfaced, logged/collected or disable only the failing primitive; never allow a partial scene commit or process panic. | G-001, G-011 |
| D-006 | Native host boundary | Define equivalents for DOM container, auto-size observation, pane host handles, font/text metrics, image loading and screenshot pixel encoding without importing GPUI into `candela-chart`. | G-007, G-009, G-011, G-012 |
| D-007 | Project licensing and attribution | Candela has no selected project license; upstream v5.3.0 is Apache-2.0 and its README describes TradingView attribution/NOTICE/link requirements. Obtain product/legal review before distribution; this audit makes no legal conclusion about clean-room behavioral reimplementation. | Release/distribution gate; G-012 |
| D-008 | Indicator semantics | Decide supported input domains, warmup/whitespace reset policy, output alignment, multi-output panes and incremental recalculation guarantees. | G-014 |
| D-009 | Drawing persistence and undo | Choose stable serialized schema/versioning, unknown-tool handling, undo/redo scope and whether drawings are workspace or chart scoped. | G-015 |
| D-010 | Supercharts analysis boundary | Keep the separately scoped analysis UI distinct from execution, broker/order management, paper trading, strategy/backtesting and replay. | G-016 |
| D-011 | Time-zone semantics | Preserve UTC as canonical data identity and do not silently shift timestamps. Optional IANA display-zone formatting is an explicit Candela enhancement; DST ambiguity/order normalization must happen before ingestion, and date-only business days should not be shifted by default. | G-004, G-012 |
| D-012 | Indicator architecture | Keep indicator registry/configuration and derived-series orchestration outside the chart model/renderer core. The existing isolated `candela-chart::indicators` module may remain modular or be extracted to a dedicated crate; decide explicitly before adding custom algorithm APIs. Indicators consume source data changes and emit ordinary derived series. | G-014 |
| D-013 | Drawing toolbar and tool ownership | Keep toolbar, tool registry, selection/editing state, persistence and undo policy in the desktop app/domain layer; `candela-chart` supplies coordinate conversion, primitives and hit testing only. | G-003, G-011, G-015 |
| D-014 | Live update and history strategy | Use full replacement for initial data/reconciliation, append/latest replacement for live ticks, and an explicit historical-correction operation; preserve viewport during append/animation. | G-004, G-007 |

## Dependency-ordered implementation sequence after Phase 0

1. **Chart model foundation:** typed chart/series/pane IDs, ownership, instance lifecycle and deterministic teardown (G-003).
2. **Atomic data layer:** transactional replacement, append/latest replacement, historical updates, whitespace reconciliation, pop/readback and event scopes (G-004).
3. **Options and series API:** full defaults/merge/validation/readback, built-in series types, visibility/order and series-owned price lines (G-005, G-011).
4. **Horizontal scale:** time/logical/pixel API, visible ranges/events, custom behavior and update compensation (G-007).
5. **Pane/price-scale composition:** runtime panes, left/right/overlay registry, assignments and autoscale ownership (G-008, G-009).
6. **Events and interactions:** chart-wide crosshair snapshots, event bus, pointer/touch/wheel policies and cancellation (G-010).
7. **Extensions:** custom series, primitives, markers, hit testing, scheduling and destruction (G-011).
8. **Formatting and export:** locale/defaults, watermarks and native snapshot boundary (G-012).
9. **Measured optimization:** benchmark baseline, invalidation/conflation/resource profile (G-013).
10. **Product extensions:** indicators and drawing semantics (G-014, G-015).
11. **Separate Supercharts analysis program** (G-016).

## Phase 0 acceptance gate

Phase 0 is not complete until G-001, G-002, G-006 and G-017 have concrete evidence, all P0 product decisions are resolved or explicitly accepted as deferred, and the published declaration inventory, matrix, scenario catalog and Rust test suite agree. A green CI run validates the repository checks; it does not by itself satisfy this gate. Parent issue #101 remains open until this gate and the subsequent implementation milestones are complete.
