use crate::{data::LogicalIndex, scale::ScreenCoordinate};
use thiserror::Error;

/// One visible-series logical index prepared for optional crosshair snapping.
///
/// The caller supplies the screen coordinate after resolving this index through
/// the active `TimeScale`. Candidates in one call must share a time domain and
/// plot-local coordinate space. `stable_order` must be stable across calls and
/// unique within the candidate set when possible.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrosshairIndexSnapCandidate {
    logical_index: LogicalIndex,
    coordinate: ScreenCoordinate,
    stable_order: u64,
}

impl CrosshairIndexSnapCandidate {
    pub const fn new(
        logical_index: LogicalIndex,
        coordinate: ScreenCoordinate,
        stable_order: u64,
    ) -> Self {
        Self {
            logical_index,
            coordinate,
            stable_order,
        }
    }
    pub const fn logical_index(self) -> LogicalIndex {
        self.logical_index
    }
    pub const fn coordinate(self) -> ScreenCoordinate {
        self.coordinate
    }
    pub const fn stable_order(self) -> u64 {
        self.stable_order
    }
}

/// Errors produced while comparing crosshair index snap coordinates.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum CrosshairIndexSnapError {
    #[error("crosshair index snap coordinate distance is not finite")]
    NonFiniteDistance,
}

/// Optionally snaps a pointer-resolved index to the nearest visible-series index.
///
/// The caller is responsible for visible-series and pane filtering, candidate
/// discovery, and logical-to-screen conversion. If snapping is disabled, an
/// exact candidate exists, or no candidates are available, the original index
/// is retained. Otherwise the nearest candidate on either side is selected in
/// screen space. Equal distances are resolved by the stable caller key and then
/// logical index, independent of incidental slice ordering. This policy is
/// horizontal and independent from vertical price magnet selection.
pub fn snap_crosshair_to_visible_series_index(
    enabled: bool,
    pointer_index: LogicalIndex,
    pointer_coordinate: ScreenCoordinate,
    candidates: &[CrosshairIndexSnapCandidate],
) -> Result<LogicalIndex, CrosshairIndexSnapError> {
    if !enabled || candidates.is_empty() {
        return Ok(pointer_index);
    }
    if candidates
        .iter()
        .any(|candidate| candidate.logical_index == pointer_index)
    {
        return Ok(pointer_index);
    }
    let mut best: Option<(&CrosshairIndexSnapCandidate, f64)> = None;
    for candidate in candidates {
        let distance = (candidate.coordinate.get() - pointer_coordinate.get()).abs();
        if !distance.is_finite() {
            return Err(CrosshairIndexSnapError::NonFiniteDistance);
        }
        let is_better = best.is_none_or(|(current, current_distance)| {
            distance
                .total_cmp(&current_distance)
                .then_with(|| candidate.stable_order.cmp(&current.stable_order))
                .then_with(|| candidate.logical_index.cmp(&current.logical_index))
                .is_lt()
        });
        if is_better {
            best = Some((candidate, distance));
        }
    }
    Ok(best.map_or(pointer_index, |(candidate, _)| candidate.logical_index))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate(index: i64, coordinate: f64, stable_order: u64) -> CrosshairIndexSnapCandidate {
        CrosshairIndexSnapCandidate::new(
            LogicalIndex::new(index),
            ScreenCoordinate::new(coordinate).unwrap(),
            stable_order,
        )
    }
    fn pointer(coordinate: f64) -> ScreenCoordinate {
        ScreenCoordinate::new(coordinate).unwrap()
    }

    #[test]
    fn disabled_snapping_preserves_pointer_index() {
        let candidates = [candidate(4, 40.0, 0)];
        assert_eq!(
            snap_crosshair_to_visible_series_index(
                false,
                LogicalIndex::new(5),
                pointer(40.0),
                &candidates
            ),
            Ok(LogicalIndex::new(5))
        );
    }
    #[test]
    fn exact_visible_index_is_preserved() {
        let candidates = [candidate(4, 40.0, 0), candidate(5, 50.0, 1)];
        assert_eq!(
            snap_crosshair_to_visible_series_index(
                true,
                LogicalIndex::new(5),
                pointer(49.0),
                &candidates
            ),
            Ok(LogicalIndex::new(5))
        );
    }
    #[test]
    fn snaps_to_nearest_candidate_on_the_left() {
        let candidates = [candidate(3, 30.0, 0), candidate(7, 70.0, 1)];
        assert_eq!(
            snap_crosshair_to_visible_series_index(
                true,
                LogicalIndex::new(5),
                pointer(42.0),
                &candidates
            ),
            Ok(LogicalIndex::new(3))
        );
    }
    #[test]
    fn snaps_to_nearest_candidate_on_the_right() {
        let candidates = [candidate(2, 20.0, 0), candidate(8, 80.0, 1)];
        assert_eq!(
            snap_crosshair_to_visible_series_index(
                true,
                LogicalIndex::new(5),
                pointer(59.0),
                &candidates
            ),
            Ok(LogicalIndex::new(8))
        );
    }
    #[test]
    fn empty_candidates_preserve_pointer_index() {
        assert_eq!(
            snap_crosshair_to_visible_series_index(true, LogicalIndex::new(5), pointer(50.0), &[]),
            Ok(LogicalIndex::new(5))
        );
    }
    #[test]
    fn equal_distance_uses_stable_order_independent_of_slice_order() {
        let left = candidate(4, 40.0, 20);
        let right = candidate(6, 60.0, 10);
        for candidates in [[left, right], [right, left]] {
            assert_eq!(
                snap_crosshair_to_visible_series_index(
                    true,
                    LogicalIndex::new(5),
                    pointer(50.0),
                    &candidates
                ),
                Ok(LogicalIndex::new(6))
            );
        }
    }
    #[test]
    fn reports_non_finite_distance_overflow() {
        let candidates = [candidate(4, f64::MAX, 0)];
        assert_eq!(
            snap_crosshair_to_visible_series_index(
                true,
                LogicalIndex::new(5),
                pointer(-f64::MAX),
                &candidates
            ),
            Err(CrosshairIndexSnapError::NonFiniteDistance)
        );
    }
}
