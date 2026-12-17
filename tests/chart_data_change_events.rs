use candela_chart::{
    chart::{
        ChartDataChangeKind, ChartError, ChartModel, SeriesHistoricalUpdate, SeriesKind,
        SeriesUpdate, SeriesValueKind,
    },
    data::{LogicalIndex, Observation, UpdateOutcome},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn time(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn point(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(time(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

fn chart_with_line() -> (ChartModel, candela_chart::chart::SeriesHandle) {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    (chart, line)
}

#[test]
fn full_replacement_emits_revision_and_full_logical_scope() {
    let (mut chart, line) = chart_with_line();
    assert_eq!(chart.data_revision(), 0);
    assert!(chart.data_changes_since(0).changes().is_empty());

    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(2_000, 2.0)])
        .unwrap();

    let batch = chart.data_changes_since(0);
    assert_eq!(batch.current_revision(), 1);
    assert!(!batch.history_truncated());
    assert_eq!(batch.changes().len(), 1);
    let event = &batch.changes()[0];
    assert_eq!(event.revision(), 1);
    assert_eq!(event.kind(), ChartDataChangeKind::FullReplacement);
    assert_eq!(event.series(), &[line]);
    let range = event.logical_range().unwrap();
    assert_eq!(range.from(), LogicalIndex::new(0));
    assert_eq!(range.to(), LogicalIndex::new(1));
}

#[test]
fn incremental_update_emits_only_the_changed_logical_coordinate() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(2_000, 2.0)])
        .unwrap();
    let cursor = chart.data_revision();

    assert_eq!(
        chart.update_scalar(line, point(3_000, 3.0)),
        Ok(UpdateOutcome::Appended)
    );

    let batch = chart.data_changes_since(cursor);
    assert_eq!(batch.changes().len(), 1);
    let event = &batch.changes()[0];
    assert_eq!(event.kind(), ChartDataChangeKind::IncrementalUpdate);
    let range = event.logical_range().unwrap();
    assert_eq!(range.from(), LogicalIndex::new(2));
    assert_eq!(range.to(), LogicalIndex::new(2));
}

#[test]
fn historical_insertion_invalidates_the_shifted_logical_tail() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(3_000, 3.0)])
        .unwrap();
    let cursor = chart.data_revision();

    assert_eq!(
        chart.update_scalar_historical(line, point(2_000, 2.0)),
        Ok(UpdateOutcome::InsertedHistorical)
    );

    let batch = chart.data_changes_since(cursor);
    let event = &batch.changes()[0];
    assert_eq!(event.kind(), ChartDataChangeKind::HistoricalCorrection);
    let range = event.logical_range().unwrap();
    assert_eq!(range.from(), LogicalIndex::new(1));
    assert_eq!(range.to(), LogicalIndex::new(2));
}

#[test]
fn batch_updates_publish_one_event_with_all_changed_series() {
    let (mut chart, line) = chart_with_line();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![point(1_000, 10.0)])
        .unwrap();
    let cursor = chart.data_revision();

    let outcomes = chart
        .update_series(vec![
            SeriesUpdate::scalar(line, point(2_000, 2.0)),
            SeriesUpdate::scalar(area, point(2_000, 20.0)),
        ])
        .unwrap();

    assert_eq!(outcomes.len(), 2);
    let batch = chart.data_changes_since(cursor);
    assert_eq!(batch.changes().len(), 1);
    let event = &batch.changes()[0];
    assert_eq!(event.kind(), ChartDataChangeKind::IncrementalUpdate);
    assert_eq!(event.series(), &[line, area]);
    assert_eq!(event.logical_range().unwrap().from(), LogicalIndex::new(1));
    assert_eq!(event.logical_range().unwrap().to(), LogicalIndex::new(1));
}

#[test]
fn failed_mutations_do_not_advance_the_revision_or_emit_events() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(3_000, 3.0)])
        .unwrap();
    let cursor = chart.data_revision();

    assert_eq!(
        chart.update_scalar(line, point(2_000, 2.0)),
        Err(ChartError::Data(candela_chart::data::DataError::OutOfOrder))
    );
    assert_eq!(chart.data_revision(), cursor);
    assert!(chart.data_changes_since(cursor).changes().is_empty());
}

#[test]
fn bounded_journal_reports_lost_history_to_slow_consumers() {
    let (mut chart, line) = chart_with_line();
    for value in 0..260 {
        chart
            .set_scalar_data(line, vec![point(1_000, f64::from(value))])
            .unwrap();
    }

    let batch = chart.data_changes_since(0);
    assert_eq!(batch.current_revision(), 260);
    assert!(batch.history_truncated());
    assert_eq!(batch.changes().len(), 256);
    assert_eq!(batch.changes().first().unwrap().revision(), 5);
    assert_eq!(batch.changes().last().unwrap().revision(), 260);
}

#[test]
fn historical_batch_is_published_as_one_change_notification() {
    let (mut chart, line) = chart_with_line();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(3_000, 3.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![point(1_000, 10.0), point(4_000, 40.0)])
        .unwrap();
    let cursor = chart.data_revision();

    chart
        .update_series_historical(vec![
            SeriesHistoricalUpdate::scalar(line, point(2_000, 2.0)),
            SeriesHistoricalUpdate::scalar(area, point(2_500, 25.0)),
        ])
        .unwrap();

    let batch = chart.data_changes_since(cursor);
    assert_eq!(batch.changes().len(), 1);
    let event = &batch.changes()[0];
    assert_eq!(event.kind(), ChartDataChangeKind::HistoricalCorrection);
    assert_eq!(event.series(), &[line, area]);
    assert_eq!(event.logical_range().unwrap().from(), LogicalIndex::new(1));
    assert_eq!(event.logical_range().unwrap().to(), LogicalIndex::new(4));
}

#[test]
fn truncation_emits_a_distinct_change_kind() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(2_000, 2.0)])
        .unwrap();
    let cursor = chart.data_revision();

    chart.pop_scalar(line, 1).unwrap();

    let batch = chart.data_changes_since(cursor);
    assert_eq!(batch.changes().len(), 1);
    assert_eq!(batch.changes()[0].kind(), ChartDataChangeKind::Truncation);
    assert_eq!(batch.changes()[0].series(), &[line]);
}

#[test]
fn series_removal_emits_a_lifecycle_change_after_reconciling_the_domain() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0)])
        .unwrap();
    let cursor = chart.data_revision();

    chart.remove_series(line).unwrap();

    let batch = chart.data_changes_since(cursor);
    assert_eq!(batch.changes().len(), 1);
    let event = &batch.changes()[0];
    assert_eq!(event.kind(), ChartDataChangeKind::SeriesRemoval);
    assert_eq!(event.series(), &[line]);
    assert!(event.logical_range().is_none());
}

#[test]
fn empty_batches_and_zero_count_pop_do_not_advance_the_revision() {
    let (mut chart, line) = chart_with_line();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0)])
        .unwrap();
    let cursor = chart.data_revision();

    assert!(chart.update_series(Vec::new()).unwrap().is_empty());
    assert!(
        chart
            .update_series_historical(Vec::new())
            .unwrap()
            .is_empty()
    );
    assert!(chart.pop_scalar(line, 0).unwrap().is_empty());

    assert_eq!(chart.data_revision(), cursor);
    assert!(chart.data_changes_since(cursor).changes().is_empty());
}
