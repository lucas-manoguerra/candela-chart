use candela_chart::{
    chart::{ChartError, ChartModel, SeriesDataReplacement, SeriesKind, SeriesValueKind},
    data::{DataError, Observation},
    time::{CalendarDate, TimePoint, UtcTimestamp},
    values::{FiniteValue, Ohlc, VolumeValue},
};

fn timestamp(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn scalar(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(timestamp(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

fn chart_with_three_series() -> (
    ChartModel,
    candela_chart::chart::SeriesHandle,
    candela_chart::chart::SeriesHandle,
    candela_chart::chart::SeriesHandle,
) {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    let retained = chart
        .add_series(SeriesKind::Baseline, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(first, vec![scalar(1_000, 1.0), scalar(2_000, 2.0)])
        .unwrap();
    chart
        .set_scalar_data(second, vec![scalar(2_000, 20.0), scalar(3_000, 30.0)])
        .unwrap();
    chart
        .set_scalar_data(retained, vec![scalar(4_000, 40.0)])
        .unwrap();
    (chart, first, second, retained)
}

#[test]
fn batch_replacement_rebuilds_one_shared_domain_and_preserves_unmentioned_series() {
    let (mut chart, first, second, retained) = chart_with_three_series();
    chart
        .set_series_data(vec![
            SeriesDataReplacement::scalar(first, vec![scalar(1_500, 1.5), scalar(2_500, 2.5)]),
            SeriesDataReplacement::scalar(second, vec![scalar(2_000, 22.0), scalar(3_500, 35.0)]),
        ])
        .unwrap();
    let domain: Vec<_> = chart
        .data()
        .shared_time_domain()
        .iter()
        .map(|(_, time)| time)
        .collect();
    assert_eq!(
        domain,
        vec![
            timestamp(1_500),
            timestamp(2_000),
            timestamp(2_500),
            timestamp(3_500),
            timestamp(4_000)
        ]
    );
    assert_eq!(
        chart.data().scalar_data(first.series_id()).unwrap(),
        &[scalar(1_500, 1.5), scalar(2_500, 2.5)]
    );
    assert_eq!(
        chart.data().scalar_data(second.series_id()).unwrap(),
        &[scalar(2_000, 22.0), scalar(3_500, 35.0)]
    );
    assert_eq!(
        chart.data().scalar_data(retained.series_id()).unwrap(),
        &[scalar(4_000, 40.0)]
    );
    let first_index = chart.data().index_map(first.series_id()).unwrap();
    assert_eq!(
        first_index.logical_index_for_observation(0),
        Some(candela_chart::data::LogicalIndex::new(0))
    );
    assert_eq!(first_index.shared_domain_len(), 5);
    let retained_index = chart.data().index_map(retained.series_id()).unwrap();
    assert_eq!(retained_index.observation_count(), 1);
    assert_eq!(retained_index.shared_domain_len(), 5);
}

#[test]
fn invalid_time_domain_in_any_replacement_preserves_every_series_and_index() {
    let (mut chart, first, second, _) = chart_with_three_series();
    let before = chart.data().clone();
    let invalid_time = TimePoint::CalendarDate(CalendarDate::new(2026, 12, 17).unwrap());
    let invalid = Observation::value(invalid_time, FiniteValue::new(99.0).unwrap()).unwrap();
    assert_eq!(
        chart.set_series_data(vec![
            SeriesDataReplacement::scalar(first, vec![scalar(5_000, 5.0)]),
            SeriesDataReplacement::scalar(second, vec![invalid]),
        ]),
        Err(ChartError::Data(DataError::MixedTimeDomains))
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn duplicate_handles_are_rejected_before_any_replacement_is_published() {
    let (mut chart, first, _, _) = chart_with_three_series();
    let before = chart.data().clone();
    assert_eq!(
        chart.set_series_data(vec![
            SeriesDataReplacement::scalar(first, vec![scalar(5_000, 5.0)]),
            SeriesDataReplacement::scalar(first, vec![scalar(6_000, 6.0)]),
        ]),
        Err(ChartError::DuplicateSeriesDataReplacement)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn foreign_and_removed_handles_are_rejected_before_batch_preparation() {
    let (mut chart, first, _, _) = chart_with_three_series();
    let mut other = ChartModel::new().unwrap();
    let foreign = other
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    assert_eq!(
        chart.set_series_data(vec![SeriesDataReplacement::scalar(
            foreign,
            vec![scalar(5_000, 5.0)]
        )]),
        Err(ChartError::ForeignSeriesHandle)
    );
    chart.remove_series(first).unwrap();
    assert_eq!(
        chart.set_series_data(vec![SeriesDataReplacement::scalar(
            first,
            vec![scalar(5_000, 5.0)]
        )]),
        Err(ChartError::UnknownSeries)
    );
}

#[test]
fn batch_replacement_rejects_a_value_kind_mismatch_transactionally() {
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
        chart.set_series_data(vec![SeriesDataReplacement::scalar(
            candles,
            vec![scalar(2_000, 2.0)]
        )]),
        Err(ChartError::SeriesValueKindMismatch)
    );
    assert_eq!(chart.data(), &before);
}

#[test]
fn empty_batch_is_a_noop() {
    let (mut chart, _, _, _) = chart_with_three_series();
    let before = chart.data().clone();
    chart.set_series_data(Vec::new()).unwrap();
    assert_eq!(chart.data(), &before);
}

#[test]
fn batch_replacement_supports_scalar_volume_and_ohlc_series_together() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let volume = chart
        .add_series(SeriesKind::Histogram, SeriesValueKind::Volume)
        .unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();

    chart
        .set_series_data(vec![
            SeriesDataReplacement::scalar(line, vec![scalar(1_000, 10.0)]),
            SeriesDataReplacement::volume(
                volume,
                vec![
                    Observation::value(timestamp(2_000), VolumeValue::new(12_500.0).unwrap())
                        .unwrap(),
                ],
            ),
            SeriesDataReplacement::ohlc(
                candles,
                vec![
                    Observation::value(timestamp(3_000), Ohlc::new(10.0, 14.0, 8.0, 12.0).unwrap())
                        .unwrap(),
                ],
            ),
        ])
        .unwrap();

    assert_eq!(chart.data().shared_time_domain().len(), 3);
    assert_eq!(
        chart.data().volume_data(volume.series_id()).unwrap()[0].value_ref(),
        Some(&VolumeValue::new(12_500.0).unwrap())
    );
    assert_eq!(
        chart.data().ohlc_data(candles.series_id()).unwrap()[0].value_ref(),
        Some(&Ohlc::new(10.0, 14.0, 8.0, 12.0).unwrap())
    );
}
