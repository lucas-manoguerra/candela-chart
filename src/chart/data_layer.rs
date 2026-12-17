use std::collections::BTreeMap;
use crate::{
    data::{DataError, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain, UpdateOutcome},
    time::TimePoint,
    values::{FiniteValue, Ohlc, VolumeValue},
};
use super::{ChartError, SeriesId, SeriesValueKind};

#[derive(Clone, Debug, PartialEq)]
enum SeriesData { Scalar(SeriesBuffer<FiniteValue>), Volume(SeriesBuffer<VolumeValue>), Ohlc(SeriesBuffer<Ohlc>) }
impl SeriesData {
    fn new(kind: SeriesValueKind) -> Self {
        match kind { SeriesValueKind::Scalar => Self::Scalar(SeriesBuffer::new()), SeriesValueKind::Volume => Self::Volume(SeriesBuffer::new()), SeriesValueKind::Ohlc => Self::Ohlc(SeriesBuffer::new()) }
    }
    fn append_times(&self, out: &mut Vec<TimePoint>) {
        match self {
            Self::Scalar(b) => out.extend(b.observations().iter().map(Observation::time)),
            Self::Volume(b) => out.extend(b.observations().iter().map(Observation::time)),
            Self::Ohlc(b) => out.extend(b.observations().iter().map(Observation::time)),
        }
    }
    fn len(&self) -> usize {
        match self { Self::Scalar(b) => b.len(), Self::Volume(b) => b.len(), Self::Ohlc(b) => b.len() }
    }
}

/// Coordinates heterogeneous series against one sorted, deduplicated time domain.
/// Full replacements/corrections are prepared on cloned state and committed only
/// after all shared indexes have been rebuilt successfully.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartDataLayer {
    series: BTreeMap<SeriesId, SeriesData>,
    domain: SharedTimeDomain,
    indexes: BTreeMap<SeriesId, SeriesIndexMap>,
}
impl ChartDataLayer {
    pub fn new() -> Self { Self::default() }
    pub fn shared_time_domain(&self) -> &SharedTimeDomain { &self.domain }
    pub fn index_map(&self, id: SeriesId) -> Option<&SeriesIndexMap> { self.indexes.get(&id) }
    pub fn series_len(&self, id: SeriesId) -> Option<usize> { self.series.get(&id).map(SeriesData::len) }
    pub fn scalar_data(&self, id: SeriesId) -> Option<&[Observation<FiniteValue>]> {
        match self.series.get(&id)? { SeriesData::Scalar(b) => Some(b.observations()), _ => None }
    }
    pub fn volume_data(&self, id: SeriesId) -> Option<&[Observation<VolumeValue>]> {
        match self.series.get(&id)? { SeriesData::Volume(b) => Some(b.observations()), _ => None }
    }
    pub fn ohlc_data(&self, id: SeriesId) -> Option<&[Observation<Ohlc>]> {
        match self.series.get(&id)? { SeriesData::Ohlc(b) => Some(b.observations()), _ => None }
    }
    pub(crate) fn insert_series(&mut self, id: SeriesId, kind: SeriesValueKind) {
        self.series.insert(id, SeriesData::new(kind));
        self.indexes.insert(id, SeriesIndexMap::empty());
    }
    pub(crate) fn remove_series(&mut self, id: SeriesId) -> Result<(), ChartError> {
        if !self.series.contains_key(&id) { return Err(ChartError::UnknownSeries); }
        let mut candidate = self.series.clone(); candidate.remove(&id); self.commit(candidate)
    }

    pub fn set_scalar_data(&mut self, id: SeriesId, data: Vec<Observation<FiniteValue>>) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) { Some(SeriesData::Scalar(b)) => b.replace_all(data)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }
        self.commit(c)
    }
    pub fn set_volume_data(&mut self, id: SeriesId, data: Vec<Observation<VolumeValue>>) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) { Some(SeriesData::Volume(b)) => b.replace_all(data)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }
        self.commit(c)
    }
    pub fn set_ohlc_data(&mut self, id: SeriesId, data: Vec<Observation<Ohlc>>) -> Result<(), ChartError> {
        let mut c = self.series.clone();
        match c.get_mut(&id) { Some(SeriesData::Ohlc(b)) => b.replace_all(data)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }
        self.commit(c)
    }

    pub fn update_scalar(&mut self, id: SeriesId, p: Observation<FiniteValue>) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(p.time())?;
        let outcome = match self.series.get_mut(&id) { Some(SeriesData::Scalar(b)) => b.update(p.clone())?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) };
        self.sync_append(id, p.time(), outcome)?; Ok(outcome)
    }
    pub fn update_volume(&mut self, id: SeriesId, p: Observation<VolumeValue>) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(p.time())?;
        let outcome = match self.series.get_mut(&id) { Some(SeriesData::Volume(b)) => b.update(p.clone())?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) };
        self.sync_append(id, p.time(), outcome)?; Ok(outcome)
    }
    pub fn update_ohlc(&mut self, id: SeriesId, p: Observation<Ohlc>) -> Result<UpdateOutcome, ChartError> {
        self.ensure_domain(p.time())?;
        let outcome = match self.series.get_mut(&id) { Some(SeriesData::Ohlc(b)) => b.update(p.clone())?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) };
        self.sync_append(id, p.time(), outcome)?; Ok(outcome)
    }

    pub fn update_scalar_historical(&mut self, id: SeriesId, p: Observation<FiniteValue>) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone(); let result = match c.get_mut(&id) { Some(SeriesData::Scalar(b)) => b.update_historical(p)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(result)
    }
    pub fn update_volume_historical(&mut self, id: SeriesId, p: Observation<VolumeValue>) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone(); let result = match c.get_mut(&id) { Some(SeriesData::Volume(b)) => b.update_historical(p)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(result)
    }
    pub fn update_ohlc_historical(&mut self, id: SeriesId, p: Observation<Ohlc>) -> Result<UpdateOutcome, ChartError> {
        let mut c = self.series.clone(); let result = match c.get_mut(&id) { Some(SeriesData::Ohlc(b)) => b.update_historical(p)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(result)
    }

    pub fn pop_scalar(&mut self, id: SeriesId, n: usize) -> Result<Vec<Observation<FiniteValue>>, ChartError> {
        let mut c = self.series.clone(); let removed = match c.get_mut(&id) { Some(SeriesData::Scalar(b)) => b.pop(n)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(removed)
    }
    pub fn pop_volume(&mut self, id: SeriesId, n: usize) -> Result<Vec<Observation<VolumeValue>>, ChartError> {
        let mut c = self.series.clone(); let removed = match c.get_mut(&id) { Some(SeriesData::Volume(b)) => b.pop(n)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(removed)
    }
    pub fn pop_ohlc(&mut self, id: SeriesId, n: usize) -> Result<Vec<Observation<Ohlc>>, ChartError> {
        let mut c = self.series.clone(); let removed = match c.get_mut(&id) { Some(SeriesData::Ohlc(b)) => b.pop(n)?, Some(_) => return Err(ChartError::SeriesValueKindMismatch), None => return Err(ChartError::UnknownSeries) }; self.commit(c)?; Ok(removed)
    }

    pub(crate) fn clear(&mut self) { self.series.clear(); self.indexes.clear(); self.domain.clear(); }

    fn ensure_domain(&self, time: TimePoint) -> Result<(), ChartError> {
        if self.domain.domain().is_some_and(|d| d != time.domain()) { Err(DataError::MixedTimeDomains.into()) } else { Ok(()) }
    }
    fn sync_append(&mut self, id: SeriesId, time: TimePoint, outcome: UpdateOutcome) -> Result<(), ChartError> {
        if outcome != UpdateOutcome::Appended { return Ok(()); }
        match self.domain.insert(time)? {
            crate::data::InsertTimeOutcome::Appended => {
                for map in self.indexes.values_mut() { map.append_shared_coordinate(); }
                let logical = self.domain.last_index().ok_or(DataError::ObservationTimeNotInSharedDomain)?;
                let index = self.series.get(&id).ok_or(ChartError::UnknownSeries)?.len() - 1;
                if !self.indexes.get_mut(&id).is_some_and(|m| m.append_observation(logical, index)) { self.rebuild()?; }
            }
            crate::data::InsertTimeOutcome::AlreadyPresent => {
                let logical = self.domain.index_of(time).ok_or(DataError::ObservationTimeNotInSharedDomain)?;
                let index = self.series.get(&id).ok_or(ChartError::UnknownSeries)?.len() - 1;
                if !self.indexes.get_mut(&id).is_some_and(|m| m.append_observation(logical, index)) { self.rebuild()?; }
            }
            crate::data::InsertTimeOutcome::InsertedHistorical => self.rebuild()?,
        }
        Ok(())
    }
    fn commit(&mut self, candidate: BTreeMap<SeriesId, SeriesData>) -> Result<(), ChartError> {
        let (domain, indexes) = Self::build_indexes(&candidate)?;
        self.series = candidate; self.domain = domain; self.indexes = indexes; Ok(())
    }
    fn rebuild(&mut self) -> Result<(), ChartError> {
        let (domain, indexes) = Self::build_indexes(&self.series)?;
        self.domain = domain; self.indexes = indexes; Ok(())
    }
    fn build_indexes(series: &BTreeMap<SeriesId, SeriesData>) -> Result<(SharedTimeDomain, BTreeMap<SeriesId, SeriesIndexMap>), ChartError> {
        let mut points = Vec::new();
        for data in series.values() { data.append_times(&mut points); }
        let domain = SharedTimeDomain::from_time_points(points)?;
        let mut indexes = BTreeMap::new();
        for (id, data) in series {
            let index = match data { SeriesData::Scalar(b) => SeriesIndexMap::new(b, &domain)?, SeriesData::Volume(b) => SeriesIndexMap::new(b, &domain)?, SeriesData::Ohlc(b) => SeriesIndexMap::new(b, &domain)? };
            indexes.insert(*id, index);
        }
        Ok((domain, indexes))
    }
}
