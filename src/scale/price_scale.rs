use super::{PriceCoordinate, PriceRange, PriceScaleError, PriceScaleMode, PriceScaleOptions};

const DEFAULT_LOGICAL_OFFSET: f64 = 4.0;
const DEFAULT_COORDINATE_OFFSET: f64 = 0.0001;
const LOG_ZERO_THRESHOLD: f64 = 1.0e-15;

/// Read-only vertical mapping between raw prices and plot-local pixel coordinates.
///
/// The supplied range is expressed in raw price units. Internally, the scale
/// transforms its endpoints according to the selected mode before mapping them
/// into the drawable height. Coordinates are not clamped to the plot bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScale {
    height: f64,
    range: PriceRange,
    logical_min: f64,
    logical_max: f64,
    mode: PriceScaleMode,
    margins: super::PriceScaleMargins,
    inverted: bool,
    base_value: Option<f64>,
    log_formula: LogFormula,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct LogFormula {
    logical_offset: f64,
    coordinate_offset: f64,
}

impl PriceScale {
    /// Creates a price scale over a raw price range and validated options.
    pub fn new(
        height: f64,
        range: PriceRange,
        options: PriceScaleOptions,
    ) -> Result<Self, PriceScaleError> {
        if !height.is_finite() {
            return Err(PriceScaleError::NonFiniteHeight);
        }
        if height <= 0.0 {
            return Err(PriceScaleError::NonPositiveHeight);
        }

        let margins = options.margins();
        let internal_height = height * (1.0 - margins.top() - margins.bottom());
        if !internal_height.is_finite() || internal_height <= 1.0 {
            return Err(PriceScaleError::InsufficientInternalHeight);
        }

        let base_value = match options.mode() {
            PriceScaleMode::Percentage | PriceScaleMode::IndexedTo100 => {
                let base = options
                    .base_value()
                    .ok_or(PriceScaleError::MissingBaseValue)?;
                if !base.is_finite() || base == 0.0 {
                    return Err(PriceScaleError::InvalidBaseValue);
                }
                Some(base)
            }
            _ => options.base_value(),
        };

        if base_value.is_some_and(|base| !base.is_finite()) {
            return Err(PriceScaleError::InvalidBaseValue);
        }

        let log_formula = LogFormula::for_range(range);
        let logical_min = transform_price(range.min(), options.mode(), base_value, log_formula)?;
        let logical_max = transform_price(range.max(), options.mode(), base_value, log_formula)?;
        let logical_span = logical_max - logical_min;

        if !logical_span.is_finite() || logical_span <= 0.0 {
            return Err(PriceScaleError::NonFiniteResult);
        }

        Ok(Self {
            height,
            range,
            logical_min,
            logical_max,
            mode: options.mode(),
            margins,
            inverted: options.is_inverted(),
            base_value,
            log_formula,
        })
    }

    /// Maps a raw price to its plot-local vertical coordinate.
    ///
    /// Values outside the configured price range extrapolate beyond the plot;
    /// this method deliberately does not clamp them.
    pub fn price_to_coordinate(&self, price: f64) -> Result<PriceCoordinate, PriceScaleError> {
        if !price.is_finite() {
            return Err(PriceScaleError::NonFinitePrice);
        }

        let logical = transform_price(price, self.mode, self.base_value, self.log_formula)?;
        let span = self.logical_max - self.logical_min;
        let internal_height = self.internal_height();
        let bottom_margin = self.bottom_margin_px();
        let inverted_coordinate =
            bottom_margin + (internal_height - 1.0) * (logical - self.logical_min) / span;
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

    /// Maps a plot-local vertical coordinate back to a raw price.
    pub fn coordinate_to_price(&self, coordinate: PriceCoordinate) -> Result<f64, PriceScaleError> {
        let inverted_coordinate = if self.inverted {
            coordinate.get()
        } else {
            self.height - 1.0 - coordinate.get()
        };
        let bottom_margin = self.bottom_margin_px();
        let ratio = (inverted_coordinate - bottom_margin) / (self.internal_height() - 1.0);
        let logical = self.logical_min + (self.logical_max - self.logical_min) * ratio;
        let price = inverse_transform_price(logical, self.mode, self.base_value, self.log_formula)?;

        if price.is_finite() {
            Ok(price)
        } else {
            Err(PriceScaleError::NonFiniteResult)
        }
    }

    /// Returns the raw price range used to construct the scale.
    pub const fn range(&self) -> PriceRange {
        self.range
    }

    /// Returns the selected mathematical scale mode.
    pub const fn mode(&self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the total plot height in pixels.
    pub const fn height(&self) -> f64 {
        self.height
    }

    /// Returns the configured proportional margins.
    pub const fn margins(&self) -> super::PriceScaleMargins {
        self.margins
    }

    /// Returns whether larger prices map toward the bottom of the plot.
    pub const fn is_inverted(&self) -> bool {
        self.inverted
    }

    /// Returns the transformed range used by the coordinate transform.
    pub const fn logical_range(&self) -> (f64, f64) {
        (self.logical_min, self.logical_max)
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

impl LogFormula {
    fn for_range(range: PriceRange) -> Self {
        let difference = range.span();
        if difference >= 1.0 || difference < LOG_ZERO_THRESHOLD {
            return Self {
                logical_offset: DEFAULT_LOGICAL_OFFSET,
                coordinate_offset: DEFAULT_COORDINATE_OFFSET,
            };
        }

        let digits = difference.log10().abs().ceil();
        let logical_offset = DEFAULT_LOGICAL_OFFSET + digits;
        Self {
            logical_offset,
            coordinate_offset: 10.0_f64.powf(-logical_offset),
        }
    }

    fn to_log(self, price: f64) -> f64 {
        let magnitude = price.abs();
        if magnitude < LOG_ZERO_THRESHOLD {
            return 0.0;
        }

        let logical = (magnitude + self.coordinate_offset).log10() + self.logical_offset;
        if price < 0.0 { -logical } else { logical }
    }

    fn decode_log(self, logical: f64) -> Result<f64, PriceScaleError> {
        let magnitude = logical.abs();
        if magnitude < LOG_ZERO_THRESHOLD {
            return Ok(0.0);
        }

        let price = 10.0_f64.powf(magnitude - self.logical_offset) - self.coordinate_offset;
        let price = if logical < 0.0 { -price } else { price };
        if price.is_finite() {
            Ok(price)
        } else {
            Err(PriceScaleError::NonFiniteResult)
        }
    }
}

fn transform_price(
    price: f64,
    mode: PriceScaleMode,
    base_value: Option<f64>,
    log_formula: LogFormula,
) -> Result<f64, PriceScaleError> {
    let transformed = match mode {
        PriceScaleMode::Normal => price,
        PriceScaleMode::Logarithmic => log_formula.to_log(price),
        PriceScaleMode::Percentage => {
            let base = base_value.ok_or(PriceScaleError::MissingBaseValue)?;
            100.0 * (price - base) / base.abs()
        }
        PriceScaleMode::IndexedTo100 => {
            let base = base_value.ok_or(PriceScaleError::MissingBaseValue)?;
            // Keep the signed 100 origin for negative reference values.
            100.0 * (price - base) / base.abs() + if base < 0.0 { -100.0 } else { 100.0 }
        }
    };

    if transformed.is_finite() {
        Ok(transformed)
    } else {
        Err(PriceScaleError::NonFiniteResult)
    }
}

fn inverse_transform_price(
    logical: f64,
    mode: PriceScaleMode,
    base_value: Option<f64>,
    log_formula: LogFormula,
) -> Result<f64, PriceScaleError> {
    let price = match mode {
        PriceScaleMode::Normal => logical,
        PriceScaleMode::Logarithmic => return log_formula.decode_log(logical),
        PriceScaleMode::Percentage => {
            let base = base_value.ok_or(PriceScaleError::MissingBaseValue)?;
            base + logical / 100.0 * base.abs()
        }
        PriceScaleMode::IndexedTo100 => {
            let base = base_value.ok_or(PriceScaleError::MissingBaseValue)?;
            // Use the algebraic inverse to keep negative-base mappings reversible.
            base + (logical - if base < 0.0 { -100.0 } else { 100.0 }) / 100.0 * base.abs()
        }
    };

    if price.is_finite() {
        Ok(price)
    } else {
        Err(PriceScaleError::NonFiniteResult)
    }
}
