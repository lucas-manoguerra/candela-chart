use candela_chart::{
    data::{DataError, Observation, SeriesBuffer, UpdateOutcome},
    time::{CalendarDate, TimeDomain, TimePoint, UtcTimestamp},
    values::{FiniteValue, Ohlc},
};

fn point(time: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(
        TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(time).unwrap()),
        FiniteValue::new(value).unwrap(),
    )
    .unwrap()
}

#[test]
fn appends_and_replaces_latest_observation() {
    let mut series = SeriesBuffer::new();
    assert_eq!(
        series.update(point(10, 1.0)).unwrap(),
        UpdateOutcome::Appended
    );
    assert_eq!(
        series.update(point(10, 2.0)).unwrap(),
        UpdateOutcome::ReplacedLatest
    );
    assert_eq!(
        series.update(point(20, 3.0)).unwrap(),
        UpdateOutcome::Appended
    );
    assert_eq!(series.len(), 2);
    assert_eq!(series.latest().unwrap().value_ref().unwrap().get(), 3.0);
}

#[test]
fn rejects_out_of_order_incremental_updates() {
    let mut series = SeriesBuffer::new();
    series.update(point(20, 2.0)).unwrap();
    assert_eq!(series.update(point(10, 1.0)), Err(DataError::OutOfOrder));
}

#[test]
fn historical_update_inserts_and_replaces_without_reordering() {
    let mut series = SeriesBuffer::new();
    series.update(point(10, 1.0)).unwrap();
    series.update(point(30, 3.0)).unwrap();

    assert_eq!(
        series.update_historical(point(20, 2.0)).unwrap(),
        UpdateOutcome::InsertedHistorical
    );
    assert_eq!(
        series.update_historical(point(20, 4.0)).unwrap(),
        UpdateOutcome::ReplacedHistorical
    );
    assert_eq!(
        series
            .observations()
            .iter()
            .map(Observation::time)
            .collect::<Vec<_>>(),
        vec![
            TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(10).unwrap()),
            TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(20).unwrap()),
            TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(30).unwrap()),
        ]
    );
}

#[test]
fn replacement_validates_before_mutating_existing_data() {
    let mut series = SeriesBuffer::new();
    series.update(point(10, 1.0)).unwrap();

    assert_eq!(
        series.replace_all(vec![point(20, 2.0), point(15, 3.0)]),
        Err(DataError::NonIncreasingTime)
    );
    assert_eq!(series.len(), 1);
    assert_eq!(
        series.latest().unwrap().time(),
        TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(10).unwrap())
    );
}

#[test]
fn replacement_rejects_mixed_time_domains() {
    let date = CalendarDate::new(2025, 1, 1).unwrap();
    let observations = vec![
        point(10, 1.0),
        Observation::value(
            TimePoint::CalendarDate(date),
            FiniteValue::new(2.0).unwrap(),
        )
        .unwrap(),
    ];
    let mut series = SeriesBuffer::new();

    assert_eq!(
        series.replace_all(observations),
        Err(DataError::MixedTimeDomains)
    );
}

#[test]
fn incremental_update_rejects_mixed_time_domains() {
    let mut series = SeriesBuffer::new();
    series.update(point(10, 1.0)).unwrap();

    let date = CalendarDate::new(2025, 1, 1).unwrap();
    let observation = Observation::value(
        TimePoint::CalendarDate(date),
        FiniteValue::new(2.0).unwrap(),
    )
    .unwrap();

    assert_eq!(series.update(observation), Err(DataError::MixedTimeDomains));
}

#[test]
fn whitespace_is_retained_in_the_time_domain() {
    let mut series = SeriesBuffer::new();
    series.update(point(10, 1.0)).unwrap();
    series
        .update(Observation::whitespace(TimePoint::UtcTimestamp(
            UtcTimestamp::from_unix_milliseconds(20).unwrap(),
        )))
        .unwrap();

    assert!(series.latest().unwrap().value_ref().is_none());
    assert_eq!(series.len(), 2);
}

#[test]
fn supports_ohlc_series_values() {
    let mut series = SeriesBuffer::new();
    let candle = Ohlc::new(10.0, 14.0, 8.0, 12.0).unwrap();
    let observation = Observation::value(
        TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(10).unwrap()),
        candle,
    )
    .unwrap();

    series.update(observation).unwrap();
    assert_eq!(series.latest().unwrap().value_ref().unwrap().close(), 12.0);
}

#[test]
fn historical_update_can_initialize_an_empty_series() {
    let mut series = SeriesBuffer::new();
    assert_eq!(
        series.update_historical(point(10, 1.0)).unwrap(),
        UpdateOutcome::InsertedHistorical
    );
    assert_eq!(series.domain(), Some(TimeDomain::UtcTimestamp));
}

#[test]
fn clear_resets_data_and_domain() {
    let mut series = SeriesBuffer::new();
    series.update(point(10, 1.0)).unwrap();
    series.clear();

    assert!(series.is_empty());
    assert_eq!(series.domain(), None);
}

#[test]
fn replacement_rejects_duplicate_time_coordinates() {
    let mut series = SeriesBuffer::new();
    assert_eq!(
        series.replace_all(vec![point(10, 1.0), point(10, 2.0)]),
        Err(DataError::NonIncreasingTime)
    );
    assert!(series.is_empty());
}
