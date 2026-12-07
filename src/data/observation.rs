use crate::{data::DataError, time::TimePoint, values::ChartValue};

/// One observation in a series. A missing value is an explicit whitespace
/// point that occupies a horizontal coordinate but is not plotted.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation<T> {
    time: TimePoint,
    value: Option<T>,
}

impl<T: ChartValue> Observation<T> {
    pub fn value(time: TimePoint, value: T) -> Result<Self, DataError> {
        value.validate()?;
        Ok(Self {
            time,
            value: Some(value),
        })
    }

    pub const fn whitespace(time: TimePoint) -> Self {
        Self { time, value: None }
    }
}

impl<T> Observation<T> {
    pub const fn time(&self) -> TimePoint {
        self.time
    }
    pub fn value_ref(&self) -> Option<&T> {
        self.value.as_ref()
    }
    pub fn into_value(self) -> Option<T> {
        self.value
    }
}
