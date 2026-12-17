use candela_chart::{
    chart::{ChartModel, SeriesHistoricalUpdate, SeriesKind, SeriesValueKind},
    data::{LogicalIndex, Observation},
    scale::{HorizontalDataDomainChange, HorizontalViewport},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn point(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    let time = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap());
    Observation::value(time, FiniteValue::new(value).unwrap()).unwrap()
}

fn populated_chart() -> (ChartModel, candela_chart::chart::SeriesHandle) {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let values = (0..100)
        .map(|index| point(index * 1_000, index as f64))
        .collect();
    chart.set_scalar_data(line, values).unwrap();
    (chart, line)
}

fn viewport() -> HorizontalViewport {
    HorizontalViewport::new(600.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap()
}

#[test]
fn historical_chart_change_maps_to_viewport_anchor_transition() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart
        .update_scalar_historical(line, point(80_500, 80.5))
        .unwrap();
    let batch = chart.data_changes_since(cursor);
    let change = &batch.changes()[0];

    let transition = HorizontalDataDomainChange::from_chart_data_change(change).unwrap();
    assert_eq!(
        transition,
        HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(81),
            new_base_index: LogicalIndex::new(100),
        }
    );

    let mut viewport = viewport();
    viewport.pan_by(-50.0).unwrap();
    let before = viewport.visible_range().unwrap();
    viewport.update_data_domain(transition).unwrap();
    assert_eq!(viewport.visible_range().unwrap(), before);
}

#[test]
fn latest_append_maps_to_right_extension_and_latest_replacement_is_noop() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart.update_scalar(line, point(100_000, 100.0)).unwrap();
    let append = chart.data_changes_since(cursor);
    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(&append.changes()[0]),
        Some(HorizontalDataDomainChange::PointsAddedToRight {
            new_base_index: LogicalIndex::new(100),
            replaced_whitespace: false,
        })
    );

    let cursor = chart.data_revision();
    chart.update_scalar(line, point(100_000, 101.0)).unwrap();
    let replacement = chart.data_changes_since(cursor);
    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(&replacement.changes()[0]),
        None
    );
}

#[test]
fn tail_truncation_maps_to_removal_transition_and_preserves_scrolled_view() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart.pop_scalar(line, 5).unwrap();
    let batch = chart.data_changes_since(cursor);
    let transition =
        HorizontalDataDomainChange::from_chart_data_change(&batch.changes()[0]).unwrap();
    assert_eq!(
        transition,
        HorizontalDataDomainChange::PointsRemovedFromRight {
            new_base_index: LogicalIndex::new(94),
        }
    );

    let mut viewport = viewport();
    viewport.pan_by(-50.0).unwrap();
    let before = viewport.visible_range().unwrap();
    viewport.update_data_domain(transition).unwrap();
    assert_eq!(viewport.visible_range().unwrap(), before);
}

#[test]
fn full_replacement_maps_to_viewport_reset() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart
        .set_scalar_data(line, vec![point(5_000, 5.0), point(6_000, 6.0)])
        .unwrap();
    let batch = chart.data_changes_since(cursor);
    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(&batch.changes()[0]),
        Some(HorizontalDataDomainChange::Reset {
            new_base_index: LogicalIndex::new(1),
        })
    );
}

#[test]
fn tail_removal_overlapping_the_visible_range_follows_the_shortened_right_edge() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart.pop_scalar(line, 5).unwrap();
    let batch = chart.data_changes_since(cursor);
    let transition =
        HorizontalDataDomainChange::from_chart_data_change(&batch.changes()[0]).unwrap();

    let mut viewport = viewport();
    let before = viewport.visible_range().unwrap();
    viewport.update_data_domain(transition).unwrap();
    assert_eq!(viewport.right_offset(), 2.0);
    assert_eq!(
        viewport.visible_range().unwrap().from().get(),
        before.from().get() - 5.0
    );
    assert_eq!(
        viewport.visible_range().unwrap().to().get(),
        before.to().get() - 5.0
    );
}

#[test]
fn series_removal_that_contracts_the_domain_maps_to_reset() {
    let mut chart = ChartModel::new().unwrap();
    let retained = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let removed = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(retained, vec![point(1_000, 1.0), point(2_000, 2.0)])
        .unwrap();
    chart
        .set_scalar_data(
            removed,
            vec![point(1_000, 10.0), point(2_000, 20.0), point(3_000, 30.0)],
        )
        .unwrap();
    let cursor = chart.data_revision();
    chart.remove_series(removed).unwrap();
    let batch = chart.data_changes_since(cursor);

    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(&batch.changes()[0]),
        Some(HorizontalDataDomainChange::Reset {
            new_base_index: LogicalIndex::new(1)
        })
    );
}

#[test]
fn empty_shared_domain_does_not_emit_a_viewport_base_transition() {
    let (mut chart, line) = populated_chart();
    let cursor = chart.data_revision();
    chart.remove_series(line).unwrap();
    let batch = chart.data_changes_since(cursor);
    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(&batch.changes()[0]),
        None
    );
}

#[test]
fn mixed_historical_batch_uses_earliest_inserted_index_not_earliest_changed_value() {
    let mut chart = ChartModel::new().unwrap();
    let line = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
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
            SeriesHistoricalUpdate::scalar(line, point(1_000, 2.0)),
            SeriesHistoricalUpdate::scalar(area, point(2_500, 25.0)),
        ])
        .unwrap();

    let batch = chart.data_changes_since(cursor);
    let change = &batch.changes()[0];
    assert_eq!(change.logical_range().unwrap().from(), LogicalIndex::new(0));
    assert_eq!(change.domain_change_index(), Some(LogicalIndex::new(1)));
    assert_eq!(
        HorizontalDataDomainChange::from_chart_data_change(change),
        Some(HorizontalDataDomainChange::HistoricalInsertion {
            insertion_index: LogicalIndex::new(1),
            new_base_index: LogicalIndex::new(3),
        })
    );
}
