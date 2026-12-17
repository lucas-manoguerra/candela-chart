use super::{ChartError, SeriesId, SeriesValueKind};
use crate::{
    data::{DataError, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain, UpdateOutcome},
    time::TimePoint,
    values::{FiniteValue, Ohlc, VolumeValue},
};
use std::collections::BTreeMap;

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
        match self {
            Self::Scalar(b) => out.extend(b.observations().iter().map(Observation::time)),
            Self::Volume(b) => out.extend(b.observations().iter().map(Observation::time)),
            Self::Ohlc(b) => out.extend(b.observations().iter().map(Observation::time)),
        }
    }
    fn len(&self) -> usize {
        match self {
            Self::Scalar(b) => b.len(),
            Self::Volume(b) => b.len(),
            Self::Ohlc(b) => b.len(),
        }
    }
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
        let mut c = self.series.clone();
        c.remove(&id);
        self.commit(c)
    }

    pub fn set_scalar_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<FiniteValue>>,
    ) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) {
            Some(SeriesData::Scalar(b)) => b.replace_all(d)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        }
        self.commit(c)
    }
    pub fn set_volume_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<VolumeValue>>,
    ) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) {
            Some(SeriesData::Volume(b)) => b.replace_all(d)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        }
        self.commit(c)
    }
    pub fn set_ohlc_data(
        &mut self,
        id: SeriesId,
        d: Vec<Observation<Ohlc>>,
    ) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) {
            Some(SeriesData::Ohlc(b)) => b.replace_all(d)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        }
        self.commit(c)
    }

    pub fn update_scalar(
        &mut self,
        id: SeriesId,
        observation: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let mut staged = match self.series.get(&id) {
            Some(SeriesData::Scalar(buffer)) => SeriesData::Scalar(buffer.clone()),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = match &mut staged {
            SeriesData::Scalar(buffer) => buffer.update(observation.clone())?,
            _ => unreachable!("staged variant is known"),
        };
        self.commit_update(id, staged, observation.time(), outcome)?;
        Ok(outcome)
    }

    pub fn update_volume(
        &mut self,
        id: SeriesId,
        observation: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let mut staged = match self.series.get(&id) {
            Some(SeriesData::Volume(buffer)) => SeriesData::Volume(buffer.clone()),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = match &mut staged {
            SeriesData::Volume(buffer) => buffer.update(observation.clone())?,
            _ => unreachable!("staged variant is known"),
        };
        self.commit_update(id, staged, observation.time(), outcome)?;
        Ok(outcome)
    }

    pub fn update_ohlc(
        &mut self,
        id: SeriesId,
        observation: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(observation.time())?;
        let mut staged = match self.series.get(&id) {
            Some(SeriesData::Ohlc(buffer)) => SeriesData::Ohlc(buffer.clone()),
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        let outcome = match &mut staged {
            SeriesData::Ohlc(buffer) => buffer.update(observation.clone())?,
            _ => unreachable!("staged variant is known"),
        };
        self.commit_update(id, staged, observation.time(), outcome)?;
        Ok(outcome)
    }

    pub fn update_scalar_historical(
        &mut self,
        id: SeriesId,
        p: Observation<FiniteValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone();
        let o = match c.get_mut(&id) {
            Some(SeriesData::Scalar(b)) => b.update_historical(p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(o)
    }
    pub fn update_volume_historical(
        &mut self,
        id: SeriesId,
        p: Observation<VolumeValue>,
    ) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone();
        let o = match c.get_mut(&id) {
            Some(SeriesData::Volume(b)) => b.update_historical(p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(o)
    }
    pub fn update_ohlc_historical(
        &mut self,
        id: SeriesId,
        p: Observation<Ohlc>,
    ) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone();
        let o = match c.get_mut(&id) {
            Some(SeriesData::Ohlc(b)) => b.update_historical(p)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(o)
    }

    pub fn pop_scalar(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<FiniteValue>>, ChartError> {
        let mut c = self.series.clone();
        let r = match c.get_mut(&id) {
            Some(SeriesData::Scalar(b)) => b.pop(n)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(r)
    }
    pub fn pop_volume(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<VolumeValue>>, ChartError> {
        let mut c = self.series.clone();
        let r = match c.get_mut(&id) {
            Some(SeriesData::Volume(b)) => b.pop(n)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(r)
    }
    pub fn pop_ohlc(
        &mut self,
        id: SeriesId,
        n: usize,
    ) -> Result<Vec<Observation<Ohlc>>, ChartError> {
        let mut c = self.series.clone();
        let r = match c.get_mut(&id) {
            Some(SeriesData::Ohlc(b)) => b.pop(n)?,
            Some(_) => return Err(ChartError::SeriesValueKindMismatch),
            None => return Err(ChartError::UnknownSeries),
        };
        self.commit(c)?;
        Ok(r)
    }

    pub(crate) fn clear(&mut self) {
        self.series.clear();
        self.indexes.clear();
        self.domain.clear();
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
        staged: SeriesData,
        time: TimePoint,
        outcome: UpdateOutcome,
    ) -> Result<(), ChartError> {
        if outcome != UpdateOutcome::Appended {
            self.series.insert(id, staged);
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
            let mut candidate = self.series.clone();
            candidate.insert(id, staged);
            return self.commit(candidate);
        }

        let observation_index = staged
            .len()
            .checked_sub(1)
            .ok_or(DataError::ObservationTimeNotInSharedDomain)?;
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

        if insertion == crate::data::InsertTimeOutcome::Appended {
            let inserted = self.domain.insert(time)?;
            debug_assert_eq!(inserted, crate::data::InsertTimeOutcome::Appended);
            for (series_id, index) in &mut self.indexes {
                if insertion == crate::data::InsertTimeOutcome::Appended {
                    index.append_shared_coordinate();
                }
                if *series_id == id && !index.append_observation(logical_index, observation_index) {
                    return Err(DataError::ObservationTimeNotInSharedDomain.into());
                }
            }
        } else {
            let index = self.indexes.get_mut(&id).ok_or(ChartError::UnknownSeries)?;
            if !index.append_observation(logical_index, observation_index) {
                return Err(DataError::ObservationTimeNotInSharedDomain.into());
            }
        }
        self.series.insert(id, staged);
        Ok(())
    }

    fn commit(&mut self, c: BTreeMap<SeriesId, SeriesData>) -> Result<(), ChartError> {
        let (d, i) = Self::build_indexes(&c)?;
        self.series = c;
        self.domain = d;
        self.indexes = i;
        Ok(())
    }
    fn build_indexes(
        s: &BTreeMap<SeriesId, SeriesData>,
    ) -> Result<(SharedTimeDomain, BTreeMap<SeriesId, SeriesIndexMap>), ChartError> {
        let mut points = Vec::new();
        for d in s.values() {
            d.append_times(&mut points)
        }
        let domain = SharedTimeDomain::from_time_points(points)?;
        let mut indexes = BTreeMap::new();
        for (id, d) in s {
            let m = match d {
                SeriesData::Scalar(b) => SeriesIndexMap::new(b, &domain)?,
                SeriesData::Volume(b) => SeriesIndexMap::new(b, &domain)?,
                SeriesData::Ohlc(b) => SeriesIndexMap::new(b, &domain)?,
            };
            indexes.insert(*id, m);
        }
        Ok((domain, indexes))
    }
}
