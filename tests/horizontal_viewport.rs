use candela_chart::{
    data::LogicalIndex,
    scale::{
        BarSpacingConstraints, HorizontalViewport, LogicalCoordinate, ScaleError, ScreenCoordinate,
        ViewportError, VisibleLogicalRange,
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

fn custom_viewport(max_spacing: f64) -> HorizontalViewport {
    let limits = BarSpacingConstraints::new(0.5, Some(max_spacing)).unwrap();
    HorizontalViewport::with_constraints(600.0, 6.0, 2.0, LogicalIndex::new(99), limits).unwrap()
}

#[test]
fn derives_visible_range_from_width_spacing_offset_and_base_index() {
    let visible = viewport().visible_range().unwrap();

    assert_eq!(visible.from().get(), 2.0);
    assert_eq!(visible.to().get(), 101.0);
    assert_eq!(visible.span(), 99.0);
}

#[test]
fn default_constraints_clamp_initial_spacing_to_half_the_plot_width() {
    let state = HorizontalViewport::new(100.0, 100.0, 0.0, LogicalIndex::new(0)).unwrap();

    assert_eq!(state.bar_spacing(), 50.0);
    assert_eq!(state.visible_range().unwrap(), range(-1.0, 0.0));
}

#[test]
fn default_constraints_enforce_the_minimum_bar_spacing() {
    let state = HorizontalViewport::new(600.0, 0.1, 0.0, LogicalIndex::new(99)).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
}

#[test]
fn rejects_default_constraints_that_do_not_fit_the_plot_width() {
    assert_eq!(
        HorizontalViewport::new(0.5, 0.5, 0.0, LogicalIndex::new(0)),
        Err(ViewportError::IncompatibleBarSpacingLimits)
    );
}

#[test]
fn custom_constraints_clamp_initial_spacing() {
    let state = custom_viewport(10.0);

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.spacing_constraints().max(), Some(10.0));
}

#[test]
fn rejects_invalid_bar_spacing_constraints() {
    assert_eq!(
        BarSpacingConstraints::new(f64::NAN, None),
        Err(ViewportError::NonFiniteBarSpacingLimit)
    );
    assert_eq!(
        BarSpacingConstraints::new(0.0, None),
        Err(ViewportError::NonPositiveBarSpacingLimit)
    );
    assert_eq!(
        BarSpacingConstraints::new(1.0, Some(0.5)),
        Err(ViewportError::InvalidBarSpacingLimits)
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
fn set_visible_range_clamps_spacing_and_reports_actual_range_on_readback() {
    let mut state = custom_viewport(10.0);

    state.set_visible_range(range(0.0, 0.5)).unwrap();

    assert_eq!(state.bar_spacing(), 10.0);
    assert_eq!(state.right_offset(), -98.0);
    assert_eq!(state.visible_range().unwrap(), range(-58.0, 1.0));
}

#[test]
fn set_visible_range_is_transactional_when_limits_allow_invalid_geometry() {
    let limits = BarSpacingConstraints::new(0.5, Some(1000.0)).unwrap();
    let mut state =
        HorizontalViewport::with_constraints(600.0, 6.0, 2.0, LogicalIndex::new(99), limits)
            .unwrap();
    let original = state;

    assert_eq!(
        state.set_visible_range(range(0.0, f64::from_bits(1))),
        Err(ViewportError::InsufficientVisibleRange)
    );
    assert_eq!(state, original);
}

#[test]
fn fit_content_shows_the_complete_shared_time_domain() {
    let mut state = viewport();

    let visible = state.fit_content(LogicalIndex::new(99), 0.0).unwrap();

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(visible, range(0.0, 99.0));
}

#[test]
fn fit_content_includes_the_requested_right_margin() {
    let mut state = viewport();

    let visible = state.fit_content(LogicalIndex::new(99), 2.0).unwrap();

    assert!((state.bar_spacing() - (600.0 / 102.0)).abs() < 1e-12);
    assert_eq!(state.right_offset(), 2.0);
    assert!((visible.from().get()).abs() < 1e-12);
    assert_eq!(visible.to().get(), 101.0);
}

#[test]
fn fit_content_handles_a_single_data_point() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();

    let visible = state.fit_content(LogicalIndex::new(0), 0.0).unwrap();

    assert_eq!(state.bar_spacing(), 300.0);
    assert_eq!(visible, range(-1.0, 0.0));
}

#[test]
fn fit_content_respects_minimum_spacing_for_large_data_sets() {
    let mut state = viewport();

    let visible = state.fit_content(LogicalIndex::new(2000), 0.0).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    assert_eq!(visible, range(801.0, 2000.0));
}

#[test]
fn invalid_fit_content_range_does_not_mutate_viewport() {
    let mut state = viewport();
    let original = state;

    assert_eq!(
        state.fit_content(LogicalIndex::new(0), -1.0),
        Err(ViewportError::EmptyOrReversedRange)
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
fn zoom_respects_maximum_spacing_and_keeps_the_anchor_fixed() {
    let mut state = custom_viewport(10.0);
    let anchor = ScreenCoordinate::new(300.0).unwrap();
    let before = state.transform().screen_to_logical(anchor).unwrap();

    state.zoom_about(anchor, 2.0).unwrap();

    let after = state.transform().screen_to_logical(anchor).unwrap();
    assert_eq!(state.bar_spacing(), 10.0);
    assert!((before.get() - after.get()).abs() < 1e-12);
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
    let mut state = custom_viewport(1000.0);
    let original = state;

    assert_eq!(
        state.zoom_about(ScreenCoordinate::new(300.0).unwrap(), 1000.0),
        Err(ViewportError::InsufficientVisibleRange)
    );
    assert_eq!(state, original);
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
fn extreme_zoom_in_is_clamped_to_maximum_spacing() {
    let mut state = viewport();
    let anchor = ScreenCoordinate::new(300.0).unwrap();
    let before = state.transform().screen_to_logical(anchor).unwrap();

    state.zoom_about(anchor, f64::MAX).unwrap();

    let after = state.transform().screen_to_logical(anchor).unwrap();
    assert_eq!(state.bar_spacing(), 300.0);
    assert!((before.get() - after.get()).abs() < 1e-12);
}

#[test]
fn extreme_zoom_out_is_clamped_to_minimum_spacing() {
    let mut state = viewport();
    let anchor = ScreenCoordinate::new(300.0).unwrap();
    let before = state.transform().screen_to_logical(anchor).unwrap();

    state.zoom_about(anchor, f64::MIN_POSITIVE).unwrap();

    let after = state.transform().screen_to_logical(anchor).unwrap();
    assert_eq!(state.bar_spacing(), 0.5);
    assert!((before.get() - after.get()).abs() < 1e-12);
}
#[test]
fn scroll_bounds_keep_two_bars_visible_when_the_domain_allows_it() {
    let bounds = viewport().scroll_bounds().unwrap();

    assert_eq!(bounds.min_right_offset(), -98.0);
    assert_eq!(bounds.max_right_offset(), 98.0);
}

#[test]
fn scroll_bounds_adapt_to_a_single_point_domain() {
    let state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    let bounds = state.scroll_bounds().unwrap();

    assert_eq!(bounds.min_right_offset(), 0.0);
    assert_eq!(bounds.max_right_offset(), 99.0);
}

#[test]
fn pan_left_clamps_to_the_minimum_right_offset() {
    let mut state = viewport();

    state.pan_by(-200.0).unwrap();

    assert_eq!(state.right_offset(), -98.0);
    assert_eq!(state.visible_range().unwrap(), range(-98.0, 1.0));
}

#[test]
fn pan_right_clamps_to_the_maximum_right_offset() {
    let mut state = viewport();

    state.pan_by(200.0).unwrap();

    assert_eq!(state.right_offset(), 98.0);
    assert_eq!(state.visible_range().unwrap(), range(98.0, 197.0));
}

#[test]
fn a_single_point_domain_cannot_pan_before_its_first_bar() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();

    state.pan_by(-10.0).unwrap();

    assert_eq!(state.right_offset(), 0.0);
}

#[test]
fn a_single_point_domain_can_pan_until_one_bar_remains_visible() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();

    state.pan_by(200.0).unwrap();

    assert_eq!(state.right_offset(), 99.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));
}

#[test]
fn constructor_corrects_an_initial_right_offset_outside_scroll_bounds() {
    let state = HorizontalViewport::new(600.0, 6.0, 1000.0, LogicalIndex::new(99)).unwrap();

    assert_eq!(state.right_offset(), 98.0);
    assert_eq!(state.visible_range().unwrap(), range(98.0, 197.0));
}

#[test]
fn fit_content_corrects_a_margin_that_exceeds_scroll_bounds() {
    let mut state = viewport();

    let visible = state.fit_content(LogicalIndex::new(99), 10_000.0).unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    assert_eq!(state.right_offset(), 1198.0);
    assert_eq!(visible, range(98.0, 1297.0));
}
#[test]
fn zoom_is_corrected_when_the_anchor_would_cross_a_scroll_bound() {
    let mut state = viewport();

    state
        .zoom_about(ScreenCoordinate::new(1000.0).unwrap(), 0.01)
        .unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    assert_eq!(state.right_offset(), -98.0);
}

#[test]
fn resize_reapplies_spacing_and_scroll_bounds_for_the_new_width() {
    let mut state = viewport();

    state.resize(10.0, false).unwrap();

    assert_eq!(state.bar_spacing(), 5.0);
    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(98.0, 99.0));
}
