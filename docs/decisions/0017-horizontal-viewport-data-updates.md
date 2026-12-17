# ADR-0017: Horizontal viewport data-domain updates

- Status: Accepted
- Date: 2026-12-08

## Context

The viewport now supports scale geometry, range operations, scroll bounds, fixed edges, and right-offset modes. It must also react correctly when the shared logical time domain changes due to appended points, a left-edge insertion, a historical insertion inside the existing domain, or a full data reset.

Lightweight Charts v5.3.0 follows new right-side points when the latest bar was visible and shiftVisibleRangeOnNewBar is enabled. Otherwise it shifts the right offset by the base-index delta to preserve the visible logical range. Replacing existing whitespace is treated separately through allowShiftVisibleRangeOnWhitespaceReplacement.

## Decision

Add HorizontalDataDomainChange to make the caller's domain classification explicit:
- PointsAddedToRight: new coordinates are appended at the right edge and the first shared time remains unchanged.
- LeftEdgeShifted: the first shared time moved earlier.
- HistoricalInsertion: a coordinate was inserted into the existing domain; the viewport preserves visible coordinates when insertion is after the visible range and otherwise follows the reindexed right-side data anchor.
- PointsRemovedFromRight: shared tail coordinates were removed; preserve a scrolled-away viewport when the removed tail is beyond it, otherwise follow the shortened right edge.
- Reset: the domain was replaced or rebuilt.

Add the v5.3.0 options with defaults shift_visible_range_on_new_bar=true and allow_shift_visible_range_on_whitespace_replacement=false.

For PointsAddedToRight, follow only when the previous latest bar is in the previous strict visible range and the options allow it. Otherwise update the base first, apply spacing and offset bounds, then subtract the base-index delta from the corrected right offset. LeftEdgeShifted and Reset do not receive append compensation. HistoricalInsertion compensates only when the inserted coordinate is strictly after the visible range; insertions before or inside the visible range preserve the right-side data anchor. PointsRemovedFromRight applies the symmetric policy for tail removal.

Keep this operation transactional and independent of data mutation, gestures, and rendering.

## Consequences

- Realtime appends follow the latest data by default when the latest bar is visible.
- Scrolled-away users retain their logical viewport when new points arrive.
- Whitespace replacement behavior is explicit and configurable.
- Historical left-edge shifts do not receive right-side append compensation; insertions within the existing domain now use an explicit anchor-aware transition.
- Gesture snapshot and animation compensation remain future work.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 src/model/chart-model.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 src/api/options/time-scale-options-defaults.ts.
- [Horizontal viewport data updates specification](../specifications/horizontal-viewport-data-updates.md).
