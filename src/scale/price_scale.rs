use super::{
    LogarithmicFormula, PriceCoordinate, PriceScaleError, PriceScaleMargins, PriceScaleMode,
    PriceScaleOptions, PriceScaleRange, PriceTransform,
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

        let margins = options.margins();
        let internal_height = height * (1.0 - margins.top() - margins.bottom());
        if !internal_height.is_finite() || internal_height <= 1.0 {
            return Err(PriceScaleError::InsufficientInternalHeight);
        }

        Ok(Self {
            height,
            range,
            mode: options.mode(),
            logarithmic_formula,
            margins,
            inverted: options.is_inverted(),
        })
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

        let logical = transform.to_logical(price)?;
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

        let inverted_coordinate = if self.inverted {
            coordinate.get()
        } else {
            self.height - 1.0 - coordinate.get()
        };
        let logical = self.range.min()
            + self.range.span()
                * ((inverted_coordinate - self.bottom_margin_px())
                    / (self.internal_height() - 1.0));

        transform.from_logical(logical)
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

    /// Returns whether larger logical prices map toward the bottom of the plot.
    pub const fn is_inverted(&self) -> bool {
        self.inverted
    }

    fn validate_transform(&self, transform: &PriceTransform) -> Result<(), PriceScaleError> {
        if transform.mode() != self.mode {
            return Err(PriceScaleError::TransformModeMismatch);
        }
        if transform.logarithmic_formula() != self.logarithmic_formula {
            return Err(PriceScaleError::MismatchedLogarithmicFormula);
        }
        Ok(())
    }

    fn internal_height(&self) -> f64 {
        self.height * (1.0 - self.margins.top() - self.margins.bottom())
    }

    fn bottom_margin_px(&self) -> f64 {
        let margin = if self.inverted {
            self.margins.top()
        } else {
            self.margins.bottom()
        };
        margin * self.height
    }
}
