use super::ViewportError;

/// Minimum and maximum horizontal bar spacing constraints.
///
/// The default minimum is 0.5 pixels. When max is None, the maximum resolves
/// to half the plot width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarSpacingConstraints {
    min: f64,
    max: Option<f64>,
}

impl Default for BarSpacingConstraints {
    fn default() -> Self {
        Self {
            min: 0.5,
            max: None,
        }
    }
}

impl BarSpacingConstraints {
    /// Creates validated limits; an absent maximum resolves to half the plot width.
    pub fn new(min: f64, max: Option<f64>) -> Result<Self, ViewportError> {
        if !min.is_finite() {
            return Err(ViewportError::NonFiniteBarSpacingLimit);
        }
        if min <= 0.0 {
            return Err(ViewportError::NonPositiveBarSpacingLimit);
        }
        if let Some(max) = max {
            if !max.is_finite() {
                return Err(ViewportError::NonFiniteBarSpacingLimit);
            }
            if max <= 0.0 {
                return Err(ViewportError::NonPositiveBarSpacingLimit);
            }
            if max < min {
                return Err(ViewportError::InvalidBarSpacingLimits);
            }
        }

        Ok(Self { min, max })
    }

    pub(crate) fn clamp(
        self,
        requested: f64,
        plot_width: f64,
        min_override: Option<f64>,
    ) -> Result<f64, ViewportError> {
        if requested.is_nan() {
            return Err(ViewportError::NonFiniteRangeResult);
        }

        let max = self.max.unwrap_or(plot_width * 0.5);
        let min = min_override.unwrap_or(self.min);
        if min_override.is_none() && max < min {
            return Err(ViewportError::IncompatibleBarSpacingLimits);
        }

        Ok(requested.clamp(min.min(max), max))
    }

    /// Returns the minimum spacing in pixels.
    pub const fn min(self) -> f64 {
        self.min
    }

    /// Returns the explicit maximum, or None for the width-derived default.
    pub const fn max(self) -> Option<f64> {
        self.max
    }
}
