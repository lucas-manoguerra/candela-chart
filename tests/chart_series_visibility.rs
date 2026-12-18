use candela_chart::{
    chart::{ChartModel, PriceAxisSide, SeriesKind, SeriesValueKind},
    data::Observation,
    scale::{HorizontalViewport, PriceScaleOptions, TimeScale},
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn scalar_values(values: [f64; 3]) -> Vec<Observation<FiniteValue>> {
    (1..=3)
        .zip(values)
        .map(|(day, value)| {
            Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap()
        })
        .collect()
}

#[test]
fn visibility_is_chart_owned_ordered_and_independent_of_data_revisions() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Area, SeriesValueKind::Scalar)
        .unwrap();

    assert!(chart.is_series_visible(first).unwrap());
    assert!(chart.is_series_visible(second).unwrap());
    assert_eq!(
        chart.visible_series_in_order().collect::<Vec<_>>(),
        vec![first, second]
    );

    let revision = chart.data_revision();
    assert!(chart.set_series_visible(first, false).unwrap());
    assert!(!chart.set_series_visible(first, false).unwrap());
    assert!(!chart.is_series_visible(first).unwrap());
    assert_eq!(chart.data_revision(), revision);
    assert_eq!(
        chart.visible_series_in_order().collect::<Vec<_>>(),
        vec![second]
    );

    assert!(chart.set_series_visible(first, true).unwrap());
    assert_eq!(
        chart.visible_series_in_order().collect::<Vec<_>>(),
        vec![first, second]
    );
}

#[test]
fn model_visibility_overrides_stale_renderer_snapshot_and_invalidates_autoscale() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(first, scalar_values([10.0, 11.0, 12.0]))
        .unwrap();
    chart
        .set_scalar_data(second, scalar_values([900.0, 1_000.0, 1_100.0]))
        .unwrap();

    let second_scale = chart
        .add_price_scale(
            chart.panes().primary_pane(),
            PriceAxisSide::Left,
            PriceScaleOptions::default(),
        )
        .unwrap();
    chart.set_series_price_scale(second, second_scale).unwrap();

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();

    let initial_max = chart
        .price_scales()
        .scale(second_scale)
        .unwrap()
        .state()
        .range()
        .unwrap()
        .max();

    chart.set_series_visible(second, false).unwrap();
    chart
        .update_scalar(
            second,
            Observation::value(date(3), FiniteValue::new(1_400.0).unwrap()).unwrap(),
        )
        .unwrap();

    // The renderer snapshot still contains the series, but chart-owned
    // visibility is authoritative and excludes it from autoscaling.
    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(
        chart.visible_series_in_order().collect::<Vec<_>>(),
        vec![first]
    );

    chart.set_series_visible(second, true).unwrap();
    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    let updated_max = chart
        .price_scales()
        .scale(second_scale)
        .unwrap()
        .state()
        .range()
        .unwrap()
        .max();
    assert!(updated_max > initial_max);
}
