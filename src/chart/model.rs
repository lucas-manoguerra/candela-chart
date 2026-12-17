use std::collections::BTreeMap;
use super::{ChartDataLayer, ChartError, ChartId, SeriesDefinition, SeriesHandle, SeriesId, SeriesKind, SeriesValueKind};
use crate::{data::{Observation, UpdateOutcome}, values::{FiniteValue, Ohlc, VolumeValue}};

/// Stateful owner for one renderer-neutral chart instance.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartModel {
    id: ChartId,
    next_series_id: u64,
    series: BTreeMap<SeriesId, SeriesDefinition>,
    order: Vec<SeriesId>,
    data: ChartDataLayer,
    removed: bool,
}
impl ChartModel {
    pub fn new() -> Result<Self, ChartError> {
        Ok(Self { id: ChartId::allocate()?, next_series_id: 1, series: BTreeMap::new(), order: Vec::new(), data: ChartDataLayer::new(), removed: false })
    }
    pub const fn id(&self) -> ChartId { self.id }
    pub fn is_removed(&self) -> bool { self.removed }
    pub fn series_count(&self) -> usize { self.series.len() }
    pub fn data(&self) -> &ChartDataLayer { &self.data }
    pub fn add_series(&mut self, kind: SeriesKind, value_kind: SeriesValueKind) -> Result<SeriesHandle, ChartError> {
        self.active()?;
        if !kind.accepts(value_kind) { return Err(ChartError::SeriesValueKindMismatch); }
        let id = SeriesId::new(self.next_series_id);
        self.next_series_id = self.next_series_id.checked_add(1).ok_or(ChartError::SeriesIdExhausted)?;
        let handle = SeriesHandle::new(self.id, id);
        self.series.insert(id, SeriesDefinition::new(handle, kind, value_kind, self.order.len()));
        self.data.insert_series(id, value_kind); self.order.push(id); Ok(handle)
    }
    pub fn series(&self, h: SeriesHandle) -> Result<&SeriesDefinition, ChartError> { self.validate(h)?; self.series.get(&h.series_id()).ok_or(ChartError::UnknownSeries) }
    pub fn series_in_order(&self) -> impl Iterator<Item=&SeriesDefinition> { self.order.iter().filter_map(|id| self.series.get(id)) }
    pub fn remove_series(&mut self, h: SeriesHandle) -> Result<(), ChartError> {
        self.validate(h)?; self.data.remove_series(h.series_id())?; self.series.remove(&h.series_id());
        self.order.retain(|id| *id != h.series_id()); self.refresh_order(); Ok(())
    }
    pub fn set_series_order(&mut self, handles: &[SeriesHandle]) -> Result<(), ChartError> {
        self.active()?;
        if handles.len()!=self.series.len() { return Err(ChartError::InvalidSeriesOrder); }
        let mut next=Vec::with_capacity(handles.len());
        for h in handles { self.validate(*h)?; if next.contains(&h.series_id()) { return Err(ChartError::InvalidSeriesOrder); } next.push(h.series_id()); }
        self.order=next; self.refresh_order(); Ok(())
    }
    pub fn set_scalar_data(&mut self,h:SeriesHandle,d:Vec<Observation<FiniteValue>>)->Result<(),ChartError>{self.validate(h)?;self.data.set_scalar_data(h.series_id(),d)}
    pub fn set_volume_data(&mut self,h:SeriesHandle,d:Vec<Observation<VolumeValue>>)->Result<(),ChartError>{self.validate(h)?;self.data.set_volume_data(h.series_id(),d)}
    pub fn set_ohlc_data(&mut self,h:SeriesHandle,d:Vec<Observation<Ohlc>>)->Result<(),ChartError>{self.validate(h)?;self.data.set_ohlc_data(h.series_id(),d)}
    pub fn update_scalar(&mut self,h:SeriesHandle,p:Observation<FiniteValue>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_scalar(h.series_id(),p)}
    pub fn update_volume(&mut self,h:SeriesHandle,p:Observation<VolumeValue>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_volume(h.series_id(),p)}
    pub fn update_ohlc(&mut self,h:SeriesHandle,p:Observation<Ohlc>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_ohlc(h.series_id(),p)}
    pub fn update_scalar_historical(&mut self,h:SeriesHandle,p:Observation<FiniteValue>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_scalar_historical(h.series_id(),p)}
    pub fn update_volume_historical(&mut self,h:SeriesHandle,p:Observation<VolumeValue>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_volume_historical(h.series_id(),p)}
    pub fn update_ohlc_historical(&mut self,h:SeriesHandle,p:Observation<Ohlc>)->Result<UpdateOutcome,ChartError>{self.validate(h)?;self.data.update_ohlc_historical(h.series_id(),p)}
    pub fn pop_scalar(&mut self,h:SeriesHandle,n:usize)->Result<Vec<Observation<FiniteValue>>,ChartError>{self.validate(h)?;self.data.pop_scalar(h.series_id(),n)}
    pub fn pop_volume(&mut self,h:SeriesHandle,n:usize)->Result<Vec<Observation<VolumeValue>>,ChartError>{self.validate(h)?;self.data.pop_volume(h.series_id(),n)}
    pub fn pop_ohlc(&mut self,h:SeriesHandle,n:usize)->Result<Vec<Observation<Ohlc>>,ChartError>{self.validate(h)?;self.data.pop_ohlc(h.series_id(),n)}
    pub fn remove(&mut self) { self.data.clear(); self.series.clear(); self.order.clear(); self.removed=true; }
    fn validate(&self,h:SeriesHandle)->Result<(),ChartError>{self.active()?;if h.chart_id()!=self.id{return Err(ChartError::ForeignSeriesHandle)}if !self.series.contains_key(&h.series_id()){return Err(ChartError::UnknownSeries)}Ok(())}
    fn active(&self)->Result<(),ChartError>{if self.removed{Err(ChartError::ChartRemoved)}else{Ok(())}}
    fn refresh_order(&mut self){for(i,id)in self.order.iter().enumerate(){if let Some(s)=self.series.get_mut(id){*s=s.with_order(i)}}}
}
