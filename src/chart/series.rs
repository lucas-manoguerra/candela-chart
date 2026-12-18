use super::SeriesHandle;
/// Built-in series families supported by the chart model.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SeriesKind {
    Candlestick,
    Bar,
    Line,
    Area,
    Baseline,
    Histogram,
}
/// Storage contract selected when a series is created.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SeriesValueKind {
    Scalar,
    Volume,
    Ohlc,
}
impl SeriesKind {
    pub(crate) const fn accepts(self, value_kind: SeriesValueKind) -> bool {
        match self {
            Self::Candlestick | Self::Bar => matches!(value_kind, SeriesValueKind::Ohlc),
            Self::Line | Self::Area | Self::Baseline => {
                matches!(value_kind, SeriesValueKind::Scalar)
            }
            Self::Histogram => matches!(
                value_kind,
                SeriesValueKind::Scalar | SeriesValueKind::Volume
            ),
        }
    }
}
/// Immutable public description of a chart-owned series.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SeriesDefinition {
    handle: SeriesHandle,
    kind: SeriesKind,
    value_kind: SeriesValueKind,
    order: usize,
    visible: bool,
}
impl SeriesDefinition {
    pub(crate) const fn new(
        handle: SeriesHandle,
        kind: SeriesKind,
        value_kind: SeriesValueKind,
        order: usize,
    ) -> Self {
        Self {
            handle,
            kind,
            value_kind,
            order,
            visible: true,
        }
    }
    pub const fn handle(self) -> SeriesHandle {
        self.handle
    }
    pub const fn kind(self) -> SeriesKind {
        self.kind
    }
    pub const fn value_kind(self) -> SeriesValueKind {
        self.value_kind
    }
    pub const fn order(self) -> usize {
        self.order
    }
    pub const fn is_visible(self) -> bool {
        self.visible
    }
    pub(crate) const fn with_visibility(self, visible: bool) -> Self {
        Self { visible, ..self }
    }
    pub(crate) const fn with_order(self, order: usize) -> Self {
        Self { order, ..self }
    }
}

/// Typed replacement payload for one built-in series data buffer.
#[derive(Clone, Debug, PartialEq)]
pub enum SeriesDataInput {
    Scalar(Vec<crate::data::Observation<crate::values::FiniteValue>>),
    Volume(Vec<crate::data::Observation<crate::values::VolumeValue>>),
    Ohlc(Vec<crate::data::Observation<crate::values::Ohlc>>),
}

/// Typed latest-point update for one built-in series.
#[derive(Clone, Debug, PartialEq)]
pub enum SeriesUpdateInput {
    Scalar(crate::data::Observation<crate::values::FiniteValue>),
    Volume(crate::data::Observation<crate::values::VolumeValue>),
    Ohlc(crate::data::Observation<crate::values::Ohlc>),
}

/// Associates one latest-point update with its chart-owned series handle.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesUpdate {
    handle: SeriesHandle,
    input: SeriesUpdateInput,
}

impl SeriesUpdate {
    pub fn new(handle: SeriesHandle, input: SeriesUpdateInput) -> Self {
        Self { handle, input }
    }

    pub fn scalar(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::FiniteValue>,
    ) -> Self {
        Self::new(handle, SeriesUpdateInput::Scalar(observation))
    }

    pub fn volume(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::VolumeValue>,
    ) -> Self {
        Self::new(handle, SeriesUpdateInput::Volume(observation))
    }

    pub fn ohlc(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::Ohlc>,
    ) -> Self {
        Self::new(handle, SeriesUpdateInput::Ohlc(observation))
    }

    pub const fn handle(&self) -> SeriesHandle {
        self.handle
    }

    pub const fn time(&self) -> crate::time::TimePoint {
        match &self.input {
            SeriesUpdateInput::Scalar(point) => point.time(),
            SeriesUpdateInput::Volume(point) => point.time(),
            SeriesUpdateInput::Ohlc(point) => point.time(),
        }
    }

    pub fn input(self) -> SeriesUpdateInput {
        self.input
    }
}

/// Typed historical correction for one built-in series.
#[derive(Clone, Debug, PartialEq)]
pub enum SeriesHistoricalUpdateInput {
    Scalar(crate::data::Observation<crate::values::FiniteValue>),
    Volume(crate::data::Observation<crate::values::VolumeValue>),
    Ohlc(crate::data::Observation<crate::values::Ohlc>),
}

/// Associates one historical correction with its chart-owned series handle.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesHistoricalUpdate {
    handle: SeriesHandle,
    input: SeriesHistoricalUpdateInput,
}

impl SeriesHistoricalUpdate {
    pub fn new(handle: SeriesHandle, input: SeriesHistoricalUpdateInput) -> Self {
        Self { handle, input }
    }

    pub fn scalar(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::FiniteValue>,
    ) -> Self {
        Self::new(handle, SeriesHistoricalUpdateInput::Scalar(observation))
    }

    pub fn volume(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::VolumeValue>,
    ) -> Self {
        Self::new(handle, SeriesHistoricalUpdateInput::Volume(observation))
    }

    pub fn ohlc(
        handle: SeriesHandle,
        observation: crate::data::Observation<crate::values::Ohlc>,
    ) -> Self {
        Self::new(handle, SeriesHistoricalUpdateInput::Ohlc(observation))
    }

    pub const fn handle(&self) -> SeriesHandle {
        self.handle
    }

    pub const fn time(&self) -> crate::time::TimePoint {
        match &self.input {
            SeriesHistoricalUpdateInput::Scalar(point) => point.time(),
            SeriesHistoricalUpdateInput::Volume(point) => point.time(),
            SeriesHistoricalUpdateInput::Ohlc(point) => point.time(),
        }
    }

    pub fn input(self) -> SeriesHistoricalUpdateInput {
        self.input
    }
}

/// Associates a complete data replacement with its chart-owned series handle.
#[derive(Clone, Debug, PartialEq)]
pub struct SeriesDataReplacement {
    handle: SeriesHandle,
    data: SeriesDataInput,
}

impl SeriesDataReplacement {
    pub fn new(handle: SeriesHandle, data: SeriesDataInput) -> Self {
        Self { handle, data }
    }

    pub fn scalar(
        handle: SeriesHandle,
        observations: Vec<crate::data::Observation<crate::values::FiniteValue>>,
    ) -> Self {
        Self::new(handle, SeriesDataInput::Scalar(observations))
    }

    pub fn volume(
        handle: SeriesHandle,
        observations: Vec<crate::data::Observation<crate::values::VolumeValue>>,
    ) -> Self {
        Self::new(handle, SeriesDataInput::Volume(observations))
    }

    pub fn ohlc(
        handle: SeriesHandle,
        observations: Vec<crate::data::Observation<crate::values::Ohlc>>,
    ) -> Self {
        Self::new(handle, SeriesDataInput::Ohlc(observations))
    }

    pub const fn handle(&self) -> SeriesHandle {
        self.handle
    }

    pub fn data(self) -> SeriesDataInput {
        self.data
    }
}
