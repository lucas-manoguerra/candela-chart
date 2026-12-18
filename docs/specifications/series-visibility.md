# Chart-owned series visibility

## Purpose

Series visibility is chart-model state. The renderer may maintain a transient visibility snapshot for frame preparation, but it must not be the authority for whether a series is visible. A hidden series must not contribute to visible price autoscaling even if a stale renderer snapshot still contains its handle.

## Contract

- A newly created series is visible by default.
- `ChartModel::set_series_visible(handle, visible)` changes the state of a live series and returns whether the value changed.
- `ChartModel::is_series_visible(handle)` reads the current state.
- `ChartModel::visible_series_in_order()` returns visible handles in the chart's current series/z-order.
- Visibility changes do not mutate series data and do not advance the data-change revision.
- The chart-owned visibility flag is authoritative during autoscaling. The renderer-provided visible-handle slice is intersected with chart-owned visible series.
- Visibility changes alter autoscale membership, so the existing per-scale autoscale input signature detects them and recalculates only the affected scale.
- Hiding a series does not remove its data, change its time-domain membership, detach it from a pane, or alter its price-scale assignment.
- Showing a series again makes its latest retained data eligible for autoscaling.

## Ownership boundary

The chart model owns semantic visibility. The native renderer remains responsible for actual drawing, hit testing and any frame-local culling. A renderer must derive its candidate list from `visible_series_in_order()` and may further filter it for viewport or resource reasons. A stale or over-inclusive renderer list cannot make a chart-hidden series contribute to autoscaling.

## Error behavior

All visibility reads and writes validate the chart-local series handle. Foreign and removed handles return the existing typed `ChartError` variants; no implicit series creation or resurrection occurs.

## Conformance scenarios

1. New series are visible and appear in insertion order.
2. Hiding and showing a series updates visible enumeration without changing data revision.
3. Repeating the same visibility assignment is idempotent and reports no change.
4. A stale renderer snapshot cannot reintroduce a hidden series into autoscaling.
5. A hidden series can continue receiving data updates; showing it again uses the latest data.
6. Visibility changes invalidate only the scale whose visible membership changes.
7. Removing a series removes it from visible enumeration and makes later visibility access fail.
