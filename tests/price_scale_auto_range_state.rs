use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        HorizontalViewport, PriceScaleAutoRangeCoordinator, PriceScaleAutoRangeCoordinatorError,
        PriceScaleAutoRangeStatus, PriceScaleError, PriceScaleMode, PriceScalePixelMargins,
        SeriesPriceScaleSource, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn domain() -> SharedTimeDomain {
    SharedTimeDomain::from_time_points([date(1), date(2), date(3)]).unwrap()
}

fn viewport(domain: &SharedTimeDomain) -> HorizontalViewport {
    HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap()
}

fn scalar_series(values: [f64; 3]) -> SeriesBuffer<FiniteValue> {
    let mut series = SeriesBuffer::new();
    for (day, value) in (1..=3).zip(values) {
        series
            .update(Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap())
            .unwrap();
    }
    series
}

#[test]
fn rejects_series_maps_built_for_a_different_shared_domain_length() {
    let old_domain = domain();
    let series = scalar_series([10.0, 12.0, 11.0]);
    let old_map = SeriesIndexMap::new(&series, &old_domain).unwrap();

    let new_domain =
        SharedTimeDomain::from_time_points([date(1), date(2), date(3), date(4)]).unwrap();
    let viewport = viewport(&new_domain);
    let time_scale = TimeScale::new(&new_domain, &viewport).unwrap();
    let source = SeriesPriceScaleSource::new(&series, &old_map, PriceScalePixelMargins::default());
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    assert_eq!(
        coordinator.recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0,),
        Err(PriceScaleAutoRangeCoordinatorError::PriceScale(
            PriceScaleError::SeriesIndexMapDomainMismatch
        ))
    );
}

#[test]
fn reset_discards_retained_range_and_reinitializes_default() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = scalar_series([10.0, 12.0, 11.0]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let source = SeriesPriceScaleSource::new(&series, &map, PriceScalePixelMargins::default());
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    coordinator
        .recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();
    coordinator.reset();

    assert_eq!(coordinator.current(), None);
    assert_eq!(coordinator.source_count(), 0);
    let update = coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
    assert_eq!(update.result().range().min(), -0.5);
    assert_eq!(update.result().range().max(), 0.5);
}

#[test]
fn initializes_default_when_the_time_scale_has_no_domain() {
    use candela_chart::data::LogicalIndex;

    let empty_domain = SharedTimeDomain::new();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    let time_scale = TimeScale::new(&empty_domain, &viewport).unwrap();
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let update = coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
    assert_eq!(update.result().range().min(), -0.5);
    assert_eq!(update.result().range().max(), 0.5);
}

#[test]
fn retained_range_refreshes_edge_margins_without_retaining_hidden_source_margins() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = scalar_series([10.0, 12.0, 11.0]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let source = SeriesPriceScaleSource::new(
        &series,
        &map,
        PriceScalePixelMargins::new(8.0, 12.0).unwrap(),
    );
    let hidden = SeriesPriceScaleSource::new(
        &series,
        &map,
        PriceScalePixelMargins::new(8.0, 12.0).unwrap(),
    )
    .with_visibility(false);
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let initial = coordinator
        .recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap()
        .result();
    let retained = coordinator
        .recalculate(&time_scale, &[&hidden], PriceScaleMode::Normal, 0.01, 2.0)
        .unwrap();

    assert_eq!(retained.status(), PriceScaleAutoRangeStatus::Retained);
    assert_eq!(retained.result().range(), initial.range());
    assert_eq!(
        retained.result().source_margins(),
        PriceScalePixelMargins::new(2.0, 2.0).unwrap()
    );
}

#[test]
fn default_empty_range_still_applies_edge_mark_padding() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let update = coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.01, 3.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
    assert_eq!(
        update.result().source_margins(),
        PriceScalePixelMargins::new(3.0, 3.0).unwrap()
    );
}
