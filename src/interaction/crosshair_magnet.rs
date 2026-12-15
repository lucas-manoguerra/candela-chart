use thiserror::Error;

use crate::{scale::PriceCoordinate, values::FiniteValue};

use super::CrosshairMode;

/// Identifies the source value represented by a crosshair magnet candidate.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CrosshairMagnetCandidateKind {
    /// A value from a single-value series, such as line or area.
    SingleValue,
    /// The open value of an OHLC observation.
    Open,
    /// The high value of an OHLC observation.
    High,
    /// The low value of an OHLC observation.
    Low,
    /// The close value of an OHLC observation.
    Close,
}

/// One already-resolved value eligible for crosshair magnet alignment.
///
/// The caller supplies the price and its coordinate after applying the series'
/// price-scale transform. Candidates in one selection call must share the
/// active pane's plot-local coordinate space. `stable_order` must be stable
/// across calls and unique within the candidate set when possible; it is the
/// primary tie-break key for candidates at equal screen distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrosshairMagnetCandidate {
    price: FiniteValue,
    coordinate: PriceCoordinate,
    kind: CrosshairMagnetCandidateKind,
    stable_order: u64,
}

impl CrosshairMagnetCandidate {
    pub const fn new(
        price: FiniteValue,
        coordinate: PriceCoordinate,
        kind: CrosshairMagnetCandidateKind,
        stable_order: u64,
    ) -> Self {
        Self {
            price,
            coordinate,
            kind,
            stable_order,
        }
    }

    pub const fn price(self) -> FiniteValue {
        self.price
    }

    pub const fn coordinate(self) -> PriceCoordinate {
        self.coordinate
    }

    pub const fn kind(self) -> CrosshairMagnetCandidateKind {
        self.kind
    }

    pub const fn stable_order(self) -> u64 {
        self.stable_order
    }
}

/// Errors produced while comparing otherwise valid screen coordinates.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum CrosshairMagnetError {
    #[error("crosshair magnet coordinate distance is not finite")]
    NonFiniteDistance,
}

/// Selects the nearest eligible candidate for a crosshair mode.
///
/// Candidate discovery and coordinate conversion are caller responsibilities.
/// The input must contain only candidates from visible, non-overlay series in
/// the active pane at the selected logical index. `Magnet` considers
/// single-value and OHLC close candidates; `MagnetOhlc` additionally considers
/// OHLC open, high, and low candidates. Equal-distance candidates are ordered
/// by stable caller identity/order, then by their typed value fields, so the
/// result does not depend on incidental slice ordering.
///
/// No distance threshold is applied: the nearest eligible candidate is chosen
/// whenever one exists, matching the pinned Lightweight Charts behavior.
pub fn select_crosshair_magnet_candidate(
    mode: CrosshairMode,
    pointer: PriceCoordinate,
    candidates: &[CrosshairMagnetCandidate],
) -> Result<Option<&CrosshairMagnetCandidate>, CrosshairMagnetError> {
    if !matches!(mode, CrosshairMode::Magnet | CrosshairMode::MagnetOhlc) {
        return Ok(None);
    }

    let mut best: Option<(&CrosshairMagnetCandidate, f64)> = None;

    for candidate in candidates {
        if !is_eligible(mode, candidate.kind) {
            continue;
        }

        let distance = (candidate.coordinate.get() - pointer.get()).abs();
        if !distance.is_finite() {
            return Err(CrosshairMagnetError::NonFiniteDistance);
        }

        let is_better = best.is_none_or(|(current, current_distance)| {
            compare_candidates(candidate, distance, current, current_distance).is_lt()
        });
        if is_better {
            best = Some((candidate, distance));
        }
    }

    Ok(best.map(|(candidate, _)| candidate))
}

fn is_eligible(mode: CrosshairMode, kind: CrosshairMagnetCandidateKind) -> bool {
    match mode {
        CrosshairMode::Magnet => matches!(
            kind,
            CrosshairMagnetCandidateKind::SingleValue | CrosshairMagnetCandidateKind::Close
        ),
        CrosshairMode::MagnetOhlc => true,
        CrosshairMode::Normal | CrosshairMode::Hidden => false,
    }
}

fn compare_candidates(
    left: &CrosshairMagnetCandidate,
    left_distance: f64,
    right: &CrosshairMagnetCandidate,
    right_distance: f64,
) -> core::cmp::Ordering {
    left_distance
        .total_cmp(&right_distance)
        .then_with(|| left.stable_order.cmp(&right.stable_order))
        .then_with(|| left.kind.cmp(&right.kind))
        .then_with(|| left.price.get().total_cmp(&right.price.get()))
        .then_with(|| left.coordinate.get().total_cmp(&right.coordinate.get()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(
        price: f64,
        coordinate: f64,
        kind: CrosshairMagnetCandidateKind,
        stable_order: u64,
    ) -> CrosshairMagnetCandidate {
        CrosshairMagnetCandidate::new(
            FiniteValue::new(price).unwrap(),
            PriceCoordinate::new(coordinate).unwrap(),
            kind,
            stable_order,
        )
    }

    fn pointer(coordinate: f64) -> PriceCoordinate {
        PriceCoordinate::new(coordinate).unwrap()
    }

    #[test]
    fn normal_and_hidden_modes_never_select_a_candidate() {
        let candidates = [candidate(
            10.0,
            50.0,
            CrosshairMagnetCandidateKind::Close,
            0,
        )];

        for mode in [CrosshairMode::Normal, CrosshairMode::Hidden] {
            assert_eq!(
                select_crosshair_magnet_candidate(mode, pointer(50.0), &candidates).unwrap(),
                None
            );
        }
    }

    #[test]
    fn magnet_selects_single_values_and_ohlc_closes_only() {
        let candidates = [
            candidate(1.0, 10.0, CrosshairMagnetCandidateKind::Open, 0),
            candidate(2.0, 20.0, CrosshairMagnetCandidateKind::High, 1),
            candidate(3.0, 30.0, CrosshairMagnetCandidateKind::Low, 2),
            candidate(4.0, 40.0, CrosshairMagnetCandidateKind::Close, 3),
            candidate(5.0, 50.0, CrosshairMagnetCandidateKind::SingleValue, 4),
        ];

        let selected =
            select_crosshair_magnet_candidate(CrosshairMode::Magnet, pointer(11.0), &candidates)
                .unwrap()
                .unwrap();

        assert_eq!(selected.kind(), CrosshairMagnetCandidateKind::Close);
        assert_eq!(selected.price().get(), 4.0);
    }

    #[test]
    fn magnet_ohlc_selects_the_nearest_ohlc_component() {
        let candidates = [
            candidate(10.0, 10.0, CrosshairMagnetCandidateKind::Open, 0),
            candidate(20.0, 20.0, CrosshairMagnetCandidateKind::High, 1),
            candidate(30.0, 30.0, CrosshairMagnetCandidateKind::Low, 2),
            candidate(40.0, 40.0, CrosshairMagnetCandidateKind::Close, 3),
        ];

        let selected = select_crosshair_magnet_candidate(
            CrosshairMode::MagnetOhlc,
            pointer(29.0),
            &candidates,
        )
        .unwrap()
        .unwrap();

        assert_eq!(selected.kind(), CrosshairMagnetCandidateKind::Low);
        assert_eq!(selected.price().get(), 30.0);
    }

    #[test]
    fn magnet_ohlc_also_accepts_single_value_series() {
        let candidates = [candidate(
            12.5,
            21.0,
            CrosshairMagnetCandidateKind::SingleValue,
            0,
        )];

        let selected = select_crosshair_magnet_candidate(
            CrosshairMode::MagnetOhlc,
            pointer(20.0),
            &candidates,
        )
        .unwrap()
        .unwrap();

        assert_eq!(selected.price().get(), 12.5);
    }

    #[test]
    fn nearest_candidate_is_selected_in_screen_coordinate_space() {
        let candidates = [
            candidate(100.0, 80.0, CrosshairMagnetCandidateKind::SingleValue, 0),
            candidate(1.0, 41.0, CrosshairMagnetCandidateKind::SingleValue, 1),
        ];

        let selected =
            select_crosshair_magnet_candidate(CrosshairMode::Magnet, pointer(40.0), &candidates)
                .unwrap()
                .unwrap();

        assert_eq!(selected.price().get(), 1.0);
    }

    #[test]
    fn equal_distance_uses_stable_order_independent_of_slice_order() {
        let first = candidate(10.0, 40.0, CrosshairMagnetCandidateKind::Close, 20);
        let second = candidate(20.0, 60.0, CrosshairMagnetCandidateKind::Close, 10);

        for candidates in [[first, second], [second, first]] {
            let selected = select_crosshair_magnet_candidate(
                CrosshairMode::Magnet,
                pointer(50.0),
                &candidates,
            )
            .unwrap()
            .unwrap();

            assert_eq!(selected.price().get(), 20.0);
            assert_eq!(selected.stable_order(), 10);
        }
    }

    #[test]
    fn empty_or_ineligible_candidate_sets_return_none() {
        assert!(
            select_crosshair_magnet_candidate(CrosshairMode::Magnet, pointer(0.0), &[])
                .unwrap()
                .is_none()
        );

        let candidates = [candidate(10.0, 10.0, CrosshairMagnetCandidateKind::Open, 0)];
        assert!(
            select_crosshair_magnet_candidate(CrosshairMode::Magnet, pointer(10.0), &candidates)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn non_finite_distance_is_reported() {
        let candidates = [candidate(
            1.0,
            f64::MAX,
            CrosshairMagnetCandidateKind::SingleValue,
            0,
        )];

        assert_eq!(
            select_crosshair_magnet_candidate(
                CrosshairMode::Magnet,
                pointer(-f64::MAX),
                &candidates
            ),
            Err(CrosshairMagnetError::NonFiniteDistance)
        );
    }
}
