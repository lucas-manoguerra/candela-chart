/// Inclusive effective limits for the viewport right offset, measured in bar widths.
///
/// Contradictory fixed-edge bounds collapse to the upper limit, matching upstream correction order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizontalScrollBounds {
    pub(super) min_right_offset: f64,
    pub(super) max_right_offset: f64,
}

impl HorizontalScrollBounds {
    /// Returns the minimum permitted right offset.
    pub const fn min_right_offset(self) -> f64 {
        self.min_right_offset
    }

    /// Returns the maximum permitted right offset.
    pub const fn max_right_offset(self) -> f64 {
        self.max_right_offset
    }
}
