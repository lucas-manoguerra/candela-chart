use candela_chart::{
    chart::{ChartModel, SeriesKind, SeriesValueKind},
    data::{LogicalIndex, Observation},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn timestamp(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn scalar(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(timestamp(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

fn chart_with_overlapping_series() -> (
    ChartModel,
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

    chart
        .set_scalar_data(first, vec![scalar(1_000, 1.0), scalar(2_000, 2.0)])
        .unwrap();
    chart
        .set_scalar_data(second, vec![scalar(2_000, 20.0), scalar(3_000, 30.0)])
        .unwrap();

    (chart, first, second)
}

#[test]
fn popping_coordinates_covered_by_another_series_preserves_shared_domain_and_other_indexes() {
    let (mut chart, first, second) = chart_with_overlapping_series();
    let original_domain = chart.data().shared_time_domain().clone();
    let original_other_index = chart.data().index_map(second.series_id()).unwrap().clone();

    let removed = chart.pop_scalar(first, 1).unwrap();

    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0].time(), timestamp(2_000));
    assert_eq!(chart.data().shared_time_domain(), &original_domain);
    assert_eq!(
        chart.data().index_map(second.series_id()),
        Some(&original_other_index)
    );
    let first_index = chart.data().index_map(first.series_id()).unwrap();
    assert_eq!(first_index.observation_count(), 1);
    assert_eq!(first_index.shared_domain_len(), 3);
    assert_eq!(
        first_index.logical_index_for_observation(0),
        Some(LogicalIndex::new(0))
    );
}

#[test]
fn popping_an_unshared_coordinate_rebuilds_the_shared_domain() {
    let (mut chart, first, second) = chart_with_overlapping_series();

    chart.pop_scalar(first, 1).unwrap();

    assert_eq!(chart.data().shared_time_domain().len(), 3);
    chart.pop_scalar(second, 1).unwrap();

    assert_eq!(chart.data().shared_time_domain().len(), 2);
    assert_eq!(
        chart.data().shared_time_domain().index_of(timestamp(3_000)),
        None
    );
}


#[test]
fn historical_insert_on_existing_shared_coordinate_preserves_unrelated_indexes() {
    let (mut chart, first, second) = chart_with_overlapping_series();
    let original_domain = chart.data().shared_time_domain().clone();
    let original_other_index = chart.data().index_map(second.series_id()).unwrap().clone();

    let outcome = chart
        .update_scalar_historical(first, scalar(3_000, 3.0))
        .unwrap();

    assert_eq!(
        outcome,
        candela_chart::data::UpdateOutcome::InsertedHistorical
    );
    assert_eq!(chart.data().shared_time_domain(), &original_domain);
    assert_eq!(
        chart.data().index_map(second.series_id()),
        Some(&original_other_index)
    );
    let first_index = chart.data().index_map(first.series_id()).unwrap();
    assert_eq!(first_index.observation_count(), 3);
    assert_eq!(
        first_index.logical_index_for_observation(2),
        original_domain.index_of(timestamp(3_000))
    );
}
