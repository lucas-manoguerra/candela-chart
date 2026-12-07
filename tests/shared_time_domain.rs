use candela_chart::{
    data::{DataError, InsertTimeOutcome, LogicalIndex, SharedTimeDomain},
    time::{CalendarDate, TimeDomain, TimePoint, UtcTimestamp},
};

fn timestamp(nanoseconds: i128) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_nanoseconds(nanoseconds).unwrap())
}

#[test]
fn builds_sorted_unique_union_from_unsorted_series_points() {
    let domain = SharedTimeDomain::from_time_points([
        timestamp(30),
        timestamp(10),
        timestamp(20),
        timestamp(20),
    ])
    .unwrap();

    assert_eq!(domain.len(), 3);
    assert_eq!(
        domain.iter().collect::<Vec<_>>(),
        vec![
            (LogicalIndex::new(0), timestamp(10)),
            (LogicalIndex::new(1), timestamp(20)),
            (LogicalIndex::new(2), timestamp(30)),
        ]
    );
}

#[test]
fn maps_time_points_to_logical_indices_and_back() {
    let domain =
        SharedTimeDomain::from_time_points([timestamp(10), timestamp(20), timestamp(30)]).unwrap();

    assert_eq!(domain.index_of(timestamp(20)), Some(LogicalIndex::new(1)));
    assert_eq!(domain.time_at(LogicalIndex::new(1)), Some(timestamp(20)));
    assert_eq!(domain.time_at(LogicalIndex::new(-1)), None);
    assert_eq!(domain.time_at(LogicalIndex::new(3)), None);
    assert_eq!(domain.index_of(timestamp(40)), None);
}

#[test]
fn insertion_distinguishes_append_historical_and_duplicate() {
    let mut domain = SharedTimeDomain::new();

    assert_eq!(
        domain.insert(timestamp(20)),
        Ok(InsertTimeOutcome::Appended)
    );
    assert_eq!(
        domain.insert(timestamp(30)),
        Ok(InsertTimeOutcome::Appended)
    );
    assert_eq!(
        domain.insert(timestamp(10)),
        Ok(InsertTimeOutcome::InsertedHistorical)
    );
    assert_eq!(
        domain.insert(timestamp(20)),
        Ok(InsertTimeOutcome::AlreadyPresent)
    );
    assert_eq!(domain.index_of(timestamp(20)), Some(LogicalIndex::new(1)));
}

#[test]
fn rejects_mixed_domains_without_mutating_existing_state() {
    let mut domain = SharedTimeDomain::from_time_points([timestamp(10)]).unwrap();
    let date = CalendarDate::new(2025, 1, 1).unwrap();

    assert_eq!(
        domain.insert(TimePoint::CalendarDate(date)),
        Err(DataError::MixedTimeDomains)
    );
    assert_eq!(domain.len(), 1);
    assert_eq!(domain.index_of(timestamp(10)), Some(LogicalIndex::new(0)));
}

#[test]
fn construction_rejects_mixed_domains() {
    let date = CalendarDate::new(2025, 1, 1).unwrap();

    assert_eq!(
        SharedTimeDomain::from_time_points([timestamp(10), TimePoint::CalendarDate(date)]),
        Err(DataError::MixedTimeDomains)
    );
}

#[test]
fn extend_is_transactional_when_batch_contains_mixed_domains() {
    let mut domain = SharedTimeDomain::from_time_points([timestamp(10)]).unwrap();
    let date = CalendarDate::new(2025, 1, 1).unwrap();

    assert_eq!(
        domain.extend([timestamp(20), TimePoint::CalendarDate(date)]),
        Err(DataError::MixedTimeDomains)
    );
    assert_eq!(domain.len(), 1);
    assert_eq!(domain.index_of(timestamp(10)), Some(LogicalIndex::new(0)));
}

#[test]
fn preserves_nanosecond_distinctions_within_one_millisecond() {
    let first = timestamp(1_000_000);
    let second = timestamp(1_000_001);
    let domain = SharedTimeDomain::from_time_points([second, first]).unwrap();

    assert_eq!(domain.index_of(first), Some(LogicalIndex::new(0)));
    assert_eq!(domain.index_of(second), Some(LogicalIndex::new(1)));
}

#[test]
fn clear_resets_domain_and_coordinates() {
    let mut domain = SharedTimeDomain::from_time_points([timestamp(10)]).unwrap();
    domain.clear();

    assert!(domain.is_empty());
    assert_eq!(domain.domain(), None);
}

#[test]
fn date_only_domain_is_supported() {
    let first = CalendarDate::new(2025, 1, 2).unwrap();
    let second = CalendarDate::new(2025, 1, 1).unwrap();
    let domain = SharedTimeDomain::from_time_points([
        TimePoint::CalendarDate(first),
        TimePoint::CalendarDate(second),
    ])
    .unwrap();

    assert_eq!(domain.domain(), Some(TimeDomain::CalendarDate));
    assert_eq!(
        domain.time_at(LogicalIndex::new(0)),
        Some(TimePoint::CalendarDate(second))
    );
}

#[test]
fn replace_all_is_transactional_when_domains_are_mixed() {
    let mut domain = SharedTimeDomain::from_time_points([timestamp(10), timestamp(20)]).unwrap();
    let date = CalendarDate::new(2025, 1, 1).unwrap();

    assert_eq!(
        domain.replace_all([timestamp(30), TimePoint::CalendarDate(date)]),
        Err(DataError::MixedTimeDomains)
    );
    assert_eq!(domain.len(), 2);
    assert_eq!(domain.index_of(timestamp(10)), Some(LogicalIndex::new(0)));
}

#[test]
fn replace_all_rebuilds_sorted_coordinates_and_domain() {
    let mut domain = SharedTimeDomain::from_time_points([timestamp(10)]).unwrap();
    let first = CalendarDate::new(2025, 1, 1).unwrap();
    let second = CalendarDate::new(2025, 1, 2).unwrap();

    domain
        .replace_all([
            TimePoint::CalendarDate(second),
            TimePoint::CalendarDate(first),
        ])
        .unwrap();

    assert_eq!(domain.domain(), Some(TimeDomain::CalendarDate));
    assert_eq!(domain.len(), 2);
    assert_eq!(
        domain.time_at(LogicalIndex::new(0)),
        Some(TimePoint::CalendarDate(first))
    );
}

#[test]
fn builds_union_from_independent_series_with_different_value_types() {
    use candela_chart::{
        data::{Observation, SeriesBuffer},
        values::{FiniteValue, Ohlc},
    };

    let mut candles = SeriesBuffer::new();
    candles
        .update(
            Observation::value(timestamp(10), Ohlc::new(10.0, 12.0, 9.0, 11.0).unwrap()).unwrap(),
        )
        .unwrap();
    candles
        .update(
            Observation::value(timestamp(20), Ohlc::new(11.0, 13.0, 10.0, 12.0).unwrap()).unwrap(),
        )
        .unwrap();

    let mut volume = SeriesBuffer::new();
    volume
        .update(Observation::value(timestamp(20), FiniteValue::new(1_000.0).unwrap()).unwrap())
        .unwrap();
    volume
        .update(Observation::value(timestamp(30), FiniteValue::new(1_500.0).unwrap()).unwrap())
        .unwrap();

    let points = candles
        .observations()
        .iter()
        .map(Observation::time)
        .chain(volume.observations().iter().map(Observation::time));
    let domain = SharedTimeDomain::from_time_points(points).unwrap();

    assert_eq!(domain.len(), 3);
    assert_eq!(domain.index_of(timestamp(20)), Some(LogicalIndex::new(1)));
}

#[test]
fn whitespace_observations_contribute_time_coordinates() {
    use candela_chart::{
        data::{Observation, SeriesBuffer},
        values::FiniteValue,
    };

    let mut series = SeriesBuffer::new();
    series
        .update(Observation::value(timestamp(10), FiniteValue::new(100.0).unwrap()).unwrap())
        .unwrap();
    series
        .update(Observation::whitespace(timestamp(20)))
        .unwrap();

    let domain =
        SharedTimeDomain::from_time_points(series.observations().iter().map(Observation::time))
            .unwrap();

    assert_eq!(domain.len(), 2);
    assert_eq!(domain.index_of(timestamp(20)), Some(LogicalIndex::new(1)));
}
