use std::cell::Cell;

use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        HorizontalViewport, LogarithmicFormula, PriceRangeBounds, PriceScaleAutoRangeCoordinator,
        PriceScaleAutoRangeCoordinatorError, PriceScaleAutoRangeSource, PriceScaleAutoRangeStatus,
        PriceScaleError, PriceScaleMode, PriceScalePixelMargins, PriceScaleSourceRange,
        SeriesPriceScaleSource, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::{FiniteValue, Ohlc},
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
fn aggregates_visible_heterogeneous_series_and_skips_hidden_sources() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let scalar = scalar_series([10.0, 12.0, 11.0]);
    let scalar_map = SeriesIndexMap::new(&scalar, &domain).unwrap();

    let mut candles = SeriesBuffer::new();
    for (day, close) in (1..=3).zip([105.0, 120.0, 110.0]) {
        candles
            .update(
                Observation::value(
                    date(day),
                    Ohlc::new(close - 2.0, close + 5.0, close - 8.0, close).unwrap(),
                )
                .unwrap(),
            )
            .unwrap();
    }
    let candle_map = SeriesIndexMap::new(&candles, &domain).unwrap();

    let scalar_source =
        SeriesPriceScaleSource::new(&scalar, &scalar_map, PriceScalePixelMargins::default());
    let candle_source =
        SeriesPriceScaleSource::new(&candles, &candle_map, PriceScalePixelMargins::default());
    let hidden_source =
        SeriesPriceScaleSource::new(&scalar, &scalar_map, PriceScalePixelMargins::default())
            .with_visibility(false);
    let sources: [&dyn PriceScaleAutoRangeSource; 3] =
        [&scalar_source, &candle_source, &hidden_source];

    let mut coordinator = PriceScaleAutoRangeCoordinator::default();
    let update = coordinator
        .recalculate(&time_scale, &sources, PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Recalculated);
    assert_eq!(update.result().range().min(), 10.0);
    assert_eq!(update.result().range().max(), 125.0);
    assert_eq!(coordinator.source_count(), 2);
}

#[test]
fn retains_the_last_compatible_range_when_no_visible_source_contributes() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = scalar_series([10.0, 12.0, 11.0]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let visible = SeriesPriceScaleSource::new(&series, &map, PriceScalePixelMargins::default());
    let hidden = SeriesPriceScaleSource::new(&series, &map, PriceScalePixelMargins::default())
        .with_visibility(false);
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let first = coordinator
        .recalculate(&time_scale, &[&visible], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap()
        .result();

    let second = coordinator
        .recalculate(&time_scale, &[&hidden], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(second.status(), PriceScaleAutoRangeStatus::Retained);
    assert_eq!(second.result(), first);
    assert_eq!(coordinator.source_count(), 0);
}

#[test]
fn initializes_upstream_default_range_when_no_source_has_contributed() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let update = coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
    assert_eq!(update.result().range().min(), -0.5);
    assert_eq!(update.result().range().max(), 0.5);
}

#[test]
fn initializes_a_mode_compatible_default_after_a_mode_change_without_sources() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();
    let update = coordinator
        .recalculate(&time_scale, &[], PriceScaleMode::Logarithmic, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
    assert_eq!(update.result().mode(), PriceScaleMode::Logarithmic);
    assert_eq!(
        update.result().logarithmic_formula(),
        Some(LogarithmicFormula::for_range(
            PriceRangeBounds::new(-0.5, 0.5).unwrap()
        ))
    );
    assert_eq!(update.result().range().min(), -0.5);
    assert_eq!(update.result().range().max(), 0.5);
}

#[test]
fn rejects_stale_series_index_maps_without_replacing_current_state() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let original_series = scalar_series([10.0, 12.0, 11.0]);
    let stale_map = SeriesIndexMap::new(&original_series, &domain).unwrap();
    let original_source = SeriesPriceScaleSource::new(
        &original_series,
        &stale_map,
        PriceScalePixelMargins::default(),
    );
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();
    let initial = coordinator
        .recalculate(
            &time_scale,
            &[&original_source],
            PriceScaleMode::Normal,
            0.01,
            0.0,
        )
        .unwrap()
        .result();

    let mut changed_series = scalar_series([10.0, 12.0, 11.0]);
    changed_series
        .update(Observation::value(date(4), FiniteValue::new(13.0).unwrap()).unwrap())
        .unwrap();
    let stale_source = SeriesPriceScaleSource::new(
        &changed_series,
        &stale_map,
        PriceScalePixelMargins::default(),
    );

    let error = coordinator
        .recalculate(
            &time_scale,
            &[&stale_source],
            PriceScaleMode::Normal,
            0.01,
            0.0,
        )
        .unwrap_err();

    assert_eq!(
        error,
        PriceScaleAutoRangeCoordinatorError::PriceScale(PriceScaleError::SeriesIndexMapMismatch)
    );
    assert_eq!(coordinator.current(), Some(initial));
}

#[test]
fn validates_autoscale_options_even_when_there_are_no_visible_sources() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    assert_eq!(
        coordinator.recalculate(&time_scale, &[], PriceScaleMode::Normal, 0.0, 0.0,),
        Err(PriceScaleAutoRangeCoordinatorError::PriceScale(
            PriceScaleError::InvalidMinMove
        ))
    );
}

struct CustomSource {
    visible: bool,
    contribution: PriceScaleSourceRange,
}

impl PriceScaleAutoRangeSource for CustomSource {
    fn is_visible(&self) -> bool {
        self.visible
    }

    fn visible_price_range(
        &self,
        _visible: candela_chart::scale::VisibleLogicalRange,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError> {
        Ok(Some(self.contribution))
    }
}

struct HiddenSource {
    calls: Cell<usize>,
}

impl PriceScaleAutoRangeSource for HiddenSource {
    fn is_visible(&self) -> bool {
        false
    }

    fn visible_price_range(
        &self,
        _visible: candela_chart::scale::VisibleLogicalRange,
    ) -> Result<Option<PriceScaleSourceRange>, PriceScaleError> {
        self.calls.set(self.calls.get() + 1);
        panic!("invisible sources must not be queried");
    }
}

#[test]
fn accepts_custom_autoscale_providers_without_series_storage_adapters() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let source = CustomSource {
        visible: true,
        contribution: PriceScaleSourceRange::new(
            PriceRangeBounds::new(5.0, 15.0).unwrap(),
            None,
            PriceScalePixelMargins::default(),
        ),
    };
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let update = coordinator
        .recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Recalculated);
    assert_eq!(update.result().range().min(), 5.0);
    assert_eq!(update.result().range().max(), 15.0);
}

#[test]
fn invisible_custom_sources_are_never_queried() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let source = HiddenSource {
        calls: Cell::new(0),
    };
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let update = coordinator
        .recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(source.calls.get(), 0);
    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Initialized);
}

#[test]
fn clears_partial_contributions_after_a_source_resolution_error() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let valid_series = scalar_series([10.0, 12.0, 11.0]);
    let valid_map = SeriesIndexMap::new(&valid_series, &domain).unwrap();
    let valid_source =
        SeriesPriceScaleSource::new(&valid_series, &valid_map, PriceScalePixelMargins::default());
    let changed_series = {
        let mut series = scalar_series([10.0, 12.0, 11.0]);
        series
            .update(Observation::value(date(4), FiniteValue::new(13.0).unwrap()).unwrap())
            .unwrap();
        series
    };
    let stale_source = SeriesPriceScaleSource::new(
        &changed_series,
        &valid_map,
        PriceScalePixelMargins::default(),
    );
    let mut coordinator = PriceScaleAutoRangeCoordinator::default();

    let error = coordinator
        .recalculate(
            &time_scale,
            &[&valid_source, &stale_source],
            PriceScaleMode::Normal,
            0.01,
            0.0,
        )
        .unwrap_err();

    assert_eq!(
        error,
        PriceScaleAutoRangeCoordinatorError::PriceScale(PriceScaleError::SeriesIndexMapMismatch)
    );
    assert_eq!(coordinator.source_count(), 0);
    assert_eq!(coordinator.current(), None);
}
