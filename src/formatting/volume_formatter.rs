use super::{LocaleProfile, NumberFormat, PriceFormatError};

const MAX_PRECISION: u8 = 16;
const THOUSAND: f64 = 1_000.0;
const MILLION: f64 = 1_000_000.0;
const BILLION: f64 = 1_000_000_000.0;
const TRILLION: f64 = 1_000_000_000_000.0;

/// Formats chart volume with compact K, M, B, and T suffixes.
///
/// Trailing fractional zeroes are removed. Thresholds and carry rounding follow
/// the public Lightweight Charts v5.3.0 volume formatter through billions; the
/// trillion suffix extends the same progression for larger finite values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct VolumeFormatter {
    precision: u8,
    number_format: NumberFormat,
}

impl VolumeFormatter {
    /// Creates a volume formatter with the requested maximum decimal precision.
    pub fn new(precision: u8) -> Result<Self, PriceFormatError> {
        if precision > MAX_PRECISION {
            return Err(PriceFormatError::InvalidPrecision);
        }
        Ok(Self {
            precision,
            number_format: NumberFormat::default(),
        })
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

    /// Returns the maximum number of fractional digits.
    pub const fn precision(self) -> u8 {
        self.precision
    }

    /// Formats a finite volume value using a compact magnitude suffix.
    pub fn format(self, volume: f64) -> Result<String, PriceFormatError> {
        if !volume.is_finite() {
            return Err(PriceFormatError::NonFiniteValue);
        }

        let sign = if volume < 0.0 { "-" } else { "" };
        let absolute = volume.abs();
        let (scaled, suffix) = compact_value(absolute);
        let formatted = self
            .number_format
            .format_fixed(scaled, usize::from(self.precision));
        let trimmed = trim_fractional_zeroes(&formatted, self.number_format.decimal_separator());
        let normalized_sign = trimmed.strip_prefix('\u{2212}').unwrap_or(&trimmed);

        Ok(format!("{sign}{normalized_sign}{suffix}"))
    }

    /// Formats volume tick marks in input order with shared precision.
    pub fn format_tickmarks(self, values: &[f64]) -> Result<Vec<String>, PriceFormatError> {
        values.iter().map(|value| self.format(*value)).collect()
    }
}

fn compact_value(value: f64) -> (f64, &'static str) {
    if value < 995.0 {
        (value, "")
    } else if value < 999_995.0 {
        (value / THOUSAND, "K")
    } else if value < 999_999_995.0 {
        (round_to_increment(value, THOUSAND) / MILLION, "M")
    } else if value < 999_999_999_995.0 {
        (round_to_increment(value, MILLION) / BILLION, "B")
    } else {
        (round_to_increment(value, BILLION) / TRILLION, "T")
    }
}

fn round_to_increment(value: f64, increment: f64) -> f64 {
    let units = value / increment;
    if units.is_finite() {
        let rounded = units.round() * increment;
        if rounded.is_finite() {
            return rounded;
        }
    }
    value
}

fn trim_fractional_zeroes(value: &str, decimal_separator: char) -> String {
    let Some((integer, fraction)) = value.split_once(decimal_separator) else {
        return value.to_owned();
    };
    let fraction = fraction.trim_end_matches('0');
    if fraction.is_empty() {
        integer.to_owned()
    } else {
        format!("{integer}{decimal_separator}{fraction}")
    }
}
