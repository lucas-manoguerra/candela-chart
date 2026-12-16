# Empty shared time domain and horizontal viewport composition

## Scope and ownership

An empty time domain is a data state, not a special numeric viewport coordinate. Ownership is split across existing layers:

- SharedTimeDomain owns the set of time coordinates. Its last_index() returns None when there are no points; clear() removes all points.
- TimeScale composes a SharedTimeDomain with a HorizontalViewport and owns domain-aware time/index/pixel queries.
- HorizontalViewport owns geometric navigation state: plot width, spacing, right offset, constraints, and a concrete logical anchor. It does not own membership of the shared data domain.
- The consuming frontend owns pointer/gesture lifecycle and decides whether navigation input is meaningful while data is unavailable.

Do not add a second empty-domain flag or optional base-index API to HorizontalViewport unless a concrete behavior cannot be expressed through this composition. In particular, do not use logical index zero as a sentinel.

## Three distinct conditions

| Condition | Meaning | Contract |
|---|---|---|
| Empty shared time domain | SharedTimeDomain contains no points and last_index() is None. | Valid data state. TimeScale reports no data-backed mappings or visible data range. |
| No initialized viewport | The chart has no prior valid logical anchor and no HorizontalViewport has been created. | Valid initial state. The caller waits for a non-empty domain before constructing a data-anchored viewport; it must not invent a base index. |
| Zero-width plot | Plot geometry has no horizontal extent. | Invalid HorizontalViewport geometry. HorizontalScaleTransform continues to reject non-finite or non-positive width. |

A one-point domain is populated and has logical index zero. It is not empty.

## Existing runtime behavior

The empty-domain composition is already partly implemented:

1. SharedTimeDomain::last_index() returns None when empty, is_empty() reports the state, and clear() removes its points.
2. TimeScale::new accepts an empty domain. It checks the viewport base index against the domain's last index only when the domain has a last index.
3. TimeScale::is_empty reports whether the shared domain has no points.
4. TimeScale's data-dependent index/time/coordinate conversions and visible logical/time range queries return None while the domain is empty.
5. HorizontalViewport remains a geometric state with its last valid base index. Its transform and visible_range are not data-backed while the shared domain is empty. Callers must use TimeScale for domain-aware conversions and visible ranges.
6. HorizontalDataDomainChange::Reset currently requires a concrete new base index. This is intentional: callers must not send a fabricated index when clearing the shared domain.

This distinction prevents an unnecessary breaking change to HorizontalViewport while preserving an explicit empty result at the data-mapping boundary.

## Empty-state operation contract

| Layer / operation | Behavior while SharedTimeDomain is empty |
|---|---|
| SharedTimeDomain::last_index / is_empty | Return None / true. |
| TimeScale::is_empty | Return true. |
| TimeScale index/time/coordinate conversions | Return None for data-dependent results. No coordinate-zero sentinel is exposed. |
| TimeScale visible_logical_range / visible_time_range | Return None. |
| HorizontalViewport::base_index / transform | Continue to expose the last valid geometric anchor/transform if the caller retains the viewport. These values must not be interpreted as the current domain's last index or used for data lookup. |
| HorizontalViewport::visible_range | Continue to describe the geometric logical interval derived from its retained anchor. It is not a visible data range; use TimeScale::visible_logical_range for that. |
| HorizontalViewport pan / zoom / set_visible_range | Remain geometry operations and do not inspect SharedTimeDomain. The frontend must suppress user navigation gestures while TimeScale::is_empty is true. |
| HorizontalViewport fit_content | The caller does not invoke it without a last_index. It is a no-op at the composition boundary while empty. |
| HorizontalViewport resize / data-bound constraints | Defer data-bound correction until a populated base index is available. The frontend may update layout geometry separately and apply viewport resize after restoration. |
| HorizontalViewport configuration setters | They remain geometry/policy operations. Preserve the viewport if retaining the user's view; do not treat its base index as a current data index. |
| HorizontalViewportTransitionSnapshot | Do not start a gesture while empty. On clearing the domain, the caller cancels any active gesture and discards its caller-owned snapshot. |
| HorizontalViewport::update_data_domain | Do not call it to represent an empty domain. Reset is used only when a replacement domain has a concrete last index. |

## Domain lifecycle

### Initially empty

The caller keeps SharedTimeDomain empty and does not construct a data-anchored HorizontalViewport until a non-empty domain and valid plot geometry are available. Chart layout and blank-pane rendering do not require a fabricated logical index.

If the caller needs to retain chart-level layout preferences before the first data point arrives, those preferences belong to the caller's configuration/state, not to a synthetic HorizontalViewport.

### Populated to empty

1. Clear or replace SharedTimeDomain so last_index() becomes None.
2. Keep the last valid HorizontalViewport if preserving the user's geometric view is desired; otherwise drop it as an explicit application reset. Never reinterpret its base_index as the current domain's last index.
3. Cancel active pointer/scroll/scale gestures and discard their caller-owned transition snapshots.
4. Gate user navigation while the domain is empty.
5. TimeScale constructed with the empty domain and a retained viewport reports empty and returns None from data-dependent queries.

The viewport is not updated with Reset and no append/follow/compensation policy is applied.

### Empty to populated

1. Build/populate SharedTimeDomain and obtain its concrete last_index().
2. If a prior viewport is retained, update it with Reset { new_base_index } so its anchor matches the new domain; the operation remains transactional and applies current constraints.
3. If no viewport exists, create one from current positive plot geometry and the new last index, then fit content.
4. Construct a new TimeScale view. TimeScale::new validates that a populated domain and viewport have the same base index.
5. Start new interactions with fresh transition snapshots; never restore a snapshot from before the empty interval.

### Empty to empty

Clearing an already empty SharedTimeDomain is idempotent. The caller keeps or drops the retained viewport according to its explicit application reset policy.

### Populated to populated

Existing HorizontalDataDomainChange semantics remain unchanged. Appends and left-edge shifts require an advancing base index; Reset installs a concrete replacement base index. Append follow/compensation and transition snapshot compensation apply only to populated-to-populated appends.

## Geometry and validation

- Empty data does not make zero-width geometry valid. HorizontalScaleTransform continues to require finite positive plot width and bar spacing.
- Logical index zero remains a valid first data index, never an empty sentinel.
- A retained viewport's base index is a last-known geometric anchor during an empty interval, not proof that the domain contains that index.
- TimeScale is the required boundary for data-backed coordinate conversion and visible-range queries.
- Failed populated-domain restoration leaves the previous viewport unchanged under the existing transactional update contract.
- No allocation, synthetic time point, fake logical index, NaN, or numeric coordinate sentinel is introduced to represent empty data.

## Upstream v5.3.0 comparison

The pinned reference is Lightweight Charts v5.3.0, commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.

Upstream TimeScale.isEmpty is true when width is zero, the points array is empty, or the base index is unset. Its visible range is invalid while empty, indexToCoordinate returns zero, fitContent returns when first/last indices are unavailable, and chart-level zoom/startScroll/startScale are guarded while empty. Candela intentionally keeps zero-width geometry invalid at the HorizontalScaleTransform boundary and uses Option results in TimeScale instead of returning zero as an ambiguous coordinate sentinel.

## References

- Candela [SharedTimeDomain](../../src/data/shared_time_domain.rs): [last_index](../../src/data/shared_time_domain.rs#L138-L145), [is_empty](../../src/data/shared_time_domain.rs#L195-L199), and [clear](../../src/data/shared_time_domain.rs#L203-L206).
- Candela [TimeScale composition](../../src/scale/time_scale.rs): [constructor and domain validation](../../src/scale/time_scale.rs#L64-L79), [is_empty](../../src/scale/time_scale.rs#L81-L83), [coordinate conversion](../../src/scale/time_scale.rs#L122-L165), and [visible ranges](../../src/scale/time_scale.rs#L209-L247).
- Candela [HorizontalViewport](../../src/scale/viewport.rs) and [domain update contract](../../src/scale/viewport/data_update.rs#L8-L20).
- Candela Desktop [ChartViewportState](https://github.com/lucas-manoguerra/candela/blob/main/crates/candela-app/src/chart/viewport.rs#L30-L90) retains an optional viewport and owns gesture state.
- Upstream [time-scale.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/time-scale.ts#L452-L465) and [chart-model.ts](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/chart-model.ts#L830-L840) define the reference empty-state and interaction guards.
