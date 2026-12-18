use std::collections::BTreeMap;

use super::{ChartId, PanePriceScaleRegistryError, SeriesHandle, SeriesId};
use crate::layout::PaneId;
use crate::scale::{PriceScaleOptions, PriceScaleState};

/// Stable chart-local identity for one independent vertical price scale.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PriceScaleId(u64);

impl PriceScaleId {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Physical side on which a pane's price axis is presented.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum PriceAxisSide {
    Left,
    #[default]
    Right,
}

/// Runtime state and immutable configuration for one pane-owned price scale.
#[derive(Debug)]
pub struct PanePriceScale {
    id: PriceScaleId,
    pane: PaneId,
    side: PriceAxisSide,
    options: PriceScaleOptions,
    state: PriceScaleState,
}

impl PanePriceScale {
    pub const fn id(&self) -> PriceScaleId {
        self.id
    }
    pub const fn pane(&self) -> PaneId {
        self.pane
    }
    pub const fn side(&self) -> PriceAxisSide {
        self.side
    }
    pub const fn options(&self) -> PriceScaleOptions {
        self.options
    }
    pub fn state(&self) -> &PriceScaleState {
        &self.state
    }
    pub fn state_mut(&mut self) -> &mut PriceScaleState {
        &mut self.state
    }
}

/// Owns independent price scales and series-to-scale assignments for one chart.
///
/// Scale state is isolated per scale: manual gestures and autoscale retention on
/// one scale cannot affect another. Geometry remains an immutable `PriceScale`
/// built by the caller from the selected range and pane plot height.
#[derive(Debug)]
pub struct PanePriceScaleRegistry {
    chart_id: ChartId,
    scales: BTreeMap<PriceScaleId, PanePriceScale>,
    pane_defaults: BTreeMap<PaneId, PriceScaleId>,
    series: BTreeMap<SeriesId, (SeriesHandle, PaneId, PriceScaleId)>,
    next_scale_id: u64,
}

impl PartialEq for PanePriceScale {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.pane == other.pane
            && self.side == other.side
            && self.options == other.options
            && self.state.range() == other.state.range()
            && self.state.is_auto_scale_enabled() == other.state.is_auto_scale_enabled()
            && self.state.is_interacting() == other.state.is_interacting()
    }
}

impl PartialEq for PanePriceScaleRegistry {
    fn eq(&self, other: &Self) -> bool {
        self.chart_id == other.chart_id
            && self.scales == other.scales
            && self.pane_defaults == other.pane_defaults
            && self.series == other.series
            && self.next_scale_id == other.next_scale_id
    }
}

impl PanePriceScaleRegistry {
    /// Creates a registry with one default right-side scale for the primary pane.
    pub fn new(chart_id: ChartId, primary_pane: PaneId, options: PriceScaleOptions) -> Self {
        let id = PriceScaleId::new(1);
        let mut scales = BTreeMap::new();
        scales.insert(
            id,
            PanePriceScale {
                id,
                pane: primary_pane,
                side: PriceAxisSide::Right,
                options,
                state: PriceScaleState::new(),
            },
        );
        let mut pane_defaults = BTreeMap::new();
        pane_defaults.insert(primary_pane, id);
        Self {
            chart_id,
            scales,
            pane_defaults,
            series: BTreeMap::new(),
            next_scale_id: 2,
        }
    }

    pub fn scales_mut(&mut self) -> impl Iterator<Item = &mut PanePriceScale> {
        self.scales.values_mut()
    }

    pub fn series_for_scale(
        &self,
        scale: PriceScaleId,
    ) -> Result<impl Iterator<Item = SeriesHandle> + '_, PanePriceScaleRegistryError> {
        self.scale(scale)?;
        Ok(self
            .series
            .values()
            .filter(move |(_, _, assigned)| *assigned == scale)
            .map(|(handle, _, _)| *handle))
    }

    pub fn scales(&self) -> impl Iterator<Item = &PanePriceScale> {
        self.scales.values()
    }
    pub fn scale(&self, id: PriceScaleId) -> Result<&PanePriceScale, PanePriceScaleRegistryError> {
        self.scales
            .get(&id)
            .ok_or(PanePriceScaleRegistryError::UnknownScale)
    }
    pub fn scale_mut(
        &mut self,
        id: PriceScaleId,
    ) -> Result<&mut PanePriceScale, PanePriceScaleRegistryError> {
        self.scales
            .get_mut(&id)
            .ok_or(PanePriceScaleRegistryError::UnknownScale)
    }
    pub fn default_scale_for_pane(
        &self,
        pane: PaneId,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        self.pane_defaults
            .get(&pane)
            .copied()
            .ok_or(PanePriceScaleRegistryError::UnknownPane)
    }

    /// Adds a pane and creates its independent default right-side scale.
    pub fn add_pane(
        &mut self,
        pane: PaneId,
        options: PriceScaleOptions,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        if self.pane_defaults.contains_key(&pane) {
            return Err(PanePriceScaleRegistryError::DuplicatePane);
        }
        let id = self.allocate_id()?;
        self.insert_scale(id, pane, PriceAxisSide::Right, options);
        self.pane_defaults.insert(pane, id);
        Ok(id)
    }

    /// Adds an additional independently configured axis to an existing pane.
    pub fn add_scale(
        &mut self,
        pane: PaneId,
        side: PriceAxisSide,
        options: PriceScaleOptions,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        if !self.pane_defaults.contains_key(&pane) {
            return Err(PanePriceScaleRegistryError::UnknownPane);
        }
        let id = self.allocate_id()?;
        self.insert_scale(id, pane, side, options);
        Ok(id)
    }

    /// Removes an unused scale, preserving at least one scale per pane.
    pub fn remove_scale(&mut self, id: PriceScaleId) -> Result<(), PanePriceScaleRegistryError> {
        let scale = self.scale(id)?;
        if self.series.values().any(|(_, _, assigned)| *assigned == id) {
            return Err(PanePriceScaleRegistryError::ScaleNotEmpty);
        }
        let pane = scale.pane;
        if self
            .scales
            .values()
            .filter(|candidate| candidate.pane == pane)
            .count()
            == 1
        {
            return Err(PanePriceScaleRegistryError::LastPaneScale);
        }
        self.scales.remove(&id);
        if self.pane_defaults.get(&pane) == Some(&id) {
            let replacement = self
                .scales
                .values()
                .find(|candidate| candidate.pane == pane)
                .expect("pane retains a scale")
                .id;
            self.pane_defaults.insert(pane, replacement);
        }
        Ok(())
    }

    /// Removes all scales for a pane after the chart's pane registry accepts removal.
    pub fn remove_pane(&mut self, pane: PaneId) -> Result<(), PanePriceScaleRegistryError> {
        if !self.pane_defaults.contains_key(&pane) {
            return Err(PanePriceScaleRegistryError::UnknownPane);
        }
        if self.series.values().any(|(_, owner, _)| *owner == pane) {
            return Err(PanePriceScaleRegistryError::ScaleNotEmpty);
        }
        self.scales.retain(|_, scale| scale.pane != pane);
        self.pane_defaults.remove(&pane);
        Ok(())
    }

    pub fn register_series(
        &mut self,
        handle: SeriesHandle,
        pane: PaneId,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        let scale = self.default_scale_for_pane(pane)?;
        if self.series.contains_key(&handle.series_id()) {
            return Err(PanePriceScaleRegistryError::DuplicateSeries);
        }
        self.series
            .insert(handle.series_id(), (handle, pane, scale));
        Ok(scale)
    }

    pub fn unregister_series(
        &mut self,
        handle: SeriesHandle,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        self.series
            .remove(&handle.series_id())
            .map(|(_, _, scale)| scale)
            .ok_or(PanePriceScaleRegistryError::UnknownSeries)
    }

    pub fn scale_for_series(
        &self,
        handle: SeriesHandle,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        self.series
            .get(&handle.series_id())
            .map(|(_, _, scale)| *scale)
            .ok_or(PanePriceScaleRegistryError::UnknownSeries)
    }

    pub fn pane_for_series(
        &self,
        handle: SeriesHandle,
    ) -> Result<PaneId, PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        self.series
            .get(&handle.series_id())
            .map(|(_, pane, _)| *pane)
            .ok_or(PanePriceScaleRegistryError::UnknownSeries)
    }

    /// Reassigns a series to a scale in its current pane; failure is atomic.
    pub fn set_series_scale(
        &mut self,
        handle: SeriesHandle,
        target: PriceScaleId,
    ) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        let target_pane = self.scale(target)?.pane;
        let (_, current_pane, current_scale) = self
            .series
            .get_mut(&handle.series_id())
            .ok_or(PanePriceScaleRegistryError::UnknownSeries)?;
        if *current_pane != target_pane {
            return Err(PanePriceScaleRegistryError::ScalePaneMismatch);
        }
        let previous = *current_scale;
        *current_scale = target;
        Ok(previous)
    }

    /// Moves a series to another pane's default scale in one atomic operation.
    pub fn move_series_to_pane(
        &mut self,
        handle: SeriesHandle,
        target_pane: PaneId,
    ) -> Result<(PaneId, PriceScaleId), PanePriceScaleRegistryError> {
        self.validate_chart(handle)?;
        let target_scale = self.default_scale_for_pane(target_pane)?;
        let (_, pane, scale) = self
            .series
            .get_mut(&handle.series_id())
            .ok_or(PanePriceScaleRegistryError::UnknownSeries)?;
        let previous = (*pane, *scale);
        if *pane == target_pane {
            return Ok(previous);
        }
        *pane = target_pane;
        *scale = target_scale;
        Ok(previous)
    }

    pub fn series_count(&self) -> usize {
        self.series.len()
    }

    fn allocate_id(&mut self) -> Result<PriceScaleId, PanePriceScaleRegistryError> {
        let next = self
            .next_scale_id
            .checked_add(1)
            .ok_or(PanePriceScaleRegistryError::ScaleIdExhausted)?;
        let id = PriceScaleId::new(self.next_scale_id);
        self.next_scale_id = next;
        Ok(id)
    }

    fn insert_scale(
        &mut self,
        id: PriceScaleId,
        pane: PaneId,
        side: PriceAxisSide,
        options: PriceScaleOptions,
    ) {
        self.scales.insert(
            id,
            PanePriceScale {
                id,
                pane,
                side,
                options,
                state: PriceScaleState::new(),
            },
        );
    }

    fn validate_chart(&self, handle: SeriesHandle) -> Result<(), PanePriceScaleRegistryError> {
        if handle.chart_id() != self.chart_id {
            return Err(PanePriceScaleRegistryError::ForeignSeriesHandle);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        chart::{ChartModel, SeriesKind, SeriesValueKind},
        scale::PriceScaleMode,
    };

    fn options() -> PriceScaleOptions {
        PriceScaleOptions::new(PriceScaleMode::Normal)
    }

    #[test]
    fn scales_are_isolated_by_pane_and_axis() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let secondary = chart.add_pane(1.0, 40.0).unwrap();
        let mut registry = PanePriceScaleRegistry::new(chart.id(), primary, options());
        let primary_left = registry
            .add_scale(primary, PriceAxisSide::Left, options())
            .unwrap();
        let secondary_default = registry.add_pane(secondary, options()).unwrap();
        assert_ne!(
            registry.default_scale_for_pane(primary).unwrap(),
            secondary_default
        );
        assert_eq!(
            registry.scale(primary_left).unwrap().side(),
            PriceAxisSide::Left
        );
        assert_eq!(registry.scale(secondary_default).unwrap().pane(), secondary);
    }

    #[test]
    fn assignments_and_moves_are_atomic_and_keep_scale_state_separate() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let secondary = chart.add_pane(1.0, 40.0).unwrap();
        let series = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let mut registry = PanePriceScaleRegistry::new(chart.id(), primary, options());
        registry.register_series(series, primary).unwrap();
        let other = registry.add_pane(secondary, options()).unwrap();
        assert_eq!(
            registry.set_series_scale(series, other),
            Err(PanePriceScaleRegistryError::ScalePaneMismatch)
        );
        assert_eq!(registry.pane_for_series(series), Ok(primary));
        assert_eq!(
            registry.move_series_to_pane(series, secondary),
            Ok((primary, PriceScaleId::new(1)))
        );
        assert_eq!(registry.scale_for_series(series), Ok(other));
        assert_eq!(
            registry.remove_scale(other),
            Err(PanePriceScaleRegistryError::ScaleNotEmpty)
        );
        registry.unregister_series(series).unwrap();
        registry.remove_pane(secondary).unwrap();
        assert_eq!(registry.series_count(), 0);
    }

    #[test]
    fn rejects_foreign_handles_and_preserves_last_scale() {
        let first = ChartModel::new().unwrap();
        let mut second = ChartModel::new().unwrap();
        let foreign = second
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let primary = first.panes().primary_pane();
        let mut registry = PanePriceScaleRegistry::new(first.id(), primary, options());
        assert_eq!(
            registry.register_series(foreign, primary),
            Err(PanePriceScaleRegistryError::ForeignSeriesHandle)
        );
        assert_eq!(
            registry.remove_scale(PriceScaleId::new(1)),
            Err(PanePriceScaleRegistryError::LastPaneScale)
        );
    }
}
