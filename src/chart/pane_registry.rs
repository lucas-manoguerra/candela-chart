use std::collections::{BTreeMap, BTreeSet};

use super::{ChartId, PaneRegistryError, SeriesHandle, SeriesId};
use crate::layout::{PaneId, PaneSpec};

/// Chart-scoped runtime ownership of panes and their series.
///
/// The registry is renderer-neutral: it owns pane identity, ordering, sizing
/// constraints, and series placement, while geometry is computed by
/// `ChartLayout`. A chart model should register and unregister series as their
/// lifecycle changes so stale handles cannot be reintroduced accidentally.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneRegistry {
    chart_id: ChartId,
    primary_pane: PaneId,
    panes: Vec<PaneSpec>,
    series: BTreeMap<SeriesId, (SeriesHandle, PaneId)>,
}

impl PaneRegistry {
    /// Creates a registry with one mandatory primary pane.
    pub fn new(chart_id: ChartId, primary: PaneSpec) -> Self {
        Self {
            chart_id,
            primary_pane: primary.id(),
            panes: vec![primary],
            series: BTreeMap::new(),
        }
    }

    pub const fn chart_id(&self) -> ChartId {
        self.chart_id
    }

    pub const fn primary_pane(&self) -> PaneId {
        self.primary_pane
    }

    pub fn panes(&self) -> &[PaneSpec] {
        &self.panes
    }

    pub fn pane(&self, id: PaneId) -> Result<&PaneSpec, PaneRegistryError> {
        self.panes
            .iter()
            .find(|pane| pane.id() == id)
            .ok_or(PaneRegistryError::UnknownPane)
    }

    pub fn add_pane(&mut self, pane: PaneSpec) -> Result<(), PaneRegistryError> {
        if self.panes.iter().any(|existing| existing.id() == pane.id()) {
            return Err(PaneRegistryError::DuplicatePane);
        }
        self.panes.push(pane);
        Ok(())
    }

    /// Replaces sizing constraints without changing pane identity or order.
    pub fn set_pane_spec(&mut self, pane: PaneSpec) -> Result<(), PaneRegistryError> {
        let current = self
            .panes
            .iter_mut()
            .find(|current| current.id() == pane.id())
            .ok_or(PaneRegistryError::UnknownPane)?;
        *current = pane;
        Ok(())
    }

    pub fn remove_pane(&mut self, id: PaneId) -> Result<(), PaneRegistryError> {
        if id == self.primary_pane {
            return Err(PaneRegistryError::PrimaryPaneRemoval);
        }
        if !self.panes.iter().any(|pane| pane.id() == id) {
            return Err(PaneRegistryError::UnknownPane);
        }
        if self.series.values().any(|(_, pane)| *pane == id) {
            return Err(PaneRegistryError::PaneNotEmpty);
        }
        self.panes.retain(|pane| pane.id() != id);
        Ok(())
    }

    /// Registers a live chart series in a pane. The chart model remains the
    /// authority on whether the handle is live; callers must invoke this only
    /// after successful series creation.
    pub fn register_series(
        &mut self,
        handle: SeriesHandle,
        pane: PaneId,
    ) -> Result<(), PaneRegistryError> {
        self.validate_chart(handle)?;
        self.pane(pane)?;
        if self.series.contains_key(&handle.series_id()) {
            return Err(PaneRegistryError::DuplicateSeries);
        }
        self.series.insert(handle.series_id(), (handle, pane));
        Ok(())
    }

    pub fn unregister_series(&mut self, handle: SeriesHandle) -> Result<PaneId, PaneRegistryError> {
        self.validate_chart(handle)?;
        self.series
            .remove(&handle.series_id())
            .map(|(_, pane)| pane)
            .ok_or(PaneRegistryError::UnknownSeries)
    }

    /// Moves a registered series atomically; failed moves leave placement intact.
    pub fn move_series(
        &mut self,
        handle: SeriesHandle,
        target: PaneId,
    ) -> Result<PaneId, PaneRegistryError> {
        self.validate_chart(handle)?;
        self.pane(target)?;
        let (_, current) = self
            .series
            .get_mut(&handle.series_id())
            .ok_or(PaneRegistryError::UnknownSeries)?;
        let previous = *current;
        *current = target;
        Ok(previous)
    }

    pub fn pane_for_series(&self, handle: SeriesHandle) -> Result<PaneId, PaneRegistryError> {
        self.validate_chart(handle)?;
        self.series
            .get(&handle.series_id())
            .map(|(_, pane)| *pane)
            .ok_or(PaneRegistryError::UnknownSeries)
    }

    pub fn series_in_pane(
        &self,
        pane: PaneId,
    ) -> Result<impl Iterator<Item = SeriesHandle> + '_, PaneRegistryError> {
        self.pane(pane)?;
        Ok(self
            .series
            .values()
            .filter(move |(_, owner)| *owner == pane)
            .map(|(handle, _)| *handle))
    }

    /// Reorders panes while preserving the primary-pane identity.
    pub fn set_pane_order(&mut self, order: &[PaneId]) -> Result<(), PaneRegistryError> {
        if order.len() != self.panes.len() {
            return Err(PaneRegistryError::InvalidPaneOrder);
        }
        let mut seen = BTreeSet::new();
        for id in order {
            if !self.panes.iter().any(|pane| pane.id() == *id) || !seen.insert(*id) {
                return Err(PaneRegistryError::InvalidPaneOrder);
            }
        }
        let mut reordered = Vec::with_capacity(order.len());
        for id in order {
            let pane = self
                .panes
                .iter()
                .find(|pane| pane.id() == *id)
                .expect("validated pane identifier");
            reordered.push(*pane);
        }
        self.panes = reordered;
        Ok(())
    }

    pub fn series_count(&self) -> usize {
        self.series.len()
    }

    fn validate_chart(&self, handle: SeriesHandle) -> Result<(), PaneRegistryError> {
        if handle.chart_id() != self.chart_id {
            return Err(PaneRegistryError::ForeignSeriesHandle);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::PaneId;

    fn pane(id: u64, weight: f64) -> PaneSpec {
        PaneSpec::new(PaneId::new(id), weight, 40.0).unwrap()
    }

    fn chart() -> (ChartId, SeriesHandle) {
        let mut model = crate::chart::ChartModel::new().unwrap();
        let handle = model
            .add_series(
                crate::chart::SeriesKind::Line,
                crate::chart::SeriesValueKind::Scalar,
            )
            .unwrap();
        (model.id(), handle)
    }

    #[test]
    fn registers_moves_and_unregisters_series_without_losing_identity() {
        let (chart_id, handle) = chart();
        let mut registry = PaneRegistry::new(chart_id, pane(1, 3.0));
        registry.add_pane(pane(2, 1.0)).unwrap();

        registry.register_series(handle, PaneId::new(1)).unwrap();
        assert_eq!(registry.pane_for_series(handle), Ok(PaneId::new(1)));
        assert_eq!(
            registry.move_series(handle, PaneId::new(2)),
            Ok(PaneId::new(1))
        );
        assert_eq!(registry.pane_for_series(handle), Ok(PaneId::new(2)));
        assert_eq!(registry.series_in_pane(PaneId::new(2)).unwrap().count(), 1);
        assert_eq!(registry.unregister_series(handle), Ok(PaneId::new(2)));
        assert_eq!(registry.series_count(), 0);
    }

    #[test]
    fn rejects_foreign_handles_and_duplicate_registration() {
        let (chart_id, handle) = chart();
        let (other_chart, foreign) = chart();
        let mut registry = PaneRegistry::new(chart_id, pane(1, 1.0));

        assert_eq!(
            registry.register_series(foreign, PaneId::new(1)),
            Err(PaneRegistryError::ForeignSeriesHandle)
        );
        registry.register_series(handle, PaneId::new(1)).unwrap();
        assert_eq!(
            registry.register_series(handle, PaneId::new(1)),
            Err(PaneRegistryError::DuplicateSeries)
        );
        assert_ne!(chart_id, other_chart);
    }

    #[test]
    fn protects_primary_and_non_empty_panes_from_removal() {
        let (chart_id, handle) = chart();
        let mut registry = PaneRegistry::new(chart_id, pane(1, 1.0));
        registry.add_pane(pane(2, 1.0)).unwrap();

        assert_eq!(
            registry.remove_pane(PaneId::new(1)),
            Err(PaneRegistryError::PrimaryPaneRemoval)
        );
        registry.register_series(handle, PaneId::new(2)).unwrap();
        assert_eq!(
            registry.remove_pane(PaneId::new(2)),
            Err(PaneRegistryError::PaneNotEmpty)
        );
        registry.unregister_series(handle).unwrap();
        registry.remove_pane(PaneId::new(2)).unwrap();
        assert_eq!(registry.panes().len(), 1);
    }

    #[test]
    fn pane_order_is_atomic_and_must_be_a_permutation() {
        let (chart_id, _) = chart();
        let mut registry = PaneRegistry::new(chart_id, pane(1, 1.0));
        registry.add_pane(pane(2, 2.0)).unwrap();
        registry.add_pane(pane(3, 3.0)).unwrap();

        assert_eq!(
            registry.set_pane_order(&[PaneId::new(2), PaneId::new(2), PaneId::new(1)]),
            Err(PaneRegistryError::InvalidPaneOrder)
        );
        assert_eq!(
            registry
                .panes()
                .iter()
                .map(|p| p.id().get())
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        registry
            .set_pane_order(&[PaneId::new(3), PaneId::new(1), PaneId::new(2)])
            .unwrap();
        assert_eq!(
            registry
                .panes()
                .iter()
                .map(|p| p.id().get())
                .collect::<Vec<_>>(),
            vec![3, 1, 2]
        );
    }
}
