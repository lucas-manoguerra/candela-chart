use candela_chart::{
    chart::{ChartError, ChartModel, SeriesKind, SeriesUpdate, SeriesValueKind},
    data::{DataError, LogicalIndex, Observation, UpdateOutcome},
    time::{CalendarDate, TimePoint, UtcTimestamp},
    values::{FiniteValue, Ohlc, VolumeValue},
};

fn timestamp(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn scalar(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(timestamp(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

fn volume(milliseconds: i64, value: f64) -> Observation<VolumeValue> {
    Observation::value(timestamp(milliseconds), VolumeValue::new(value).unwrap()).unwrap()
}

fn ohlc(milliseconds: i64, open: f64) -> Observation<Ohlc> {
    Observation::value(
        timestamp(milliseconds),
        Ohlc::new(open, open + 2.0, open - 1.0, open + 1.0).unwrap(),
    )
    .unwrap()
}

#[test]
fn batch_appends_distinct_tail_coordinates_in_sorted_order_once() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let volume_series = chart
        .add_series(SeriesKind::Histogram, SeriesValueKind::Volume)
        .unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();

    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    chart
        .set_volume_data(volume_series, vec![volume(1_000, 100.0)])
        .unwrap();
    chart
        .set_ohlc_data(candles, vec![ohlc(1_000, 10.0)])
        .unwrap();

    let outcomes = chart
        .update_series(vec![
            SeriesUpdate::ohlc(candles, ohlc(4_000, 40.0)),
            SeriesUpdate::scalar(line, scalar(3_000, 3.0)),
            SeriesUpdate::volume(volume_series, volume(2_000, 200.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (candles, UpdateOutcome::Appended),
            (line, UpdateOutcome::Appended),
            (volume_series, UpdateOutcome::Appended),
        ]
    );
    let domain: Vec<_> = chart
        .data()
        .shared_time_domain()
        .iter()
        .map(|(_, time)| time)
        .collect();
    assert_eq!(
        domain,
        vec![
            timestamp(1_000),
            timestamp(2_000),
            timestamp(3_000),
            timestamp(4_000)
        ]
    );
    assert_eq!(
        chart
            .data()
            .index_map(candles.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(3))
    );
    assert_eq!(
        chart
            .data()
            .index_map(line.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(2))
    );
    assert_eq!(
        chart
            .data()
            .index_map(volume_series.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
}

#[test]
fn batch_supports_latest_replacement_and_shared_coordinate_append() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(2_000, 2.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![scalar(1_000, 10.0)])
        .unwrap();

    let outcomes = chart
        .update_series(vec![
            SeriesUpdate::scalar(line, scalar(2_000, 22.0)),
            SeriesUpdate::scalar(area, scalar(2_000, 20.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (line, UpdateOutcome::ReplacedLatest),
            (area, UpdateOutcome::Appended),
        ]
    );
    assert_eq!(chart.data().shared_time_domain().len(), 2);
    assert_eq!(
        chart.data().scalar_data(line.series_id()).unwrap()[1].value_ref(),
        Some(&FiniteValue::new(22.0).unwrap())
    );
    assert_eq!(
        chart
            .data()
            .index_map(area.series_id())
            .unwrap()
            .observation_index_at(LogicalIndex::new(1)),
        Some(1)
    );
}

#[test]
fn mixed_time_domains_roll_back_the_entire_batch() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let volume_series = chart
        .add_series(SeriesKind::Histogram, SeriesValueKind::Volume)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    chart
        .set_volume_data(volume_series, vec![volume(1_000, 10.0)])
        .unwrap();
    let before = chart.data().clone();
    let date = TimePoint::CalendarDate(CalendarDate::new(2026, 12, 17).unwrap());
    let invalid = Observation::value(date, VolumeValue::new(99.0).unwrap()).unwrap();

    assert_eq!(
        chart.update_series(vec![
            SeriesUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesUpdate::volume(volume_series, invalid),
        ]),
        Err(ChartError::Data(DataError::MixedTimeDomains))
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn historical_coordinate_is_rejected_without_partial_mutation() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(4_000, 4.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![scalar(1_000, 10.0), scalar(3_000, 30.0)])
        .unwrap();
    let before = chart.data().clone();

    assert_eq!(
        chart.update_series(vec![
            SeriesUpdate::scalar(line, scalar(5_000, 5.0)),
            SeriesUpdate::scalar(area, scalar(2_000, 20.0)),
        ]),
        Err(ChartError::Data(DataError::OutOfOrder))
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn duplicate_and_foreign_handles_are_rejected_before_mutation() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let mut other = ChartModel::new().unwrap();
    let foreign = other
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let before = chart.data().clone();

    assert_eq!(
        chart.update_series(vec![
            SeriesUpdate::scalar(line, scalar(1_000, 1.0)),
            SeriesUpdate::scalar(line, scalar(2_000, 2.0)),
        ]),
        Err(ChartError::DuplicateSeriesDataUpdate)
    );
    assert_eq!(
        chart.update_series(vec![SeriesUpdate::scalar(foreign, scalar(1_000, 1.0))]),
        Err(ChartError::ForeignSeriesHandle)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn value_kind_mismatch_is_transactional() {
    let mut chart = ChartModel::new().unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    let before = chart.data().clone();

    assert_eq!(
        chart.update_series(vec![
            SeriesUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesUpdate::scalar(candles, scalar(2_000, 20.0)),
        ]),
        Err(ChartError::SeriesValueKindMismatch)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn shared_batch_timestamp_is_deduplicated_and_whitespace_keeps_its_slot() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    let untouched = chart
        .add_series(SeriesKind::Baseline, SeriesValueKind::Scalar)
        .unwrap();

    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![scalar(1_000, 10.0)])
        .unwrap();
    chart
        .set_scalar_data(untouched, vec![scalar(1_000, 100.0)])
        .unwrap();

    let outcomes = chart
        .update_series(vec![
            SeriesUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesUpdate::new(
                area,
                candela_chart::chart::SeriesUpdateInput::Scalar(Observation::whitespace(
                    timestamp(2_000),
                )),
            ),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (line, UpdateOutcome::Appended),
            (area, UpdateOutcome::Appended),
        ]
    );
    assert_eq!(chart.data().shared_time_domain().len(), 2);

    let line_index = chart.data().index_map(line.series_id()).unwrap();
    let area_index = chart.data().index_map(area.series_id()).unwrap();
    let untouched_index = chart.data().index_map(untouched.series_id()).unwrap();
    assert_eq!(
        line_index.logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        area_index.logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        chart.data().scalar_data(area.series_id()).unwrap()[1].value_ref(),
        None
    );
    assert_eq!(untouched_index.shared_domain_len(), 2);
    assert_eq!(untouched_index.observation_count(), 1);
    assert_eq!(
        untouched_index.observation_index_at(LogicalIndex::new(1)),
        None
    );
}

#[test]
fn batch_initializes_an_empty_chart_with_multiple_tail_coordinates() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();

    let outcomes = chart
        .update_series(vec![
            SeriesUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesUpdate::ohlc(candles, ohlc(1_000, 10.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (line, UpdateOutcome::Appended),
            (candles, UpdateOutcome::Appended),
        ]
    );
    let domain: Vec<_> = chart
        .data()
        .shared_time_domain()
        .iter()
        .map(|(_, time)| time)
        .collect();
    assert_eq!(domain, vec![timestamp(1_000), timestamp(2_000)]);
    assert_eq!(
        chart
            .data()
            .index_map(line.series_id())
            .unwrap()
            .logical_index_for_observation(0),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        chart
            .data()
            .index_map(candles.series_id())
            .unwrap()
            .logical_index_for_observation(0),
        Some(LogicalIndex::new(0))
    );
}

#[test]
fn empty_batch_is_a_noop() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    let before = chart.data().clone();
    assert!(chart.update_series(Vec::new()).unwrap().is_empty());
    assert_eq!(chart.data(), &before);
}
