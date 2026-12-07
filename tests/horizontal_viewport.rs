use candela_chart::{
    data::LogicalIndex,
    scale::{
        HorizontalViewport, LogicalCoordinate, ScaleError, ScreenCoordinate, ViewportError,
        VisibleLogicalRange,
    },
};

fn logical(value: f64) -> LogicalCoordinate {
    LogicalCoordinate::new(value).unwrap()
}

fn range(from: f64, to: f64) -> VisibleLogicalRange {
    VisibleLogicalRange::new(logical(from), logical(to)).unwrap()
}

fn viewport() -> HorizontalViewport {
    HorizontalViewport::new(600.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap()
}

#[test]
fn derives_visible_range_from_width_spacing_offset_and_base_index() {
    let visible = viewport().visible_range().unwrap();

    assert_eq!(visible.from().get(), 2.0);
    assert_eq!(visible.to().get(), 101.0);
    assert_eq!(visible.span(), 99.0);
}

#[test]
fn rejects_a_viewport_with_no_positive_visible_range() {
    assert_eq!(
        HorizontalViewport::new(100.0, 100.0, 0.0, LogicalIndex::new(0)),
        Err(ViewportError::InsufficientVisibleRange)
    );
}

#[test]
fn set_visible_range_derives_bar_spacing_and_right_offset() {
    let mut state = viewport();

    state.set_visible_range(range(20.5, 119.5)).unwrap();

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.right_offset(), 20.5);
    assert_eq!(state.visible_range().unwrap(), range(20.5, 119.5));
}

#[test]
fn set_visible_range_is_transactional_when_range_cannot_be_represented() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.set_visible_range(range(0.0, f64::from_bits(1))),
        Err(ViewportError::InsufficientVisibleRange)
    );
    assert_eq!(state, original);
}

#[test]
fn pan_shifts_the_visible_range_without_changing_bar_spacing() {
    let mut state = viewport();

    state.pan_by(5.0).unwrap();

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.right_offset(), 7.0);
    assert_eq!(state.visible_range().unwrap(), range(7.0, 106.0));
}

#[test]
fn zoom_about_preserves_the_logical_coordinate_under_the_screen_anchor() {
    let mut state = viewport();
    let anchor = ScreenCoordinate::new(300.0).unwrap();
    let before = state.transform().screen_to_logical(anchor).unwrap();

    state.zoom_about(anchor, 2.0).unwrap();

    let after = state.transform().screen_to_logical(anchor).unwrap();
    assert!((before.get() - after.get()).abs() < 1e-12);
    assert_eq!(state.bar_spacing(), 12.0);
}

#[test]
fn zoom_out_increases_the_visible_range() {
    let mut state = viewport();

    state
        .zoom_about(ScreenCoordinate::new(300.0).unwrap(), 0.5)
        .unwrap();

    assert_eq!(
        state.visible_range().unwrap(),
        range(-48.16666666666666, 150.83333333333334)
    );
    assert_eq!(state.bar_spacing(), 3.0);
}

#[test]
fn resize_can_preserve_the_visible_logical_range() {
    let mut state = viewport();
    let before = state.visible_range().unwrap();

    state.resize(1200.0, true).unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    assert_eq!(state.visible_range().unwrap(), before);
}

#[test]
fn resize_without_lock_keeps_spacing_and_changes_visible_range() {
    let mut state = viewport();

    state.resize(1200.0, false).unwrap();

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.visible_range().unwrap(), range(-98.0, 101.0));
}

#[test]
fn invalid_resize_does_not_mutate_viewport() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.resize(0.0, true),
        Err(ViewportError::Scale(ScaleError::NonPositivePlotWidth))
    );
    assert_eq!(state, original);
}

#[test]
fn viewport_exposes_a_consistent_scale_transform_snapshot() {
    let state = viewport();
    let transform = state.transform();
    let center = transform.logical_to_screen(logical(99.0)).unwrap();

    assert_eq!(transform.plot_width(), 600.0);
    assert_eq!(transform.bar_spacing(), 6.0);
    assert_eq!(transform.right_offset(), 2.0);
    assert_eq!(center.get(), 584.0);
}

#[test]
fn invalid_pan_does_not_mutate_viewport() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.pan_by(f64::NAN),
        Err(ViewportError::NonFinitePanDelta)
    );
    assert_eq!(state, original);
}

#[test]
fn invalid_zoom_factor_does_not_mutate_viewport() {
    let mut state = viewport();
    let original = state;
    let anchor = ScreenCoordinate::new(300.0).unwrap();

    assert_eq!(
        state.zoom_about(anchor, 0.0),
        Err(ViewportError::NonPositiveZoomFactor)
    );
    assert_eq!(state, original);
}

#[test]
fn zoom_anchor_outside_plot_bounds_is_not_clamped() {
    let mut state = viewport();
    let anchor = ScreenCoordinate::new(700.0).unwrap();
    let before = state.transform().screen_to_logical(anchor).unwrap();

    state.zoom_about(anchor, 1.5).unwrap();

    let after = state.transform().screen_to_logical(anchor).unwrap();
    assert!((before.get() - after.get()).abs() < 1e-12);
}

#[test]
fn zoom_that_cannot_produce_a_visible_range_is_transactional() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.zoom_about(ScreenCoordinate::new(300.0).unwrap(), 1000.0),
        Err(ViewportError::InsufficientVisibleRange)
    );
    assert_eq!(state, original);
}
