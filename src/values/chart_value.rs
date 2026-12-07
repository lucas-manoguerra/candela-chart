use crate::data::DataError;

/// A value that can be stored in a chart series.
///
/// Implementations must reject values that cannot be represented safely by
/// chart coordinate calculations. This trait does not define trading or P&L
/// arithmetic.
pub trait ChartValue: Clone {
    fn validate(&self) -> Result<(), DataError>;
}
