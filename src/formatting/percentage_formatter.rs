use super::{LocaleProfile, NumberFormat, PriceFormatError, PriceFormatter};

const DEFAULT_MIN_MOVE: f64 = 0.01;

/// Formats percentage values with fixed decimal precision and a `%` suffix.
///
/// Values are already expressed in percentage points: `1.5` is rendered as
/// `1.50%`, not multiplied by 100. The default precision matches the chart
/// reference's default percentage formatter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PercentageFormatter {
    price: PriceFormatter,
}

impl PercentageFormatter {
    /// Creates a percentage formatter with two decimal places.
    pub fn new() -> Self {
        Self {
            price: PriceFormatter::new(DEFAULT_MIN_MOVE)
                .expect("the default percentage minimum movement is valid"),
        }
    }

    /// Overrides the displayed precision without hiding the default 0.01 step.
    pub fn with_precision(mut self, precision: u8) -> Result<Self, PriceFormatError> {
        self.price = self.price.with_precision(precision)?;
        Ok(self)
    }

    /// Sets explicit decimal and integer grouping separators.
    pub const fn with_number_format(mut self, number_format: NumberFormat) -> Self {
        self.price = self.price.with_number_format(number_format);
        self
    }

    /// Applies a built-in locale profile for decimal and grouping symbols.
    pub fn with_locale(self, locale: LocaleProfile) -> Self {
        self.with_number_format(locale.number_format())
    }

    /// Returns the number of fractional digits used for output.
    pub const fn precision(self) -> u8 {
        self.price.precision()
    }

    /// Formats a percentage value and appends `%`.
    pub fn format(self, value: f64) -> Result<String, PriceFormatError> {
        Ok(format!("{}%", self.price.format(value)?))
    }

    /// Formats percentage tick marks in input order with shared precision.
    pub fn format_tickmarks(self, values: &[f64]) -> Result<Vec<String>, PriceFormatError> {
        values.iter().map(|value| self.format(*value)).collect()
    }
}

impl Default for PercentageFormatter {
    fn default() -> Self {
        Self::new()
    }
}
