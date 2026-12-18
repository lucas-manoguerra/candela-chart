use candela_chart::{
    chart::{ChartModel, SeriesKind, SeriesValueKind},
    render::ChartVisibilityInvalidation,
};

#[test]
fn visibility_transitions_have_an_independent_revision_and_renderer_cursor() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();

    let data_revision = chart.data_revision();
    let visibility_revision = chart.visibility_revision();
    assert!(chart.set_series_visible(first, false).unwrap());
    assert!(!chart.set_series_visible(first, false).unwrap());
    assert!(chart.set_series_visible(second, false).unwrap());

    assert_eq!(chart.data_revision(), data_revision);
    assert_eq!(chart.visibility_revision(), visibility_revision + 2);

    let batch = chart.visibility_changes_since(visibility_revision);
    assert!(!batch.history_truncated());
    assert_eq!(batch.current_revision(), visibility_revision + 2);
    assert_eq!(batch.changes().len(), 2);
    assert_eq!(batch.changes()[0].series(), first);
    assert!(!batch.changes()[0].is_visible());
    assert_eq!(batch.changes()[1].series(), second);
    assert!(!batch.changes()[1].is_visible());

    let invalidation = ChartVisibilityInvalidation::from_visibility_changes(&batch);
    assert!(!invalidation.full_rebuild());
    assert!(!invalidation.all_series_geometry());
    assert_eq!(invalidation.affected_series(), &[first, second]);
    assert!(invalidation.price_scale());
    assert!(!invalidation.time_scale());
    assert!(invalidation.grid());
    assert!(invalidation.crosshair());
}

#[test]
fn visibility_invalidation_coalesces_repeated_series_changes_in_first_seen_order() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();
    let cursor = chart.visibility_revision();

    chart.set_series_visible(first, false).unwrap();
    chart.set_series_visible(second, false).unwrap();
    chart.set_series_visible(first, true).unwrap();

    let invalidation = ChartVisibilityInvalidation::from_visibility_changes(
        &chart.visibility_changes_since(cursor),
    );
    assert_eq!(invalidation.affected_series(), &[first, second]);
    assert_eq!(invalidation.from_revision(), cursor);
    assert_eq!(invalidation.to_revision(), cursor + 3);
}

#[test]
fn truncated_visibility_history_requires_conservative_renderer_rebuild() {
    let mut chart = ChartModel::new().unwrap();
    let series = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let cursor = chart.visibility_revision();

    for index in 0..258 {
        chart.set_series_visible(series, index % 2 == 0).unwrap();
    }

    let batch = chart.visibility_changes_since(cursor);
    assert!(batch.history_truncated());
    let invalidation = ChartVisibilityInvalidation::from_visibility_changes(&batch);
    assert!(invalidation.full_rebuild());
    assert!(invalidation.all_series_geometry());
    assert!(invalidation.affected_series().is_empty());
    assert!(invalidation.price_scale());
    assert!(!invalidation.time_scale());
    assert!(invalidation.grid());
    assert!(invalidation.crosshair());
}

#[test]
fn current_visibility_cursor_produces_an_empty_invalidation() {
    let mut chart = ChartModel::new().unwrap();
    let series = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart.set_series_visible(series, false).unwrap();
    let cursor = chart.visibility_revision();

    let invalidation = ChartVisibilityInvalidation::from_visibility_changes(
        &chart.visibility_changes_since(cursor),
    );
    assert!(invalidation.is_empty());
    assert_eq!(invalidation.from_revision(), cursor);
    assert_eq!(invalidation.to_revision(), cursor);
}
