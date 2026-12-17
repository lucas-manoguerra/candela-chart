# Horizontal viewport data-domain updates

## Scope

HorizontalViewport::update_data_domain applies the v5.3.0 behavior for a changing shared logical time domain. It updates the base index and either follows newly added right-side points or compensates the right offset to keep the current logical range in place.

The viewport remains independent of SeriesBuffer and SharedTimeDomain mutation. The caller classifies the domain update and supplies the new base index.

## Update classification

HorizontalDataDomainChange has five variants:

- PointsAddedToRight: the base index advances while the first shared time point remains unchanged. This is reserved for new rightmost coordinates; insertions within the existing domain use HistoricalInsertion. replaced_whitespace indicates that an existing whitespace point was replaced by real data.
- LeftEdgeShifted: the first shared time point moved earlier, shifting existing logical indices. No append compensation is applied.
- HistoricalInsertion: one or more coordinates were inserted into the existing domain. The caller supplies the earliest actually inserted logical index and the new base index. When adapting a chart change, use its `domain_change_index`, not the minimum changed observation in a mixed correction batch. If the insertion is strictly after the visible range, the right offset is compensated to preserve all visible logical coordinates. If it is before or inside the visible range, the right-side data anchor follows the reindexed domain.
- PointsRemovedFromRight: one or more shared tail coordinates were removed while the domain remained non-empty. If the removed tail is strictly after the visible range, the right offset is compensated to preserve the visible interval; otherwise the visible range follows the shortened right edge.
- Reset: the domain was replaced or rebuilt. No append compensation is applied.

A PointsAddedToRight, LeftEdgeShifted or HistoricalInsertion transition must advance the base index. PointsRemovedFromRight must move it left. Reset may move it in either direction and always requires a concrete new base index. Clearing SharedTimeDomain is not a viewport Reset; see the [empty-domain composition specification](horizontal-viewport-empty-domain.md).

## Mapping from the shared time domain

The caller can map SharedTimeDomain outcomes without making the scale module depend on the data module:

- InsertTimeOutcome::Appended maps to PointsAddedToRight.
- InsertTimeOutcome::InsertedHistorical maps to LeftEdgeShifted when the first shared time point moved earlier. An insertion within the existing domain maps to HistoricalInsertion with its new logical index.
- A full domain replacement/rebuild maps to Reset.
- InsertTimeOutcome::AlreadyPresent does not advance the shared base index and does not require a viewport domain update.
- A committed ChartDataChange is converted with `HorizontalDataDomainChange::from_chart_data_change`: right extension, historical insertion, tail truncation and full replacement/contraction map to the matching viewport transition. Empty domains return `None` and are handled by the empty-domain composition boundary.

The replaced_whitespace flag is supplied from the series update classification. It is not inferred from the shared domain alone because whitespace is series-specific.
## Follow behavior

The options match v5.3.0 defaults:

- shift_visible_range_on_new_bar defaults to true.
- allow_shift_visible_range_on_whitespace_replacement defaults to false.

For PointsAddedToRight, the viewport follows the new base only when:
1. The previous latest bar is inside the previous strict visible range.
2. shift_visible_range_on_new_bar is enabled.
3. The update does not replace whitespace, or allow_shift_visible_range_on_whitespace_replacement is enabled.

Strict visibility uses floor(from) <= base_index <= ceil(to), matching TimeScaleVisibleRange.strictRange.

## Append compensation

When the viewport must not follow, the base index is updated and corrected first. Then the appended logical-index delta is subtracted from the corrected right offset:

right_offset' = right_offset - (new_base_index - old_base_index)

This preserves the visible logical interval, subject to active bar-spacing, data-bound, and fixed-edge constraints.

When the caller supplies an active `HorizontalViewportTransitionSnapshot` through `update_data_domain_with_transition`, the same appended logical-index delta is subtracted from its captured right offset. This keeps an in-progress scroll/scale transition anchored to the compensated viewport instead of restoring its pre-append absolute offset. The snapshot bar spacing is retained. Snapshot and viewport candidates are committed together; validation failure leaves both unchanged. Follow-new-bar, left-edge-shift, reset, and historical insertions at or before the visible range do not compensate the snapshot. A historical insertion strictly after the visible range compensates the snapshot by the full base-index delta.

When the viewport follows, the right offset is not shifted, so the visible logical range advances with the new base.

LeftEdgeShifted and Reset update the base without append compensation. HistoricalInsertion applies anchor-aware compensation only when the inserted coordinate is after the visible range. PointsRemovedFromRight compensates only when the removed tail is after the visible range; otherwise the shortened right edge becomes the new anchor.

## API

- set_shift_visible_range_on_new_bar and shift_visible_range_on_new_bar configure/read follow behavior.
- set_allow_shift_visible_range_on_whitespace_replacement and its getter configure/read whitespace replacement behavior.
- update_data_domain applies a classified domain transition transactionally.
- Invalid append/left-edge/historical-insertion/tail-removal transitions return InvalidDataDomainTransition without mutating the viewport.

## Deferred behavior

The viewport can now compensate a caller-owned transition snapshot for active horizontal scroll/scale operations. Pointer lifecycle and event routing remain caller responsibilities. Running animation compensation and kinetic scrolling remain separate work. Empty SharedTimeDomain handling is implemented at the TimeScale composition boundary; viewport retention and frontend lifecycle responsibilities are defined in the [empty-domain specification](horizontal-viewport-empty-domain.md).

## References

- Lightweight Charts v5.3.0 pinned source: chart-model.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, method updateTimeScale.
- Lightweight Charts v5.3.0 pinned source: time-scale.ts, methods setBaseIndex, shiftRightOffset, and visibleStrictRange.
- Lightweight Charts v5.3.0 pinned defaults: time-scale-options-defaults.ts.
