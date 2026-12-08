use candela_chart::{
    data::LogicalIndex,
    scale::{
        HorizontalViewport, LogicalCoordinate, RightOffsetMode, ViewportError, VisibleLogicalRange,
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

fn close(left: f64, right: f64) {
    assert!((left - right).abs() < 1e-10, "{left} != {right}");
}

#[test]
fn pixel_mode_takes_priority_over_bar_margin_during_fit_content() {
    let mut state = viewport();
    state.set_right_offset_pixels(30.0).unwrap();

    let visible = state.fit_content(LogicalIndex::new(99), 2.0).unwrap();

    close(state.bar_spacing(), 5.7);
    close(state.right_offset(), 30.0 / 5.7);
    close(state.right_offset() * state.bar_spacing(), 30.0);
    assert_eq!(state.right_offset_mode(), RightOffsetMode::Pixels(30.0));
    close(visible.from().get(), 0.0);
}

#[test]
fn pixel_mode_preserves_current_pixel_margin_when_bar_spacing_changes() {
    let mut state = viewport();
    state.set_right_offset_pixels(30.0).unwrap();

    state.set_bar_spacing(12.0).unwrap();

    close(state.bar_spacing(), 12.0);
    close(state.right_offset(), 2.5);
    close(state.right_offset() * state.bar_spacing(), 30.0);
}

#[test]
fn bar_mode_preserves_bar_margin_when_bar_spacing_changes() {
    let mut state = viewport();

    state.set_bar_spacing(12.0).unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    assert_eq!(state.right_offset(), 2.0);
    assert_eq!(state.right_offset_mode(), RightOffsetMode::Bars(2.0));
}

#[test]
fn setting_bar_margin_switches_out_of_pixel_mode() {
    let mut state = viewport();
    state.set_right_offset_pixels(30.0).unwrap();

    state.set_right_offset_bars(4.0).unwrap();
    state.set_bar_spacing(12.0).unwrap();

    assert_eq!(state.right_offset(), 4.0);
    assert_eq!(state.right_offset_mode(), RightOffsetMode::Bars(4.0));
}

#[test]
fn setting_pixel_margin_switches_out_of_bar_mode() {
    let mut state = viewport();

    state.set_right_offset_pixels(30.0).unwrap();

    assert_eq!(state.right_offset_mode(), RightOffsetMode::Pixels(30.0));
    close(state.right_offset() * state.bar_spacing(), 30.0);
}

#[test]
fn pixel_mode_preserves_margin_when_spacing_is_clamped() {
    let mut state = viewport();
    state.set_right_offset_pixels(30.0).unwrap();

    state.set_bar_spacing(0.1).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    close(state.right_offset() * state.bar_spacing(), 30.0);
}

#[test]
fn pixel_fit_content_supports_a_single_point_domain() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    state.set_right_offset_pixels(30.0).unwrap();

    let visible = state.fit_content(LogicalIndex::new(0), 99.0).unwrap();

    assert_eq!(state.bar_spacing(), 300.0);
    close(state.right_offset(), 0.1);
    close(state.right_offset() * state.bar_spacing(), 30.0);
    close(visible.from().get(), -0.9);
    close(visible.to().get(), 0.1);
}

#[test]
fn non_finite_pixel_margin_is_rejected_transactionally() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.set_right_offset_pixels(f64::NAN),
        Err(ViewportError::NonFiniteRightOffsetPixels)
    );
    assert_eq!(state, original);
}

#[test]
fn non_finite_bar_margin_is_rejected_transactionally() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.set_right_offset_bars(f64::INFINITY),
        Err(ViewportError::Scale(
            candela_chart::scale::ScaleError::NonFiniteRightOffset
        ))
    );
    assert_eq!(state, original);
}

#[test]
fn very_large_pixel_margins_are_corrected_to_scroll_bounds() {
    let mut state = viewport();

    state.set_right_offset_pixels(f64::MAX).unwrap();

    assert_eq!(state.right_offset(), 98.0);
    assert_eq!(state.visible_range().unwrap(), range(98.0, 197.0));
}

#[test]
fn pixel_fit_content_uses_scroll_bounds_after_spacing_clamps() {
    let mut state = viewport();
    state.set_right_offset_pixels(10_000.0).unwrap();

    let visible = state.fit_content(LogicalIndex::new(99), 0.0).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    assert_eq!(state.right_offset(), 1198.0);
    assert_eq!(visible, range(98.0, 1297.0));
}
#[test]
fn pixel_mode_preserves_the_current_margin_after_pan() {
    let mut state = viewport();
    state.set_right_offset_pixels(30.0).unwrap();
    state.pan_by(2.0).unwrap();
    let pixel_margin_before = state.right_offset() * state.bar_spacing();

    state.set_bar_spacing(12.0).unwrap();

    close(
        state.right_offset() * state.bar_spacing(),
        pixel_margin_before,
    );
    assert_eq!(state.right_offset_mode(), RightOffsetMode::Pixels(30.0));
}
