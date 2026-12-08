use candela_chart::{
    data::{DataError, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        LogicalCoordinate, PriceScaleError, PriceScalePixelMargins, VisibleLogicalRange,
        VisibleSeriesPriceRange,
    },
    time::{CalendarDate, TimePoint},
    values::{ChartValue, FiniteValue, Ohlc, PriceValue},
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn visible(from: f64, to: f64) -> VisibleLogicalRange {
    VisibleLogicalRange::new(
        LogicalCoordinate::new(from).unwrap(),
        LogicalCoordinate::new(to).unwrap(),
    )
    .unwrap()
}

fn domain(days: &[u8]) -> SharedTimeDomain {
    SharedTimeDomain::from_time_points(days.iter().copied().map(date)).unwrap()
}

fn scalar_series(points: &[(u8, Option<f64>)]) -> SeriesBuffer<FiniteValue> {
    let mut series = SeriesBuffer::new();
    for (day, value) in points.iter().copied() {
        let observation = match value {
            Some(value) => Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap(),
            None => Observation::whitespace(date(day)),
        };
        series.update(observation).unwrap();
    }
    series
}

#[derive(Clone)]
struct NonFiniteReference;

impl ChartValue for NonFiniteReference {
    fn validate(&self) -> Result<(), DataError> {
        Ok(())
    }
}

impl PriceValue for NonFiniteReference {
    fn price_bounds(&self) -> (f64, f64) {
        (1.0, 2.0)
    }

    fn reference_value(&self) -> f64 {
        f64::NAN
    }
}

fn calculate<T: candela_chart::values::PriceValue>(
    series: &SeriesBuffer<T>,
    domain: &SharedTimeDomain,
    range: VisibleLogicalRange,
) -> Result<Option<candela_chart::scale::PriceScaleSourceRange>, PriceScaleError> {
    let map = SeriesIndexMap::new(series, domain).unwrap();
    VisibleSeriesPriceRange::calculate(series, &map, range, PriceScalePixelMargins::default())
}

#[test]
fn uses_floor_ceil_inclusive_bounds_and_visible_first_reference() {
    let series = scalar_series(&[
        (1, Some(10.0)),
        (2, Some(20.0)),
        (3, None),
        (4, Some(40.0)),
        (5, Some(50.0)),
    ]);
    let domain = domain(&[1, 2, 3, 4, 5]);

    let source = calculate(&series, &domain, visible(1.2, 3.1))
        .unwrap()
        .unwrap();

    assert_eq!(source.bounds().min(), 20.0);
    assert_eq!(source.bounds().max(), 50.0);
    assert_eq!(source.base_value(), Some(20.0));
}

#[test]
fn resolves_first_reference_to_next_non_whitespace_observation() {
    let series = scalar_series(&[
        (1, Some(10.0)),
        (2, None),
        (3, None),
        (4, Some(40.0)),
        (5, Some(50.0)),
    ]);
    let domain = domain(&[1, 2, 3, 4, 5]);

    let source = calculate(&series, &domain, visible(1.1, 3.2))
        .unwrap()
        .unwrap();

    assert_eq!(source.bounds().min(), 40.0);
    assert_eq!(source.bounds().max(), 50.0);
    assert_eq!(source.base_value(), Some(40.0));
}

#[test]
fn ohlc_contributes_low_high_but_uses_close_as_reference() {
    let mut series = SeriesBuffer::new();
    series
        .update(Observation::value(date(1), Ohlc::new(10.0, 15.0, 8.0, 12.0).unwrap()).unwrap())
        .unwrap();
    series
        .update(Observation::value(date(2), Ohlc::new(20.0, 25.0, 18.0, 22.0).unwrap()).unwrap())
        .unwrap();
    let domain = domain(&[1, 2]);

    let source = calculate(&series, &domain, visible(0.0, 1.0))
        .unwrap()
        .unwrap();

    assert_eq!(source.bounds().min(), 8.0);
    assert_eq!(source.bounds().max(), 25.0);
    assert_eq!(source.base_value(), Some(12.0));
}

#[test]
fn returns_none_when_no_prices_are_inside_visible_range() {
    let series = scalar_series(&[(1, Some(10.0)), (4, Some(40.0))]);
    let domain = domain(&[1, 2, 3, 4, 5]);

    assert_eq!(
        calculate(&series, &domain, visible(1.0, 2.0)).unwrap(),
        None
    );
}

#[test]
fn returns_none_when_no_non_whitespace_value_exists_after_visible_start() {
    let series = scalar_series(&[(1, Some(10.0)), (2, None)]);
    let domain = domain(&[1, 2, 3]);

    assert_eq!(
        calculate(&series, &domain, visible(2.0, 2.5)).unwrap(),
        None
    );
}

#[test]
fn rejects_a_stale_index_map_with_a_different_observation_count() {
    let mut series = scalar_series(&[(1, Some(10.0))]);
    let domain = domain(&[1, 2]);
    let stale_map = SeriesIndexMap::new(&series, &domain).unwrap();
    series
        .update(Observation::value(date(2), FiniteValue::new(20.0).unwrap()).unwrap())
        .unwrap();

    assert_eq!(
        VisibleSeriesPriceRange::calculate(
            &series,
            &stale_map,
            visible(0.0, 1.0),
            PriceScalePixelMargins::default(),
        ),
        Err(PriceScaleError::SeriesIndexMapMismatch)
    );
}

#[test]
fn rejects_visible_ranges_outside_precise_logical_index_bounds() {
    let series = scalar_series(&[(1, Some(10.0))]);
    let domain = domain(&[1]);
    let range = visible(4_503_599_627_370_496.0, 4_503_599_627_370_497.0);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();

    assert_eq!(
        VisibleSeriesPriceRange::calculate(&series, &map, range, PriceScalePixelMargins::default(),),
        Err(PriceScaleError::VisibleLogicalRangeOutOfBounds)
    );
}

#[test]
fn handles_ranges_before_and_after_the_loaded_domain() {
    let series = scalar_series(&[(2, Some(20.0)), (3, Some(30.0))]);
    let domain = domain(&[1, 2, 3]);

    let before = calculate(&series, &domain, visible(-5.0, 0.0)).unwrap();
    let after = calculate(&series, &domain, visible(5.0, 6.0)).unwrap();

    assert_eq!(before, None);
    assert_eq!(after, None);
}

#[test]
fn rejects_non_finite_custom_reference_values() {
    let mut series = SeriesBuffer::new();
    series
        .update(Observation::value(date(1), NonFiniteReference).unwrap())
        .unwrap();
    let domain = domain(&[1]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();

    assert_eq!(
        VisibleSeriesPriceRange::calculate(
            &series,
            &map,
            visible(0.0, f64::EPSILON),
            PriceScalePixelMargins::default(),
        ),
        Err(PriceScaleError::NonFinitePrice)
    );
}
