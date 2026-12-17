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
    pub(crate) const fn with_order(self, order: usize) -> Self {
        Self { order, ..self }
    }
}
