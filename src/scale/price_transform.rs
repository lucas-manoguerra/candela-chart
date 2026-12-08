use super::{PriceRangeBounds, PriceScaleError, PriceScaleMode, PriceScaleRangeBounds};

const DEFAULT_LOGICAL_OFFSET: f64 = 4.0;
const DEFAULT_COORDINATE_OFFSET: f64 = 0.0001;
const LOG_ZERO_THRESHOLD: f64 = 1.0e-15;

/// Range-dependent parameters for the signed logarithmic transformation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogarithmicFormula {
    logical_offset: f64,
    coordinate_offset: f64,
}

impl LogarithmicFormula {
    /// Derives the same logarithmic offsets used by Lightweight Charts v5.3.0.
    pub fn for_range(range: PriceRangeBounds) -> Self {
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

    /// Returns the logical offset used before logarithmic conversion.
    pub const fn logical_offset(self) -> f64 {
        self.logical_offset
    }

    /// Returns the coordinate offset added before taking the logarithm.
    pub const fn coordinate_offset(self) -> f64 {
        self.coordinate_offset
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

/// Per-series conversion between raw prices and shared price-scale logical values.
///
/// Percentage and indexed modes carry the reference value of one series. A
/// shared PriceScale can therefore map several series with different references.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceTransform {
    mode: PriceScaleMode,
    base_value: Option<f64>,
    logarithmic_formula: Option<LogarithmicFormula>,
}

impl PriceTransform {
    /// Creates an identity transform for raw prices.
    pub const fn normal() -> Self {
        Self {
            mode: PriceScaleMode::Normal,
            base_value: None,
            logarithmic_formula: None,
        }
    }

    /// Creates a logarithmic transform using a formula shared by the price scale.
    pub const fn logarithmic(formula: LogarithmicFormula) -> Self {
        Self {
            mode: PriceScaleMode::Logarithmic,
            base_value: None,
            logarithmic_formula: Some(formula),
        }
    }

    /// Creates a percentage transform for one series reference value.
    pub fn percentage(base_value: f64) -> Result<Self, PriceScaleError> {
        validate_base_value(base_value)?;
        Ok(Self {
            mode: PriceScaleMode::Percentage,
            base_value: Some(base_value),
            logarithmic_formula: None,
        })
    }

    /// Creates an indexed-to-100 transform for one series reference value.
    pub fn indexed_to_100(base_value: f64) -> Result<Self, PriceScaleError> {
        validate_base_value(base_value)?;
        Ok(Self {
            mode: PriceScaleMode::IndexedTo100,
            base_value: Some(base_value),
            logarithmic_formula: None,
        })
    }

    /// Converts one raw price into the logical coordinate space of the scale.
    pub fn to_logical(self, price: f64) -> Result<f64, PriceScaleError> {
        if !price.is_finite() {
            return Err(PriceScaleError::NonFinitePrice);
        }

        let logical = match self.mode {
            PriceScaleMode::Normal => price,
            PriceScaleMode::Logarithmic => self
                .logarithmic_formula
                .ok_or(PriceScaleError::MissingLogarithmicFormula)?
                .to_log(price),
            PriceScaleMode::Percentage => {
                let base = self.base_value.ok_or(PriceScaleError::InvalidBaseValue)?;
                100.0 * (price - base) / base.abs()
            }
            PriceScaleMode::IndexedTo100 => {
                let base = self.base_value.ok_or(PriceScaleError::InvalidBaseValue)?;
                100.0 * (price - base) / base.abs() + signed_index_origin(base)
            }
        };

        if logical.is_finite() {
            Ok(logical)
        } else {
            Err(PriceScaleError::NonFiniteResult)
        }
    }

    /// Converts one logical scale value back to the raw price of this series.
    pub fn from_logical(self, logical: f64) -> Result<f64, PriceScaleError> {
        if !logical.is_finite() {
            return Err(PriceScaleError::NonFiniteResult);
        }

        let price = match self.mode {
            PriceScaleMode::Normal => logical,
            PriceScaleMode::Logarithmic => {
                return self
                    .logarithmic_formula
                    .ok_or(PriceScaleError::MissingLogarithmicFormula)?
                    .decode_log(logical);
            }
            PriceScaleMode::Percentage => {
                let base = self.base_value.ok_or(PriceScaleError::InvalidBaseValue)?;
                base + logical / 100.0 * base.abs()
            }
            PriceScaleMode::IndexedTo100 => {
                let base = self.base_value.ok_or(PriceScaleError::InvalidBaseValue)?;
                // Keep the inverse algebraically consistent for negative bases.
                base + (logical - signed_index_origin(base)) / 100.0 * base.abs()
            }
        };

        if price.is_finite() {
            Ok(price)
        } else {
            Err(PriceScaleError::NonFiniteResult)
        }
    }

    /// Transforms raw inclusive bounds into this series' logical scale space.
    pub fn transform_bounds(
        self,
        bounds: PriceRangeBounds,
    ) -> Result<PriceScaleRangeBounds, PriceScaleError> {
        PriceScaleRangeBounds::new(
            self.to_logical(bounds.min())?,
            self.to_logical(bounds.max())?,
        )
    }

    /// Returns the logarithmic formula used by this series, if applicable.
    pub const fn logarithmic_formula(self) -> Option<LogarithmicFormula> {
        self.logarithmic_formula
    }

    /// Returns the selected mathematical transform mode.
    pub const fn mode(self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the optional per-series reference value.
    pub const fn base_value(self) -> Option<f64> {
        self.base_value
    }
}

fn validate_base_value(base_value: f64) -> Result<(), PriceScaleError> {
    if !base_value.is_finite() || base_value == 0.0 {
        return Err(PriceScaleError::InvalidBaseValue);
    }
    Ok(())
}

fn signed_index_origin(base_value: f64) -> f64 {
    if base_value < 0.0 { -100.0 } else { 100.0 }
}
