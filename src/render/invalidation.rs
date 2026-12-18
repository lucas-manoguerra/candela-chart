use crate::chart::{
    ChartDataChange, ChartDataDomainChange, DataChangeBatch, LogicalRange, SeriesHandle,
};

/// Renderer-neutral description of the work required after chart data changes.
///
/// The plan contains no backend resources or callbacks. A renderer can use it
/// to rebuild only affected series and dependent axes, or perform a full rebuild
/// when the journal no longer contains a complete mutation history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChartRenderInvalidation {
    from_revision: u64,
    to_revision: u64,
    full_rebuild: bool,
    all_series_geometry: bool,
    affected_series: Vec<SeriesHandle>,
    logical_range: Option<LogicalRange>,
    price_scale: bool,
    time_scale: bool,
    grid: bool,
    crosshair: bool,
}

impl ChartRenderInvalidation {
    /// Coalesces a cursor result into one deterministic renderer work plan.
    pub fn from_data_changes(batch: &DataChangeBatch) -> Self {
        let from_revision = batch
            .changes()
            .first()
            .map_or(batch.current_revision(), |change| {
                change.revision().saturating_sub(1)
            });
        let mut plan = Self {
            from_revision,
            to_revision: batch.current_revision(),
            full_rebuild: batch.history_truncated(),
            all_series_geometry: batch.history_truncated(),
            affected_series: Vec::new(),
            logical_range: None,
            price_scale: batch.history_truncated(),
            time_scale: batch.history_truncated(),
            grid: batch.history_truncated(),
            crosshair: batch.history_truncated(),
        };

        if batch.history_truncated() {
            return plan;
        }

        for change in batch.changes() {
            plan.include(change);
        }
        plan
    }

    fn include(&mut self, change: &ChartDataChange) {
        for handle in change.series() {
            if !self.affected_series.contains(handle) {
                self.affected_series.push(*handle);
            }
        }
        self.logical_range = merge_logical_ranges(self.logical_range, change.logical_range());
        self.crosshair = true;

        match change.domain_change() {
            ChartDataDomainChange::Replaced => {
                self.full_rebuild = true;
                self.all_series_geometry = true;
                self.price_scale = true;
                self.time_scale = true;
            }
            ChartDataDomainChange::HistoricalInsertion | ChartDataDomainChange::Contracted => {
                self.all_series_geometry = true;
                self.price_scale = true;
                self.time_scale = true;
            }
            ChartDataDomainChange::ExtendedRight => {
                self.price_scale = true;
                self.time_scale = true;
            }
            ChartDataDomainChange::Unchanged => {
                self.price_scale = true;
            }
        }

        self.grid |= self.price_scale || self.time_scale;
    }

    pub const fn from_revision(&self) -> u64 {
        self.from_revision
    }
    pub const fn to_revision(&self) -> u64 {
        self.to_revision
    }
    pub const fn full_rebuild(&self) -> bool {
        self.full_rebuild
    }
    pub const fn all_series_geometry(&self) -> bool {
        self.all_series_geometry
    }
    pub fn affected_series(&self) -> &[SeriesHandle] {
        &self.affected_series
    }
    pub const fn logical_range(&self) -> Option<LogicalRange> {
        self.logical_range
    }
    pub const fn price_scale(&self) -> bool {
        self.price_scale
    }
    pub const fn time_scale(&self) -> bool {
        self.time_scale
    }
    pub const fn grid(&self) -> bool {
        self.grid
    }
    pub const fn crosshair(&self) -> bool {
        self.crosshair
    }
    pub fn is_empty(&self) -> bool {
        !self.full_rebuild
            && !self.all_series_geometry
            && self.affected_series.is_empty()
            && !self.price_scale
            && !self.time_scale
            && !self.grid
            && !self.crosshair
    }
}

fn merge_logical_ranges(
    left: Option<LogicalRange>,
    right: Option<LogicalRange>,
) -> Option<LogicalRange> {
    match (left, right) {
        (Some(a), Some(b)) => LogicalRange::new(a.from().min(b.from()), a.to().max(b.to())),
        (Some(range), None) | (None, Some(range)) => Some(range),
        (None, None) => None,
    }
}

/// Renderer work required after chart-owned series visibility transitions.
///
/// This cursor is deliberately separate from data revisions: hiding a series
/// changes semantic rendering state without mutating observations or the shared
/// time domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChartVisibilityInvalidation {
    from_revision: u64,
    to_revision: u64,
    full_rebuild: bool,
    all_series_geometry: bool,
    affected_series: Vec<SeriesHandle>,
    price_scale: bool,
    time_scale: bool,
    grid: bool,
    crosshair: bool,
}

impl ChartVisibilityInvalidation {
    /// Coalesces visibility transitions into a deterministic renderer work plan.
    pub fn from_visibility_changes(batch: &crate::chart::VisibilityChangeBatch) -> Self {
        let from_revision = batch
            .changes()
            .first()
            .map_or(batch.current_revision(), |change| {
                change.revision().saturating_sub(1)
            });
        let mut plan = Self {
            from_revision,
            to_revision: batch.current_revision(),
            full_rebuild: batch.history_truncated(),
            all_series_geometry: batch.history_truncated(),
            affected_series: Vec::new(),
            price_scale: batch.history_truncated(),
            time_scale: false,
            grid: batch.history_truncated(),
            crosshair: batch.history_truncated(),
        };
        if batch.history_truncated() {
            return plan;
        }
        for change in batch.changes() {
            if !plan.affected_series.contains(&change.series()) {
                plan.affected_series.push(change.series());
            }
            plan.price_scale = true;
            plan.grid = true;
            plan.crosshair = true;
        }
        plan
    }

    pub const fn from_revision(&self) -> u64 {
        self.from_revision
    }
    pub const fn to_revision(&self) -> u64 {
        self.to_revision
    }
    pub const fn full_rebuild(&self) -> bool {
        self.full_rebuild
    }
    pub const fn all_series_geometry(&self) -> bool {
        self.all_series_geometry
    }
    pub fn affected_series(&self) -> &[SeriesHandle] {
        &self.affected_series
    }
    pub const fn price_scale(&self) -> bool {
        self.price_scale
    }
    pub const fn time_scale(&self) -> bool {
        self.time_scale
    }
    pub const fn grid(&self) -> bool {
        self.grid
    }
    pub const fn crosshair(&self) -> bool {
        self.crosshair
    }
    pub fn is_empty(&self) -> bool {
        !self.full_rebuild
            && !self.all_series_geometry
            && self.affected_series.is_empty()
            && !self.price_scale
            && !self.grid
            && !self.crosshair
    }
}
