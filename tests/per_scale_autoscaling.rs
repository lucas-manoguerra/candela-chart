use candela_chart::{
    chart::{ChartModel, PriceAxisSide, SeriesKind, SeriesValueKind},
    data::Observation,
    scale::{
        HorizontalViewport, PriceScaleMode, PriceScaleOptions,
        PriceScalePixelMargins, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn values(values: [f64; 3]) -> Vec<Observation<FiniteValue>> {
    (1..=3)
        .zip(values)
        .map(|(day, value)| {
            Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap()
        })
        .collect()
}

#[test]
fn autoscaling_uses_only_visible_series_assigned_to_each_scale() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(first, values([10.0, 11.0, 12.0]))
        .unwrap();
    chart
        .set_scalar_data(second, values([900.0, 1_000.0, 1_100.0]))
        .unwrap();

    let pane = chart.panes().primary_pane();
    let second_scale = chart
        .add_price_scale(
            pane,
            PriceAxisSide::Left,
            PriceScaleOptions::new(PriceScaleMode::Normal)
                .with_source_margins(PriceScalePixelMargins::default()),
        )
        .unwrap();
    chart.set_series_price_scale(second, second_scale).unwrap();

    let domain = chart.data().shared_time_domain();
    let viewport =
        HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(domain, &viewport).unwrap();

    let updates = chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(updates.len(), 2);

    let first_scale = chart.price_scales().scale_for_series(first).unwrap();
    let first_range = chart
        .price_scales()
        .scale(first_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();
    let second_range = chart
        .price_scales()
        .scale(second_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();

    assert!(first_range.max() < second_range.min());
}

#[test]
fn hidden_series_does_not_contribute_and_empty_scale_keeps_its_own_range() {
    let mut chart = ChartModel::new().unwrap();
    let first = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let second = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(first, values([10.0, 11.0, 12.0]))
        .unwrap();
    chart
        .set_scalar_data(second, values([900.0, 1_000.0, 1_100.0]))
        .unwrap();
    let second_scale = chart
        .add_price_scale(
            chart.panes().primary_pane(),
            PriceAxisSide::Left,
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
    chart.set_series_price_scale(second, second_scale).unwrap();

    let domain = chart.data().shared_time_domain();
    let viewport =
        HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(domain, &viewport).unwrap();
    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();

    let first_scale = chart.price_scales().scale_for_series(first).unwrap();
    let before = chart
        .price_scales()
        .scale(first_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();

    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[second], 0.01, 0.0)
        .unwrap();
    let after = chart
        .price_scales()
        .scale(first_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();
    assert_eq!(before, after);
}
