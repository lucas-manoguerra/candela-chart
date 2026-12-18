use super::SeriesHandle;
use crate::data::LogicalIndex;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChartDataChangeKind {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChartDataDomainChange {
    Unchanged,
    /// New coordinates were appended after the previous final coordinate.
    ExtendedRight,
    /// Historical coordinates were inserted and later logical indices shifted.
    HistoricalInsertion,
    /// Coordinates were removed from the right edge.
    Contracted,
    /// A full replacement may have rebuilt the shared coordinate domain.
    Replaced,
}

impl ChartDataDomainChange {
    fn classify(kind: ChartDataChangeKind, previous_len: usize, current_len: usize) -> Self {
        match kind {
            ChartDataChangeKind::FullReplacement => Self::Replaced,
            ChartDataChangeKind::IncrementalUpdate if current_len > previous_len => {
                Self::ExtendedRight
            }
            ChartDataChangeKind::HistoricalCorrection if current_len > previous_len => {
                Self::HistoricalInsertion
            }
            ChartDataChangeKind::Truncation | ChartDataChangeKind::SeriesRemoval
                if current_len < previous_len =>
            {
                Self::Contracted
            }
            _ => Self::Unchanged,
        }
    }
}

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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChartDataChange {
    revision: u64,
    kind: ChartDataChangeKind,
    domain_change: ChartDataDomainChange,
    previous_domain_len: usize,
    current_domain_len: usize,
    domain_change_index: Option<LogicalIndex>,
    series: Vec<SeriesHandle>,
    logical_range: Option<LogicalRange>,
}
impl ChartDataChange {
    pub(crate) fn new(
        revision: u64,
        kind: ChartDataChangeKind,
        previous_domain_len: usize,
        current_domain_len: usize,
        domain_change_index: Option<LogicalIndex>,
        series: Vec<SeriesHandle>,
        logical_range: Option<LogicalRange>,
    ) -> Self {
        Self {
            revision,
            kind,
            domain_change: ChartDataDomainChange::classify(
                kind,
                previous_domain_len,
                current_domain_len,
            ),
            previous_domain_len,
            current_domain_len,
            domain_change_index,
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
    pub const fn domain_change(&self) -> ChartDataDomainChange {
        self.domain_change
    }
    pub const fn previous_domain_len(&self) -> usize {
        self.previous_domain_len
    }
    pub const fn current_domain_len(&self) -> usize {
        self.current_domain_len
    }
    /// Earliest newly inserted logical coordinate, when the domain was reindexed.
    pub const fn domain_change_index(&self) -> Option<LogicalIndex> {
        self.domain_change_index
    }
    pub fn series(&self) -> &[SeriesHandle] {
        &self.series
    }
    pub const fn logical_range(&self) -> Option<LogicalRange> {
        self.logical_range
    }
}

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
    pub const fn history_truncated(&self) -> bool {
        self.history_truncated
    }
    pub fn changes(&self) -> &[ChartDataChange] {
        &self.changes
    }
}


/// One semantic visibility transition for a chart-owned series.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChartVisibilityChange {
    revision: u64,
    series: SeriesHandle,
    visible: bool,
}

impl ChartVisibilityChange {
    pub(crate) const fn new(revision: u64, series: SeriesHandle, visible: bool) -> Self {
        Self {
            revision,
            series,
            visible,
        }
    }

    pub const fn revision(self) -> u64 {
        self.revision
    }
    pub const fn series(self) -> SeriesHandle {
        self.series
    }
    pub const fn is_visible(self) -> bool {
        self.visible
    }
}

/// Bounded visibility journal result since a renderer's last acknowledged revision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VisibilityChangeBatch {
    current_revision: u64,
    history_truncated: bool,
    changes: Vec<ChartVisibilityChange>,
}

impl VisibilityChangeBatch {
    pub(crate) fn new(
        current_revision: u64,
        history_truncated: bool,
        changes: Vec<ChartVisibilityChange>,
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
    pub const fn history_truncated(&self) -> bool {
        self.history_truncated
    }
    pub fn changes(&self) -> &[ChartVisibilityChange] {
        &self.changes
    }
}
