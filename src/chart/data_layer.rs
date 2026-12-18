use super::series::{SeriesDataInput, SeriesHistoricalUpdateInput};
use super::{ChartError, SeriesId, SeriesValueKind};
use crate::{
    data::{
        DataError, HistoricalUpdatePlan, LogicalIndex, Observation, SeriesBuffer, SeriesIndexMap,
        SharedTimeDomain, UpdateOutcome, UpdatePlan,
    },
    scale::{PriceScaleAutoRangeSource, PriceScalePixelMargins, SeriesPriceScaleSource},
    time::TimePoint,
    values::{FiniteValue, Ohlc, VolumeValue},
};
use std::collections::BTreeMap;

/// Typed, borrowed autoscale adapter for one chart-owned series.
pub(crate) enum ChartSeriesPriceScaleSource<'a> {
    Scalar(SeriesPriceScaleSource<'a, FiniteValue>),
    Volume(SeriesPriceScaleSource<'a, VolumeValue>),
    Ohlc(SeriesPriceScaleSource<'a, Ohlc>),
}

impl PriceScaleAutoRangeSource for ChartSeriesPriceScaleSource<'_> {
    fn is_visible(&self) -> bool {
        match self {
            Self::Scalar(source) => source.is_visible(),
            Self::Volume(source) => source.is_visible(),
            Self::Ohlc(source) => source.is_visible(),
        }
    }

    fn validate_time_domain(
        &self,
        logical_count: usize,
    ) -> Result<(), crate::scale::PriceScaleError> {
        match self {
            Self::Scalar(source) => source.validate_time_domain(logical_count),
            Self::Volume(source) => source.validate_time_domain(logical_count),
            Self::Ohlc(source) => source.validate_time_domain(logical_count),
        }
    }

    fn visible_price_range(
        &self,
        visible: crate::scale::VisibleLogicalRange,
    ) -> Result<Option<crate::scale::PriceScaleSourceRange>, crate::scale::PriceScaleError> {
        match self {
            Self::Scalar(source) => source.visible_price_range(visible),
            Self::Volume(source) => source.visible_price_range(visible),
            Self::Ohlc(source) => source.visible_price_range(visible),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum SeriesData {
    Scalar(SeriesBuffer<FiniteValue>),
    Volume(SeriesBuffer<VolumeValue>),
    Ohlc(SeriesBuffer<Ohlc>),
}
impl SeriesData {
    fn new(kind: SeriesValueKind) -> Self {
        match kind {
            SeriesValueKind::Scalar => Self::Scalar(SeriesBuffer::new()),
            SeriesValueKind::Volume => Self::Volume(SeriesBuffer::new()),
            SeriesValueKind::Ohlc => Self::Ohlc(SeriesBuffer::new()),
        }
    }
    fn append_times(&self, out: &mut Vec<TimePoint>) {
        self.append_times_prefix(out, self.len());
    }
    fn append_times_prefix(&self, out: &mut Vec<TimePoint>, retained_len: usize) {
        match self {
            Self::Scalar(b) => out.extend(
                b.observations()[..retained_len]
                    .iter()
                    .map(Observation::time),
            ),
            Self::Volume(b) => out.extend(
                b.observations()[..retained_len]
                    .iter()
                    .map(Observation::time),
            ),
            Self::Ohlc(b) => out.extend(
                b.observations()[..retained_len]
                    .iter()
                    .map(Observation::time),
            ),
        }
    }
    fn index_map(
        &self,
        domain: &SharedTimeDomain,
        retained_len: usize,
    ) -> Result<SeriesIndexMap, ChartError> {
        let index = match self {
            Self::Scalar(b) => {
                SeriesIndexMap::new_from_observations(&b.observations()[..retained_len], domain)?
            }
            Self::Volume(b) => {
                SeriesIndexMap::new_from_observations(&b.observations()[..retained_len], domain)?
            }
            Self::Ohlc(b) => {
                SeriesIndexMap::new_from_observations(&b.observations()[..retained_len], domain)?
            }
        };
        Ok(index)
    }
    fn index_map_with_inserted_time(
        &self,
        domain: &SharedTimeDomain,
        insertion_index: usize,
        time: TimePoint,
    ) -> Result<SeriesIndexMap, ChartError> {
        let index = match self {
            Self::Scalar(b) => SeriesIndexMap::new_with_inserted_time(
                b.observations(),
                insertion_index,
                time,
                domain,
            )?,
            Self::Volume(b) => SeriesIndexMap::new_with_inserted_time(
                b.observations(),
                insertion_index,
                time,
                domain,
            )?,
            Self::Ohlc(b) => SeriesIndexMap::new_with_inserted_time(
                b.observations(),
                insertion_index,
                time,
                domain,
            )?,
        };
        Ok(index)
    }
    fn len(&self) -> usize {
        match self {
            Self::Scalar(b) => b.len(),
            Self::Volume(b) => b.len(),
            Self::Ohlc(b) => b.len(),
        }
    }

    fn same_kind(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Self::Scalar(_), Self::Scalar(_))
                | (Self::Volume(_), Self::Volume(_))
                | (Self::Ohlc(_), Self::Ohlc(_))
        )
    }

    fn time_at(&self, index: usize) -> Option<TimePoint> {
        match self {
            Self::Scalar(buffer) => buffer.observations().get(index).map(Observation::time),
            Self::Volume(buffer) => buffer.observations().get(index).map(Observation::time),
            Self::Ohlc(buffer) => buffer.observations().get(index).map(Observation::time),
        }
    }

    fn contains_time(&self, time: TimePoint) -> bool {
        match self {
            Self::Scalar(buffer) => observations_contain_time(buffer.observations(), time),
            Self::Volume(buffer) => observations_contain_time(buffer.observations(), time),
            Self::Ohlc(buffer) => observations_contain_time(buffer.observations(), time),
        }
    }
}

fn validate_batch_domain(
    domain: &mut Option<crate::time::TimeDomain>,
    time: TimePoint,
) -> Result<(), ChartError> {
    match domain {
        Some(existing) if *existing != time.domain() => Err(DataError::MixedTimeDomains.into()),
        Some(_) => Ok(()),
        None => {
            *domain = Some(time.domain());
            Ok(())
        }
    }
}

fn observations_contain_time<T: crate::values::ChartValue>(
    observations: &[Observation<T>],
    time: TimePoint,
) -> bool {
    observations
        .binary_search_by(|observation| {
            observation
                .time()
                .cmp_same_domain(time)
                .expect("all chart series share one validated time domain")
        })
        .is_ok()
}

impl SeriesDataInput {
    fn into_series_data(self) -> Result<SeriesData, ChartError> {
        match self {
            Self::Scalar(observations) => {
                let mut buffer = SeriesBuffer::new();
                buffer.replace_all(observations)?;
                Ok(SeriesData::Scalar(buffer))
            }
            Self::Volume(observations) => {
                let mut buffer = SeriesBuffer::new();
                buffer.replace_all(observations)?;
                Ok(SeriesData::Volume(buffer))
            }
            Self::Ohlc(observations) => {
                let mut buffer = SeriesBuffer::new();
                buffer.replace_all(observations)?;
                Ok(SeriesData::Ohlc(buffer))
            }
        }
    }
}

enum PreparedSeriesUpdate {
    Scalar {
        id: SeriesId,
        observation: Observation<FiniteValue>,
        plan: UpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
        observation_index: usize,
    },
    Volume {
        id: SeriesId,
        observation: Observation<VolumeValue>,
        plan: UpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
        observation_index: usize,
    },
    Ohlc {
        id: SeriesId,
        observation: Observation<Ohlc>,
        plan: UpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
        observation_index: usize,
    },
}

impl PreparedSeriesUpdate {
    fn id(&self) -> SeriesId {
        match self {
            Self::Scalar { id, .. } | Self::Volume { id, .. } | Self::Ohlc { id, .. } => *id,
        }
    }

    fn time(&self) -> TimePoint {
        match self {
            Self::Scalar { time, .. } | Self::Volume { time, .. } | Self::Ohlc { time, .. } => {
                *time
            }
        }
    }

    fn outcome(&self) -> UpdateOutcome {
        match self {
            Self::Scalar { outcome, .. }
            | Self::Volume { outcome, .. }
            | Self::Ohlc { outcome, .. } => *outcome,
        }
    }

    fn observation_index(&self) -> usize {
        match self {
            Self::Scalar {
                observation_index, ..
            }
            | Self::Volume {
                observation_index, ..
            }
            | Self::Ohlc {
                observation_index, ..
            } => *observation_index,
        }
    }

    fn apply(self, series: &mut BTreeMap<SeriesId, SeriesData>) -> UpdateOutcome {
        match self {
            Self::Scalar {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Scalar(buffer)) = series.get_mut(&id) else {
                    unreachable!("validated scalar series kind changed during batch preparation");
                };
                let applied = buffer.apply_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
            Self::Volume {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Volume(buffer)) = series.get_mut(&id) else {
                    unreachable!("validated volume series kind changed during batch preparation");
                };
                let applied = buffer.apply_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
            Self::Ohlc {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Ohlc(buffer)) = series.get_mut(&id) else {
                    unreachable!("validated OHLC series kind changed during batch preparation");
                };
                let applied = buffer.apply_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
        }
    }
}

enum PreparedHistoricalUpdate {
    Scalar {
        id: SeriesId,
        observation: Observation<FiniteValue>,
        plan: HistoricalUpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
    },
    Volume {
        id: SeriesId,
        observation: Observation<VolumeValue>,
        plan: HistoricalUpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
    },
    Ohlc {
        id: SeriesId,
        observation: Observation<Ohlc>,
        plan: HistoricalUpdatePlan,
        outcome: UpdateOutcome,
        time: TimePoint,
    },
}

impl PreparedHistoricalUpdate {
    fn id(&self) -> SeriesId {
        match self {
            Self::Scalar { id, .. } | Self::Volume { id, .. } | Self::Ohlc { id, .. } => *id,
        }
    }

    fn time(&self) -> TimePoint {
        match self {
            Self::Scalar { time, .. } | Self::Volume { time, .. } | Self::Ohlc { time, .. } => {
                *time
            }
        }
    }

    fn insertion_index(&self) -> Option<usize> {
        match self {
            Self::Scalar { plan, outcome, .. }
            | Self::Volume { plan, outcome, .. }
            | Self::Ohlc { plan, outcome, .. } => {
                (*outcome == UpdateOutcome::InsertedHistorical).then(|| plan.index())
            }
        }
    }

    fn apply(self, series: &mut BTreeMap<SeriesId, SeriesData>) -> UpdateOutcome {
        match self {
            Self::Scalar {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Scalar(buffer)) = series.get_mut(&id) else {
                    unreachable!(
                        "validated scalar series kind changed during historical batch preparation"
                    );
                };
                let applied = buffer.apply_historical_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
            Self::Volume {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Volume(buffer)) = series.get_mut(&id) else {
                    unreachable!(
                        "validated volume series kind changed during historical batch preparation"
                    );
                };
                let applied = buffer.apply_historical_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
            Self::Ohlc {
                id,
                observation,
                plan,
                outcome,
                ..
            } => {
                let Some(SeriesData::Ohlc(buffer)) = series.get_mut(&id) else {
                    unreachable!(
                        "validated OHLC series kind changed during historical batch preparation"
                    );
                };
                let applied = buffer.apply_historical_update(observation, plan);
                debug_assert_eq!(applied, outcome);
                applied
            }
        }
    }
}

enum PreparedPop {
    DomainUnchanged(SeriesIndexMap),
    DomainChanged {
        domain: SharedTimeDomain,
        indexes: BTreeMap<SeriesId, SeriesIndexMap>,
    },
}

enum PreparedHistoricalInsertion {
    DomainUnchanged(SeriesIndexMap),
    DomainChanged {
        domain: SharedTimeDomain,
        indexes: BTreeMap<SeriesId, SeriesIndexMap>,
    },
}

/// Coordinates heterogeneous series against one sorted, deduplicated time domain.
/// Replacement and historical operations publish only after rebuilding all indexes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartDataLayer {
    series: BTreeMap<SeriesId, SeriesData>,
    domain: SharedTimeDomain,
    indexes: BTreeMap<SeriesId, SeriesIndexMap>,
}
impl ChartDataLayer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces any number of series in one chart-wide data transaction.
    ///
    /// Every replacement is validated and every derived index is built before
    /// the new buffers, shared time domain, and index maps are published.
    /// Unmentioned series retain their existing buffers.
    pub fn set_series_data(
        &mut self,
        replacements: Vec<(SeriesId, SeriesDataInput)>,
    ) -> Result<(), ChartError> {
        if replacements.is_empty() {
            return Ok(());
        }

        let mut prepared = BTreeMap::new();
        for (id, input) in replacements {
            let current = self.series.get(&id).ok_or(ChartError::UnknownSeries)?;
            let replacement = input.into_series_data()?;
            if !current.same_kind(&replacement) {
                return Err(ChartError::SeriesValueKindMismatch);
            }
            if prepared.insert(id, replacement).is_some() {
                return Err(ChartError::DuplicateSeriesDataReplacement);
            }
        }

        self.commit_replacements(prepared)
    }

    /// Applies one latest-point update to each selected series as one transaction.
    ///
    /// Appended coordinates are sorted and deduplicated across the batch. The
    /// shared domain and all reverse maps are extended once per new coordinate;
    /// existing series buffers are never cloned or rebuilt on the live path.
    /// Historical corrections must use the explicit historical-update APIs.
    pub(crate) fn update_series(
        &mut self,
        updates: Vec<super::series::SeriesUpdate>,
    ) -> Result<Vec<UpdateOutcome>, ChartError> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }

        let mut batch_domain = self.domain.domain();
        let mut prepared = Vec::with_capacity(updates.len());

        for update in updates {
            let id = update.handle().series_id();
            let input = update.input();
            let data = self.series.get(&id).ok_or(ChartError::UnknownSeries)?;
            let update = match (data, input) {
                (
                    SeriesData::Scalar(buffer),
                    super::series::SeriesUpdateInput::Scalar(observation),
                ) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_update(&observation)?;
                    let outcome = plan.outcome();
                    if outcome == UpdateOutcome::Appended
                        && self.requires_historical_rebuild(observation.time())
                    {
                        return Err(DataError::ObservationTimeNotInSharedDomain.into());
                    }
                    PreparedSeriesUpdate::Scalar {
                        id,
                        time: observation.time(),
                        observation_index: buffer.len(),
                        observation,
                        plan,
                        outcome,
                    }
                }
                (
                    SeriesData::Volume(buffer),
                    super::series::SeriesUpdateInput::Volume(observation),
                ) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_update(&observation)?;
                    let outcome = plan.outcome();
                    if outcome == UpdateOutcome::Appended
                        && self.requires_historical_rebuild(observation.time())
                    {
                        return Err(DataError::ObservationTimeNotInSharedDomain.into());
                    }
                    PreparedSeriesUpdate::Volume {
                        id,
                        time: observation.time(),
                        observation_index: buffer.len(),
                        observation,
                        plan,
                        outcome,
                    }
                }
                (SeriesData::Ohlc(buffer), super::series::SeriesUpdateInput::Ohlc(observation)) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_update(&observation)?;
                    let outcome = plan.outcome();
                    if outcome == UpdateOutcome::Appended
                        && self.requires_historical_rebuild(observation.time())
                    {
                        return Err(DataError::ObservationTimeNotInSharedDomain.into());
                    }
                    PreparedSeriesUpdate::Ohlc {
                        id,
                        time: observation.time(),
                        observation_index: buffer.len(),
                        observation,
                        plan,
                        outcome,
                    }
                }
                _ => return Err(ChartError::SeriesValueKindMismatch),
            };
            prepared.push(update);
        }

        let mut new_times: Vec<_> = prepared
            .iter()
            .filter(|update| update.outcome() == UpdateOutcome::Appended)
            .map(PreparedSeriesUpdate::time)
            .filter(|time| self.domain.index_of(*time).is_none())
            .collect();
        new_times.sort_unstable_by(|left, right| {
            left.cmp_same_domain(*right)
                .expect("all batch timestamps were validated to share one domain")
        });
        new_times.dedup();

        let final_domain_len = self
            .domain
            .len()
            .checked_add(new_times.len())
            .ok_or(DataError::ObservationTimeNotInSharedDomain)?;
        let mut logical_indices = Vec::with_capacity(prepared.len());
        for update in &prepared {
            if update.outcome() != UpdateOutcome::Appended {
                logical_indices.push(None);
                continue;
            }
            let time = update.time();
            let logical = if let Some(existing) = self.domain.index_of(time) {
                existing
            } else {
                let position = new_times
                    .binary_search_by(|candidate| {
                        candidate
                            .cmp_same_domain(time)
                            .expect("batch timestamps share one validated domain")
                    })
                    .map_err(|_| DataError::ObservationTimeNotInSharedDomain)?;
                let index = self
                    .domain
                    .len()
                    .checked_add(position)
                    .ok_or(DataError::ObservationTimeNotInSharedDomain)?;
                LogicalIndex::new(
                    i64::try_from(index)
                        .map_err(|_| DataError::ObservationTimeNotInSharedDomain)?,
                )
            };
            let index = self
                .indexes
                .get(&update.id())
                .ok_or(ChartError::UnknownSeries)?;
            if index.shared_domain_len() != self.domain.len()
                || index.observation_count() != update.observation_index()
                || usize::try_from(logical.get()).map_or(true, |value| value >= final_domain_len)
                || self
                    .domain
                    .index_of(time)
                    .is_some_and(|_| index.observation_index_at(logical).is_some())
            {
                return Err(DataError::ObservationTimeNotInSharedDomain.into());
            }
            logical_indices.push(Some(logical));
        }

        // No fallible operation remains after this point: every timestamp is
        // same-domain, strictly after the current tail, sorted and unique.
        for time in new_times {
            self.domain.append_validated(time);
            for index in self.indexes.values_mut() {
                index.append_shared_coordinate();
            }
        }

        let mut outcomes = Vec::with_capacity(prepared.len());
        for (update, logical) in prepared.into_iter().zip(logical_indices) {
            let id = update.id();
            let time = update.time();
            let outcome = update.apply(&mut self.series);
            if outcome == UpdateOutcome::Appended {
                let logical = logical.expect("appended updates have a prepared logical index");
                debug_assert_eq!(self.domain.time_at(logical), Some(time));
                let index = self
                    .indexes
                    .get_mut(&id)
                    .expect("series index was validated before publishing the batch");
                let appended = index.append_observation(logical, index.observation_count());
                debug_assert!(appended);
            }
            outcomes.push(outcome);
        }

        Ok(outcomes)
    }

    /// Applies historical corrections to several series in one chart-wide transaction.
    ///
    /// When any correction introduces a new shared coordinate, the domain and
    /// all reverse maps are rebuilt once from the virtual post-update data.
    /// Corrections at coordinates already owned by another series rebuild only
    /// the affected series maps. Series buffers are never cloned.
    pub(crate) fn update_series_historical(
        &mut self,
        updates: Vec<super::series::SeriesHistoricalUpdate>,
    ) -> Result<Vec<UpdateOutcome>, ChartError> {
        if updates.is_empty() {
            return Ok(Vec::new());
        }

        let mut batch_domain = self.domain.domain();
        let mut prepared = Vec::with_capacity(updates.len());

        for update in updates {
            let id = update.handle().series_id();
            let input = update.input();
            let data = self.series.get(&id).ok_or(ChartError::UnknownSeries)?;
            let correction = match (data, input) {
                (SeriesData::Scalar(buffer), SeriesHistoricalUpdateInput::Scalar(observation)) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_historical_update(&observation)?;
                    PreparedHistoricalUpdate::Scalar {
                        id,
                        time: observation.time(),
                        outcome: plan.outcome(),
                        observation,
                        plan,
                    }
                }
                (SeriesData::Volume(buffer), SeriesHistoricalUpdateInput::Volume(observation)) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_historical_update(&observation)?;
                    PreparedHistoricalUpdate::Volume {
                        id,
                        time: observation.time(),
                        outcome: plan.outcome(),
                        observation,
                        plan,
                    }
                }
                (SeriesData::Ohlc(buffer), SeriesHistoricalUpdateInput::Ohlc(observation)) => {
                    self.ensure_domain(observation.time())?;
                    validate_batch_domain(&mut batch_domain, observation.time())?;
                    let plan = buffer.preview_historical_update(&observation)?;
                    PreparedHistoricalUpdate::Ohlc {
                        id,
                        time: observation.time(),
                        outcome: plan.outcome(),
                        observation,
                        plan,
                    }
                }
                _ => return Err(ChartError::SeriesValueKindMismatch),
            };
            prepared.push(correction);
        }

        let insertions: Vec<_> = prepared
            .iter()
            .filter_map(|update| {
                update
                    .insertion_index()
                    .map(|index| (update.id(), index, update.time()))
            })
            .collect();

        let prepared_indexes = if insertions.is_empty() {
            None
        } else {
            let domain_changed = insertions
                .iter()
                .any(|(_, _, time)| self.domain.index_of(*time).is_none());

            if domain_changed {
                let mut points = Vec::new();
                for data in self.series.values() {
                    data.append_times(&mut points);
                }
                points.extend(insertions.iter().map(|(_, _, time)| *time));
                let domain = SharedTimeDomain::from_time_points(points)?;

                let mut indexes = BTreeMap::new();
                for (id, data) in &self.series {
                    let index = if let Some((_, insertion_index, time)) =
                        insertions.iter().find(|(target, _, _)| target == id)
                    {
                        data.index_map_with_inserted_time(&domain, *insertion_index, *time)?
                    } else {
                        data.index_map(&domain, data.len())?
                    };
                    indexes.insert(*id, index);
                }
                Some((Some(domain), indexes))
            } else {
                let mut indexes = BTreeMap::new();
                for (id, insertion_index, time) in &insertions {
                    let data = self.series.get(id).ok_or(ChartError::UnknownSeries)?;
                    indexes.insert(
                        *id,
                        data.index_map_with_inserted_time(&self.domain, *insertion_index, *time)?,
                    );
                }
                Some((None, indexes))
            }
        };

        let mut outcomes = Vec::with_capacity(prepared.len());
        for correction in prepared {
            outcomes.push(correction.apply(&mut self.series));
        }

        match prepared_indexes {
            Some((Some(domain), indexes)) => {
                self.domain = domain;
                self.indexes = indexes;
            }
            Some((None, indexes)) => {
                for (id, index) in indexes {
                    self.indexes.insert(id, index);
                }
            }
            None => {}
        }

        Ok(outcomes)
    }

    pub(crate) fn price_scale_source(
        &self,
        id: SeriesId,
        margins: PriceScalePixelMargins,
    ) -> Option<ChartSeriesPriceScaleSource<'_>> {
        let index_map = self.index_map(id)?;
        if let Some(data) = self.scalar_data(id) {
            return Some(ChartSeriesPriceScaleSource::Scalar(
                SeriesPriceScaleSource::from_observations(data, index_map, margins),
            ));
        }
        if let Some(data) = self.volume_data(id) {
            return Some(ChartSeriesPriceScaleSource::Volume(
                SeriesPriceScaleSource::from_observations(data, index_map, margins),
            ));
        }
        self.ohlc_data(id).map(|data| {
            ChartSeriesPriceScaleSource::Ohlc(SeriesPriceScaleSource::from_observations(
                data, index_map, margins,
            ))
        })
    }

    pub fn shared_time_domain(&self) -> &SharedTimeDomain {
        &self.domain
    }
    pub fn index_map(&self, id: SeriesId) -> Option<&SeriesIndexMap> {
        self.indexes.get(&id)
    }
    pub fn series_len(&self, id: SeriesId) -> Option<usize> {
        self.series.get(&id).map(SeriesData::len)
    }
    pub fn scalar_data(&self, id: SeriesId) -> Option<&[Observation<FiniteValue>]> {
        match self.series.get(&id)? {
            SeriesData::Scalar(b) => Some(b.observations()),
            _ => None,
        }
    }
    pub fn volume_data(&self, id: SeriesId) -> Option<&[Observation<VolumeValue>]> {
        match self.series.get(&id)? {
            SeriesData::Volume(b) => Some(b.observations()),
            _ => None,
        }
    }
    pub fn ohlc_data(&self, id: SeriesId) -> Option<&[Observation<Ohlc>]> {
        match self.series.get(&id)? {
            SeriesData::Ohlc(b) => Some(b.observations()),
            _ => None,
        }
    }
    pub(crate) fn insert_series(
        &mut self,
        id: SeriesId,
        kind: SeriesValueKind,
    ) -> Result<(), ChartError> {
        let data = SeriesData::new(kind);
        let index = match &data {
            SeriesData::Scalar(buffer) => SeriesIndexMap::new(buffer, &self.domain)?,
            SeriesData::Volume(buffer) => SeriesIndexMap::new(buffer, &self.domain)?,
            SeriesData::Ohlc(buffer) => SeriesIndexMap::new(buffer, &self.domain)?,
        };
        self.series.insert(id, data);
        self.indexes.insert(id, index);
        Ok(())
    }
    pub(crate) fn remove_series(&mut self, id: SeriesId) -> Result<(), ChartError> {
        if !self.series.contains_key(&id) {
            return Err(ChartError::UnknownSeries);
        }
        self.commit_removal(id)
    }

    pub fn set_scalar_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<FiniteValue>>,
    ) -> Result<(), ChartError> {
        let mut buffer = match self.series.get(&id) {
            Some(SeriesData::Scalar(_)) => SeriesBuffer::new(),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        buffer.replace_all(d)?;
        self.commit_replacement(id, SeriesData::Scalar(buffer))
    }
    pub fn set_volume_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<VolumeValue>>,
    ) -> Result<(), ChartError> {
        let mut buffer = match self.series.get(&id) {
            Some(SeriesData::Volume(_)) => SeriesBuffer::new(),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        buffer.replace_all(d)?;
        self.commit_replacement(id, SeriesData::Volume(buffer))
    }
    pub fn set_ohlc_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<Ohlc>>,
    ) -> Result<(), ChartError> {
        let mut buffer = match self.series.get(&id) {
            Some(SeriesData::Ohlc(_)) => SeriesBuffer::new(),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        buffer.replace_all(d)?;
        self.commit_replacement(id, SeriesData::Ohlc(buffer))
    }

    pub fn update_scalar(
        &mut self,
        id: SeriesId,
        observation: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let plan = match self.series.get(&id) {
            Some(SeriesData::Scalar(buffer)) => buffer.preview_update(&observation)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        if outcome == UpdateOutcome::Appended
            && self.requires_historical_rebuild(observation.time())
        {
            let insertion_index = match self.series.get(&id) {
                Some(SeriesData::Scalar(buffer)) => buffer.len(),
                Some(_) => return Err(ChartError::SeriesValueKindMismatch),
                None => return Err(ChartError::UnknownSeries),
            };
            let prepared =
                self.prepare_historical_insertion(id, insertion_index, observation.time())?;
            let Some(SeriesData::Scalar(buffer)) = self.series.get_mut(&id) else {
                unreachable!("series kind was validated before preparing the append");
            };
            let applied = buffer.apply_update(observation, plan);
            debug_assert_eq!(applied, outcome);
            self.publish_historical_insertion(id, prepared);
            return Ok(outcome);
        }
        self.commit_update(id, observation.time(), outcome)?;
        let Some(SeriesData::Scalar(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before committing the update");
        };
        let applied = buffer.apply_update(observation, plan);
        debug_assert_eq!(applied, outcome);
        Ok(outcome)
    }

    pub fn update_volume(
        &mut self,
        id: SeriesId,
        observation: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let plan = match self.series.get(&id) {
            Some(SeriesData::Volume(buffer)) => buffer.preview_update(&observation)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        if outcome == UpdateOutcome::Appended
            && self.requires_historical_rebuild(observation.time())
        {
            let insertion_index = match self.series.get(&id) {
                Some(SeriesData::Volume(buffer)) => buffer.len(),
                Some(_) => return Err(ChartError::SeriesValueKindMismatch),
                None => return Err(ChartError::UnknownSeries),
            };
            let prepared =
                self.prepare_historical_insertion(id, insertion_index, observation.time())?;
            let Some(SeriesData::Volume(buffer)) = self.series.get_mut(&id) else {
                unreachable!("series kind was validated before preparing the append");
            };
            let applied = buffer.apply_update(observation, plan);
            debug_assert_eq!(applied, outcome);
            self.publish_historical_insertion(id, prepared);
            return Ok(outcome);
        }
        self.commit_update(id, observation.time(), outcome)?;
        let Some(SeriesData::Volume(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before committing the update");
        };
        let applied = buffer.apply_update(observation, plan);
        debug_assert_eq!(applied, outcome);
        Ok(outcome)
    }

    pub fn update_ohlc(
        &mut self,
        id: SeriesId,
        observation: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let plan = match self.series.get(&id) {
            Some(SeriesData::Ohlc(buffer)) => buffer.preview_update(&observation)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        if outcome == UpdateOutcome::Appended
            && self.requires_historical_rebuild(observation.time())
        {
            let insertion_index = match self.series.get(&id) {
                Some(SeriesData::Ohlc(buffer)) => buffer.len(),
                Some(_) => return Err(ChartError::SeriesValueKindMismatch),
                None => return Err(ChartError::UnknownSeries),
            };
            let prepared =
                self.prepare_historical_insertion(id, insertion_index, observation.time())?;
            let Some(SeriesData::Ohlc(buffer)) = self.series.get_mut(&id) else {
                unreachable!("series kind was validated before preparing the append");
            };
            let applied = buffer.apply_update(observation, plan);
            debug_assert_eq!(applied, outcome);
            self.publish_historical_insertion(id, prepared);
            return Ok(outcome);
        }
        self.commit_update(id, observation.time(), outcome)?;
        let Some(SeriesData::Ohlc(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before committing the update");
        };
        let applied = buffer.apply_update(observation, plan);
        debug_assert_eq!(applied, outcome);
        Ok(outcome)
    }

    pub fn update_scalar_historical(
        &mut self,
        id: SeriesId,
        p: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        let plan = match self.series.get(&id) {
            Some(SeriesData::Scalar(buffer)) => buffer.preview_historical_update(&p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        let prepared = if outcome == UpdateOutcome::InsertedHistorical {
            Some(self.prepare_historical_insertion(id, plan.index(), p.time())?)
        } else {
            None
        };
        let Some(SeriesData::Scalar(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the historical update");
        };
        let applied = buffer.apply_historical_update(p, plan);
        debug_assert_eq!(applied, outcome);
        if let Some(prepared) = prepared {
            self.publish_historical_insertion(id, prepared);
        }
        Ok(outcome)
    }
    pub fn update_volume_historical(
        &mut self,
        id: SeriesId,
        p: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        let plan = match self.series.get(&id) {
            Some(SeriesData::Volume(buffer)) => buffer.preview_historical_update(&p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        let prepared = if outcome == UpdateOutcome::InsertedHistorical {
            Some(self.prepare_historical_insertion(id, plan.index(), p.time())?)
        } else {
            None
        };
        let Some(SeriesData::Volume(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the historical update");
        };
        let applied = buffer.apply_historical_update(p, plan);
        debug_assert_eq!(applied, outcome);
        if let Some(prepared) = prepared {
            self.publish_historical_insertion(id, prepared);
        }
        Ok(outcome)
    }
    pub fn update_ohlc_historical(
        &mut self,
        id: SeriesId,
        p: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        let plan = match self.series.get(&id) {
            Some(SeriesData::Ohlc(buffer)) => buffer.preview_historical_update(&p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = plan.outcome();
        let prepared = if outcome == UpdateOutcome::InsertedHistorical {
            Some(self.prepare_historical_insertion(id, plan.index(), p.time())?)
        } else {
            None
        };
        let Some(SeriesData::Ohlc(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the historical update");
        };
        let applied = buffer.apply_historical_update(p, plan);
        debug_assert_eq!(applied, outcome);
        if let Some(prepared) = prepared {
            self.publish_historical_insertion(id, prepared);
        }
        Ok(outcome)
    }

    pub fn pop_scalar(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<FiniteValue>>, ChartError> {
        let retained_len = self
            .series
            .get(&id)
            .ok_or(ChartError::UnknownSeries)
            .and_then(|data| match data {
                SeriesData::Scalar(buffer) => Ok(buffer
                    .len()
                    .checked_sub(n)
                    .ok_or(DataError::PopCountExceedsSeriesLength)?),
                _ => Err(ChartError::SeriesValueKindMismatch),
            })?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let prepared = self.prepare_pop(id, retained_len)?;
        let Some(SeriesData::Scalar(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the pop");
        };
        let removed = buffer.pop(n)?;
        match prepared {
            PreparedPop::DomainUnchanged(index) => {
                self.indexes.insert(id, index);
            }
            PreparedPop::DomainChanged { domain, indexes } => {
                self.domain = domain;
                self.indexes = indexes;
            }
        }
        Ok(removed)
    }
    pub fn pop_volume(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<VolumeValue>>, ChartError> {
        let retained_len = self
            .series
            .get(&id)
            .ok_or(ChartError::UnknownSeries)
            .and_then(|data| match data {
                SeriesData::Volume(buffer) => Ok(buffer
                    .len()
                    .checked_sub(n)
                    .ok_or(DataError::PopCountExceedsSeriesLength)?),
                _ => Err(ChartError::SeriesValueKindMismatch),
            })?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let prepared = self.prepare_pop(id, retained_len)?;
        let Some(SeriesData::Volume(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the pop");
        };
        let removed = buffer.pop(n)?;
        match prepared {
            PreparedPop::DomainUnchanged(index) => {
                self.indexes.insert(id, index);
            }
            PreparedPop::DomainChanged { domain, indexes } => {
                self.domain = domain;
                self.indexes = indexes;
            }
        }
        Ok(removed)
    }
    pub fn pop_ohlc(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<Ohlc>>, ChartError> {
        let retained_len = self
            .series
            .get(&id)
            .ok_or(ChartError::UnknownSeries)
            .and_then(|data| match data {
                SeriesData::Ohlc(buffer) => Ok(buffer
                    .len()
                    .checked_sub(n)
                    .ok_or(DataError::PopCountExceedsSeriesLength)?),
                _ => Err(ChartError::SeriesValueKindMismatch),
            })?;
        if n == 0 {
            return Ok(Vec::new());
        }
        let prepared = self.prepare_pop(id, retained_len)?;
        let Some(SeriesData::Ohlc(buffer)) = self.series.get_mut(&id) else {
            unreachable!("series kind was validated before preparing the pop");
        };
        let removed = buffer.pop(n)?;
        match prepared {
            PreparedPop::DomainUnchanged(index) => {
                self.indexes.insert(id, index);
            }
            PreparedPop::DomainChanged { domain, indexes } => {
                self.domain = domain;
                self.indexes = indexes;
            }
        }
        Ok(removed)
    }

    pub(crate) fn clear(&mut self) {
        self.series.clear();
        self.indexes.clear();
        self.domain.clear();
    }
    fn requires_historical_rebuild(&self, time: TimePoint) -> bool {
        self.domain.index_of(time).is_none()
            && self
                .domain
                .last_index()
                .and_then(|index| self.domain.time_at(index))
                .is_some_and(|latest| {
                    latest
                        .cmp_same_domain(time)
                        .is_some_and(|ordering| !ordering.is_lt())
                })
    }

    fn ensure_domain(&self, t: TimePoint) -> Result<(), ChartError> {
        if self.domain.domain().is_some_and(|d| d != t.domain()) {
            Err(DataError::MixedTimeDomains.into())
        } else {
            Ok(())
        }
    }
    fn commit_update(
        &mut self,
        id: SeriesId,
        time: TimePoint,
        outcome: UpdateOutcome,
    ) -> Result<(), ChartError> {
        if outcome != UpdateOutcome::Appended {
            return Ok(());
        }

        // An append to one series can still land on an existing shared
        // coordinate. Only a genuinely new tail coordinate needs every
        // reverse map extended.
        let existing_logical_index = self.domain.index_of(time);
        let insertion = if existing_logical_index.is_some() {
            crate::data::InsertTimeOutcome::AlreadyPresent
        } else if self
            .domain
            .last_index()
            .and_then(|index| self.domain.time_at(index))
            .is_none_or(|latest| {
                latest
                    .cmp_same_domain(time)
                    .is_some_and(|ordering| ordering.is_lt())
            })
        {
            crate::data::InsertTimeOutcome::Appended
        } else {
            crate::data::InsertTimeOutcome::InsertedHistorical
        };

        if insertion == crate::data::InsertTimeOutcome::InsertedHistorical {
            // A different series may already extend beyond this observation.
            // Historical changes shift logical coordinates, so rebuild all
            // maps off to the side and publish only after validation.
            return Err(DataError::ObservationTimeNotInSharedDomain.into());
        }

        let observation_index = self.series.get(&id).ok_or(ChartError::UnknownSeries)?.len();
        let logical_index = match insertion {
            crate::data::InsertTimeOutcome::AlreadyPresent => {
                existing_logical_index.ok_or(DataError::ObservationTimeNotInSharedDomain)?
            }
            crate::data::InsertTimeOutcome::Appended => self
                .domain
                .len()
                .try_into()
                .map(crate::data::LogicalIndex::new)
                .map_err(|_| DataError::ObservationTimeNotInSharedDomain)?,
            crate::data::InsertTimeOutcome::InsertedHistorical => {
                return Err(DataError::ObservationTimeNotInSharedDomain.into());
            }
        };

        // Validate the affected map before publishing any part of the update.
        let index = self.indexes.get(&id).ok_or(ChartError::UnknownSeries)?;
        if !index.can_append_observation(
            logical_index,
            observation_index,
            insertion == crate::data::InsertTimeOutcome::Appended,
        ) {
            return Err(DataError::ObservationTimeNotInSharedDomain.into());
        }

        let coordinate_is_new = insertion == crate::data::InsertTimeOutcome::Appended;
        if !self.indexes.contains_key(&id) {
            return Err(ChartError::UnknownSeries);
        }
        for (series_id, index) in &self.indexes {
            if index.shared_domain_len() != self.domain.len() {
                return Err(DataError::ObservationTimeNotInSharedDomain.into());
            }
            if *series_id == id
                && !index.can_append_observation(
                    logical_index,
                    observation_index,
                    coordinate_is_new,
                )
            {
                return Err(DataError::ObservationTimeNotInSharedDomain.into());
            }
        }

        if coordinate_is_new {
            // All ordering and index invariants were checked above. The insert
            // can now only append, so no recoverable error remains after the
            // first mutation of the published state.
            let inserted = self.domain.insert(time)?;
            debug_assert_eq!(inserted, crate::data::InsertTimeOutcome::Appended);
            for index in self.indexes.values_mut() {
                index.append_shared_coordinate();
            }
        }

        let index = self
            .indexes
            .get_mut(&id)
            .expect("series index was validated before publishing the update");
        let appended = index.append_observation(logical_index, observation_index);
        debug_assert!(appended);
        Ok(())
    }

    /// Prepares a historical insertion using borrowed series data and a virtual target point.
    ///
    /// If another series already contributes the coordinate, the shared domain and
    /// every unrelated index remain valid; only the target index is rebuilt.
    fn prepare_historical_insertion(
        &self,
        id: SeriesId,
        insertion_index: usize,
        time: TimePoint,
    ) -> Result<PreparedHistoricalInsertion, ChartError> {
        let target = self.series.get(&id).ok_or(ChartError::UnknownSeries)?;
        if insertion_index > target.len() {
            return Err(DataError::ObservationTimeNotInSharedDomain.into());
        }

        if self.domain.index_of(time).is_some() {
            let index = target.index_map_with_inserted_time(&self.domain, insertion_index, time)?;
            return Ok(PreparedHistoricalInsertion::DomainUnchanged(index));
        }

        let mut points = Vec::new();
        for data in self.series.values() {
            data.append_times(&mut points);
        }
        points.push(time);
        let domain = SharedTimeDomain::from_time_points(points)?;

        let mut indexes = BTreeMap::new();
        for (series_id, data) in &self.series {
            let index = if *series_id == id {
                data.index_map_with_inserted_time(&domain, insertion_index, time)?
            } else {
                data.index_map(&domain, data.len())?
            };
            indexes.insert(*series_id, index);
        }

        Ok(PreparedHistoricalInsertion::DomainChanged { domain, indexes })
    }

    fn publish_historical_insertion(
        &mut self,
        id: SeriesId,
        prepared: PreparedHistoricalInsertion,
    ) {
        match prepared {
            PreparedHistoricalInsertion::DomainUnchanged(index) => {
                self.indexes.insert(id, index);
            }
            PreparedHistoricalInsertion::DomainChanged { domain, indexes } => {
                self.domain = domain;
                self.indexes = indexes;
            }
        }
    }

    /// Prepares the post-pop domain and indexes from borrowed retained slices.
    ///
    /// No series buffer is cloned or mutated until every derived structure has
    /// been validated, preserving the chart-wide transaction boundary.
    fn prepare_pop(&self, id: SeriesId, retained_len: usize) -> Result<PreparedPop, ChartError> {
        let target = self.series.get(&id).ok_or(ChartError::UnknownSeries)?;

        // Removing a tail coordinate does not change the shared domain when
        // another series still contributes every removed coordinate. In that
        // case only the affected series map needs to be rebuilt.
        let removed_coordinates_are_shared = (retained_len..target.len()).all(|index| {
            let time = target
                .time_at(index)
                .expect("the removed range is within the target series");
            self.series
                .iter()
                .any(|(series_id, data)| *series_id != id && data.contains_time(time))
        });

        if removed_coordinates_are_shared {
            let index = target.index_map(&self.domain, retained_len)?;
            return Ok(PreparedPop::DomainUnchanged(index));
        }

        let mut points = Vec::new();
        for (series_id, data) in &self.series {
            let len = if *series_id == id {
                retained_len
            } else {
                data.len()
            };
            data.append_times_prefix(&mut points, len);
        }

        let domain = SharedTimeDomain::from_time_points(points)?;
        let mut indexes = BTreeMap::new();
        for (series_id, data) in &self.series {
            let len = if *series_id == id {
                retained_len
            } else {
                data.len()
            };
            indexes.insert(*series_id, data.index_map(&domain, len)?);
        }

        Ok(PreparedPop::DomainChanged { domain, indexes })
    }

    fn commit_removal(&mut self, id: SeriesId) -> Result<(), ChartError> {
        if !self.series.contains_key(&id) {
            return Err(ChartError::UnknownSeries);
        }

        let mut points = Vec::new();
        for (series_id, data) in &self.series {
            if *series_id != id {
                data.append_times(&mut points);
            }
        }
        let domain = SharedTimeDomain::from_time_points(points)?;
        let mut indexes = BTreeMap::new();
        for (series_id, data) in &self.series {
            if *series_id == id {
                continue;
            }
            let index = match data {
                SeriesData::Scalar(buffer) => SeriesIndexMap::new(buffer, &domain)?,
                SeriesData::Volume(buffer) => SeriesIndexMap::new(buffer, &domain)?,
                SeriesData::Ohlc(buffer) => SeriesIndexMap::new(buffer, &domain)?,
            };
            indexes.insert(*series_id, index);
        }

        self.series.remove(&id);
        self.domain = domain;
        self.indexes = indexes;
        Ok(())
    }

    fn commit_replacement(
        &mut self,
        id: SeriesId,
        replacement: SeriesData,
    ) -> Result<(), ChartError> {
        self.commit_replacements(BTreeMap::from([(id, replacement)]))
    }

    fn commit_replacements(
        &mut self,
        replacements: BTreeMap<SeriesId, SeriesData>,
    ) -> Result<(), ChartError> {
        if replacements.keys().any(|id| !self.series.contains_key(id)) {
            return Err(ChartError::UnknownSeries);
        }

        let mut points = Vec::new();
        for (series_id, current) in &self.series {
            replacements
                .get(series_id)
                .unwrap_or(current)
                .append_times(&mut points);
        }
        let domain = SharedTimeDomain::from_time_points(points)?;
        let mut indexes = BTreeMap::new();
        for (series_id, current) in &self.series {
            let data = replacements.get(series_id).unwrap_or(current);
            let index = match data {
                SeriesData::Scalar(buffer) => SeriesIndexMap::new(buffer, &domain)?,
                SeriesData::Volume(buffer) => SeriesIndexMap::new(buffer, &domain)?,
                SeriesData::Ohlc(buffer) => SeriesIndexMap::new(buffer, &domain)?,
            };
            indexes.insert(*series_id, index);
        }

        // Publish only after the replacement domain and every index validate.
        self.series.extend(replacements);
        self.domain = domain;
        self.indexes = indexes;
        Ok(())
    }
}
