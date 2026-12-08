use candela_chart::{
    data::LogicalIndex,
    scale::{
        HorizontalViewport, LogicalCoordinate, RightOffsetMode, ScreenCoordinate, ViewportError,
    },
};

fn logical_under_cursor(state: HorizontalViewport, point: ScreenCoordinate) -> LogicalCoordinate {
    state.transform().screen_to_logical(point).unwrap()
}

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-10, "{left} != {right}");
}

fn viewport() -> HorizontalViewport {
    HorizontalViewport::new(600.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap()
}

#[test]
fn zoom_preserves_the_cursor_logical_coordinate_by_default() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    let before = logical_under_cursor(state, point);

    state.zoom(point, 10.0).unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    close(logical_under_cursor(state, point).get(), before.get());
    assert!(!state.right_bar_stays_on_scroll());
}

#[test]
fn right_bar_stays_on_scroll_preserves_bar_offset_during_zoom() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    state.set_right_bar_stays_on_scroll(true);

    state.zoom(point, 10.0).unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    assert_eq!(state.right_offset(), 2.0);
    assert!(state.right_bar_stays_on_scroll());
}

#[test]
fn right_bar_stays_on_scroll_preserves_pixel_offset_during_zoom() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    state.set_right_offset_pixels(30.0).unwrap();
    state.set_right_bar_stays_on_scroll(true);

    state.zoom(point, 10.0).unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    close(state.right_offset() * state.bar_spacing(), 30.0);
    assert_eq!(state.right_offset_mode(), RightOffsetMode::Pixels(30.0));
}

#[test]
fn negative_zoom_scale_zooms_out_and_keeps_cursor_anchor() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    let before = logical_under_cursor(state, point);

    state.zoom(point, -5.0).unwrap();

    assert_eq!(state.bar_spacing(), 3.0);
    close(logical_under_cursor(state, point).get(), before.get());
}

#[test]
fn large_negative_zoom_scale_is_clamped_to_minimum_spacing() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    let before = logical_under_cursor(state, point);

    state.zoom(point, -100.0).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    close(logical_under_cursor(state, point).get(), before.get());
}

#[test]
fn non_finite_zoom_scale_is_rejected_transactionally() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.zoom(ScreenCoordinate::new(300.0).unwrap(), f64::NAN),
        Err(ViewportError::NonFiniteZoomScale)
    );
    assert_eq!(state, original);
}

#[test]
fn right_bar_stays_on_scroll_policy_survives_fit_content_and_range_changes() {
    let mut state = viewport();
    state.set_right_bar_stays_on_scroll(true);

    state.fit_content(LogicalIndex::new(99), 2.0).unwrap();
    assert!(state.right_bar_stays_on_scroll());

    let range = state.visible_range().unwrap();
    state.set_visible_range(range).unwrap();
    state.pan_by(-1.0).unwrap();

    assert!(state.right_bar_stays_on_scroll());
}

#[test]
fn disabling_right_bar_stays_on_scroll_restores_cursor_anchored_zoom() {
    let mut state = viewport();
    let point = ScreenCoordinate::new(300.0).unwrap();
    state.set_right_bar_stays_on_scroll(true);
    state.zoom(point, 10.0).unwrap();

    let before = logical_under_cursor(state, point);
    state.set_right_bar_stays_on_scroll(false);
    state.zoom(point, -5.0).unwrap();

    close(logical_under_cursor(state, point).get(), before.get());
    assert!(!state.right_bar_stays_on_scroll());
}
