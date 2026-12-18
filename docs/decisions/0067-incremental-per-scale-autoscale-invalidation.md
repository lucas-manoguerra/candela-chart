# ADR-0067: Incremental per-scale autoscale invalidation

- Status: Accepted
- Date: 2026-12-18

## Context

ADR-0066 connected visible series and the shared viewport to each independent price-scale autoscale coordinator. Recalculating every scale on every renderer frame repeats source adaptation and range aggregation even when a scale's inputs have not changed.

The chart model already retains a bounded history of data changes, including affected series and shared-domain changes. The renderer supplies visibility and viewport state for each autoscale pass.

## Decision

Cache the last successfully processed autoscale input signature independently for each price scale. The signature includes:

- The shared time-domain length and exact visible logical viewport interval.
- The visible series assigned to that scale.
- Numeric minimum movement and edge-mark padding.
- The last observed chart data revision.

On a subsequent pass, a scale can skip source construction and aggregation when its viewport, visible membership, and numeric inputs are unchanged and the data-change history proves that none of its visible sources were affected.

Data changes invalidate:
- Every scale when the shared logical domain is reindexed, extended, contracted, or replaced, because every series index map is aligned to that domain.
- Only scales containing an affected visible series when the shared domain is unchanged.
- Every scale whose cache predates truncated change history.

Viewport, visibility, and numeric input changes invalidate only the corresponding scale. Manual scales never retain an automatic-input cache. Accessing mutable scale state clears that scale's cache conservatively, so an explicit manual-to-auto reset cannot reuse an obsolete signature.

## Invariants

1. A cache hit never skips a relevant source or shared-domain change.
2. An unrelated update on an unchanged shared domain does not force other scales to aggregate again.
3. A shared-domain reindex invalidates every scale, including scales whose series were not directly updated.
4. Visibility and viewport remain renderer-owned inputs; no renderer state is stored in the chart model.
5. Cache state is an implementation detail and does not affect ChartModel value equality.
6. Failed calculations do not publish a new cache signature.

## Consequences

- Repeated render passes with stable inputs avoid per-scale source construction and range aggregation.
- Unrelated series updates can be isolated to their owning visible scale.
- The bounded data-change history provides a safe fallback: truncated history causes a full recalculation.
- Cache lifecycle follows price-scale lifecycle and is released when a scale or chart is removed.
