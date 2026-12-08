/// Policies that prevent scrolling beyond the first or latest data edge.
/// Both options default to false, matching the default chart behavior.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct HorizontalEdgeConstraints {
    fix_left_edge: bool,
    fix_right_edge: bool,
}

impl HorizontalEdgeConstraints {
    /// Creates edge constraints for the first and most recent data points.
    pub const fn new(fix_left_edge: bool, fix_right_edge: bool) -> Self {
        Self {
            fix_left_edge,
            fix_right_edge,
        }
    }

    /// Returns whether the viewport prevents scrolling before the first point.
    pub const fn fix_left_edge(self) -> bool {
        self.fix_left_edge
    }

    /// Returns whether the viewport prevents scrolling beyond the last point.
    pub const fn fix_right_edge(self) -> bool {
        self.fix_right_edge
    }
}
