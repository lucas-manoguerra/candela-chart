use candela_chart::{
    chart::{ChartError, ChartModel, SeriesHistoricalUpdate, SeriesKind, SeriesValueKind},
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
fn heterogeneous_historical_insertions_rebuild_the_shared_domain_once() {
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
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    chart
        .set_volume_data(
            volume_series,
            vec![volume(1_000, 10.0), volume(4_000, 40.0)],
        )
        .unwrap();
    chart
        .set_ohlc_data(candles, vec![ohlc(1_000, 10.0), ohlc(5_000, 50.0)])
        .unwrap();

    let outcomes = chart
        .update_series_historical(vec![
            SeriesHistoricalUpdate::ohlc(candles, ohlc(1_500, 15.0)),
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::volume(volume_series, volume(2_500, 25.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (candles, UpdateOutcome::InsertedHistorical),
            (line, UpdateOutcome::InsertedHistorical),
            (volume_series, UpdateOutcome::InsertedHistorical),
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
            timestamp(1_500),
            timestamp(2_000),
            timestamp(2_500),
            timestamp(3_000),
            timestamp(4_000),
            timestamp(5_000),
        ]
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
        Some(LogicalIndex::new(3))
    );
    assert_eq!(
        chart
            .data()
            .index_map(candles.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
}

#[test]
fn same_historical_timestamp_from_multiple_series_is_deduplicated() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![scalar(1_000, 10.0), scalar(4_000, 40.0)])
        .unwrap();
    let previous_domain_len = chart.data().shared_time_domain().len();

    let outcomes = chart
        .update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::scalar(area, scalar(2_000, 20.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (line, UpdateOutcome::InsertedHistorical),
            (area, UpdateOutcome::InsertedHistorical),
        ]
    );
    assert_eq!(
        chart.data().shared_time_domain().len(),
        previous_domain_len + 1
    );
    assert_eq!(
        chart
            .data()
            .index_map(line.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        chart
            .data()
            .index_map(area.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
}

#[test]
fn insertion_at_an_existing_shared_coordinate_keeps_the_domain_unchanged() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    chart
        .set_scalar_data(
            area,
            vec![
                scalar(1_000, 10.0),
                scalar(2_000, 20.0),
                scalar(4_000, 40.0),
            ],
        )
        .unwrap();
    let before = chart.data().shared_time_domain().clone();

    assert_eq!(
        chart
            .update_series_historical(vec![SeriesHistoricalUpdate::scalar(
                line,
                scalar(2_000, 2.0)
            ),])
            .unwrap(),
        vec![(line, UpdateOutcome::InsertedHistorical)]
    );
    assert_eq!(chart.data().shared_time_domain(), &before);
    assert_eq!(
        chart
            .data()
            .index_map(line.series_id())
            .unwrap()
            .logical_index_for_observation(1),
        Some(LogicalIndex::new(1))
    );
}

#[test]
fn historical_replacements_do_not_rebuild_or_change_shared_coordinates() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(
            line,
            vec![scalar(1_000, 1.0), scalar(2_000, 2.0), scalar(3_000, 3.0)],
        )
        .unwrap();
    let before = chart.data().shared_time_domain().clone();

    let outcomes = chart
        .update_series_historical(vec![SeriesHistoricalUpdate::scalar(
            line,
            scalar(2_000, 22.0),
        )])
        .unwrap();

    assert_eq!(outcomes, vec![(line, UpdateOutcome::ReplacedHistorical)]);
    assert_eq!(chart.data().shared_time_domain(), &before);
    assert_eq!(
        chart.data().scalar_data(line.series_id()).unwrap()[1].value_ref(),
        Some(&FiniteValue::new(22.0).unwrap())
    );
}

#[test]
fn mixed_time_domains_roll_back_the_entire_historical_batch() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let volume_series = chart
        .add_series(SeriesKind::Histogram, SeriesValueKind::Volume)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    chart
        .set_volume_data(
            volume_series,
            vec![volume(1_000, 10.0), volume(3_000, 30.0)],
        )
        .unwrap();
    let before = chart.data().clone();
    let date = TimePoint::CalendarDate(CalendarDate::new(2026, 12, 17).unwrap());
    let invalid = Observation::value(date, VolumeValue::new(20.0).unwrap()).unwrap();

    assert_eq!(
        chart.update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::volume(volume_series, invalid),
        ]),
        Err(ChartError::Data(DataError::MixedTimeDomains))
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn duplicate_and_foreign_handles_are_rejected_before_historical_mutation() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let mut other = ChartModel::new().unwrap();
    let foreign = other
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    let before = chart.data().clone();

    assert_eq!(
        chart.update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::scalar(line, scalar(2_500, 2.5)),
        ]),
        Err(ChartError::DuplicateSeriesHistoricalUpdate)
    );
    assert_eq!(
        chart.update_series_historical(vec![SeriesHistoricalUpdate::scalar(
            foreign,
            scalar(2_000, 2.0)
        ),]),
        Err(ChartError::ForeignSeriesHandle)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn value_kind_mismatch_is_transactional_for_historical_batches() {
    let mut chart = ChartModel::new().unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0), scalar(3_000, 3.0)])
        .unwrap();
    let before = chart.data().clone();

    assert_eq!(
        chart.update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::scalar(candles, scalar(2_000, 20.0)),
        ]),
        Err(ChartError::SeriesValueKindMismatch)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn historical_batch_can_initialize_an_empty_chart() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();

    let outcomes = chart
        .update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, scalar(2_000, 2.0)),
            SeriesHistoricalUpdate::ohlc(candles, ohlc(1_000, 10.0)),
        ])
        .unwrap();

    assert_eq!(
        outcomes,
        vec![
            (line, UpdateOutcome::InsertedHistorical),
            (candles, UpdateOutcome::InsertedHistorical),
        ]
    );
    assert_eq!(chart.data().shared_time_domain().len(), 2);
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
fn empty_historical_batch_is_a_noop() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![scalar(1_000, 1.0)])
        .unwrap();
    let before = chart.data().clone();
    assert!(
        chart
            .update_series_historical(Vec::new())
            .unwrap()
            .is_empty()
    );
    assert_eq!(chart.data(), &before);
}
