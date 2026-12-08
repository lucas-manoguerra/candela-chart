use candela_chart::{
    data::{DataError, Observation},
    scale::{PriceRangeAccumulator, PriceRangeBounds, PriceScaleError},
    time::{CalendarDate, TimePoint},
    values::{ChartValue, FiniteValue, Ohlc, PriceValue},
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn value_observation(day: u8, value: f64) -> Observation<FiniteValue> {
    Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap()
}

#[derive(Clone)]
struct InvalidBounds;

impl ChartValue for InvalidBounds {
    fn validate(&self) -> Result<(), DataError> {
        Ok(())
    }
}

impl PriceValue for InvalidBounds {
    fn price_bounds(&self) -> (f64, f64) {
        (f64::NAN, f64::NAN)
    }

    fn reference_value(&self) -> f64 {
        f64::NAN
    }
}

#[derive(Clone)]
struct InvalidChartValue;

impl ChartValue for InvalidChartValue {
    fn validate(&self) -> Result<(), DataError> {
        Err(DataError::NonFiniteValue)
    }
}

impl PriceValue for InvalidChartValue {
    fn price_bounds(&self) -> (f64, f64) {
        (0.0, 0.0)
    }

    fn reference_value(&self) -> f64 {
        0.0
    }
}
#[test]
fn finite_values_contribute_identical_minimum_and_maximum() {
    let mut accumulator = PriceRangeAccumulator::default();

    accumulator
        .include_value(&FiniteValue::new(42.5).unwrap())
        .unwrap();

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 42.5);
    assert_eq!(bounds.max(), 42.5);
    assert!(bounds.is_degenerate());
}

#[test]
fn ohlc_values_contribute_low_and_high_not_open_and_close() {
    let mut accumulator = PriceRangeAccumulator::default();
    let candle = Ohlc::new(100.0, 115.0, 85.0, 108.0).unwrap();

    accumulator.include_value(&candle).unwrap();

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 85.0);
    assert_eq!(bounds.max(), 115.0);
}

#[test]
fn observations_skip_whitespace_points() {
    let observations = vec![
        value_observation(1, 10.0),
        Observation::whitespace(date(2)),
        value_observation(3, 30.0),
    ];
    let mut accumulator = PriceRangeAccumulator::default();

    accumulator
        .include_observations(&observations, 0..observations.len())
        .unwrap();

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 10.0);
    assert_eq!(bounds.max(), 30.0);
}

#[test]
fn visible_observation_range_is_half_open() {
    let observations = vec![
        value_observation(1, 100.0),
        value_observation(2, 25.0),
        value_observation(3, 200.0),
        value_observation(4, 300.0),
    ];
    let mut accumulator = PriceRangeAccumulator::default();

    accumulator
        .include_observations(&observations, 1..3)
        .unwrap();

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 25.0);
    assert_eq!(bounds.max(), 200.0);
}

#[test]
fn multiple_series_ranges_can_be_merged_without_losing_extrema() {
    let first = vec![value_observation(1, 10.0), value_observation(2, 20.0)];
    let second = vec![value_observation(1, -5.0), value_observation(2, 15.0)];
    let mut first_series = PriceRangeAccumulator::default();
    let mut second_series = PriceRangeAccumulator::default();

    first_series
        .include_observations(&first, 0..first.len())
        .unwrap();
    second_series
        .include_observations(&second, 0..second.len())
        .unwrap();

    let mut combined = PriceRangeAccumulator::default();
    combined
        .include_bounds(first_series.finish().unwrap())
        .unwrap();
    combined
        .include_bounds(second_series.finish().unwrap())
        .unwrap();

    let bounds = combined.finish().unwrap();
    assert_eq!(bounds.min(), -5.0);
    assert_eq!(bounds.max(), 20.0);
}

#[test]
fn degenerate_bounds_are_preserved_for_later_autoscale_expansion() {
    let mut accumulator = PriceRangeAccumulator::default();

    accumulator
        .include_observations(&[value_observation(1, 7.5)], 0..1)
        .unwrap();

    let bounds = accumulator.finish().unwrap();
    assert!(bounds.is_degenerate());
    assert_eq!(bounds.span(), 0.0);
}

#[test]
fn empty_accumulator_and_whitespace_only_ranges_have_no_bounds() {
    let mut accumulator = PriceRangeAccumulator::default();
    assert!(accumulator.is_empty());
    assert_eq!(accumulator.finish(), None);

    let whitespace = [Observation::<FiniteValue>::whitespace(date(1))];
    accumulator.include_observations(&whitespace, 0..1).unwrap();

    assert!(accumulator.is_empty());
    assert_eq!(accumulator.finish(), None);
}

#[test]
fn empty_visible_range_does_not_change_existing_bounds() {
    let observations = [value_observation(1, 12.0)];
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_value(&FiniteValue::new(5.0).unwrap())
        .unwrap();

    accumulator
        .include_observations(&observations, 0..0)
        .unwrap();

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 5.0);
    assert_eq!(bounds.max(), 5.0);
}

#[test]
fn invalid_visible_ranges_are_rejected_without_mutating_the_accumulator() {
    let observations = [value_observation(1, 12.0)];
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_value(&FiniteValue::new(5.0).unwrap())
        .unwrap();

    assert_eq!(
        accumulator.include_observations(&observations, 0..2),
        Err(PriceScaleError::InvalidObservationRange)
    );
    assert_eq!(
        accumulator.include_observations(&observations, std::ops::Range { start: 1, end: 0 }),
        Err(PriceScaleError::InvalidObservationRange)
    );

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 5.0);
    assert_eq!(bounds.max(), 5.0);
}

#[test]
fn invalid_price_bounds_do_not_mutate_the_accumulator() {
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_value(&FiniteValue::new(5.0).unwrap())
        .unwrap();

    assert_eq!(
        accumulator.include_value(&InvalidBounds),
        Err(PriceScaleError::NonFinitePrice)
    );

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 5.0);
    assert_eq!(bounds.max(), 5.0);
}

#[test]
fn invalid_observation_bounds_leave_the_accumulator_unchanged() {
    let observations = [Observation::value(date(1), InvalidBounds).unwrap()];
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_value(&FiniteValue::new(5.0).unwrap())
        .unwrap();

    assert_eq!(
        accumulator.include_observations(&observations, 0..1),
        Err(PriceScaleError::NonFinitePrice)
    );

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), 5.0);
    assert_eq!(bounds.max(), 5.0);
}
#[test]
fn bounds_validate_order_finiteness_and_span() {
    assert_eq!(
        PriceRangeBounds::new(2.0, 1.0),
        Err(PriceScaleError::InvalidPriceRange)
    );
    assert_eq!(
        PriceRangeBounds::new(f64::NAN, 1.0),
        Err(PriceScaleError::NonFinitePrice)
    );
    assert_eq!(
        PriceRangeBounds::new(-f64::MAX, f64::MAX),
        Err(PriceScaleError::NonFiniteRangeSpan)
    );
    assert_eq!(PriceRangeBounds::new(3.0, 3.0).unwrap().span(), 0.0);
}

#[test]
fn chart_value_validation_errors_are_preserved() {
    let mut accumulator = PriceRangeAccumulator::default();

    assert_eq!(
        accumulator.include_value(&InvalidChartValue),
        Err(PriceScaleError::ChartValue(DataError::NonFiniteValue))
    );
    assert!(accumulator.is_empty());
}

#[test]
fn merging_overflowing_ranges_is_transactional() {
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_bounds(PriceRangeBounds::new(-f64::MAX, -f64::MAX / 2.0).unwrap())
        .unwrap();

    let additional = PriceRangeBounds::new(f64::MAX / 2.0, f64::MAX).unwrap();
    assert_eq!(
        accumulator.include_bounds(additional),
        Err(PriceScaleError::NonFiniteRangeSpan)
    );

    let bounds = accumulator.finish().unwrap();
    assert_eq!(bounds.min(), -f64::MAX);
    assert_eq!(bounds.max(), -f64::MAX / 2.0);
}
#[test]
fn clearing_resets_all_accumulated_bounds() {
    let mut accumulator = PriceRangeAccumulator::default();
    accumulator
        .include_value(&FiniteValue::new(5.0).unwrap())
        .unwrap();

    accumulator.clear();

    assert!(accumulator.is_empty());
    assert_eq!(accumulator.finish(), None);
}
