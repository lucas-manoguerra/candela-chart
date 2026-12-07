use candela_chart::{
    data::LogicalIndex,
    scale::{HorizontalScaleTransform, LogicalCoordinate, ScaleError, ScreenCoordinate},
};

fn scale(width: f64, spacing: f64, offset: f64, base: i64) -> HorizontalScaleTransform {
    HorizontalScaleTransform::new(width, spacing, offset, LogicalIndex::new(base)).unwrap()
}

fn logical(value: f64) -> LogicalCoordinate {
    LogicalCoordinate::new(value).unwrap()
}

fn screen(value: f64) -> ScreenCoordinate {
    ScreenCoordinate::new(value).unwrap()
}

#[test]
fn maps_integer_logical_indices_to_bar_centers() {
    let transform = scale(800.0, 8.0, 0.0, 99);

    assert_eq!(
        transform.logical_to_screen(logical(99.0)).unwrap().get(),
        795.0
    );
    assert_eq!(
        transform.logical_to_screen(logical(98.0)).unwrap().get(),
        787.0
    );
}

#[test]
fn maps_fractional_logical_coordinates_without_rounding() {
    let transform = scale(800.0, 10.0, 0.0, 99);

    let left = transform.logical_to_screen(logical(99.0)).unwrap().get();
    let middle = transform.logical_to_screen(logical(99.5)).unwrap().get();
    let right = transform.logical_to_screen(logical(100.0)).unwrap().get();

    assert_eq!(left, 794.0);
    assert_eq!(middle, 799.0);
    assert_eq!(right, 804.0);
}

#[test]
fn logical_and_screen_transforms_are_inverses() {
    let transform = scale(1024.0, 5.75, 3.25, 250);
    let coordinates = [-12.75, -0.5, 0.0, 1.25, 99.5, 250.0, 251.75, 900.0];

    for value in coordinates {
        let pixel = transform.logical_to_screen(logical(value)).unwrap();
        let round_trip = transform.screen_to_logical(pixel).unwrap();
        assert!((round_trip.get() - value).abs() < 1e-10);
    }
}

#[test]
fn screen_and_logical_conversion_are_not_clamped_to_plot_bounds() {
    let transform = scale(100.0, 6.0, 0.0, 10);

    let left_of_plot = transform.screen_to_logical(screen(-20.0)).unwrap();
    let right_of_plot = transform.screen_to_logical(screen(120.0)).unwrap();

    assert!(left_of_plot.get() < right_of_plot.get());
    assert!(transform.logical_to_screen(left_of_plot).unwrap().get() < 0.0);
    assert!(transform.logical_to_screen(right_of_plot).unwrap().get() > 100.0);
}

#[test]
fn positive_right_offset_moves_data_left_by_bar_widths() {
    let without_offset = scale(800.0, 8.0, 0.0, 99);
    let with_offset = scale(800.0, 8.0, 3.0, 99);

    let x_without = without_offset.logical_to_screen(logical(99.0)).unwrap();
    let x_with = with_offset.logical_to_screen(logical(99.0)).unwrap();

    assert_eq!(x_without.get() - x_with.get(), 24.0);
}

#[test]
fn larger_bar_spacing_increases_distance_between_adjacent_bars() {
    let compact = scale(800.0, 4.0, 0.0, 99);
    let expanded = scale(800.0, 12.0, 0.0, 99);

    let compact_delta = compact.logical_to_screen(logical(99.0)).unwrap().get()
        - compact.logical_to_screen(logical(98.0)).unwrap().get();
    let expanded_delta = expanded.logical_to_screen(logical(99.0)).unwrap().get()
        - expanded.logical_to_screen(logical(98.0)).unwrap().get();

    assert_eq!(compact_delta, 4.0);
    assert_eq!(expanded_delta, 12.0);
}

#[test]
fn rejects_invalid_transform_configuration() {
    assert_eq!(
        HorizontalScaleTransform::new(0.0, 6.0, 0.0, LogicalIndex::new(0)),
        Err(ScaleError::NonPositivePlotWidth)
    );
    assert_eq!(
        HorizontalScaleTransform::new(100.0, 0.0, 0.0, LogicalIndex::new(0)),
        Err(ScaleError::NonPositiveBarSpacing)
    );
    assert_eq!(
        HorizontalScaleTransform::new(f64::NAN, 6.0, 0.0, LogicalIndex::new(0)),
        Err(ScaleError::NonFinitePlotWidth)
    );
    assert_eq!(
        HorizontalScaleTransform::new(100.0, f64::INFINITY, 0.0, LogicalIndex::new(0)),
        Err(ScaleError::NonFiniteBarSpacing)
    );
    assert_eq!(
        HorizontalScaleTransform::new(100.0, 6.0, f64::NAN, LogicalIndex::new(0)),
        Err(ScaleError::NonFiniteRightOffset)
    );
    assert_eq!(
        HorizontalScaleTransform::new(100.0, 6.0, 0.0, LogicalIndex::new(-1)),
        Err(ScaleError::NegativeBaseIndex)
    );
    assert_eq!(
        HorizontalScaleTransform::new(100.0, 6.0, 0.0, LogicalIndex::new(4_503_599_627_370_496)),
        Err(ScaleError::BaseIndexPrecisionLoss)
    );
}

#[test]
fn rejects_non_finite_coordinates() {
    assert_eq!(
        LogicalCoordinate::new(f64::INFINITY),
        Err(ScaleError::NonFiniteLogicalCoordinate)
    );
    assert_eq!(
        ScreenCoordinate::new(f64::NAN),
        Err(ScaleError::NonFiniteScreenCoordinate)
    );
}

#[test]
fn detects_non_finite_results_from_extreme_inputs() {
    let transform = scale(800.0, f64::MAX, 0.0, 99);

    assert_eq!(
        transform.logical_to_screen(logical(-f64::MAX)),
        Err(ScaleError::NonFiniteTransformResult)
    );
}

#[test]
fn rejects_integer_conversion_outside_precise_half_bar_range() {
    assert_eq!(
        LogicalCoordinate::from_index(LogicalIndex::new(4_503_599_627_370_496)),
        Err(ScaleError::LogicalCoordinatePrecisionLoss)
    );
}

#[test]
fn preserves_half_bar_precision_at_the_supported_base_index_limit() {
    let base = LogicalIndex::new(4_503_599_627_370_495);
    let transform = HorizontalScaleTransform::new(800.0, 2.0, 0.0, base).unwrap();
    let logical_index = LogicalCoordinate::from_index(base).unwrap();
    let pixel = transform.logical_to_screen(logical_index).unwrap();
    let round_trip = transform.screen_to_logical(pixel).unwrap();

    assert_eq!(round_trip, logical_index);
}
