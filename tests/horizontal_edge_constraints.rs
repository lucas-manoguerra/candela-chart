use candela_chart::{
    data::LogicalIndex,
    scale::{
        BarSpacingConstraints, HorizontalEdgeConstraints, HorizontalViewport, LogicalCoordinate,
        ScreenCoordinate, VisibleLogicalRange,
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
fn fix_left_edge_prevents_scrolling_before_the_first_point() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, false))
        .unwrap();

    let bounds = state.scroll_bounds().unwrap();
    assert_eq!(bounds.min_right_offset(), 0.0);
    assert_eq!(bounds.max_right_offset(), 98.0);

    state.pan_by(-200.0).unwrap();

    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));
}

#[test]
fn fix_right_edge_prevents_scrolling_beyond_the_latest_point() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(false, true))
        .unwrap();

    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.scroll_bounds().unwrap().max_right_offset(), 0.0);

    state.pan_by(200.0).unwrap();

    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));
}

#[test]
fn both_fixed_edges_keep_the_complete_domain_visible_when_zoomed_out() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();

    assert_eq!(state.scroll_bounds().unwrap().min_right_offset(), 0.0);
    assert_eq!(state.scroll_bounds().unwrap().max_right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));

    state
        .zoom_about(ScreenCoordinate::new(300.0).unwrap(), 0.1)
        .unwrap();

    assert_eq!(state.bar_spacing(), 6.0);
    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));
}

#[test]
fn both_fixed_edges_allow_zooming_in_but_not_out_past_the_full_domain() {
    let mut state = viewport();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();

    state
        .zoom_about(ScreenCoordinate::new(300.0).unwrap(), 2.0)
        .unwrap();

    assert_eq!(state.bar_spacing(), 12.0);
    assert_eq!(state.scroll_bounds().unwrap().max_right_offset(), 0.0);
    assert!(state.visible_range().unwrap().from().get() > 0.0);
}

#[test]
fn fix_left_edge_handles_a_single_point_domain() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, false))
        .unwrap();

    assert_eq!(state.right_offset(), 99.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 99.0));
}

#[test]
fn fix_right_edge_handles_a_single_point_domain() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(false, true))
        .unwrap();

    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(-99.0, 0.0));
}

#[test]
fn both_fixed_edges_keep_a_single_point_range_non_empty() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();

    assert_eq!(state.bar_spacing(), 300.0);
    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(-1.0, 0.0));
}

#[test]
fn both_fixed_edges_keep_single_point_range_non_empty_with_large_maximum() {
    let limits = BarSpacingConstraints::new(0.5, Some(1000.0)).unwrap();
    let mut state =
        HorizontalViewport::with_constraints(600.0, 6.0, 0.0, LogicalIndex::new(0), limits)
            .unwrap();

    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();

    assert_eq!(state.bar_spacing(), 300.0);
    assert_eq!(state.visible_range().unwrap(), range(-1.0, 0.0));
}

#[test]
fn default_edge_constraints_leave_the_default_scroll_policy_unchanged() {
    let state = viewport();

    assert_eq!(
        state.edge_constraints(),
        HorizontalEdgeConstraints::default()
    );
    assert_eq!(state.scroll_bounds().unwrap().min_right_offset(), -98.0);
    assert_eq!(state.scroll_bounds().unwrap().max_right_offset(), 98.0);
}
#[test]
fn both_fixed_edges_allow_spacing_below_default_minimum_to_fit_all_data() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(2000)).unwrap();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();

    state
        .zoom_about(ScreenCoordinate::new(300.0).unwrap(), 0.01)
        .unwrap();

    assert!((state.bar_spacing() - (600.0 / 2001.0)).abs() < 1e-12);
    assert_eq!(state.right_offset(), 0.0);
    assert_eq!(state.visible_range().unwrap(), range(0.0, 2000.0));
}
#[test]
fn disabling_both_fixed_edges_restores_the_configured_minimum_spacing() {
    let mut state = HorizontalViewport::new(600.0, 6.0, 0.0, LogicalIndex::new(2000)).unwrap();
    state
        .set_edge_constraints(HorizontalEdgeConstraints::new(true, true))
        .unwrap();
    state
        .zoom_about(ScreenCoordinate::new(300.0).unwrap(), 0.01)
        .unwrap();
    assert!((state.bar_spacing() - (600.0 / 2001.0)).abs() < 1e-12);

    state
        .set_edge_constraints(HorizontalEdgeConstraints::default())
        .unwrap();

    assert_eq!(state.bar_spacing(), 0.5);
    assert_eq!(state.visible_range().unwrap(), range(801.0, 2000.0));
}
