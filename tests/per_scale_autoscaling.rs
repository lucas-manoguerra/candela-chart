use candela_chart::{
    chart::{ChartModel, PriceAxisSide, SeriesKind, SeriesValueKind},
    data::Observation,
    scale::{
        HorizontalViewport, PriceScaleMode, PriceScaleOptions, PriceScalePixelMargins, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::{FiniteValue, Ohlc, VolumeValue},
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

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();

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

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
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

#[test]
fn volume_and_ohlc_series_use_their_typed_price_bounds() {
    let mut chart = ChartModel::new().unwrap();
    let volume = chart
        .add_series(SeriesKind::Histogram, SeriesValueKind::Volume)
        .unwrap();
    let candles = chart
        .add_series(SeriesKind::Candlestick, SeriesValueKind::Ohlc)
        .unwrap();

    chart
        .set_volume_data(
            volume,
            (1..=3)
                .map(|day| {
                    Observation::value(
                        date(day),
                        VolumeValue::new(1_000.0 + f64::from(day) * 100.0).unwrap(),
                    )
                    .unwrap()
                })
                .collect(),
        )
        .unwrap();
    chart
        .set_ohlc_data(
            candles,
            vec![
                Observation::value(date(1), Ohlc::new(20.0, 30.0, 10.0, 25.0).unwrap()).unwrap(),
                Observation::value(date(2), Ohlc::new(25.0, 40.0, 15.0, 35.0).unwrap()).unwrap(),
                Observation::value(date(3), Ohlc::new(35.0, 45.0, 22.0, 30.0).unwrap()).unwrap(),
            ],
        )
        .unwrap();

    let pane = chart.panes().primary_pane();
    let volume_scale = chart
        .add_price_scale(pane, PriceAxisSide::Left, PriceScaleOptions::default())
        .unwrap();
    let candle_scale = chart
        .add_price_scale(pane, PriceAxisSide::Left, PriceScaleOptions::default())
        .unwrap();
    chart.set_series_price_scale(volume, volume_scale).unwrap();
    chart.set_series_price_scale(candles, candle_scale).unwrap();

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[volume, candles], 0.01, 0.0)
        .unwrap();

    let volume_range = chart
        .price_scales()
        .scale(volume_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();
    let candle_range = chart
        .price_scales()
        .scale(candle_scale)
        .unwrap()
        .state()
        .range()
        .unwrap();
    assert!(volume_range.min() >= 1_000.0);
    assert!(volume_range.max() <= 1_400.0);
    assert_eq!(candle_range.min(), 10.0);
    assert_eq!(candle_range.max(), 45.0);
}

#[test]
fn manual_scale_skips_source_resolution_and_preserves_its_range() {
    let mut chart = ChartModel::new().unwrap();
    let manual = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    let populated = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(populated, values([1.0, 2.0, 3.0]))
        .unwrap();

    let manual_scale = chart.price_scales().scale_for_series(manual).unwrap();
    let selected = candela_chart::scale::PriceScaleRange::new(-50.0, 50.0).unwrap();
    chart
        .price_scale_state_mut(manual_scale)
        .unwrap()
        .set_manual_range(selected);

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();

    let updates = chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[manual, populated], 0.01, 0.0)
        .unwrap();

    assert_eq!(
        chart
            .price_scales()
            .scale(manual_scale)
            .unwrap()
            .state()
            .range(),
        Some(selected)
    );
    assert!(!updates.iter().any(|(id, _)| *id == manual_scale));
}

#[test]
fn autoscale_cache_invalidates_only_the_scale_with_changed_visible_data() {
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
            PriceScaleOptions::default(),
        )
        .unwrap();
    chart.set_series_price_scale(second, second_scale).unwrap();

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let initial = chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(initial.len(), 2);

    chart
        .update_scalar(
            second,
            Observation::value(date(3), FiniteValue::new(1_200.0).unwrap()).unwrap(),
        )
        .unwrap();
    let changed_second = chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(changed_second.len(), 1);
    assert_eq!(changed_second[0].0, second_scale);

    assert!(
        chart
            .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
            .unwrap()
            .is_empty()
    );

    chart
        .update_scalar(
            first,
            Observation::value(date(3), FiniteValue::new(13.0).unwrap()).unwrap(),
        )
        .unwrap();
    let changed_first = chart
        .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(changed_first.len(), 1);
    assert_eq!(
        changed_first[0].0,
        chart.price_scales().scale_for_series(first).unwrap()
    );
}

#[test]
fn autoscale_cache_invalidates_on_viewport_and_manual_reset() {
    let mut chart = ChartModel::new().unwrap();
    let series = chart
        .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
        .unwrap();
    chart
        .set_scalar_data(series, values([10.0, 11.0, 12.0]))
        .unwrap();
    let scale = chart.price_scales().scale_for_series(series).unwrap();

    let domain = chart.data().shared_time_domain().clone();
    let first_viewport =
        HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let first_time_scale = TimeScale::new(&domain, &first_viewport).unwrap();
    assert_eq!(
        chart
            .recalculate_price_scale_auto_ranges(&first_time_scale, &[series], 0.01, 0.0)
            .unwrap()
            .len(),
        1
    );

    let second_viewport =
        HorizontalViewport::new(24.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let second_time_scale = TimeScale::new(&domain, &second_viewport).unwrap();
    assert_eq!(
        chart
            .recalculate_price_scale_auto_ranges(&second_time_scale, &[series], 0.01, 0.0)
            .unwrap()
            .len(),
        1
    );

    let selected = candela_chart::scale::PriceScaleRange::new(-20.0, 20.0).unwrap();
    let state = chart.price_scale_state_mut(scale).unwrap();
    state.set_manual_range(selected);
    state.reset_auto_scale();
    assert_eq!(
        chart
            .recalculate_price_scale_auto_ranges(&second_time_scale, &[series], 0.01, 0.0)
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn shared_domain_extension_invalidates_every_scale_even_with_same_visible_interval() {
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
            PriceScaleOptions::default(),
        )
        .unwrap();
    chart.set_series_price_scale(second, second_scale).unwrap();

    let domain = chart.data().shared_time_domain().clone();
    let viewport = HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    assert_eq!(
        chart
            .recalculate_price_scale_auto_ranges(&time_scale, &[first, second], 0.01, 0.0)
            .unwrap()
            .len(),
        2
    );

    chart
        .update_scalar(
            second,
            Observation::value(date(4), FiniteValue::new(1_200.0).unwrap()).unwrap(),
        )
        .unwrap();

    let updated_domain = chart.data().shared_time_domain().clone();
    let same_visible_viewport =
        HorizontalViewport::new(18.0, 6.0, -1.0, updated_domain.last_index().unwrap()).unwrap();
    assert_eq!(
        viewport.visible_range().unwrap(),
        same_visible_viewport.visible_range().unwrap()
    );
    let same_visible_time_scale =
        TimeScale::new(&updated_domain, &same_visible_viewport).unwrap();
    let updates = chart
        .recalculate_price_scale_auto_ranges(&same_visible_time_scale, &[first, second], 0.01, 0.0)
        .unwrap();
    assert_eq!(updates.len(), 2);
}
