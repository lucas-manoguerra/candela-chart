use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    scale::{
        HorizontalViewport, PriceCoordinate, PriceScale, PriceScaleAutoRangeStatus,
        PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScaleRange, PriceScaleState,
        SeriesPriceScaleSource, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn domain() -> SharedTimeDomain {
    SharedTimeDomain::from_time_points([date(1), date(2), date(3)]).unwrap()
}

fn viewport(domain: &SharedTimeDomain) -> HorizontalViewport {
    HorizontalViewport::new(18.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap()
}

fn source<'a>(
    series: &'a SeriesBuffer<FiniteValue>,
    map: &'a SeriesIndexMap,
) -> SeriesPriceScaleSource<'a, FiniteValue> {
    SeriesPriceScaleSource::new(series, map, Default::default())
}

fn series() -> SeriesBuffer<FiniteValue> {
    let mut series = SeriesBuffer::new();
    for (day, value) in (1..=3).zip([10.0, 12.0, 11.0]) {
        series
            .update(Observation::value(date(day), FiniteValue::new(value).unwrap()).unwrap())
            .unwrap();
    }
    series
}

fn scale(range: PriceScaleRange) -> PriceScale {
    PriceScale::new(
        100.0,
        range,
        PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(PriceScaleMargins::default()),
    )
    .unwrap()
}

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

fn range(min: f64, max: f64) -> PriceScaleRange {
    PriceScaleRange::new(min, max).unwrap()
}

#[test]
fn default_trait_enables_auto_scale() {
    assert!(PriceScaleState::default().is_auto_scale_enabled());
}

#[test]
fn starts_in_auto_mode_and_recalculates_visible_sources() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = series();
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let source = source(&series, &map);
    let mut state = PriceScaleState::new();

    assert!(state.is_auto_scale_enabled());
    assert_eq!(state.range(), None);
    let update = state
        .recalculate_auto_range(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap()
        .unwrap();

    assert_eq!(update.status(), PriceScaleAutoRangeStatus::Recalculated);
    assert_eq!(state.range(), Some(update.result().range()));
}

#[test]
fn manual_range_disables_auto_updates_and_reset_restores_last_auto_range() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = series();
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let source = source(&series, &map);
    let mut state = PriceScaleState::new();
    let automatic = state
        .recalculate_auto_range(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap()
        .unwrap()
        .result()
        .range();

    state.set_manual_range(range(20.0, 40.0));
    assert!(!state.is_auto_scale_enabled());
    assert_eq!(state.range(), Some(range(20.0, 40.0)));
    assert!(
        state
            .recalculate_auto_range(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
            .unwrap()
            .is_none()
    );

    state.reset_auto_scale();
    assert!(state.is_auto_scale_enabled());
    assert_eq!(state.range(), Some(automatic));
}

#[test]
fn scroll_gesture_transitions_to_manual_and_updates_the_active_range() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));

    assert!(state.start_scroll(&scale, coordinate(50.0)));
    assert!(!state.is_auto_scale_enabled());
    assert!(state.is_interacting());
    let moved = state.scroll_to(&scale, coordinate(60.0)).unwrap().unwrap();
    assert!(moved.min() > 0.0);
    assert_eq!(state.range(), Some(moved));
    assert!(state.end_scroll());
    assert!(!state.is_interacting());
}

#[test]
fn scale_gesture_transitions_to_manual_and_updates_the_active_range() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));

    assert!(state.start_scale(&scale, coordinate(50.0)));
    let moved = state.scale_to(&scale, coordinate(40.0)).unwrap().unwrap();
    assert!(moved.span() < 100.0);
    assert_eq!(state.range(), Some(moved));
    assert!(state.end_scale());
}

#[test]
fn scroll_updates_reject_stale_geometry_after_applying_a_range() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let initial = scale(range(0.0, 100.0));
    assert!(state.start_scroll(&initial, coordinate(50.0)));
    let moved = state
        .scroll_to(&initial, coordinate(60.0))
        .unwrap()
        .unwrap();

    assert_eq!(state.scroll_to(&initial, coordinate(70.0)).unwrap(), None);
    assert_eq!(state.range(), Some(moved));
    let refreshed = scale(moved);
    assert!(
        state
            .scroll_to(&refreshed, coordinate(70.0))
            .unwrap()
            .is_some()
    );
}

#[test]
fn scale_updates_reject_stale_geometry_after_applying_a_range() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let initial = scale(range(0.0, 100.0));
    assert!(state.start_scale(&initial, coordinate(50.0)));
    let moved = state.scale_to(&initial, coordinate(40.0)).unwrap().unwrap();

    assert_eq!(state.scale_to(&initial, coordinate(30.0)).unwrap(), None);
    assert_eq!(state.range(), Some(moved));
    let refreshed = scale(moved);
    assert!(
        state
            .scale_to(&refreshed, coordinate(30.0))
            .unwrap()
            .is_some()
    );
}
#[test]
fn rejects_gestures_when_the_rendered_scale_is_stale() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let stale = scale(range(10.0, 110.0));

    assert!(!state.start_scroll(&stale, coordinate(50.0)));
    assert!(!state.start_scale(&stale, coordinate(50.0)));
    assert!(!state.is_interacting());
}

#[test]
fn reset_cancels_active_gesture_and_restores_auto_mode() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));
    assert!(state.start_scroll(&scale, coordinate(50.0)));

    state.reset_auto_scale();

    assert!(state.is_auto_scale_enabled());
    assert!(!state.is_interacting());
    assert_eq!(state.range(), None);
}

#[test]
fn cancel_preserves_manual_range_and_releases_gesture() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));
    assert!(state.start_scroll(&scale, coordinate(50.0)));

    assert!(state.cancel_interaction());
    assert!(!state.is_interacting());
    assert_eq!(state.range(), Some(range(0.0, 100.0)));
    assert!(!state.cancel_interaction());
}

#[test]
fn wheel_zoom_switches_auto_scale_to_manual_and_updates_the_range() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));

    let zoomed = state
        .zoom_by_wheel(&scale, coordinate(49.5), -100.0)
        .unwrap()
        .unwrap();

    assert!(!state.is_auto_scale_enabled());
    assert_eq!(state.range(), Some(zoomed));
    assert!(zoomed.span() < 100.0);
}

#[test]
fn wheel_zoom_rejects_stale_scale_geometry_without_changing_state() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let stale = scale(range(10.0, 110.0));

    assert_eq!(
        state
            .zoom_by_wheel(&stale, coordinate(49.5), -100.0)
            .unwrap(),
        None
    );
    assert_eq!(state.range(), Some(range(0.0, 100.0)));
}

#[test]
fn wheel_zoom_is_ignored_while_a_pointer_gesture_is_active() {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    let scale = scale(range(0.0, 100.0));
    assert!(state.start_scroll(&scale, coordinate(49.5)));

    assert_eq!(
        state
            .zoom_by_wheel(&scale, coordinate(49.5), -100.0)
            .unwrap(),
        None
    );
    assert!(state.is_interacting());
    assert_eq!(state.range(), Some(range(0.0, 100.0)));
}

#[test]
fn wheel_zoom_transitions_a_calculated_auto_range_to_manual_mode() {
    let domain = domain();
    let viewport = viewport(&domain);
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();
    let series = series();
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let source = source(&series, &map);
    let mut state = PriceScaleState::new();
    let automatic = state
        .recalculate_auto_range(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap()
        .unwrap()
        .result()
        .range();
    let scale = scale(automatic);

    let zoomed = state
        .zoom_by_wheel(&scale, coordinate(49.5), -100.0)
        .unwrap()
        .unwrap();

    assert!(!state.is_auto_scale_enabled());
    assert_eq!(state.range(), Some(zoomed));
    assert!(zoomed.span() < automatic.span());
}

#[test]
fn wheel_zoom_without_an_available_range_keeps_auto_scale_enabled() {
    let mut state = PriceScaleState::new();
    let scale = scale(range(0.0, 100.0));

    assert_eq!(
        state
            .zoom_by_wheel(&scale, coordinate(49.5), -100.0)
            .unwrap(),
        None
    );
    assert!(state.is_auto_scale_enabled());
}
