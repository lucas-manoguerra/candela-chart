use candela_chart::{
    data::{LogicalIndex, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    interaction::{CrosshairError, CrosshairPosition, SeriesCrosshairData, resolve_series_data},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn timestamp(nanoseconds: i128) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_nanoseconds(nanoseconds).unwrap())
}

fn value(time: i128, value: f64) -> Observation<FiniteValue> {
    Observation::value(timestamp(time), FiniteValue::new(value).unwrap()).unwrap()
}

fn domain(times: &[i128]) -> SharedTimeDomain {
    SharedTimeDomain::from_time_points(times.iter().copied().map(timestamp)).unwrap()
}

#[test]
fn resolves_logical_position_to_exact_shared_time() {
    let shared = domain(&[10, 20, 30]);
    let position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();

    assert_eq!(position.logical_index(), LogicalIndex::new(1));
    assert_eq!(position.time(), timestamp(20));
}

#[test]
fn rejects_negative_and_out_of_range_positions() {
    let shared = domain(&[10, 20]);

    assert!(CrosshairPosition::at(LogicalIndex::new(-1), &shared).is_none());
    assert!(CrosshairPosition::at(LogicalIndex::new(2), &shared).is_none());
}

#[test]
fn resolves_exact_series_value_without_nearest_point_fallback() {
    let mut series = SeriesBuffer::new();
    series.update(value(10, 1.0)).unwrap();
    series.update(value(30, 3.0)).unwrap();
    let shared = domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &shared).unwrap();
    let position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();

    assert!(matches!(
        resolve_series_data(position, &series, &map).unwrap(),
        SeriesCrosshairData::Missing
    ));
}

#[test]
fn distinguishes_whitespace_from_a_missing_series_observation() {
    let mut series = SeriesBuffer::new();
    series.update(value(10, 1.0)).unwrap();
    series
        .update(Observation::whitespace(timestamp(20)))
        .unwrap();
    let shared = domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &shared).unwrap();

    let whitespace_position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();
    let missing_position = CrosshairPosition::at(LogicalIndex::new(2), &shared).unwrap();

    assert!(matches!(
        resolve_series_data(whitespace_position, &series, &map).unwrap(),
        SeriesCrosshairData::Whitespace {
            observation_index: 1,
            ..
        }
    ));
    assert!(matches!(
        resolve_series_data(missing_position, &series, &map).unwrap(),
        SeriesCrosshairData::Missing
    ));
}

#[test]
fn returns_value_and_original_observation_for_exact_match() {
    let mut series = SeriesBuffer::new();
    series.update(value(20, 42.5)).unwrap();
    let shared = domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &shared).unwrap();
    let position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();

    match resolve_series_data(position, &series, &map).unwrap() {
        SeriesCrosshairData::Value {
            observation_index,
            observation,
            value,
        } => {
            assert_eq!(observation_index, 0);
            assert_eq!(observation.time(), timestamp(20));
            assert_eq!(value.get(), 42.5);
        }
        other => panic!("expected exact value, got {other:?}"),
    }
}

#[test]
fn detects_stale_map_when_observation_time_changes() {
    let mut series = SeriesBuffer::new();
    series.update(value(20, 2.0)).unwrap();
    let shared = domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &shared).unwrap();

    series.replace_all(vec![value(30, 3.0)]).unwrap();
    let old_position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();

    assert_eq!(
        resolve_series_data(old_position, &series, &map),
        Err(CrosshairError::StaleSeriesIndexMap)
    );
}

#[test]
fn detects_map_built_for_a_different_shared_domain_length() {
    let mut series = SeriesBuffer::new();
    series.update(value(10, 1.0)).unwrap();
    let original_domain = domain(&[10, 20]);
    let map = SeriesIndexMap::new(&series, &original_domain).unwrap();
    let different_domain = domain(&[10, 20, 30]);
    let position = CrosshairPosition::at(LogicalIndex::new(0), &different_domain).unwrap();

    assert_eq!(
        resolve_series_data(position, &series, &map),
        Err(CrosshairError::SharedDomainMismatch)
    );
}

#[test]
fn detects_stale_map_when_series_observation_count_changes() {
    let mut series = SeriesBuffer::new();
    series.update(value(10, 1.0)).unwrap();
    let shared = domain(&[10, 20, 30]);
    let map = SeriesIndexMap::new(&series, &shared).unwrap();

    series.update(value(20, 2.0)).unwrap();
    let position = CrosshairPosition::at(LogicalIndex::new(0), &shared).unwrap();

    assert_eq!(
        resolve_series_data(position, &series, &map),
        Err(CrosshairError::StaleSeriesIndexMap)
    );
}

#[test]
fn resolves_each_series_independently_at_the_same_crosshair_position() {
    let mut primary = SeriesBuffer::new();
    primary.update(value(10, 1.0)).unwrap();
    primary.update(value(20, 2.0)).unwrap();

    let mut sparse = SeriesBuffer::new();
    sparse.update(value(10, 10.0)).unwrap();
    sparse.update(value(30, 30.0)).unwrap();

    let shared = domain(&[10, 20, 30]);
    let primary_map = SeriesIndexMap::new(&primary, &shared).unwrap();
    let sparse_map = SeriesIndexMap::new(&sparse, &shared).unwrap();
    let position = CrosshairPosition::at(LogicalIndex::new(1), &shared).unwrap();

    assert!(matches!(
        resolve_series_data(position, &primary, &primary_map).unwrap(),
        SeriesCrosshairData::Value { value, .. } if value.get() == 2.0
    ));
    assert!(matches!(
        resolve_series_data(position, &sparse, &sparse_map).unwrap(),
        SeriesCrosshairData::Missing
    ));
}
