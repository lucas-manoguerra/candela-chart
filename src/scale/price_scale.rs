use super::{
    LogarithmicFormula, PriceCoordinate, PriceScaleError, PriceScaleMargins, PriceScaleMode,
    PriceScaleOptions, PriceScalePixelMargins, PriceScaleRange, PriceTransform,
};

/// Immutable vertical pixel mapping shared by series with independent price transforms.
///
/// The range is expressed in logical price-scale space. Each series supplies its
/// own PriceTransform when converting to or from a raw price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScale {
    height: f64,
    range: PriceScaleRange,
    mode: PriceScaleMode,
    logarithmic_formula: Option<LogarithmicFormula>,
    margins: PriceScaleMargins,
    source_margins: PriceScalePixelMargins,
    align_labels: bool,
    inverted: bool,
}

impl PriceScale {
    /// Creates a shared coordinate scale over a transformed logical price range.
    pub fn new(
        height: f64,
        range: PriceScaleRange,
        options: PriceScaleOptions,
    ) -> Result<Self, PriceScaleError> {
        if !height.is_finite() {
            return Err(PriceScaleError::NonFiniteHeight);
        }
        if height <= 0.0 {
            return Err(PriceScaleError::NonPositiveHeight);
        }

        let logarithmic_formula = match (options.mode(), options.logarithmic_formula()) {
            (PriceScaleMode::Logarithmic, Some(formula)) => Some(formula),
            (PriceScaleMode::Logarithmic, None) => {
                return Err(PriceScaleError::MissingLogarithmicFormula);
            }
            (_, Some(_)) => return Err(PriceScaleError::UnexpectedLogarithmicFormula),
            (_, None) => None,
        };

        let scale = Self {
            height,
            range,
            mode: options.mode(),
            logarithmic_formula,
            margins: options.margins(),
            source_margins: options.source_margins(),
            align_labels: options.align_labels(),
            inverted: options.is_inverted(),
        };
        let internal_height = scale.internal_height();
        if !internal_height.is_finite() || internal_height <= 1.0 {
            return Err(PriceScaleError::InsufficientInternalHeight);
        }

        Ok(scale)
    }

    /// Maps a raw series price to its plot-local vertical coordinate.
    ///
    /// The supplied transform may differ between series sharing this scale.
    /// Values outside the configured logical range extrapolate without clamping.
    pub fn price_to_coordinate(
        &self,
        price: f64,
        transform: &PriceTransform,
    ) -> Result<PriceCoordinate, PriceScaleError> {
        self.validate_transform(transform)?;
        self.logical_to_coordinate(transform.to_logical(price)?)
    }

    /// Maps a value that is already expressed in the scale's logical space.
    ///
    /// This internal path avoids converting logical tick values back to raw
    /// prices and then transforming them again, which is lossy near the
    /// logarithmic zero threshold.
    pub(crate) fn logical_to_coordinate(
        &self,
        logical: f64,
    ) -> Result<PriceCoordinate, PriceScaleError> {
        if !logical.is_finite() {
            return Err(PriceScaleError::NonFiniteResult);
        }

        let internal_height = self.internal_height();
        let inverted_coordinate = self.bottom_margin_px()
            + (internal_height - 1.0) * (logical - self.range.min()) / self.range.span();
        let coordinate = if self.inverted {
            inverted_coordinate
        } else {
            self.height - 1.0 - inverted_coordinate
        };

        if !coordinate.is_finite() {
            return Err(PriceScaleError::NonFiniteResult);
        }
        PriceCoordinate::new(coordinate)
    }

    /// Maps a plot-local vertical coordinate back to a raw series price.
    pub fn coordinate_to_price(
        &self,
        coordinate: PriceCoordinate,
        transform: &PriceTransform,
    ) -> Result<f64, PriceScaleError> {
        self.validate_transform(transform)?;
        transform.from_logical(self.coordinate_to_logical(coordinate)?)
    }

    pub(crate) fn coordinate_to_logical(
        &self,
        coordinate: PriceCoordinate,
    ) -> Result<f64, PriceScaleError> {
        let inverted_coordinate = if self.inverted {
            coordinate.get()
        } else {
            self.height - 1.0 - coordinate.get()
        };
        let logical = self.range.min()
            + self.range.span()
                * ((inverted_coordinate - self.bottom_margin_px())
                    / (self.internal_height() - 1.0));
        if !logical.is_finite() {
            return Err(PriceScaleError::NonFiniteResult);
        }
        Ok(logical)
    }

    /// Returns the transformed logical range shared by all series.
    pub const fn range(&self) -> PriceScaleRange {
        self.range
    }

    /// Returns the transform mode shared by all series on this scale.
    pub const fn mode(&self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the total plot height in pixels.
    pub const fn height(&self) -> f64 {
        self.height
    }

    /// Returns the configured proportional margins.
    pub const fn margins(&self) -> PriceScaleMargins {
        self.margins
    }

    /// Returns additional source-provided pixel margins.
    pub const fn source_margins(&self) -> PriceScalePixelMargins {
        self.source_margins
    }

    /// Returns whether visible, non-fixed price-axis labels should be aligned.
    pub const fn align_labels(&self) -> bool {
        self.align_labels
    }
    /// Returns whether larger logical prices map toward the bottom of the plot.
    pub const fn is_inverted(&self) -> bool {
        self.inverted
    }

    pub(crate) fn validate_transform(
        &self,
        transform: &PriceTransform,
    ) -> Result<(), PriceScaleError> {
        if transform.mode() != self.mode {
            return Err(PriceScaleError::TransformModeMismatch);
        }
        if transform.logarithmic_formula() != self.logarithmic_formula {
            return Err(PriceScaleError::MismatchedLogarithmicFormula);
        }
        Ok(())
    }

    pub(crate) fn internal_height(&self) -> f64 {
        self.height - self.top_margin_px() - self.bottom_margin_px()
    }

    fn top_margin_px(&self) -> f64 {
        let scale_margin = if self.inverted {
            self.margins.bottom()
        } else {
            self.margins.top()
        };
        let source_margin = if self.inverted {
            self.source_margins.below()
        } else {
            self.source_margins.above()
        };
        scale_margin * self.height + source_margin
    }

    fn bottom_margin_px(&self) -> f64 {
        let scale_margin = if self.inverted {
            self.margins.top()
        } else {
            self.margins.bottom()
        };
        let source_margin = if self.inverted {
            self.source_margins.above()
        } else {
            self.source_margins.below()
        };
        scale_margin * self.height + source_margin
    }
}
