use candela_chart::{
    chart::{ChartDataChangeKind, ChartDataDomainChange, ChartModel, SeriesKind, SeriesValueKind},
    data::{Observation, UpdateOutcome},
    render::ChartRenderInvalidation,
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn point(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    let time = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap());
    Observation::value(time, FiniteValue::new(value).unwrap()).unwrap()
}

fn chart() -> (ChartModel, candela_chart::chart::SeriesHandle) {
    let mut chart = ChartModel::new().unwrap();
    let series = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    (chart, series)
}

#[test]
fn append_and_latest_replacement_have_distinct_domain_metadata() {
    let (mut chart, series) = chart();
    chart
        .set_scalar_data(series, vec![point(1_000, 1.0), point(2_000, 2.0)])
        .unwrap();
    let cursor = chart.data_revision();
    assert_eq!(
        chart.update_scalar(series, point(3_000, 3.0)),
        Ok(UpdateOutcome::Appended)
    );
    let append_batch = chart.data_changes_since(cursor);
    let append = &append_batch.changes()[0];
    assert_eq!(append.domain_change(), ChartDataDomainChange::ExtendedRight);
    assert_eq!(append.previous_domain_len(), 2);
    assert_eq!(append.current_domain_len(), 3);

    let cursor = chart.data_revision();
    assert_eq!(
        chart.update_scalar(series, point(3_000, 4.0)),
        Ok(UpdateOutcome::ReplacedLatest)
    );
    let replace_batch = chart.data_changes_since(cursor);
    let replace = &replace_batch.changes()[0];
    assert_eq!(replace.domain_change(), ChartDataDomainChange::Unchanged);
    assert_eq!(replace.previous_domain_len(), 3);
    assert_eq!(replace.current_domain_len(), 3);
}

#[test]
fn historical_insert_and_tail_truncation_report_domain_reindexing() {
    let (mut chart, series) = chart();
    chart
        .set_scalar_data(series, vec![point(1_000, 1.0), point(3_000, 3.0)])
        .unwrap();
    let cursor = chart.data_revision();
    assert_eq!(
        chart.update_scalar_historical(series, point(2_000, 2.0)),
        Ok(UpdateOutcome::InsertedHistorical)
    );
    let insertion_batch = chart.data_changes_since(cursor);
    let insertion = &insertion_batch.changes()[0];
    assert_eq!(
        insertion.domain_change(),
        ChartDataDomainChange::HistoricalInsertion
    );
    assert_eq!(insertion.previous_domain_len(), 2);
    assert_eq!(insertion.current_domain_len(), 3);

    let cursor = chart.data_revision();
    chart.pop_scalar(series, 1).unwrap();
    let truncation_batch = chart.data_changes_since(cursor);
    let truncation = &truncation_batch.changes()[0];
    assert_eq!(
        truncation.domain_change(),
        ChartDataDomainChange::Contracted
    );
    assert_eq!(truncation.previous_domain_len(), 3);
    assert_eq!(truncation.current_domain_len(), 2);
    assert_eq!(truncation.kind(), ChartDataChangeKind::Truncation);
}

#[test]
fn append_invalidation_is_incremental_and_targets_only_changed_series() {
    let (mut chart, series) = chart();
    chart
        .set_scalar_data(series, vec![point(1_000, 1.0)])
        .unwrap();
    let cursor = chart.data_revision();
    chart.update_scalar(series, point(2_000, 2.0)).unwrap();
    let batch = chart.data_changes_since(cursor);
    let invalidation = ChartRenderInvalidation::from_data_changes(&batch);

    assert!(!invalidation.full_rebuild());
    assert!(!invalidation.all_series_geometry());
    assert_eq!(invalidation.affected_series(), &[series]);
    assert!(invalidation.price_scale());
    assert!(invalidation.time_scale());
    assert!(invalidation.grid());
    assert!(invalidation.crosshair());
}

#[test]
fn latest_replacement_does_not_invalidate_the_time_scale() {
    let (mut chart, series) = chart();
    chart
        .set_scalar_data(series, vec![point(1_000, 1.0)])
        .unwrap();
    let cursor = chart.data_revision();
    chart.update_scalar(series, point(1_000, 2.0)).unwrap();
    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(cursor));

    assert!(!invalidation.full_rebuild());
    assert!(!invalidation.all_series_geometry());
    assert!(!invalidation.time_scale());
    assert!(invalidation.price_scale());
    assert_eq!(invalidation.logical_range().unwrap().from().get(), 0);
}

#[test]
fn historical_insertion_invalidates_all_series_geometry_from_its_range() {
    let (mut chart, line) = chart();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(line, vec![point(1_000, 1.0), point(3_000, 3.0)])
        .unwrap();
    chart
        .set_scalar_data(area, vec![point(1_000, 10.0), point(3_000, 30.0)])
        .unwrap();
    let cursor = chart.data_revision();
    chart
        .update_scalar_historical(line, point(2_000, 2.0))
        .unwrap();
    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(cursor));

    assert!(!invalidation.full_rebuild());
    assert!(invalidation.all_series_geometry());
    assert!(invalidation.time_scale());
    assert_eq!(invalidation.affected_series(), &[line]);
    assert_eq!(invalidation.logical_range().unwrap().from().get(), 1);
    assert_eq!(invalidation.logical_range().unwrap().to().get(), 2);
}

#[test]
fn truncated_change_history_requires_a_full_renderer_rebuild() {
    let (mut chart, series) = chart();
    for value in 0..257 {
        chart
            .set_scalar_data(series, vec![point(1_000, f64::from(value))])
            .unwrap();
    }
    let invalidation = ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(0));

    assert!(invalidation.full_rebuild());
    assert!(invalidation.all_series_geometry());
    assert!(invalidation.price_scale());
    assert!(invalidation.time_scale());
    assert!(invalidation.grid());
    assert!(invalidation.crosshair());
    assert!(invalidation.affected_series().is_empty());
}

#[test]
fn multiple_revisions_coalesce_ranges_and_series_without_losing_order() {
    let (mut chart, line) = chart();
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
    chart.update_scalar(line, point(2_000, 2.0)).unwrap();
    chart.update_scalar(area, point(3_000, 30.0)).unwrap();

    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(cursor));
    assert_eq!(invalidation.from_revision(), cursor);
    assert_eq!(invalidation.to_revision(), cursor + 2);
    assert_eq!(invalidation.affected_series(), &[line, area]);
    assert_eq!(invalidation.logical_range().unwrap().from().get(), 1);
    assert_eq!(invalidation.logical_range().unwrap().to().get(), 2);
}

#[test]
fn empty_cursor_result_produces_an_empty_plan_at_the_current_revision() {
    let (chart, _) = chart();
    let revision = chart.data_revision();
    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(revision));
    assert!(invalidation.is_empty());
    assert_eq!(invalidation.from_revision(), revision);
    assert_eq!(invalidation.to_revision(), revision);
}

#[test]
fn truncating_a_series_without_changing_the_shared_domain_is_series_local() {
    let (mut chart, line) = chart();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    let values = vec![point(1_000, 1.0), point(2_000, 2.0)];
    chart.set_scalar_data(line, values.clone()).unwrap();
    chart.set_scalar_data(area, values).unwrap();
    let cursor = chart.data_revision();
    chart.pop_scalar(line, 1).unwrap();

    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(cursor));
    assert!(!invalidation.all_series_geometry());
    assert!(!invalidation.time_scale());
    assert_eq!(invalidation.affected_series(), &[line]);
}

#[test]
fn removing_a_series_without_domain_contraction_keeps_other_geometry_reusable() {
    let (mut chart, line) = chart();
    let area = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    let values = vec![point(1_000, 1.0), point(2_000, 2.0)];
    chart.set_scalar_data(line, values.clone()).unwrap();
    chart.set_scalar_data(area, values).unwrap();
    let cursor = chart.data_revision();
    chart.remove_series(line).unwrap();

    let invalidation =
        ChartRenderInvalidation::from_data_changes(&chart.data_changes_since(cursor));
    assert!(!invalidation.all_series_geometry());
    assert!(!invalidation.time_scale());
    assert_eq!(invalidation.affected_series(), &[line]);
}
