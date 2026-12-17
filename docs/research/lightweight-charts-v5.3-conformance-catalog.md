# Lightweight Charts v5.3.0 — behavior conformance catalog

- Reference: `tradingview/lightweight-charts@v5.3.0`
- Commit: `0bad38a070220e6315aa779bb80483fe97cf6d1b`
- Parent parity program: [#101](https://github.com/lucas-manoguerra/candela-chart/issues/101)
- Research task: [#104](https://github.com/lucas-manoguerra/candela-chart/issues/104)
- Companion: [parity matrix](lightweight-charts-v5.3-parity-matrix.md)

This catalog specifies observable behavior to reproduce. It is independently authored; it does not copy upstream implementation or tests. Scenario IDs are stable references for future Rust tests. A scenario is not passing merely because a lower-level primitive exists.

## Scenario format

Each scenario names the observable contract, normal path, boundary/invalid variants, lifecycle implications, and the current Rust evidence. The test target is a proposed location until a chart-level API exists. Missing chart/model APIs are explicitly recorded as blocked rather than represented by tests against unrelated primitives.

## A. Chart instance and lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| CH-001 | Create two chart instances | Defaults are independent; mutations in A do not affect B | No chart owner; Missing |
| CH-002 | Read chart options after creation | Full effective defaults, not merely supplied partial options | Focused option structs only; Missing |
| CH-003 | Apply nested partial options | Omitted nested fields retain prior values; supplied fields replace; validate atomically | No option tree/merge; Missing |
| CH-004 | Resize chart | Preserve valid visible-range policy; recalculate layout; zero/minimal dimensions are deterministic | `ChartLayout`; Partial |
| CH-005 | Remove chart | Detach series, panes, primitives and subscriptions; repeated removal behavior is deterministic | No lifecycle owner; Missing |
| CH-006 | Call APIs after removal | Document and test rejected/no-op behavior without panic | No lifecycle owner; Missing |
| CH-007 | Screenshot/snapshot | Snapshot state is coherent; renderer-specific pixels are delegated to host | Scene primitives only; Partial |
| CH-008 | Browser/native sizing boundary | Auto-size host integration changes chart dimensions without engine DOM dependency | Host concern; N/A with native equivalent |

## B. Series identity, data and update lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| SR-001 | Add each built-in series type | Stable identity, default options, owning pane/scale, deterministic order | Scene builders only; Partial |
| SR-002 | Remove series | Remove data from shared domain when no other series uses it; release annotations/primitives/subscriptions | Buffer/domain primitives; Missing lifecycle |
| SR-003 | setData on empty series | Sorted data, empty input, whitespace rows, duplicate timestamps, invalid values | `SeriesBuffer`; Partial |
| SR-004 | Replace existing data | Atomic replacement; stale shared timestamps removed only when no series retains them | Buffer/domain separate; Missing transaction |
| SR-005 | update at latest timestamp | Replace latest observation, no extra logical index | `SeriesBuffer::update`; Partial |
| SR-006 | update at newer timestamp | Append one point and update shared domain | Buffer/domain primitives; Partial |
| SR-007 | historical update enabled | Insert/replace historical point, preserve ordering, remap logical indices | Historical buffer support; Partial integration |
| SR-008 | historical update disabled | Reject out-of-order update with stable typed error and no partial mutation | Buffer validation; Partial |
| SR-009 | pop tail observations | Remove requested count; reject/define count beyond length; reconcile shared domain | No public pop; Missing |
| SR-010 | dataByIndex mismatch direction | Exact, nearest-left, nearest-right, none; before-first/after-last/whitespace | Index map primitives; Partial |
| SR-011 | barsInLogicalRange | Exact barsBefore/barsAfter around fractional and out-of-range bounds | Visible range/index map; Partial |
| SR-012 | data-change events | Full vs update scope; subscriber ordering; unsubscribe during dispatch; chart removal | No event bus; Missing |
| SR-013 | whitespace lifecycle | Whitespace contributes to horizontal domain but has no price value; all-series whitespace cleanup | Shared domain primitives; Partial |
| SR-014 | per-point style override | Overrides affect only specified point and reset on replacement as upstream specifies | Scene styles limited; Partial |

## C. Horizontal/time scale and viewport

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| TS-001 | timeToCoordinate / coordinateToTime | Exact point, between points, before/after data, whitespace and fractional coordinate | Horizontal transforms; Partial |
| TS-002 | logicalToCoordinate / coordinateToLogical | Fractional logical indices and inverse tolerance | Logical/scale primitives; Partial |
| TS-003 | timeToIndex | Exact, nearest-left, nearest-right, none; empty domain | Index map; Partial |
| TS-004 | getVisibleRange / getVisibleLogicalRange | Empty chart, fractional edges, right offset and partially visible bars | Visible range; Partial |
| TS-005 | setVisibleRange | Clamp/edge policy, reversed/invalid ranges, empty data and range outside data | Viewport transitions; Partial |
| TS-006 | fitContent | Empty/single/many points; bar spacing and right offset after fit | Viewport primitives; Partial |
| TS-007 | scrollToPosition / scrollToRealTime | Right-offset semantics and edge constraints | Viewport primitives; Partial |
| TS-008 | scrollTo/scrollByPixels | Positive/negative deltas, fixed edges, no-op at bounds | Viewport primitives; Partial |
| TS-009 | zoom around coordinate | Anchor remains visually stable; min/max bar spacing; invalid scale factors | Viewport zoom; Partial |
| TS-010 | resize with fixed visible range | LockVisibleTimeRangeOnResize and edge constraints interact deterministically | Layout + viewport separate; Partial |
| TS-011 | append data while scrolled | Right-edge compensation follows configured policy; user browsing history is not unexpectedly pulled to real time | Data update policy primitives; Partial |
| TS-012 | whitespace replacement | Default disallows range shift on whitespace replacement; explicit option changes behavior | Policy incomplete; Missing/Partial |
| TS-013 | custom horizontal behavior | Custom key/order/time conversion/tick formatter and option synchronization | No behavior trait; Missing |
| TS-014 | yield curve/options scale | Specialized numeric coordinate, formatting and supported series restrictions | Missing |
| TS-015 | tick generation | Weight priority, locale, DST, seconds, uniform distribution, collision and hidden labels | Tick primitives; Partial |

## D. Price scales and series autoscale

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PS-001 | Normal/log/percentage/indexed transforms | Forward/inverse, reference value, zero/negative/invalid inputs | Transform primitives; Partial API |
| PS-002 | Invert scale | Coordinate direction and labels reverse consistently | Scale primitives; Partial |
| PS-003 | Autoscale visible data | Visible range only, whitespace, hidden series, multiple series and margins | Autoscale coordinator; Partial |
| PS-004 | Custom autoscale provider | Base result, extension margins, null result and invalid ranges | No public callback; Missing |
| PS-005 | Multiple left/right/overlay scales | Independent options/ranges, stable IDs, series assignment and cleanup | No chart registry; Missing |
| PS-006 | Price/value coordinate conversion | Attached series scale, out-of-range values and mode reference | Transform primitives; Partial |
| PS-007 | Axis interaction | Drag, wheel, double click, lock and auto-scale transitions | Input primitives; Partial |
| PS-008 | Tick generation/layout | Minimum width, density, edge ticks, label collision and formatter | Tick/layout primitives; Partial |
| PS-009 | Price line lifecycle | Create/update/remove/list; axis label visibility and hit test | PriceLine collection; Partial |

## E. Panes and layout

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PN-001 | Create/remove panes | Stable IDs, minimum pane count, empty pane behavior and cleanup | `ChartLayout`/PaneSpec; Partial |
| PN-002 | Move series between panes | Data/series identity preserved; scale and autoscale ownership changes | No runtime owner; Missing |
| PN-003 | Reorder/swap panes | Series order, pane index and geometry remain coherent | Layout geometry only; Partial |
| PN-004 | Resize pane | Min heights, separator drag, total-height conservation and rounding | Layout primitives; Partial |
| PN-005 | Pane visibility/empty state | Hidden/empty pane behavior and axis allocation | Missing |
| PN-006 | Shared horizontal domain | All panes remain synchronized under scroll/zoom/data update | Separate primitives; Partial |
| PN-007 | Layout invalidation | Only dependent geometry/scenes invalidated; no stale hit regions | No unified invalidation owner; Missing |

## F. Crosshair, events and input

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| CR-001 | Crosshair modes | Normal, Magnet, Hidden, MagnetOHLC with missing/whitespace data | Crosshair primitives; Partial |
| CR-002 | Magnet selection | Nearest eligible series/point, tie-breaking and hidden-series policy | Magnet primitives; Partial |
| CR-003 | Data at cursor | Map contains data for every series at resolved horizontal coordinate | Individual resolver only; Partial |
| CR-004 | External crosshair position | Set by series/time/price; clear; invalid series/time | No chart API; Missing |
| CR-005 | Crosshair event payload | Time, logical, point, pane, seriesData, hoveredInfo and deprecated aliases | No event payload; Missing |
| CR-006 | Click/double-click events | Ordering, coordinates, source event and subscription lifecycle | No event bus; Missing |
| IN-001 | Primary plot drag | Horizontal and vertical simultaneous pan; pointer capture and cancellation | Primitive router in app; engine policy Partial |
| IN-002 | Axis drag/wheel/double click | Independent time/price gates and deterministic reset | Primitive input; Partial |
| IN-003 | Touch/pinch | One/two finger transitions, cancellation, kinetic policy and edge constraints | Missing |
| IN-004 | Wheel precise/non-precise | Platform event distinction, diagonal deltas and zoom/pan policy | App adapter; engine policy Partial |
| IN-005 | Pointer cancellation/resize/removal | No stuck capture or active gesture; idempotent cleanup | Partial input primitives |

## G. Markers, primitives, custom series and drawing

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| EX-001 | Series markers | All shapes/positions, size/text, autoscale, z-order and update lifecycle | Marker scenes; Partial |
| EX-002 | Up/down markers | Positive/negative/neutral signs, visibility duration and data-derived updates | Missing |
| EX-003 | Series primitive attach/detach | Attach params, update request, all view families, hit test and destruction | Spec only; Partial |
| EX-004 | Pane primitive lifecycle | Background/pane draw order, hit test and detach | Spec only; Missing |
| EX-005 | Custom series | Default options, whitespace, price-value builder, visible data and renderer update | Spec only; Partial |
| EX-006 | Primitive hit test | Priority, z-order, distance, cursor, object ID and deterministic tie-breaking | Drawing primitives; Partial |
| DR-001 | Drawing coordinate anchoring | Time/logical + price/pixel anchors; scale/pane ownership | Drawing subsystem exists; audit required |
| DR-002 | Drawing edit lifecycle | Select, handles, move, resize, lock, hide, delete, cancel and undo policy | Drawing subsystem exists; audit required |
| DR-003 | Drawing serialization | Versioned stable representation; invalid/missing object handling | Audit required |

## H. Formatting, visual options and export

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| FM-001 | Price/volume/percentage formatting | Precision, minMove, negative values, large values, locale separators | Formatter modules; Partial |
| FM-002 | Time/date formatting | UTC/business-day, locale, timezone/DST and custom callback | Formatter modules; Partial |
| FM-003 | Font/color/layout defaults | Exact defaults, gradients, theme changes and native font fallback | Scene styles only; Partial |
| FM-004 | Label collision | Multiple labels, minimum spacing, edge ticks and resize | Label layout primitives; Partial |
| FM-005 | Watermarks | Text lines, alignment, font fallback, alpha and image resource lifecycle | Missing |
| FM-006 | Screenshot/export | Layer selection, pixel ratio, background, crosshair and renderer host boundary | Missing API |
| FM-007 | Attribution | Required visible attribution behavior and host integration | Product/legal review required |

## I. Performance, invalidation and resource lifecycle

| ID | Contract / operation | Required assertions and variants | Current evidence / status |
|---|---|---|---|
| PF-001 | Large history ingestion | 10k/100k/1m points; bounded allocations and predictable asymptotic behavior | Buffers; benchmark suite needs chart workload |
| PF-002 | Dense visible window | Work scales with visible range where possible, not total history | Scene builders; audit required |
| PF-003 | Frequent latest updates | No avoidable full-history rebuild; benchmark append and replacement | Buffer primitives; no chart data layer |
| PF-004 | Historical corrections | Correctness and cost measured separately from append path | O(n) insertion documented |
| PF-005 | Pointer/crosshair movement | No full-series scan/allocation per event without evidence | No chart model |
| PF-006 | Multi-series/multi-pane | Scale/layout invalidation bounded to affected dependents | No invalidation graph |
| PF-007 | Repeated create/destroy | No retained handlers, stale IDs, resource leaks or unbounded caches | No chart lifecycle |
| PF-008 | Scene allocation profile | Count allocations/bytes per primitive and per frame; compare baseline | Scene builders and Divan exist |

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
