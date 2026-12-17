use super::SeriesHandle;
use crate::data::LogicalIndex;

/// Semantic category of a successful chart data mutation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChartDataChangeKind {
    /// Replaces one or more complete series buffers.
    FullReplacement,
    /// Appends or replaces the latest observation in one or more series.
    IncrementalUpdate,
    /// Inserts or replaces historical observations.
    HistoricalCorrection,
    /// Removes observations from the tail of one or more series.
    Truncation,
    /// Removes a series and its data from the chart.
    SeriesRemoval,
}

/// Inclusive logical interval affected by a data mutation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogicalRange {
    from: LogicalIndex,
    to: LogicalIndex,
}

impl LogicalRange {
    pub const fn new(from: LogicalIndex, to: LogicalIndex) -> Option<Self> {
        if from.get() <= to.get() {
            Some(Self { from, to })
        } else {
            None
        }
    }

    pub const fn from(self) -> LogicalIndex {
        self.from
    }

    pub const fn to(self) -> LogicalIndex {
        self.to
    }
}

/// Immutable notification emitted after a data mutation has been published.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChartDataChange {
    revision: u64,
    kind: ChartDataChangeKind,
    series: Vec<SeriesHandle>,
    logical_range: Option<LogicalRange>,
}

impl ChartDataChange {
    pub(crate) fn new(
        revision: u64,
        kind: ChartDataChangeKind,
        series: Vec<SeriesHandle>,
        logical_range: Option<LogicalRange>,
    ) -> Self {
        Self {
            revision,
            kind,
            series,
            logical_range,
        }
    }

    pub const fn revision(&self) -> u64 {
        self.revision
    }

    pub const fn kind(&self) -> ChartDataChangeKind {
        self.kind
    }

    pub fn series(&self) -> &[SeriesHandle] {
        &self.series
    }

    pub const fn logical_range(&self) -> Option<LogicalRange> {
        self.logical_range
    }
}

/// Cursor-based read result for the bounded chart data change journal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataChangeBatch {
    current_revision: u64,
    history_truncated: bool,
    changes: Vec<ChartDataChange>,
}

impl DataChangeBatch {
    pub(crate) fn new(
        current_revision: u64,
        history_truncated: bool,
        changes: Vec<ChartDataChange>,
    ) -> Self {
        Self {
            current_revision,
            history_truncated,
            changes,
        }
    }

    pub const fn current_revision(&self) -> u64 {
        self.current_revision
    }

    /// True when the requested cursor predates retained history.
    pub const fn history_truncated(&self) -> bool {
        self.history_truncated
    }

    pub fn changes(&self) -> &[ChartDataChange] {
        &self.changes
    }
}
