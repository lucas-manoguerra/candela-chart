use super::PriceFormatError;

/// Separators and grouping rules used when rendering a decimal number.
///
/// The primary group is applied immediately left of the decimal point; the
/// secondary group is repeated for every group further to the left. Equal
/// sizes represent conventional Western grouping, while 3/2 represents
/// patterns such as `12,34,56,789`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NumberFormat {
    decimal_separator: char,
    grouping_separator: Option<char>,
    primary_grouping_size: usize,
    secondary_grouping_size: usize,
}

impl NumberFormat {
    /// Creates a number format with uniform integer grouping.
    pub fn new(
        decimal_separator: char,
        grouping_separator: Option<char>,
        grouping_size: usize,
    ) -> Result<Self, PriceFormatError> {
        Self::new_with_grouping_sizes(
            decimal_separator,
            grouping_separator,
            grouping_size,
            grouping_size,
        )
    }

    /// Creates a number format with independent primary and secondary groups.
    pub fn new_with_grouping_sizes(
        decimal_separator: char,
        grouping_separator: Option<char>,
        primary_grouping_size: usize,
        secondary_grouping_size: usize,
    ) -> Result<Self, PriceFormatError> {
        validate_grouping_size(primary_grouping_size)?;
        validate_grouping_size(secondary_grouping_size)?;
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
            primary_grouping_size,
            secondary_grouping_size,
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

    /// Returns the number of digits in the group nearest the decimal point.
    pub const fn grouping_size(self) -> usize {
        self.primary_grouping_size
    }

    /// Returns the number of digits in each group left of the primary group.
    pub const fn secondary_grouping_size(self) -> usize {
        self.secondary_grouping_size
    }

    pub(super) fn format_fixed(self, value: f64, precision: usize) -> String {
        let raw = format!("{value:.precision$}");
        let (integer, fraction) = raw
            .split_once('.')
            .map_or((raw.as_str(), None), |(integer, fraction)| {
                (integer, Some(fraction))
            });

        let mut output = String::with_capacity(raw.len() + raw.len() / self.primary_grouping_size);
        let (sign, digits) = integer
            .strip_prefix('-')
            .map_or(("", integer), |digits| ("\u{2212}", digits));
        output.push_str(sign);

        if let Some(separator) = self.grouping_separator {
            let mut grouped =
                String::with_capacity(digits.len() + digits.len() / self.primary_grouping_size);
            for (index, digit) in digits.chars().rev().enumerate() {
                if index == self.primary_grouping_size
                    || (index > self.primary_grouping_size
                        && (index - self.primary_grouping_size) % self.secondary_grouping_size == 0)
                {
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
            primary_grouping_size: 3,
            secondary_grouping_size: 3,
        }
    }
}

fn validate_grouping_size(size: usize) -> Result<(), PriceFormatError> {
    if !(1..=9).contains(&size) {
        return Err(PriceFormatError::InvalidGroupingSize);
    }
    Ok(())
}

fn is_valid_separator(separator: char) -> bool {
    !separator.is_ascii_digit() && !matches!(separator, '+' | '-' | '\u{2212}')
}
