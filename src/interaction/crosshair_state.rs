use crate::values::FiniteValue;

use super::{CrosshairMode, CrosshairPosition};

/// A crosshair's resolved horizontal data anchor and raw vertical price.
///
/// The horizontal anchor is discrete because it identifies an exact shared
/// time-domain point for data-at-cursor lookup. The price remains a raw value;
/// renderers convert it to pixels through the selected price scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrosshairLocation {
    horizontal: CrosshairPosition,
    price: FiniteValue,
}

impl CrosshairLocation {
    pub const fn new(horizontal: CrosshairPosition, price: FiniteValue) -> Self {
        Self { horizontal, price }
    }

    pub const fn horizontal(self) -> CrosshairPosition {
        self.horizontal
    }

    pub const fn price(self) -> FiniteValue {
        self.price
    }
}

/// Framework-independent crosshair mode and active-position state.
///
/// This type does not perform hit testing, pixel conversion, or magnet
/// candidate selection. Frontends/model adapters supply a resolved location;
/// the state preserves it for rendering and exact per-series data lookup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrosshairState {
    mode: CrosshairMode,
    location: Option<CrosshairLocation>,
}

impl CrosshairState {
    pub const fn new(mode: CrosshairMode) -> Self {
        Self {
            mode,
            location: None,
        }
    }

    pub const fn mode(&self) -> CrosshairMode {
        self.mode
    }

    /// Returns the active location, or `None` when hidden or cleared.
    pub const fn location(&self) -> Option<CrosshairLocation> {
        self.location
    }

    pub const fn is_visible(&self) -> bool {
        !matches!(self.mode, CrosshairMode::Hidden) && self.location.is_some()
    }

    /// Changes the snapping policy. Entering Hidden always clears the location.
    ///
    /// Returns true when either the mode or active location changed.
    pub fn set_mode(&mut self, mode: CrosshairMode) -> bool {
        let previous_mode = self.mode;
        let previous_location = self.location;
        self.mode = mode;
        if mode == CrosshairMode::Hidden {
            self.location = None;
        }
        self.mode != previous_mode || self.location != previous_location
    }

    /// Stores a validated data-domain location unless the crosshair is hidden.
    ///
    /// `FiniteValue` guarantees that the raw price is finite before it enters
    /// the state. Returns false when hidden or when the location is unchanged.
    pub fn update(&mut self, location: CrosshairLocation) -> bool {
        if self.mode == CrosshairMode::Hidden || self.location == Some(location) {
            return false;
        }
        self.location = Some(location);
        true
    }

    /// Clears the active location without changing the selected mode.
    pub fn clear(&mut self) -> bool {
        self.location.take().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::{LogicalIndex, SharedTimeDomain},
        time::{CalendarDate, TimePoint},
    };

    fn location(price: f64) -> CrosshairLocation {
        let time = TimePoint::CalendarDate(CalendarDate::new(2026, 12, 15).unwrap());
        let domain = SharedTimeDomain::from_time_points([time]).unwrap();
        let horizontal = CrosshairPosition::at(LogicalIndex::new(0), &domain).unwrap();
        CrosshairLocation::new(horizontal, FiniteValue::new(price).unwrap())
    }

    #[test]
    fn default_state_is_normal_and_inactive() {
        let state = CrosshairState::default();
        assert_eq!(state.mode(), CrosshairMode::Normal);
        assert_eq!(state.location(), None);
        assert!(!state.is_visible());
    }

    #[test]
    fn update_stores_horizontal_anchor_and_raw_price_independently() {
        let mut state = CrosshairState::default();
        let next = location(123.45);

        assert!(state.update(next));
        assert_eq!(state.location(), Some(next));
        assert_eq!(state.location().unwrap().price().get(), 123.45);
        assert_eq!(
            state.location().unwrap().horizontal().logical_index(),
            LogicalIndex::new(0)
        );
        assert!(state.is_visible());
        assert!(!state.update(next));
    }

    #[test]
    fn hidden_mode_clears_and_rejects_active_locations() {
        let mut state = CrosshairState::default();
        assert!(state.update(location(10.0)));

        assert!(state.set_mode(CrosshairMode::Hidden));
        assert_eq!(state.location(), None);
        assert!(!state.is_visible());
        assert!(!state.update(location(11.0)));
    }

    #[test]
    fn leaving_hidden_mode_does_not_restore_a_stale_location() {
        let mut state = CrosshairState::new(CrosshairMode::Hidden);
        assert!(state.set_mode(CrosshairMode::Magnet));
        assert_eq!(state.location(), None);
        assert!(!state.is_visible());
        assert!(state.update(location(20.0)));
        assert!(state.is_visible());
    }

    #[test]
    fn mode_changes_preserve_location_except_when_hidden() {
        let mut state = CrosshairState::default();
        let current = location(-5.0);
        assert!(state.update(current));

        assert!(state.set_mode(CrosshairMode::MagnetOhlc));
        assert_eq!(state.location(), Some(current));
        assert!(state.set_mode(CrosshairMode::Magnet));
        assert_eq!(state.location(), Some(current));
    }

    #[test]
    fn clear_is_idempotent_and_keeps_the_mode() {
        let mut state = CrosshairState::new(CrosshairMode::Magnet);
        assert!(state.update(location(42.0)));
        assert!(state.clear());
        assert!(!state.clear());
        assert_eq!(state.mode(), CrosshairMode::Magnet);
        assert_eq!(state.location(), None);
    }

    #[test]
    fn non_finite_prices_are_rejected_before_state_mutation() {
        assert!(FiniteValue::new(f64::NAN).is_err());
        assert!(FiniteValue::new(f64::INFINITY).is_err());
        assert!(FiniteValue::new(f64::NEG_INFINITY).is_err());

        let mut state = CrosshairState::default();
        assert!(state.update(location(7.0)));
        let before = state.location();
        assert!(FiniteValue::new(f64::NAN).is_err());
        assert_eq!(state.location(), before);
    }
}
