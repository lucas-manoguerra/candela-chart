use super::{
    ChartDataChange, ChartDataChangeKind, ChartDataDomainChange, ChartDataLayer, ChartError,
    ChartId, ChartVisibilityChange, DataChangeBatch, LogicalRange, PriceAxisSide, PriceScaleId,
    SeriesDataReplacement, SeriesDefinition, SeriesHandle, SeriesHistoricalUpdate, SeriesId,
    SeriesKind, SeriesUpdate, SeriesValueKind, VisibilityChangeBatch,
};
use crate::scale::{PriceScaleAutoRangeUpdate, TimeScale};
use crate::{
    data::{LogicalIndex, Observation, UpdateOutcome},
    layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
    scale::PriceScaleOptions,
    values::{FiniteValue, Ohlc, VolumeValue},
};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
const DATA_CHANGE_HISTORY_LIMIT: usize = 256;
const VISIBILITY_CHANGE_HISTORY_LIMIT: usize = 256;

/// Last successful autoscale inputs for one independent price scale.
#[derive(Clone, Debug, PartialEq)]
struct PriceScaleAutoRangeCache {
    data_revision: u64,
    domain_len: usize,
    visible_range: Option<(u64, u64)>,
    visible_series: Vec<SeriesHandle>,
    min_move_bits: u64,
    edge_mark_padding_bits: u64,
}

/// Stateful owner for one renderer-neutral chart instance.
#[derive(Debug)]
pub struct ChartModel {
    id: ChartId,
    next_series_id: u64,
    series: BTreeMap<SeriesId, SeriesDefinition>,
    order: Vec<SeriesId>,
    data: ChartDataLayer,
    data_revision: u64,
    data_changes: VecDeque<ChartDataChange>,
    visibility_revision: u64,
    visibility_changes: VecDeque<ChartVisibilityChange>,
    removed: bool,
    panes: super::PaneRegistry,
    next_pane_id: u64,
    price_scales: super::PanePriceScaleRegistry,
    auto_range_cache: BTreeMap<PriceScaleId, PriceScaleAutoRangeCache>,
}
impl PartialEq for ChartModel {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.next_series_id == other.next_series_id
            && self.series == other.series
            && self.order == other.order
            && self.data == other.data
            && self.data_revision == other.data_revision
            && self.data_changes == other.data_changes
            && self.visibility_revision == other.visibility_revision
            && self.visibility_changes == other.visibility_changes
            && self.removed == other.removed
            && self.panes == other.panes
            && self.next_pane_id == other.next_pane_id
            && self.price_scales == other.price_scales
    }
}

impl ChartModel {
    pub fn new() -> Result<Self, ChartError> {
        let id = ChartId::allocate()?;
        let primary_pane = PaneSpec::new(PaneId::new(1), 1.0, 40.0).map_err(ChartError::Layout)?;
        Ok(Self {
            id,
            next_series_id: 1,
            series: BTreeMap::new(),
            order: Vec::new(),
            data: ChartDataLayer::new(),
            data_revision: 0,
            data_changes: VecDeque::new(),
            visibility_revision: 0,
            visibility_changes: VecDeque::new(),
            removed: false,
            panes: super::PaneRegistry::new(id, primary_pane),
            next_pane_id: 2,
            price_scales: super::PanePriceScaleRegistry::new(
                id,
                PaneId::new(1),
                PriceScaleOptions::default(),
            ),
            auto_range_cache: BTreeMap::new(),
        })
    }
    pub const fn id(&self) -> ChartId {
        self.id
    }
    pub fn is_removed(&self) -> bool {
        self.removed
    }
    pub fn series_count(&self) -> usize {
        self.series.len()
    }
    pub fn data(&self) -> &ChartDataLayer {
        &self.data
    }

    /// Returns the chart-owned pane registry.
    pub fn panes(&self) -> &super::PaneRegistry {
        &self.panes
    }

    /// Returns the chart-owned price-scale registry.
    pub fn price_scales(&self) -> &super::PanePriceScaleRegistry {
        &self.price_scales
    }

    pub fn price_scale_state_mut(
        &mut self,
        id: PriceScaleId,
    ) -> Result<&mut crate::scale::PriceScaleState, ChartError> {
        self.active()?;
        self.auto_range_cache.remove(&id);
        self.price_scales
            .scale_mut(id)
            .map(|scale| scale.state_mut())
            .map_err(ChartError::PriceScale)
    }

    /// Recalculates each scale from only its assigned, currently visible series.
    ///
    /// The renderer supplies a frame-local candidate snapshot, which is
    /// intersected with chart-owned series visibility before each scale is
    /// calculated. Each scale keeps its own coordinator and retained range.
    pub fn recalculate_price_scale_auto_ranges(
        &mut self,
        time_scale: &TimeScale<'_>,
        visible_series: &[SeriesHandle],
        min_move: f64,
        edge_mark_padding: f64,
    ) -> Result<Vec<(PriceScaleId, PriceScaleAutoRangeUpdate)>, ChartError> {
        self.active()?;
        let mut visible_ids = HashSet::with_capacity(visible_series.len());
        for handle in visible_series {
            self.validate(*handle)?;
            if self.series(*handle)?.is_visible() {
                visible_ids.insert(handle.series_id());
            }
        }
        let domain_len = time_scale.len();
        let visible_range = time_scale
            .visible_logical_range()
            .map_err(crate::scale::PriceScaleAutoRangeCoordinatorError::from)?
            .map(|range| (range.from().get().to_bits(), range.to().get().to_bits()));

        let memberships = self
            .price_scales
            .scales()
            .map(|scale| {
                Ok((
                    scale.id(),
                    scale.options(),
                    scale.state().is_auto_scale_enabled(),
                    self.price_scales
                        .series_for_scale(scale.id())
                        .map_err(ChartError::PriceScale)?
                        .filter(|handle| visible_ids.contains(&handle.series_id()))
                        .collect::<Vec<_>>(),
                ))
            })
            .collect::<Result<Vec<_>, ChartError>>()?;

        let mut updates = Vec::with_capacity(memberships.len());
        for (scale_id, options, auto_scale_enabled, handles) in memberships {
            if !auto_scale_enabled {
                self.auto_range_cache.remove(&scale_id);
                continue;
            }

            let cache_inputs_match = self.auto_range_cache.get(&scale_id).is_some_and(|cache| {
                cache.domain_len == domain_len
                    && cache.visible_range == visible_range
                    && cache.visible_series == handles
                    && cache.min_move_bits == min_move.to_bits()
                    && cache.edge_mark_padding_bits == edge_mark_padding.to_bits()
            });
            if cache_inputs_match {
                let cached_revision = self.auto_range_cache[&scale_id].data_revision;
                let changes = self.data_changes_since(cached_revision);
                let affected = changes.history_truncated()
                    || changes.changes().iter().any(|change| {
                        change.domain_change() != ChartDataDomainChange::Unchanged
                            || change
                                .series()
                                .iter()
                                .any(|changed| handles.contains(changed))
                    });
                if !affected {
                    self.auto_range_cache.insert(
                        scale_id,
                        PriceScaleAutoRangeCache {
                            data_revision: self.data_revision,
                            domain_len,
                            visible_range,
                            visible_series: handles,
                            min_move_bits: min_move.to_bits(),
                            edge_mark_padding_bits: edge_mark_padding.to_bits(),
                        },
                    );
                    continue;
                }
            }

            let mut sources = Vec::with_capacity(handles.len());
            for handle in &handles {
                let source = self
                    .data
                    .price_scale_source(handle.series_id(), options.source_margins())
                    .ok_or(ChartError::SeriesPriceScaleSourceMissing)?;
                sources.push(source);
            }
            let source_refs: Vec<&dyn crate::scale::PriceScaleAutoRangeSource> = sources
                .iter()
                .map(|source| source as &dyn crate::scale::PriceScaleAutoRangeSource)
                .collect();
            let scale = self
                .price_scales
                .scale_mut(scale_id)
                .map_err(ChartError::PriceScale)?;
            if let Some(update) = scale.state_mut().recalculate_auto_range(
                time_scale,
                &source_refs,
                options.mode(),
                min_move,
                edge_mark_padding,
            )? {
                updates.push((scale_id, update));
            }
            self.auto_range_cache.insert(
                scale_id,
                PriceScaleAutoRangeCache {
                    data_revision: self.data_revision,
                    domain_len,
                    visible_range,
                    visible_series: handles,
                    min_move_bits: min_move.to_bits(),
                    edge_mark_padding_bits: edge_mark_padding.to_bits(),
                },
            );
        }
        Ok(updates)
    }

    /// Adds an additional independent price axis to a pane.
    pub fn add_price_scale(
        &mut self,
        pane: PaneId,
        side: PriceAxisSide,
        options: PriceScaleOptions,
    ) -> Result<PriceScaleId, ChartError> {
        self.active()?;
        self.price_scales
            .add_scale(pane, side, options)
            .map_err(ChartError::PriceScale)
    }

    pub fn remove_price_scale(&mut self, scale: PriceScaleId) -> Result<(), ChartError> {
        self.active()?;
        self.price_scales
            .remove_scale(scale)
            .map_err(ChartError::PriceScale)?;
        self.auto_range_cache.remove(&scale);
        Ok(())
    }

    pub fn set_series_price_scale(
        &mut self,
        handle: SeriesHandle,
        scale: PriceScaleId,
    ) -> Result<PriceScaleId, ChartError> {
        self.validate(handle)?;
        self.price_scales
            .set_series_scale(handle, scale)
            .map_err(ChartError::PriceScale)
    }

    /// Adds a pane and assigns its stable chart-local identity.
    pub fn add_pane(&mut self, weight: f64, min_height: f64) -> Result<PaneId, ChartError> {
        self.active()?;
        let next = self
            .next_pane_id
            .checked_add(1)
            .ok_or(ChartError::PaneIdExhausted)?;
        let id = PaneId::new(self.next_pane_id);
        let spec = PaneSpec::new(id, weight, min_height).map_err(ChartError::Layout)?;
        self.panes.add_pane(spec).map_err(ChartError::Pane)?;
        if let Err(error) = self.price_scales.add_pane(id, PriceScaleOptions::default()) {
            let _ = self.panes.remove_pane(id);
            return Err(ChartError::PriceScale(error));
        }
        self.next_pane_id = next;
        Ok(id)
    }

    /// Updates a pane's layout constraints without changing its identity.
    pub fn set_pane_spec(&mut self, spec: PaneSpec) -> Result<(), ChartError> {
        self.active()?;
        self.panes.set_pane_spec(spec).map_err(ChartError::Pane)
    }

    /// Removes an empty non-primary pane.
    pub fn remove_pane(&mut self, pane: PaneId) -> Result<(), ChartError> {
        self.active()?;
        if pane == self.panes.primary_pane() {
            return Err(ChartError::Pane(
                super::PaneRegistryError::PrimaryPaneRemoval,
            ));
        }
        self.panes.pane(pane).map_err(ChartError::Pane)?;
        if self
            .panes
            .series_in_pane(pane)
            .map_err(ChartError::Pane)?
            .next()
            .is_some()
        {
            return Err(ChartError::Pane(super::PaneRegistryError::PaneNotEmpty));
        }
        let removed_scales: Vec<_> = self
            .price_scales
            .scales()
            .filter(|scale| scale.pane() == pane)
            .map(|scale| scale.id())
            .collect();
        self.price_scales
            .remove_pane(pane)
            .map_err(ChartError::PriceScale)?;
        for scale in removed_scales {
            self.auto_range_cache.remove(&scale);
        }
        self.panes.remove_pane(pane).map_err(ChartError::Pane)
    }

    /// Moves a live series to another pane without changing its identity.
    pub fn move_series_to_pane(
        &mut self,
        handle: SeriesHandle,
        target: PaneId,
    ) -> Result<PaneId, ChartError> {
        self.validate(handle)?;
        self.panes.pane(target).map_err(ChartError::Pane)?;
        // Preflight both ownership registries before mutating either one. Once
        // these checks pass, the scale move cannot fail unless the registries
        // were already inconsistent; if it does, restore only pane placement
        // and leave the original (possibly custom) scale assignment untouched.
        let previous_pane = self
            .panes
            .pane_for_series(handle)
            .map_err(ChartError::Pane)?;
        self.price_scales
            .pane_for_series(handle)
            .map_err(ChartError::PriceScale)?;

        let moved_from = self
            .panes
            .move_series(handle, target)
            .map_err(ChartError::Pane)?;
        debug_assert_eq!(moved_from, previous_pane);

        if let Err(error) = self.price_scales.move_series_to_pane(handle, target) {
            let rollback = self.panes.move_series(handle, previous_pane);
            debug_assert!(rollback.is_ok(), "pane ownership rollback must succeed");
            return Err(ChartError::PriceScale(error));
        }

        Ok(previous_pane)
    }

    pub fn pane_for_series(&self, handle: SeriesHandle) -> Result<PaneId, ChartError> {
        self.validate(handle)?;
        self.panes.pane_for_series(handle).map_err(ChartError::Pane)
    }

    pub fn set_pane_order(&mut self, order: &[PaneId]) -> Result<(), ChartError> {
        self.active()?;
        self.panes.set_pane_order(order).map_err(ChartError::Pane)
    }

    /// Computes renderer-neutral geometry from the chart's current pane state.
    pub fn compute_layout(
        &self,
        width: f64,
        height: f64,
        options: LayoutOptions,
    ) -> Result<ChartLayout, ChartError> {
        self.active()?;
        ChartLayout::compute(width, height, self.panes.panes(), options).map_err(ChartError::Layout)
    }

    pub const fn data_revision(&self) -> u64 {
        self.data_revision
    }

    pub fn data_changes_since(&self, revision: u64) -> DataChangeBatch {
        let oldest_revision = self.data_changes.front().map(ChartDataChange::revision);
        let history_truncated =
            oldest_revision.is_some_and(|oldest| revision < oldest.saturating_sub(1));
        let changes = self
            .data_changes
            .iter()
            .filter(|change| change.revision() > revision)
            .cloned()
            .collect();
        DataChangeBatch::new(self.data_revision, history_truncated, changes)
    }

    /// Current semantic visibility revision, independent from data revisions.
    pub const fn visibility_revision(&self) -> u64 {
        self.visibility_revision
    }

    /// Returns visibility transitions newer than the supplied renderer cursor.
    pub fn visibility_changes_since(&self, revision: u64) -> VisibilityChangeBatch {
        let oldest_revision = self
            .visibility_changes
            .front()
            .map(|change| change.revision());
        let history_truncated =
            oldest_revision.is_some_and(|oldest| revision < oldest.saturating_sub(1));
        let changes = self
            .visibility_changes
            .iter()
            .filter(|change| change.revision() > revision)
            .copied()
            .collect();
        VisibilityChangeBatch::new(self.visibility_revision, history_truncated, changes)
    }
    pub fn add_series(
        &mut self,
        k: SeriesKind,
        v: SeriesValueKind,
    ) -> Result<SeriesHandle, ChartError> {
        self.active()?;
        if !k.accepts(v) {
            return Err(ChartError::SeriesValueKindMismatch);
        }
        let id = SeriesId::new(self.next_series_id);
        self.next_series_id = self
            .next_series_id
            .checked_add(1)
            .ok_or(ChartError::SeriesIdExhausted)?;
        let h = SeriesHandle::new(self.id, id);
        let primary_pane = self.panes.primary_pane();
        self.panes
            .register_series(h, primary_pane)
            .map_err(ChartError::Pane)?;
        if let Err(error) = self.price_scales.register_series(h, primary_pane) {
            let _ = self.panes.unregister_series(h);
            return Err(ChartError::PriceScale(error));
        }
        if let Err(error) = self.data.insert_series(id, v) {
            let _ = self.price_scales.unregister_series(h);
            let _ = self.panes.unregister_series(h);
            return Err(error);
        }
        self.series
            .insert(id, SeriesDefinition::new(h, k, v, self.order.len()));
        self.order.push(id);
        Ok(h)
    }
    pub fn series(&self, h: SeriesHandle) -> Result<&SeriesDefinition, ChartError> {
        self.validate(h)?;
        self.series
            .get(&h.series_id())
            .ok_or(ChartError::UnknownSeries)
    }

    /// Changes whether a live series participates in visible chart behavior.
    /// Returns true only when the stored visibility state changes.
    pub fn set_series_visible(
        &mut self,
        handle: SeriesHandle,
        visible: bool,
    ) -> Result<bool, ChartError> {
        self.validate(handle)?;
        let current = self.series(handle)?.is_visible();
        if current == visible {
            return Ok(false);
        }
        let next_revision = self
            .visibility_revision
            .checked_add(1)
            .ok_or(ChartError::VisibilityRevisionExhausted)?;
        let definition = self
            .series
            .get_mut(&handle.series_id())
            .ok_or(ChartError::UnknownSeries)?;
        *definition = definition.with_visibility(visible);
        self.visibility_revision = next_revision;
        self.visibility_changes
            .push_back(ChartVisibilityChange::new(next_revision, handle, visible));
        if self.visibility_changes.len() > VISIBILITY_CHANGE_HISTORY_LIMIT {
            self.visibility_changes.pop_front();
        }
        Ok(true)
    }

    pub fn is_series_visible(&self, handle: SeriesHandle) -> Result<bool, ChartError> {
        Ok(self.series(handle)?.is_visible())
    }

    pub fn series_in_order(&self) -> impl Iterator<Item = &SeriesDefinition> {
        self.order.iter().filter_map(|id| self.series.get(id))
    }

    /// Iterates visible series in their current z-order.
    pub fn visible_series_in_order(&self) -> impl Iterator<Item = SeriesHandle> + '_ {
        self.series_in_order()
            .filter(|definition| definition.is_visible())
            .map(|definition| definition.handle())
    }
    pub fn remove_series(&mut self, h: SeriesHandle) -> Result<(), ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        self.data.remove_series(h.series_id())?;
        self.price_scales
            .unregister_series(h)
            .map_err(ChartError::PriceScale)?;
        self.panes.unregister_series(h).map_err(ChartError::Pane)?;
        self.series.remove(&h.series_id());
        self.order.retain(|id| *id != h.series_id());
        self.refresh_order();
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::SeriesRemoval,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(())
    }
    pub fn set_series_order(&mut self, hs: &[SeriesHandle]) -> Result<(), ChartError> {
        self.active()?;
        if hs.len() != self.series.len() {
            return Err(ChartError::InvalidSeriesOrder);
        }
        let mut ids = Vec::with_capacity(hs.len());
        for h in hs {
            self.validate(*h)?;
            if ids.contains(&h.series_id()) {
                return Err(ChartError::InvalidSeriesOrder);
            }
            ids.push(h.series_id())
        }
        self.order = ids;
        self.refresh_order();
        Ok(())
    }
    pub fn set_scalar_data(
        &mut self,
        h: SeriesHandle,
        d: Vec<Observation<FiniteValue>>,
    ) -> Result<(), ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        self.data.set_scalar_data(h.series_id(), d)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::FullReplacement,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(())
    }

    /// Atomically replaces data for multiple series with one shared-domain rebuild.
    ///
    /// Handles must belong to this chart and may occur only once. All series
    /// kinds, observations, time domains, and derived indexes are validated
    /// before any replacement becomes visible.
    pub fn set_series_data(
        &mut self,
        replacements: Vec<SeriesDataReplacement>,
    ) -> Result<(), ChartError> {
        self.active()?;
        if replacements.is_empty() {
            return Ok(());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let mut changed_handles = Vec::with_capacity(replacements.len());
        let mut seen = BTreeSet::new();
        let mut prepared = Vec::with_capacity(replacements.len());
        for replacement in replacements {
            let handle = replacement.handle();
            self.validate(handle)?;
            if !seen.insert(handle.series_id()) {
                return Err(ChartError::DuplicateSeriesDataReplacement);
            }
            changed_handles.push(handle);
            prepared.push((handle.series_id(), replacement.data()));
        }
        self.data.set_series_data(prepared)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::FullReplacement,
            previous_domain_len,
            changed_handles,
            range,
        );
        Ok(())
    }

    /// Applies latest-point updates to multiple series atomically.
    ///
    /// Returns one outcome per request in the same order as the input batch.
    /// Each series may occur only once; historical corrections use the explicit
    /// per-series historical update methods instead.
    pub fn update_series(
        &mut self,
        updates: Vec<SeriesUpdate>,
    ) -> Result<Vec<(SeriesHandle, UpdateOutcome)>, ChartError> {
        self.active()?;
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let times: Vec<_> = updates.iter().map(SeriesUpdate::time).collect();
        let mut seen = HashSet::with_capacity(updates.len());
        let mut handles = Vec::with_capacity(updates.len());
        for update in &updates {
            let handle = update.handle();
            self.validate(handle)?;
            if !seen.insert(handle.series_id()) {
                return Err(ChartError::DuplicateSeriesDataUpdate);
            }
            handles.push(handle);
        }
        let outcomes = self.data.update_series(updates)?;
        let range = self.logical_range_for_times(&times, false);
        self.record_data_change(
            ChartDataChangeKind::IncrementalUpdate,
            previous_domain_len,
            handles.clone(),
            range,
        );
        Ok(handles.into_iter().zip(outcomes).collect())
    }

    /// Applies historical corrections to several series as one transaction.
    ///
    /// Each series may appear only once. The returned outcomes preserve request
    /// order and distinguish inserted points from historical/latest replacements.
    pub fn update_series_historical(
        &mut self,
        updates: Vec<SeriesHistoricalUpdate>,
    ) -> Result<Vec<(SeriesHandle, UpdateOutcome)>, ChartError> {
        self.active()?;
        if updates.is_empty() {
            return Ok(Vec::new());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let times: Vec<_> = updates.iter().map(SeriesHistoricalUpdate::time).collect();
        let mut seen = HashSet::with_capacity(updates.len());
        let mut handles = Vec::with_capacity(updates.len());
        for update in &updates {
            let handle = update.handle();
            self.validate(handle)?;
            if !seen.insert(handle.series_id()) {
                return Err(ChartError::DuplicateSeriesHistoricalUpdate);
            }
            handles.push(handle);
        }
        let outcomes = self.data.update_series_historical(updates)?;
        let inserted = outcomes.contains(&UpdateOutcome::InsertedHistorical);
        let domain_change_index = outcomes
            .iter()
            .zip(&times)
            .filter(|(outcome, _)| **outcome == UpdateOutcome::InsertedHistorical)
            .filter_map(|(_, time)| self.data.shared_time_domain().index_of(*time))
            .min();
        let range = self.logical_range_for_times(&times, inserted);
        self.record_data_change_with_domain_index(
            ChartDataChangeKind::HistoricalCorrection,
            previous_domain_len,
            domain_change_index,
            handles.clone(),
            range,
        );
        Ok(handles.into_iter().zip(outcomes).collect())
    }

    pub fn set_volume_data(
        &mut self,
        h: SeriesHandle,
        d: Vec<Observation<VolumeValue>>,
    ) -> Result<(), ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        self.data.set_volume_data(h.series_id(), d)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::FullReplacement,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(())
    }
    pub fn set_ohlc_data(
        &mut self,
        h: SeriesHandle,
        d: Vec<Observation<Ohlc>>,
    ) -> Result<(), ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        self.data.set_ohlc_data(h.series_id(), d)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::FullReplacement,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(())
    }
    pub fn update_scalar(
        &mut self,
        h: SeriesHandle,
        p: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_scalar(h.series_id(), p)?;
        let range = self.logical_range_for_times(&[time], false);
        self.record_data_change(
            ChartDataChangeKind::IncrementalUpdate,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn update_volume(
        &mut self,
        h: SeriesHandle,
        p: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_volume(h.series_id(), p)?;
        let range = self.logical_range_for_times(&[time], false);
        self.record_data_change(
            ChartDataChangeKind::IncrementalUpdate,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn update_ohlc(
        &mut self,
        h: SeriesHandle,
        p: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_ohlc(h.series_id(), p)?;
        let range = self.logical_range_for_times(&[time], false);
        self.record_data_change(
            ChartDataChangeKind::IncrementalUpdate,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn update_scalar_historical(
        &mut self,
        h: SeriesHandle,
        p: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_scalar_historical(h.series_id(), p)?;
        let range =
            self.logical_range_for_times(&[time], outcome == UpdateOutcome::InsertedHistorical);
        let domain_change_index = (outcome == UpdateOutcome::InsertedHistorical)
            .then(|| self.data.shared_time_domain().index_of(time))
            .flatten();
        self.record_data_change_with_domain_index(
            ChartDataChangeKind::HistoricalCorrection,
            previous_domain_len,
            domain_change_index,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn update_volume_historical(
        &mut self,
        h: SeriesHandle,
        p: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_volume_historical(h.series_id(), p)?;
        let range =
            self.logical_range_for_times(&[time], outcome == UpdateOutcome::InsertedHistorical);
        let domain_change_index = (outcome == UpdateOutcome::InsertedHistorical)
            .then(|| self.data.shared_time_domain().index_of(time))
            .flatten();
        self.record_data_change_with_domain_index(
            ChartDataChangeKind::HistoricalCorrection,
            previous_domain_len,
            domain_change_index,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn update_ohlc_historical(
        &mut self,
        h: SeriesHandle,
        p: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.validate(h)?;
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let time = p.time();
        let outcome = self.data.update_ohlc_historical(h.series_id(), p)?;
        let range =
            self.logical_range_for_times(&[time], outcome == UpdateOutcome::InsertedHistorical);
        let domain_change_index = (outcome == UpdateOutcome::InsertedHistorical)
            .then(|| self.data.shared_time_domain().index_of(time))
            .flatten();
        self.record_data_change_with_domain_index(
            ChartDataChangeKind::HistoricalCorrection,
            previous_domain_len,
            domain_change_index,
            vec![h],
            range,
        );
        Ok(outcome)
    }
    pub fn pop_scalar(
        &mut self,
        h: SeriesHandle,
        n: usize,
    ) -> Result<Vec<Observation<FiniteValue>>, ChartError> {
        self.validate(h)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let removed = self.data.pop_scalar(h.series_id(), n)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::Truncation,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(removed)
    }
    pub fn pop_volume(
        &mut self,
        h: SeriesHandle,
        n: usize,
    ) -> Result<Vec<Observation<VolumeValue>>, ChartError> {
        self.validate(h)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let removed = self.data.pop_volume(h.series_id(), n)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::Truncation,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(removed)
    }
    pub fn pop_ohlc(
        &mut self,
        h: SeriesHandle,
        n: usize,
    ) -> Result<Vec<Observation<Ohlc>>, ChartError> {
        self.validate(h)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        self.ensure_data_revision_available()?;
        let previous_domain_len = self.data.shared_time_domain().len();
        let removed = self.data.pop_ohlc(h.series_id(), n)?;
        let range = self.full_logical_range();
        self.record_data_change(
            ChartDataChangeKind::Truncation,
            previous_domain_len,
            vec![h],
            range,
        );
        Ok(removed)
    }
    pub fn remove(&mut self) {
        let handles: Vec<_> = self
            .series_in_order()
            .map(|definition| definition.handle())
            .collect();
        for handle in handles {
            let _ = self.price_scales.unregister_series(handle);
            let _ = self.panes.unregister_series(handle);
        }
        self.data.clear();
        self.auto_range_cache.clear();
        self.series.clear();
        self.order.clear();
        self.removed = true
    }
    fn ensure_data_revision_available(&self) -> Result<(), ChartError> {
        if self.data_revision == u64::MAX {
            Err(ChartError::DataRevisionExhausted)
        } else {
            Ok(())
        }
    }

    fn record_data_change(
        &mut self,
        kind: ChartDataChangeKind,
        previous_domain_len: usize,
        series: Vec<SeriesHandle>,
        logical_range: Option<LogicalRange>,
    ) {
        self.record_data_change_with_domain_index(
            kind,
            previous_domain_len,
            None,
            series,
            logical_range,
        );
    }

    fn record_data_change_with_domain_index(
        &mut self,
        kind: ChartDataChangeKind,
        previous_domain_len: usize,
        domain_change_index: Option<LogicalIndex>,
        series: Vec<SeriesHandle>,
        logical_range: Option<LogicalRange>,
    ) {
        self.data_revision += 1;
        self.data_changes.push_back(ChartDataChange::new(
            self.data_revision,
            kind,
            previous_domain_len,
            self.data.shared_time_domain().len(),
            domain_change_index,
            series,
            logical_range,
        ));
        if self.data_changes.len() > DATA_CHANGE_HISTORY_LIMIT {
            self.data_changes.pop_front();
        }
    }

    fn full_logical_range(&self) -> Option<LogicalRange> {
        let last = i64::try_from(self.data.shared_time_domain().len().checked_sub(1)?).ok()?;
        LogicalRange::new(LogicalIndex::new(0), LogicalIndex::new(last))
    }

    fn logical_range_for_times(
        &self,
        times: &[crate::time::TimePoint],
        extend_to_domain_end: bool,
    ) -> Option<LogicalRange> {
        let mut indexes = times
            .iter()
            .filter_map(|time| self.data.shared_time_domain().index_of(*time));
        let first = indexes.next()?;
        let (mut from, mut to) = (first, first);
        for index in indexes {
            from = from.min(index);
            to = to.max(index);
        }
        if extend_to_domain_end {
            let last = i64::try_from(self.data.shared_time_domain().len().checked_sub(1)?).ok()?;
            to = LogicalIndex::new(last);
        }
        LogicalRange::new(from, to)
    }

    fn validate(&self, h: SeriesHandle) -> Result<(), ChartError> {
        self.active()?;
        if h.chart_id() != self.id {
            return Err(ChartError::ForeignSeriesHandle);
        }
        if !self.series.contains_key(&h.series_id()) {
            return Err(ChartError::UnknownSeries);
        }
        Ok(())
    }
    fn active(&self) -> Result<(), ChartError> {
        if self.removed {
            Err(ChartError::ChartRemoved)
        } else {
            Ok(())
        }
    }
    fn refresh_order(&mut self) {
        for (i, id) in self.order.iter().enumerate() {
            if let Some(s) = self.series.get_mut(id) {
                *s = s.with_order(i)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{CalendarDate, TimePoint, UtcTimestamp};

    fn timestamp(milliseconds: i64) -> TimePoint {
        TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
    }

    fn scalar(time: TimePoint, value: f64) -> Observation<FiniteValue> {
        Observation::value(time, FiniteValue::new(value).unwrap()).unwrap()
    }

    #[test]
    fn rejects_handles_from_another_chart() {
        let mut first = ChartModel::new().unwrap();
        let second = ChartModel::new().unwrap();
        let handle = first
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();

        assert_eq!(second.series(handle), Err(ChartError::ForeignSeriesHandle));
    }

    #[test]
    fn maintains_one_shared_domain_and_incremental_series_indexes() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();

        chart
            .set_scalar_data(
                line,
                vec![
                    scalar(timestamp(1_000), 10.0),
                    scalar(timestamp(3_000), 30.0),
                ],
            )
            .unwrap();
        chart
            .set_scalar_data(area, vec![scalar(timestamp(2_000), 20.0)])
            .unwrap();

        let domain = chart.data().shared_time_domain();
        assert_eq!(domain.len(), 3);
        assert_eq!(
            chart
                .data()
                .index_map(line.series_id())
                .unwrap()
                .observation_count(),
            2
        );
        assert_eq!(
            chart
                .data()
                .index_map(area.series_id())
                .unwrap()
                .observation_count(),
            1
        );

        chart
            .update_scalar(line, scalar(timestamp(4_000), 40.0))
            .unwrap();
        assert_eq!(chart.data().shared_time_domain().len(), 4);
        assert_eq!(
            chart
                .data()
                .index_map(line.series_id())
                .unwrap()
                .observation_count(),
            3
        );
        assert_eq!(
            chart
                .data()
                .index_map(area.series_id())
                .unwrap()
                .shared_domain_len(),
            4
        );
    }

    #[test]
    fn incremental_update_reuses_a_coordinate_already_in_the_shared_domain() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();

        chart
            .set_scalar_data(line, vec![scalar(timestamp(1_000), 1.0)])
            .unwrap();
        chart
            .set_scalar_data(area, vec![scalar(timestamp(2_000), 2.0)])
            .unwrap();

        chart
            .update_scalar(line, scalar(timestamp(2_000), 3.0))
            .unwrap();

        let index = chart.data().index_map(line.series_id()).unwrap();
        assert_eq!(chart.data().shared_time_domain().len(), 2);
        assert_eq!(index.observation_count(), 2);
        assert_eq!(
            index.observation_index_at(crate::data::LogicalIndex::new(1)),
            Some(1)
        );
        assert_eq!(
            chart.data().scalar_data(line.series_id()).unwrap()[1].value_ref(),
            Some(&FiniteValue::new(3.0).unwrap())
        );
    }

    #[test]
    fn incremental_append_before_another_series_tail_rebuilds_shifted_indexes() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();
        chart
            .set_scalar_data(
                line,
                vec![scalar(timestamp(1_000), 1.0), scalar(timestamp(2_000), 2.0)],
            )
            .unwrap();
        chart
            .set_scalar_data(
                area,
                vec![
                    scalar(timestamp(1_000), 10.0),
                    scalar(timestamp(3_000), 30.0),
                ],
            )
            .unwrap();

        assert_eq!(
            chart.update_scalar(line, scalar(timestamp(2_500), 2.5)),
            Ok(UpdateOutcome::Appended)
        );

        let domain = chart.data().shared_time_domain();
        assert_eq!(domain.len(), 4);
        assert_eq!(
            domain.time_at(crate::data::LogicalIndex::new(2)),
            Some(timestamp(2_500))
        );
        let line_index = chart.data().index_map(line.series_id()).unwrap();
        let area_index = chart.data().index_map(area.series_id()).unwrap();
        assert_eq!(
            line_index.observation_index_at(crate::data::LogicalIndex::new(2)),
            Some(2)
        );
        assert_eq!(
            area_index.observation_index_at(crate::data::LogicalIndex::new(3)),
            Some(1)
        );
        assert_eq!(area_index.shared_domain_len(), 4);
    }
    #[test]
    fn historical_insertions_rebuild_indexes_without_cloning_series_buffers() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();
        chart
            .set_scalar_data(
                line,
                vec![scalar(timestamp(1_000), 1.0), scalar(timestamp(3_000), 3.0)],
            )
            .unwrap();
        chart
            .set_scalar_data(
                area,
                vec![
                    scalar(timestamp(2_000), 20.0),
                    scalar(timestamp(4_000), 40.0),
                ],
            )
            .unwrap();

        assert_eq!(
            chart.update_scalar_historical(line, scalar(timestamp(2_000), 2.0)),
            Ok(UpdateOutcome::InsertedHistorical)
        );
        let domain = chart.data().shared_time_domain();
        assert_eq!(domain.len(), 4);
        let line_index = chart.data().index_map(line.series_id()).unwrap();
        let area_index = chart.data().index_map(area.series_id()).unwrap();
        assert_eq!(
            line_index.observation_index_at(crate::data::LogicalIndex::new(1)),
            Some(1)
        );
        assert_eq!(
            area_index.observation_index_at(crate::data::LogicalIndex::new(1)),
            Some(0)
        );

        let before = line_index.clone();
        assert_eq!(
            chart.update_scalar_historical(line, scalar(timestamp(2_000), 22.0)),
            Ok(UpdateOutcome::ReplacedHistorical)
        );
        assert_eq!(chart.data().index_map(line.series_id()).unwrap(), &before);
        assert_eq!(
            chart.data().scalar_data(line.series_id()).unwrap()[1].value_ref(),
            Some(&FiniteValue::new(22.0).unwrap())
        );
    }

    #[test]
    fn pop_rebuilds_indexes_from_retained_data_without_losing_shared_coordinates() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();

        chart
            .set_scalar_data(
                line,
                vec![
                    scalar(timestamp(1_000), 1.0),
                    scalar(timestamp(2_000), 2.0),
                    scalar(timestamp(3_000), 3.0),
                ],
            )
            .unwrap();
        chart
            .set_scalar_data(
                area,
                vec![
                    scalar(timestamp(2_000), 20.0),
                    scalar(timestamp(3_000), 30.0),
                    scalar(timestamp(4_000), 40.0),
                ],
            )
            .unwrap();

        assert!(chart.pop_scalar(line, 0).unwrap().is_empty());
        assert_eq!(chart.pop_scalar(line, 3).unwrap().len(), 3);
        assert!(
            chart
                .data()
                .scalar_data(line.series_id())
                .unwrap()
                .is_empty()
        );

        let domain = chart.data().shared_time_domain();
        assert_eq!(domain.len(), 3);
        assert_eq!(
            domain.time_at(crate::data::LogicalIndex::new(0)),
            Some(timestamp(2_000))
        );
        assert_eq!(
            domain.time_at(crate::data::LogicalIndex::new(2)),
            Some(timestamp(4_000))
        );

        let area_index = chart.data().index_map(area.series_id()).unwrap();
        assert_eq!(area_index.observation_count(), 3);
        assert_eq!(
            area_index.observation_index_at(crate::data::LogicalIndex::new(0)),
            Some(0)
        );
        assert_eq!(
            area_index.observation_index_at(crate::data::LogicalIndex::new(2)),
            Some(2)
        );

        assert_eq!(
            chart.pop_scalar(area, 4),
            Err(ChartError::Data(
                crate::data::DataError::PopCountExceedsSeriesLength
            ))
        );
        assert_eq!(chart.data().shared_time_domain().len(), 3);
        assert_eq!(chart.data().scalar_data(area.series_id()).unwrap().len(), 3);

        chart.pop_scalar(area, 3).unwrap();
        assert!(chart.data().shared_time_domain().is_empty());
        assert_eq!(
            chart
                .data()
                .index_map(line.series_id())
                .unwrap()
                .shared_domain_len(),
            0
        );
        assert_eq!(
            chart
                .data()
                .index_map(area.series_id())
                .unwrap()
                .shared_domain_len(),
            0
        );
    }

    #[test]
    fn rejected_incremental_update_preserves_series_and_shared_indexes() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        chart
            .set_scalar_data(
                line,
                vec![scalar(timestamp(1_000), 1.0), scalar(timestamp(3_000), 3.0)],
            )
            .unwrap();

        let before = chart.data().scalar_data(line.series_id()).unwrap().to_vec();
        let domain_len = chart.data().shared_time_domain().len();
        let index_len = chart
            .data()
            .index_map(line.series_id())
            .unwrap()
            .observation_count();

        assert_eq!(
            chart.update_scalar(line, scalar(timestamp(2_000), 2.0)),
            Err(ChartError::Data(crate::data::DataError::OutOfOrder))
        );
        assert_eq!(chart.data().scalar_data(line.series_id()).unwrap(), before);
        assert_eq!(chart.data().shared_time_domain().len(), domain_len);
        assert_eq!(
            chart
                .data()
                .index_map(line.series_id())
                .unwrap()
                .observation_count(),
            index_len
        );
    }

    #[test]
    fn rejects_invalid_series_order_without_mutating_order() {
        let mut chart = ChartModel::new().unwrap();
        let first = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let second = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();

        assert_eq!(
            chart.set_series_order(&[first, first]),
            Err(ChartError::InvalidSeriesOrder)
        );
        let order: Vec<_> = chart
            .series_in_order()
            .map(|series| series.handle())
            .collect();
        assert_eq!(order, vec![first, second]);
    }

    #[test]
    fn removal_invalidates_handles_and_releases_data() {
        let mut chart = ChartModel::new().unwrap();
        let handle = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        chart
            .set_scalar_data(handle, vec![scalar(timestamp(1_000), 1.0)])
            .unwrap();

        chart.remove();
        assert!(chart.is_removed());
        assert_eq!(chart.series(handle), Err(ChartError::ChartRemoved));
        assert!(chart.data().shared_time_domain().is_empty());
    }

    #[test]
    fn mixed_time_domains_fail_without_publishing_replacement() {
        let mut chart = ChartModel::new().unwrap();
        let line = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let area = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();
        chart
            .set_scalar_data(line, vec![scalar(timestamp(1_000), 1.0)])
            .unwrap();

        let date = CalendarDate::new(2026, 12, 17).unwrap();
        let invalid = scalar(TimePoint::CalendarDate(date), 2.0);
        assert_eq!(
            chart.set_scalar_data(area, vec![invalid]),
            Err(ChartError::Data(crate::data::DataError::MixedTimeDomains))
        );
        assert_eq!(chart.data().series_len(area.series_id()), Some(0));
        assert_eq!(chart.data().shared_time_domain().len(), 1);
    }
}

#[cfg(test)]
mod index_alignment_tests {
    use super::*;
    use crate::time::{TimePoint, UtcTimestamp};

    #[test]
    fn newly_added_empty_series_maps_the_existing_shared_domain() {
        let mut chart = ChartModel::new().unwrap();
        let first = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let time = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(1_000).unwrap());
        chart
            .set_scalar_data(
                first,
                vec![Observation::value(time, FiniteValue::new(1.0).unwrap()).unwrap()],
            )
            .unwrap();

        let second = chart
            .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
            .unwrap();
        let index = chart.data().index_map(second.series_id()).unwrap();
        assert_eq!(index.observation_count(), 0);
        assert_eq!(index.shared_domain_len(), 1);
        assert_eq!(
            index.observation_index_at(crate::data::LogicalIndex::new(0)),
            None
        );
    }
}

#[cfg(test)]
mod pane_lifecycle_tests {
    use super::*;
    use crate::{
        chart::PaneRegistryError,
        layout::{LayoutError, PaneId},
    };

    #[test]
    fn chart_model_owns_series_pane_lifecycle() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let series = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();

        assert_eq!(chart.pane_for_series(series), Ok(primary));
        assert_eq!(chart.panes().series_count(), 1);

        let secondary = chart.add_pane(1.0, 40.0).unwrap();
        assert_eq!(chart.move_series_to_pane(series, secondary), Ok(primary));
        assert_eq!(chart.pane_for_series(series), Ok(secondary));
        assert_eq!(
            chart.remove_pane(secondary),
            Err(ChartError::Pane(PaneRegistryError::PaneNotEmpty))
        );

        chart.remove_series(series).unwrap();
        assert_eq!(chart.panes().series_count(), 0);
        chart.remove_pane(secondary).unwrap();
        assert_eq!(chart.panes().panes().len(), 1);
    }

    #[test]
    fn chart_layout_uses_current_pane_ownership_and_order() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let secondary = chart.add_pane(3.0, 40.0).unwrap();
        chart.set_pane_order(&[secondary, primary]).unwrap();

        let layout = chart
            .compute_layout(800.0, 600.0, LayoutOptions::new(64.0, 24.0, 4.0).unwrap())
            .unwrap();

        assert_eq!(layout.panes().len(), 2);
        assert_eq!(layout.panes()[0].id(), secondary);
        assert_eq!(layout.panes()[1].id(), primary);
        assert_eq!(layout.panes()[0].bounds().y(), 0.0);
        assert!(layout.panes()[1].bounds().y() > layout.panes()[0].bounds().y());
    }

    #[test]
    fn failed_pane_move_and_invalid_layout_leave_chart_state_unchanged() {
        let mut chart = ChartModel::new().unwrap();
        let series = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let primary = chart.panes().primary_pane();
        let unknown = PaneId::new(u64::MAX);

        assert_eq!(
            chart.move_series_to_pane(series, unknown),
            Err(ChartError::Pane(PaneRegistryError::UnknownPane))
        );
        assert_eq!(chart.pane_for_series(series), Ok(primary));
        assert!(matches!(
            chart.add_pane(f64::NAN, 40.0),
            Err(ChartError::Layout(LayoutError::InvalidPaneWeight))
        ));
        assert_eq!(chart.panes().panes().len(), 1);
    }

    #[test]
    fn removing_chart_releases_all_series_pane_ownership() {
        let mut chart = ChartModel::new().unwrap();
        let series = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        chart.remove();
        assert_eq!(chart.panes().series_count(), 0);
        assert_eq!(chart.pane_for_series(series), Err(ChartError::ChartRemoved));
    }
}

#[cfg(test)]
mod pane_price_scale_lifecycle_tests {
    use super::*;
    use crate::chart::PriceAxisSide;
    use crate::scale::{PriceScaleMode, PriceScaleOptions};

    #[test]
    fn chart_model_keeps_pane_and_price_scale_ownership_synchronized() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let series = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let primary_scale = chart.price_scales().scale_for_series(series).unwrap();

        let secondary = chart.add_pane(1.0, 40.0).unwrap();
        let secondary_scale = chart
            .price_scales()
            .default_scale_for_pane(secondary)
            .unwrap();
        assert_ne!(primary_scale, secondary_scale);

        assert_eq!(chart.move_series_to_pane(series, secondary), Ok(primary));
        assert_eq!(chart.pane_for_series(series), Ok(secondary));
        assert_eq!(
            chart.price_scales().scale_for_series(series),
            Ok(secondary_scale)
        );

        let left = chart
            .add_price_scale(
                secondary,
                PriceAxisSide::Left,
                PriceScaleOptions::new(PriceScaleMode::Normal),
            )
            .unwrap();
        assert_eq!(
            chart.set_series_price_scale(series, left),
            Ok(secondary_scale)
        );
        assert_eq!(chart.price_scales().scale_for_series(series), Ok(left));
        assert_eq!(
            chart.remove_price_scale(left),
            Err(ChartError::PriceScale(
                super::super::PanePriceScaleRegistryError::ScaleNotEmpty
            ))
        );

        chart.remove_series(series).unwrap();
        chart.remove_price_scale(left).unwrap();
        chart.remove_pane(secondary).unwrap();
        assert_eq!(chart.price_scales().series_count(), 0);
        assert_eq!(chart.panes().panes().len(), 1);
        assert_eq!(
            chart.price_scales().default_scale_for_pane(primary),
            Ok(primary_scale)
        );
    }

    #[test]
    fn primary_pane_removal_does_not_mutate_price_scale_registry() {
        let mut chart = ChartModel::new().unwrap();
        let primary = chart.panes().primary_pane();
        let default_scale = chart
            .price_scales()
            .default_scale_for_pane(primary)
            .unwrap();
        assert_eq!(
            chart.remove_pane(primary),
            Err(ChartError::Pane(
                super::super::PaneRegistryError::PrimaryPaneRemoval
            ))
        );
        assert_eq!(
            chart.price_scales().default_scale_for_pane(primary),
            Ok(default_scale)
        );
    }
}
