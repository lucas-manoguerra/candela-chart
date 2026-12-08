use super::{LocaleProfile, NumberFormat, PriceFormatError};

const MAX_DECIMAL_PRECISION: u8 = 16;
const MAX_EXACT_INTEGER: f64 = 9_007_199_254_740_992.0;

/// Formats chart prices using a minimum movement and decimal precision.
///
/// The formatter rounds values to the nearest configured minimum movement,
/// then renders a fixed number of fractional digits. It is intended for chart
/// labels and is not an exact representation for accounting or order execution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceFormatter {
    min_move: f64,
    precision: u8,
    number_format: NumberFormat,
}

impl PriceFormatter {
    /// Creates a formatter whose decimal precision is inferred from `min_move`.
    pub fn new(min_move: f64) -> Result<Self, PriceFormatError> {
        let precision = decimal_precision(min_move)?;
        Ok(Self {
            min_move,
            precision,
            number_format: NumberFormat::default(),
        })
    }

    /// Overrides the inferred precision while retaining the minimum movement.
    pub fn with_precision(mut self, precision: u8) -> Result<Self, PriceFormatError> {
        if precision > MAX_DECIMAL_PRECISION {
            return Err(PriceFormatError::InvalidPrecision);
        }
        if precision < decimal_precision(self.min_move)? {
            return Err(PriceFormatError::PrecisionBelowMinMove);
        }
        self.precision = precision;
        Ok(self)
    }

    /// Sets explicit decimal and integer grouping separators.
    pub const fn with_number_format(mut self, number_format: NumberFormat) -> Self {
        self.number_format = number_format;
        self
    }

    /// Applies a built-in locale profile for decimal and grouping symbols.
    pub fn with_locale(self, locale: LocaleProfile) -> Self {
        self.with_number_format(locale.number_format())
    }

    /// Returns the configured minimum price movement.
    pub const fn min_move(self) -> f64 {
        self.min_move
    }

    /// Returns the number of fractional digits used for output.
    pub const fn precision(self) -> u8 {
        self.precision
    }

    /// Formats a collection of tick marks using this formatter's shared precision.
    ///
    /// The returned strings preserve input order. Precision is not inferred from
    /// the collection; configure it once with `with_precision` when needed.
    pub fn format_tickmarks(self, values: &[f64]) -> Result<Vec<String>, PriceFormatError> {
        values.iter().map(|value| self.format(*value)).collect()
    }

    /// Formats a finite price, rounded to the nearest minimum movement.
    pub fn format(self, value: f64) -> Result<String, PriceFormatError> {
        if !value.is_finite() {
            return Err(PriceFormatError::NonFiniteValue);
        }

        let rounded = round_to_min_move(value, self.min_move)?;
        let normalized = if rounded == 0.0 { 0.0 } else { rounded };
        let formatted = self
            .number_format
            .format_fixed(normalized, usize::from(self.precision));
        Ok(formatted)
    }
}

fn decimal_precision(min_move: f64) -> Result<u8, PriceFormatError> {
    if !min_move.is_finite() || min_move <= 0.0 {
        return Err(PriceFormatError::InvalidMinMove);
    }

    let scientific = format!("{min_move:e}");
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("scientific float formatting always includes an exponent");
    let fractional_digits = mantissa
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.len());
    let exponent = exponent
        .parse::<i32>()
        .expect("scientific float formatting emits an integer exponent");
    let precision = (fractional_digits as i32 - exponent).max(0);

    if precision > i32::from(MAX_DECIMAL_PRECISION) {
        return Err(PriceFormatError::UnsupportedMinMovePrecision);
    }
    Ok(precision as u8)
}

fn round_to_min_move(value: f64, min_move: f64) -> Result<f64, PriceFormatError> {
    let units = value / min_move;
    if !units.is_finite() || units.abs() > MAX_EXACT_INTEGER {
        // At this magnitude the f64 input cannot resolve individual min-move
        // steps. Avoid overflowing the quotient or inventing false precision.
        return Ok(value);
    }

    let rounded = units.round() * min_move;
    if rounded.is_finite() {
        Ok(rounded)
    } else {
        Err(PriceFormatError::RoundingOverflow)
    }
}
