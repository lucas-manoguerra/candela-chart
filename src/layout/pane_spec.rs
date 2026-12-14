/// Stable identity for a chart pane.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PaneId(u64);

impl PaneId {
    /// Creates a pane identifier.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the underlying identifier.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Requested vertical space for one pane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneSpec {
    id: PaneId,
    weight: f64,
    min_height: f64,
}

impl PaneSpec {
    /// Creates a pane with a positive allocation weight and non-negative minimum height.
    pub fn new(id: PaneId, weight: f64, min_height: f64) -> Result<Self, super::LayoutError> {
        if !weight.is_finite() || weight <= 0.0 {
            return Err(super::LayoutError::InvalidPaneWeight);
        }
        if !min_height.is_finite() || min_height < 0.0 {
            return Err(super::LayoutError::InvalidPaneMinimumHeight);
        }

        Ok(Self {
            id,
            weight,
            min_height,
        })
    }

    pub const fn id(self) -> PaneId {
        self.id
    }

    pub const fn weight(self) -> f64 {
        self.weight
    }

    pub const fn min_height(self) -> f64 {
        self.min_height
    }
}
