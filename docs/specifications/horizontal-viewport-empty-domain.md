# Horizontal viewport empty-domain semantics

## Scope and ownership

This specification defines the renderer-neutral horizontal viewport contract when the shared logical time domain contains no points. It covers the distinction between absent data and invalid plot geometry, and the transition between empty and populated domains.

SharedTimeDomain owns whether time coordinates exist. Its last_index() returns None for an empty domain. HorizontalViewport owns plot geometry and navigation policy. The viewport must not manufacture a logical index to stand in for absent data.

The contract is independent of GPUI, pointer-event lifecycle, rendering, animation controllers, and kinetic scrolling.

## Three distinct conditions

These conditions must not be conflated:

| Condition | Meaning | Contract |
|---|---|---|
| Empty data domain | The shared time domain contains no points; last_index() is None. | Valid application state. A viewport may retain valid plot geometry and user settings, but has no logical anchor or data-derived visible range. |
| Unset base index | No latest LogicalIndex is available for the current domain. | The explicit representation of an empty data domain. Index zero is a valid populated-domain index and must never be used as an empty sentinel. |
| Zero-width plot | Plot geometry has no horizontal extent. | Invalid viewport geometry, not an empty data domain. Construction or resize must continue to reject non-finite or non-positive width with the existing scale error. |

A one-point domain is populated: its base index is LogicalIndex::new(0). It is not empty, even though fit-content must continue to expand a single point to at least two visible bar slots.

## State model

The viewport should remain available while the domain is empty so the chart can retain its layout and navigation preferences. Its data anchor is optional:

- A populated viewport has a concrete base index and a valid HorizontalScaleTransform.
- An empty viewport has no base index and no usable logical/pixel transform.
- Plot width, bar spacing, right-offset mode/value, spacing constraints, fixed-edge policies, follow-new-bar policy, whitespace-replacement policy, and right-bar-stays-on-scroll preference remain viewport configuration/state and are retained while data is empty.
- No stale transform based on the previous domain may be exposed as though it were current. No synthetic base index (including zero) may be returned.

This implies an optional data-anchor contract at the viewport boundary. HorizontalScaleTransform remains a populated-domain affine transform; it should not acquire empty-domain sentinel behavior merely to keep viewport configuration alive.

## Observable behavior while empty

The following behavior is normative for the future implementation. It defines semantics, not the exact Rust method signatures; API changes must remain narrow and preserve transactional updates.

| Operation | Empty-domain behavior |
|---|---|
| Query base index | Return None. |
| Query visible logical range | Return None; do not derive a range from a stale base index. |
| Query the active horizontal transform | Return None; coordinate conversion is unavailable without a logical anchor. |
| Query geometry and policy (plot width, bar spacing, right offset/mode, spacing/edge constraints, and follow/zoom options) | Return the retained geometry and configuration values. These values remain meaningful without data. |
| Convert logical index to screen coordinate, or screen coordinate to logical coordinate | Return an explicit unavailable result (None or a dedicated empty-domain error); never return a fabricated coordinate. |
| Replace visible logical range | Reject as unavailable while empty and leave all state unchanged. |
| Fit content | No-op and report that no range was produced. Do not reset spacing or offset preferences. |
| Pan or anchored zoom | No-op while empty. There is no data interval to navigate; preserve current spacing and offset preferences. Invalid numeric arguments must still be validated consistently rather than silently accepted. |
| Resize to a positive width | Succeed for a valid positive width when spacing constraints remain satisfiable. Preserve the configured right-offset mode/value and all interaction policies; no data-bound correction is possible until a base index exists. |
| Resize to zero or negative width | Reject as invalid geometry. Empty data does not make zero-width geometry valid. |
| Change bar spacing or right-offset configuration | Update the retained viewport preference subject to finite-value and spacing constraints. Defer any correction that requires a data-derived base index until the domain is populated. |
| Change follow-new-bar, whitespace-replacement, or right-bar-stays-on-scroll policy | Update and return the retained policy value; no data-dependent correction occurs while empty. |
| Change fixed-edge constraints | Retain the requested policy. Data-dependent edge correction is deferred until a base index is available. |
| Capture a transition snapshot | Return None. A scroll/scale transition cannot start without a populated domain. |
| Update with an active transition snapshot | A reset to empty does not compensate the snapshot. The caller must cancel the gesture and discard the caller-owned snapshot; append compensation is only defined for populated-to-populated updates. |

The public API may choose Option results or a dedicated EmptyDataDomain error where appropriate, but it must not overload numeric zero, NaN, or a fabricated logical index to represent unavailable data.

## Domain transitions

### Populated to empty

A full reset whose replacement domain has no points clears the viewport's base index and invalidates its active transform. It preserves plot geometry and the viewport preferences listed above. The transition is transactional: validation failure must not partially clear or mutate the viewport.

No append compensation, left-edge compensation, or follow-new-bar behavior is applied to an empty reset.

The transition snapshot is caller-owned. The caller must end/cancel any active scroll or scale gesture and discard its HorizontalViewportTransitionSnapshot when clearing the domain. The viewport does not own pointer lifecycle and must not silently manage a frontend gesture.

### Empty to populated

A full reset with a non-empty replacement domain installs the supplied latest logical index. It retains viewport geometry and policies, then applies spacing and scroll-bound corrections exactly once against the new domain. The resulting viewport must satisfy the same visible-range and spacing invariants as an ordinary populated viewport.

The operation is transactional. If the new base index cannot be represented precisely or the corrected geometry is invalid, the viewport remains empty with its previous geometry and preferences unchanged.

No transition snapshot is restored across the empty interval. A new interaction must capture a fresh snapshot after the domain is populated.

### Populated to populated

Existing semantics remain unchanged:

- PointsAddedToRight and LeftEdgeShifted require a current base index and an advancing new base index.
- Reset may replace the base index in either direction.
- Append follow/compensation rules and active transition snapshot compensation continue to apply only to valid populated-domain appends.
- Historical insertion and reset do not receive append compensation.

### Empty to empty

Resetting an already empty domain is idempotent. It preserves geometry and preferences and leaves the transform unavailable.

## Transactional and numeric guarantees

- Empty/populated transitions commit the domain anchor and any derived transform as one candidate state.
- Failed transitions leave the previous viewport state unchanged.
- Geometry validation remains independent of data availability. Plot width and bar spacing must remain finite and positive; spacing constraints must remain internally consistent.
- A base index must satisfy the existing precise logical-coordinate range before a transform is published.
- Empty-domain queries must not force allocation or synthesize a data point.
- Existing populated-domain behavior and public numeric conventions must remain unchanged except for API result types required to represent absence explicitly.

## Upstream v5.3.0 behavior and intentional Rust contract

The pinned reference is Lightweight Charts v5.3.0, commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.

Observed upstream behavior:

- TimeScale.isEmpty() is true when width is zero, the points array is empty, or the base index is unset (src/model/time-scale.ts, isEmpty).
- visibleStrictRange() delegates to the visible-range cache; _updateVisibleRange() stores an invalid range when isEmpty() is true.
- indexToCoordinate() returns coordinate zero when the scale is empty. This is an upstream sentinel, not a suitable Rust result because zero is also a valid plot coordinate.
- setBaseIndex() accepts null, making the unset state explicit.
- fitContent() returns without changing the range when either the first or last index is unavailable.
- ChartModel.zoomTime() returns without zooming when the time scale is empty; startScroll() and startScale() also decline to start a gesture while empty.
- setWidth() treats width as geometry and runs spacing/offset correction independently of data availability.

Candela intentionally separates empty data from zero-width geometry. HorizontalScaleTransform::new already rejects non-positive plot width, and that invariant remains. Unlike upstream indexToCoordinate()'s zero sentinel, Candela exposes unavailable transforms/conversions explicitly. Candela also retains viewport preferences across an empty domain instead of treating the empty state as a fabricated index-zero transform.

## References

- Upstream time-scale.ts: [isEmpty](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L452-L456), [visibleStrictRange](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L461-L465), [setWidth](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L509-L551), [indexToCoordinate](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L553-L561), [setBaseIndex](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L743-L749), [startScale](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L774-L785), [startScroll](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L816-L827), [fitContent](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L928-L940), and [_updateVisibleRange](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L1057-L1076).
- Upstream chart-model.ts: [zoomTime](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/chart-model.ts#L830-L840) and [updateTimeScale](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/chart-model.ts#L954-L990).
- [Candela SharedTimeDomain](../../src/data/shared_time_domain.rs): last_index() and is_empty() define the empty shared-domain source of truth.
- [Horizontal viewport state specification](horizontal-viewport-state.md).
- [Horizontal viewport data updates specification](horizontal-viewport-data-updates.md).
- [Horizontal viewport scroll bounds specification](horizontal-viewport-scroll-bounds.md).
- [Horizontal viewport constraints specification](horizontal-viewport-constraints.md).
