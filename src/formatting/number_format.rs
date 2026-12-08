use super::PriceFormatError;

/// Separators and grouping rules used when rendering a decimal number.
///
/// This type deliberately accepts explicit symbols rather than locale names.
/// Locale-to-symbol resolution belongs to a higher-level localization layer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NumberFormat {
    decimal_separator: char,
    grouping_separator: Option<char>,
    grouping_size: usize,
}

impl NumberFormat {
    /// Creates a number format with explicit decimal and optional grouping separators.
    pub fn new(
        decimal_separator: char,
        grouping_separator: Option<char>,
        grouping_size: usize,
    ) -> Result<Self, PriceFormatError> {
        if !(1..=9).contains(&grouping_size) {
            return Err(PriceFormatError::InvalidGroupingSize);
        }
        if !is_valid_separator(decimal_separator)
            || grouping_separator.is_some_and(|separator| !is_valid_separator(separator))
        {
            return Err(PriceFormatError::InvalidSeparator);
        }
        if grouping_separator == Some(decimal_separator) {
            return Err(PriceFormatError::AmbiguousSeparators);
        }

        Ok(Self {
            decimal_separator,
            grouping_separator,
            grouping_size,
        })
    }

    /// Returns the decimal separator.
    pub const fn decimal_separator(self) -> char {
        self.decimal_separator
    }

    /// Returns the optional integer grouping separator.
    pub const fn grouping_separator(self) -> Option<char> {
        self.grouping_separator
    }

    /// Returns the number of digits in each integer group.
    pub const fn grouping_size(self) -> usize {
        self.grouping_size
    }

    pub(super) fn format_fixed(self, value: f64, precision: usize) -> String {
        let raw = format!("{value:.precision$}");
        let (integer, fraction) = raw
            .split_once('.')
            .map_or((raw.as_str(), None), |(integer, fraction)| {
                (integer, Some(fraction))
            });

        let mut output = String::with_capacity(raw.len() + raw.len() / self.grouping_size);
        let (sign, digits) = integer
            .strip_prefix('-')
            .map_or(("", integer), |digits| ("\u{2212}", digits));
        output.push_str(sign);

        if let Some(separator) = self.grouping_separator {
            let mut grouped =
                String::with_capacity(digits.len() + digits.len() / self.grouping_size);
            for (index, digit) in digits.chars().rev().enumerate() {
                if index > 0 && index % self.grouping_size == 0 {
                    grouped.push(separator);
                }
                grouped.push(digit);
            }
            output.extend(grouped.chars().rev());
        } else {
            output.push_str(digits);
        }

        if let Some(fraction) = fraction {
            output.push(self.decimal_separator);
            output.push_str(fraction);
        }
        output
    }
}

impl Default for NumberFormat {
    fn default() -> Self {
        Self {
            decimal_separator: '.',
            grouping_separator: None,
            grouping_size: 3,
        }
    }
}

fn is_valid_separator(separator: char) -> bool {
    !separator.is_ascii_digit() && !matches!(separator, '+' | '-' | '\u{2212}')
}
