use super::PriceTickMarkError;

/// Optional behavior applied while generating price-axis tick marks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceTickMarkOptions {
    edge_mark_padding: Option<f64>,
}

impl PriceTickMarkOptions {
    /// Creates options with edge marks disabled.
    pub const fn new() -> Self {
        Self {
            edge_mark_padding: None,
        }
    }

    /// Enables top and bottom boundary marks using the requested pixel inset.
    ///
    /// The price scale should reserve at least this much pixel margin above and
    /// below its data range (for example through `PriceScaleAutoRange`).
    pub fn with_edge_mark_padding(mut self, padding: f64) -> Result<Self, PriceTickMarkError> {
        if !padding.is_finite() || padding <= 0.0 {
            return Err(PriceTickMarkError::InvalidEdgeMarkPadding);
        }
        self.edge_mark_padding = Some(padding);
        Ok(self)
    }

    /// Returns the configured edge-mark inset, or `None` when disabled.
    pub const fn edge_mark_padding(self) -> Option<f64> {
        self.edge_mark_padding
    }
}
