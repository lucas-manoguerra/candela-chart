# Domain-aware data changes and renderer invalidation

## Purpose

Extend chart mutation notifications with the minimum shared-domain metadata required to distinguish append, latest replacement, historical insertion, truncation and full replacement. Convert a cursor result into a renderer-neutral work plan without coupling the chart core to a concrete drawing backend.

## Domain transition metadata

Every `ChartDataChange` stores the shared logical-domain length before and after publication and derives one of:

- `Unchanged`: the shared coordinate set length did not change.
- `ExtendedRight`: a latest-point update introduced one or more rightmost coordinates.
- `HistoricalInsertion`: a historical correction inserted coordinates into the existing ordered domain.
- `Contracted`: truncation or series removal removed shared coordinates.
- `Replaced`: a full series replacement occurred; consumers conservatively treat the domain as rebuilt even when lengths happen to match.

The metadata is captured around the already-transactional mutation. Failed operations never publish an event and therefore cannot expose a partial transition.

## Renderer invalidation plan

`ChartRenderInvalidation::from_data_changes` coalesces a `DataChangeBatch` into a single plan containing:

- revision interval,
- affected series handles in first-seen order,
- union of inclusive logical ranges,
- whether all series geometry must be invalidated,
- whether price scale, time scale, grid and crosshair need refresh,
- whether a full rebuild is required.

Latest-value replacement does not invalidate the time scale. Right-edge append invalidates time and price scales but leaves unrelated series geometry eligible for reuse. Historical insertion and domain contraction invalidate all series geometry because logical indexes can shift. Full replacement is conservative and requests a full rebuild. If journal history was truncated, the plan requests a full rebuild and does not pretend the retained event subset is complete.

## Boundaries

The plan is a deterministic description of work, not a renderer executor. Backend resource ownership, scene caching, viewport anchoring, autoscale calculation and actual partial redraw scheduling remain in the consumer. A renderer must treat `all_series_geometry` as a logical-range invalidation and may intersect it with its own visible range before rebuilding.

## Validation

`tests/chart_data_change_events.rs` validates the original event lifecycle. `tests/chart_render_invalidation.rs` validates domain transition classification, append versus latest replacement, historical insertion, truncation, coalescing, empty cursor results and recovery after journal truncation.
