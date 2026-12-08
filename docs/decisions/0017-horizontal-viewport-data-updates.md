# ADR-0017: Horizontal viewport data-domain updates

- Status: Accepted
- Date: 2026-12-08

## Context

The viewport now supports scale geometry, range operations, scroll bounds, fixed edges, and right-offset modes. It must also react correctly when the shared logical time domain changes due to appended points, a left-edge insertion, or a full data reset.

Lightweight Charts v5.3.0 follows new right-side points when the latest bar was visible and shiftVisibleRangeOnNewBar is enabled. Otherwise it shifts the right offset by the base-index delta to preserve the visible logical range. Replacing existing whitespace is treated separately through allowShiftVisibleRangeOnWhitespaceReplacement.

## Decision

Add HorizontalDataDomainChange to make the caller's domain classification explicit:
- PointsAddedToRight: the base advances and the first shared time remains unchanged.
- LeftEdgeShifted: the first shared time moved earlier.
- Reset: the domain was replaced or rebuilt.

Add the v5.3.0 options with defaults shift_visible_range_on_new_bar=true and allow_shift_visible_range_on_whitespace_replacement=false.

For PointsAddedToRight, follow only when the previous latest bar is in the previous strict visible range and the options allow it. Otherwise update the base first, apply spacing and offset bounds, then subtract the base-index delta from the corrected right offset. LeftEdgeShifted and Reset do not receive append compensation.

Keep this operation transactional and independent of data mutation, gestures, and rendering.

## Consequences

- Realtime appends follow the latest data by default when the latest bar is visible.
- Scrolled-away users retain their logical viewport when new points arrive.
- Whitespace replacement behavior is explicit and configurable.
- Historical left-edge shifts do not receive right-side append compensation.
- Gesture snapshot and animation compensation remain future work.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 src/model/chart-model.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 src/api/options/time-scale-options-defaults.ts.
- [Horizontal viewport data updates specification](../specifications/horizontal-viewport-data-updates.md).
