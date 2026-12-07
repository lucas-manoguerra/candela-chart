use candela_chart::scale::{LogicalCoordinate, ViewportError, VisibleLogicalRange};

fn logical(value: f64) -> LogicalCoordinate {
    LogicalCoordinate::new(value).unwrap()
}

fn range(from: f64, to: f64) -> VisibleLogicalRange {
    VisibleLogicalRange::new(logical(from), logical(to)).unwrap()
}

#[test]
fn constructs_a_fractional_visible_range() {
    let visible = range(-2.25, 12.75);

    assert_eq!(visible.from().get(), -2.25);
    assert_eq!(visible.to().get(), 12.75);
    assert_eq!(visible.span(), 15.0);
}

#[test]
fn rejects_empty_and_reversed_ranges() {
    assert_eq!(
        VisibleLogicalRange::new(logical(4.0), logical(4.0)),
        Err(ViewportError::EmptyOrReversedRange)
    );
    assert_eq!(
        VisibleLogicalRange::new(logical(5.0), logical(4.0)),
        Err(ViewportError::EmptyOrReversedRange)
    );
}

#[test]
fn rejects_a_range_whose_span_overflows() {
    assert_eq!(
        VisibleLogicalRange::new(logical(-f64::MAX), logical(f64::MAX)),
        Err(ViewportError::NonFiniteRangeSpan)
    );
}

#[test]
fn pan_moves_both_endpoints_without_changing_span() {
    let moved = range(10.25, 30.75).pan_by(4.5).unwrap();

    assert_eq!(moved.from().get(), 14.75);
    assert_eq!(moved.to().get(), 35.25);
    assert_eq!(moved.span(), 20.5);
}

#[test]
fn negative_pan_moves_the_view_toward_older_indices() {
    let moved = range(10.0, 20.0).pan_by(-3.0).unwrap();

    assert_eq!(moved.from().get(), 7.0);
    assert_eq!(moved.to().get(), 17.0);
}

#[test]
fn pan_does_not_clamp_to_loaded_data_bounds() {
    let moved = range(0.0, 10.0).pan_by(-25.0).unwrap();

    assert_eq!(moved.from().get(), -25.0);
    assert_eq!(moved.to().get(), -15.0);
}

#[test]
fn zoom_in_preserves_the_anchor_and_contracts_the_range() {
    let original = range(0.0, 100.0);
    let zoomed = original.zoom_about(logical(25.0), 0.5).unwrap();

    assert_eq!(zoomed.from().get(), 12.5);
    assert_eq!(zoomed.to().get(), 62.5);
    assert_eq!(zoomed.span(), 50.0);
}

#[test]
fn zoom_out_preserves_the_anchor_and_expands_the_range() {
    let original = range(0.0, 100.0);
    let zoomed = original.zoom_about(logical(25.0), 2.0).unwrap();

    assert_eq!(zoomed.from().get(), -25.0);
    assert_eq!(zoomed.to().get(), 175.0);
    assert_eq!(zoomed.span(), 200.0);
}

#[test]
fn zoom_anchor_can_be_outside_the_visible_range() {
    let zoomed = range(10.0, 20.0).zoom_about(logical(30.0), 0.5).unwrap();

    assert_eq!(zoomed.from().get(), 20.0);
    assert_eq!(zoomed.to().get(), 25.0);
}

#[test]
fn rejects_non_finite_pan_and_zoom_inputs() {
    assert_eq!(
        range(0.0, 10.0).pan_by(f64::INFINITY),
        Err(ViewportError::NonFinitePanDelta)
    );
    assert_eq!(
        range(0.0, 10.0).zoom_about(logical(5.0), f64::NAN),
        Err(ViewportError::NonFiniteZoomFactor)
    );
    assert_eq!(
        range(0.0, 10.0).zoom_about(logical(5.0), 0.0),
        Err(ViewportError::NonPositiveZoomFactor)
    );
}

#[test]
fn rejects_non_finite_results_from_pan_and_zoom() {
    assert_eq!(
        range(f64::MAX / 2.0, f64::MAX / 1.5).pan_by(f64::MAX),
        Err(ViewportError::NonFiniteRangeResult)
    );
    assert_eq!(
        range(0.0, 10.0).zoom_about(logical(5.0), f64::MAX),
        Err(ViewportError::NonFiniteRangeResult)
    );
}
