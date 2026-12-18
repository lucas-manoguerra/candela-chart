use proptest::prelude::*;

use candela_chart::{
    data::{DataError, LogicalIndex, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    time::{CalendarDate, TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn timestamp(nanoseconds: i128) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_nanoseconds(nanoseconds).unwrap())
}

fn series_at(times: &[i128]) -> SeriesBuffer<FiniteValue> {
    let mut series = SeriesBuffer::new();
    for (index, time) in times.iter().copied().enumerate() {
        series
            .update(
                Observation::value(timestamp(time), FiniteValue::new(index as f64).unwrap())
                    .unwrap(),
            )
            .unwrap();
    }
    series
}

fn shared_domain(times: &[i128]) -> SharedTimeDomain {
    SharedTimeDomain::from_time_points(times.iter().copied().map(timestamp)).unwrap()
}

#[test]
fn maps_sparse_series_in_both_directions() {
    let candles = series_at(&[10, 30]);
    let domain = shared_domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&candles, &domain).unwrap();

    assert_eq!(map.observation_count(), 2);
    assert_eq!(map.shared_domain_len(), 3);
    assert_eq!(
        map.logical_index_for_observation(0),
        Some(LogicalIndex::new(0))
    );
    assert_eq!(
        map.logical_index_for_observation(1),
        Some(LogicalIndex::new(2))
    );
    assert_eq!(map.logical_index_for_observation(2), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(0)), Some(0));
    assert_eq!(map.observation_index_at(LogicalIndex::new(1)), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(2)), Some(1));
    assert_eq!(map.observation_index_at(LogicalIndex::new(-1)), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(3)), None);
    assert_eq!(
        map.first_observation_at_or_after(LogicalIndex::new(1)),
        Some(1)
    );
    assert_eq!(
        map.first_observation_at_or_after(LogicalIndex::new(3)),
        None
    );
    assert_eq!(
        map.observation_range(LogicalIndex::new(1), LogicalIndex::new(2)),
        Some(1..2)
    );
    assert_eq!(
        map.observation_range(LogicalIndex::new(1), LogicalIndex::new(1)),
        Some(1..1)
    );
    assert_eq!(
        map.observation_range(LogicalIndex::new(2), LogicalIndex::new(1)),
        None
    );
}

#[test]
fn maps_each_series_independently_over_the_same_domain() {
    let candles = series_at(&[10, 30]);
    let volume = series_at(&[20, 30]);
    let domain = shared_domain(&[10, 20, 30]);
    let candle_map = SeriesIndexMap::new(&candles, &domain).unwrap();
    let volume_map = SeriesIndexMap::new(&volume, &domain).unwrap();

    assert_eq!(
        candle_map.iter().collect::<Vec<_>>(),
        vec![(0, LogicalIndex::new(0)), (1, LogicalIndex::new(2))]
    );
    assert_eq!(
        volume_map.iter().collect::<Vec<_>>(),
        vec![(0, LogicalIndex::new(1)), (1, LogicalIndex::new(2))]
    );
}

#[test]
fn whitespace_observations_are_mapped_as_real_coordinates() {
    let mut series = SeriesBuffer::<FiniteValue>::new();
    series
        .update(Observation::value(timestamp(10), FiniteValue::new(1.0).unwrap()).unwrap())
        .unwrap();
    series
        .update(Observation::whitespace(timestamp(20)))
        .unwrap();
    let domain = shared_domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();

    assert_eq!(map.observation_count(), 2);
    assert_eq!(
        map.logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(map.observation_index_at(LogicalIndex::new(1)), Some(1));
    assert_eq!(map.observation_index_at(LogicalIndex::new(2)), None);
}

#[test]
fn rejects_series_with_a_different_time_domain() {
    let mut dates = SeriesBuffer::<FiniteValue>::new();
    let date = CalendarDate::new(2025, 1, 1).unwrap();
    dates
        .update(
            Observation::value(
                TimePoint::CalendarDate(date),
                FiniteValue::new(1.0).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let domain = shared_domain(&[10]);

    assert_eq!(
        SeriesIndexMap::new(&dates, &domain),
        Err(DataError::MixedTimeDomains)
    );
}

#[test]
fn maps_calendar_date_series_without_converting_to_utc() {
    let first = CalendarDate::new(2025, 1, 1).unwrap();
    let second = CalendarDate::new(2025, 1, 2).unwrap();
    let mut series = SeriesBuffer::<FiniteValue>::new();
    series
        .update(
            Observation::value(
                TimePoint::CalendarDate(second),
                FiniteValue::new(2.0).unwrap(),
            )
            .unwrap(),
        )
        .unwrap();
    let domain = SharedTimeDomain::from_time_points([
        TimePoint::CalendarDate(first),
        TimePoint::CalendarDate(second),
    ])
    .unwrap();
    let map = SeriesIndexMap::new(&series, &domain).unwrap();

    assert_eq!(
        map.logical_index_for_observation(0),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(map.observation_index_at(LogicalIndex::new(0)), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(1)), Some(0));
}

#[test]
fn rejects_series_observations_missing_from_the_shared_domain() {
    let series = series_at(&[10, 20]);
    let incomplete_domain = shared_domain(&[10]);

    assert_eq!(
        SeriesIndexMap::new(&series, &incomplete_domain),
        Err(DataError::ObservationTimeNotInSharedDomain)
    );
}

#[test]
fn empty_series_maps_to_absent_values_across_the_shared_domain() {
    let series = SeriesBuffer::<FiniteValue>::new();
    let domain = shared_domain(&[10, 20]);
    let map = SeriesIndexMap::new(&series, &domain).unwrap();

    assert!(map.is_empty());
    assert_eq!(map.observation_count(), 0);
    assert_eq!(map.shared_domain_len(), 2);
    assert_eq!(map.observation_index_at(LogicalIndex::new(0)), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(1)), None);
}

#[test]
fn rebuilding_after_historical_insertion_updates_shifted_indices() {
    let series = series_at(&[20, 30]);
    let mut domain = shared_domain(&[20, 30]);
    let initial = SeriesIndexMap::new(&series, &domain).unwrap();

    domain.insert(timestamp(10)).unwrap();
    let rebuilt = SeriesIndexMap::new(&series, &domain).unwrap();

    assert_eq!(
        initial.logical_index_for_observation(0),
        Some(LogicalIndex::new(0))
    );
    assert_eq!(
        rebuilt.logical_index_for_observation(0),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        rebuilt.logical_index_for_observation(1),
        Some(LogicalIndex::new(2))
    );
}

#[test]
fn appends_shared_coordinates_and_sparse_observations_incrementally() {
    let initial = series_at(&[10, 30]);
    let domain = shared_domain(&[10, 30]);
    let mut map = SeriesIndexMap::new(&initial, &domain).unwrap();

    map.try_append_shared_coordinate(LogicalIndex::new(2))
        .unwrap();
    map.try_append_observation(LogicalIndex::new(2), 2).unwrap();
    assert_eq!(map.shared_domain_len(), 3);
    assert_eq!(map.observation_count(), 3);
    assert_eq!(map.observation_index_at(LogicalIndex::new(2)), Some(2));

    // A shared coordinate can exist without an observation in this series.
    map.try_append_shared_coordinate(LogicalIndex::new(3))
        .unwrap();
    assert_eq!(map.shared_domain_len(), 4);
    assert_eq!(map.observation_count(), 3);
}

#[test]
fn appends_observation_to_existing_sparse_shared_coordinate() {
    let initial = series_at(&[10]);
    let domain = shared_domain(&[10, 20, 30]);
    let mut map = SeriesIndexMap::new(&initial, &domain).unwrap();

    map.try_append_observation(LogicalIndex::new(2), 1).unwrap();
    assert_eq!(map.observation_count(), 2);
    assert_eq!(map.observation_index_at(LogicalIndex::new(1)), None);
    assert_eq!(map.observation_index_at(LogicalIndex::new(2)), Some(1));
}

#[test]
fn rejects_non_tail_or_duplicate_index_map_appends_without_mutation() {
    let initial = series_at(&[10, 30]);
    let domain = shared_domain(&[10, 30]);
    let mut map = SeriesIndexMap::new(&initial, &domain).unwrap();
    let original = map.clone();

    assert_eq!(
        map.try_append_shared_coordinate(LogicalIndex::new(3)),
        Err(DataError::InvalidSeriesIndexMapAppend)
    );
    assert_eq!(
        map.try_append_observation(LogicalIndex::new(1), 2),
        Err(DataError::InvalidSeriesIndexMapAppend)
    );
    assert_eq!(
        map.try_append_observation(LogicalIndex::new(2), 1),
        Err(DataError::InvalidSeriesIndexMapAppend)
    );
    assert_eq!(map, original);

    map.try_append_shared_coordinate(LogicalIndex::new(2))
        .unwrap();
    let extended = map.clone();
    assert_eq!(
        map.try_append_shared_coordinate(LogicalIndex::new(2)),
        Err(DataError::InvalidSeriesIndexMapAppend)
    );
    assert_eq!(
        map.try_append_observation(LogicalIndex::new(2), 0),
        Err(DataError::InvalidSeriesIndexMapAppend)
    );
    assert_eq!(map, extended);
}

proptest::proptest! {
    #[test]
    fn generated_sparse_series_indexes_are_bidirectionally_consistent(
        times in proptest::collection::btree_set(-1_000i64..1_000, 0..100),
        selected in proptest::collection::vec(proptest::bool::ANY, 0..100),
    ) {
        let ordered_times = times.into_iter().map(i128::from).collect::<Vec<_>>();
        let domain = shared_domain(&ordered_times);
        let selected_times = ordered_times
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(index, time)| {
                selected
                    .get(index)
                    .copied()
                    .unwrap_or(index % 2 == 0)
                    .then_some(time)
            })
            .collect::<Vec<_>>();

        let mut series = SeriesBuffer::<FiniteValue>::new();
        for (index, time) in selected_times.iter().copied().enumerate() {
            series
                .update(
                    Observation::value(
                        timestamp(time),
                        FiniteValue::new(index as f64).unwrap(),
                    )
                    .unwrap(),
                )
                .unwrap();
        }

        let map = SeriesIndexMap::new(&series, &domain).unwrap();
        prop_assert_eq!(map.observation_count(), selected_times.len());
        prop_assert_eq!(map.shared_domain_len(), ordered_times.len());

        for (observation_index, time) in selected_times.iter().copied().enumerate() {
            let logical_index = domain.index_of(timestamp(time)).unwrap();
            prop_assert_eq!(
                map.logical_index_for_observation(observation_index),
                Some(logical_index)
            );
            prop_assert_eq!(
                map.observation_index_at(logical_index),
                Some(observation_index)
            );
        }

        for (logical_index, time) in domain.iter() {
            let expected = selected_times
                .iter()
                .position(|selected_time| timestamp(*selected_time) == time);
            prop_assert_eq!(map.observation_index_at(logical_index), expected);
        }
    }
}
