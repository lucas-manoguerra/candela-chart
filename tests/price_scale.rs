use candela_chart::scale::{
    LogarithmicFormula, PriceCoordinate, PriceRangeBounds, PriceScale, PriceScaleError,
    PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScalePixelMargins, PriceScaleRange,
    PriceScaleRangeBounds, PriceTransform,
};

fn logical_range(min: f64, max: f64) -> PriceScaleRange {
    PriceScaleRange::new(min, max).unwrap()
}

fn scale(range: PriceScaleRange) -> PriceScale {
    PriceScale::new(100.0, range, PriceScaleOptions::default()).unwrap()
}

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

#[test]
fn normal_scale_maps_logical_range_endpoints_into_margin_boundaries() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 89.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0, &transform).unwrap().get() - 20.0).abs() < 1e-10);
}

#[test]
fn normal_scale_round_trips_prices_inside_the_visible_range() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::normal();

    for price in [0.0, 1.0, 12.5, 50.0, 99.0, 100.0] {
        let coordinate = scale.price_to_coordinate(price, &transform).unwrap();
        let actual = scale.coordinate_to_price(coordinate, &transform).unwrap();
        assert!((actual - price).abs() < 1e-10);
    }
}

#[test]
fn normal_scale_extrapolates_prices_outside_the_visible_range() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::normal();

    let below = scale.price_to_coordinate(-10.0, &transform).unwrap();
    let above = scale.price_to_coordinate(110.0, &transform).unwrap();

    assert!(below.get() > 89.0);
    assert!(above.get() < 20.0);
    assert!((scale.coordinate_to_price(below, &transform).unwrap() + 10.0).abs() < 1e-10);
}

#[test]
fn inverted_scale_reverses_vertical_direction_and_swaps_margin_placement() {
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_inverted(true);
    let scale = PriceScale::new(100.0, logical_range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 20.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0, &transform).unwrap().get() - 89.0).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(42.0, &transform).unwrap();
    assert!((scale.coordinate_to_price(coordinate, &transform).unwrap() - 42.0).abs() < 1e-10);
    assert!(scale.is_inverted());
}

#[test]
fn custom_margins_are_applied_to_the_plot_height() {
    let margins = PriceScaleMargins::new(0.1, 0.2).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(margins);
    let scale = PriceScale::new(100.0, logical_range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 79.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0, &transform).unwrap().get() - 10.0).abs() < 1e-10);
}

#[test]
fn source_pixel_margins_are_added_to_proportional_scale_margins() {
    let source_margins = PriceScalePixelMargins::new(3.0, 5.0).unwrap();
    let options =
        PriceScaleOptions::new(PriceScaleMode::Normal).with_source_margins(source_margins);
    let scale = PriceScale::new(100.0, logical_range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 84.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0, &transform).unwrap().get() - 23.0).abs() < 1e-10);
    assert_eq!(scale.source_margins(), source_margins);
}

#[test]
fn inverted_scale_swaps_source_pixel_margin_placement() {
    let source_margins = PriceScalePixelMargins::new(3.0, 5.0).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_source_margins(source_margins)
        .with_inverted(true);
    let scale = PriceScale::new(100.0, logical_range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 23.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0, &transform).unwrap().get() - 84.0).abs() < 1e-10);
}
#[test]
fn zero_margins_use_the_full_plot_height() {
    let margins = PriceScaleMargins::new(0.0, 0.0).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(margins);
    let scale = PriceScale::new(101.0, logical_range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::normal();

    assert!((scale.price_to_coordinate(0.0, &transform).unwrap().get() - 100.0).abs() < 1e-10);
    assert!(
        scale
            .price_to_coordinate(100.0, &transform)
            .unwrap()
            .get()
            .abs()
            < 1e-10
    );
}

#[test]
fn one_shared_scale_maps_series_with_different_percentage_bases() {
    let first = PriceTransform::percentage(100.0).unwrap();
    let second = PriceTransform::percentage(200.0).unwrap();
    let first_bounds = first
        .transform_bounds(PriceRangeBounds::new(80.0, 120.0).unwrap())
        .unwrap();
    let second_bounds = second
        .transform_bounds(PriceRangeBounds::new(160.0, 240.0).unwrap())
        .unwrap();
    assert_eq!(first_bounds, second_bounds);

    let range = PriceScaleRange::from_bounds(first_bounds).unwrap();
    let scale = PriceScale::new(
        100.0,
        range,
        PriceScaleOptions::new(PriceScaleMode::Percentage),
    )
    .unwrap();
    let first_coordinate = scale.price_to_coordinate(110.0, &first).unwrap();
    let second_coordinate = scale.price_to_coordinate(220.0, &second).unwrap();

    assert_eq!(first_coordinate, second_coordinate);
    assert!((scale.coordinate_to_price(first_coordinate, &first).unwrap() - 110.0).abs() < 1e-10);
    assert!(
        (scale
            .coordinate_to_price(second_coordinate, &second)
            .unwrap()
            - 220.0)
            .abs()
            < 1e-10
    );
}

#[test]
fn one_shared_scale_maps_series_with_different_indexed_bases() {
    let first = PriceTransform::indexed_to_100(50.0).unwrap();
    let second = PriceTransform::indexed_to_100(100.0).unwrap();
    let first_bounds = first
        .transform_bounds(PriceRangeBounds::new(40.0, 60.0).unwrap())
        .unwrap();
    let second_bounds = second
        .transform_bounds(PriceRangeBounds::new(80.0, 120.0).unwrap())
        .unwrap();
    assert_eq!(first_bounds, second_bounds);

    let range = PriceScaleRange::from_bounds(first_bounds).unwrap();
    let scale = PriceScale::new(
        100.0,
        range,
        PriceScaleOptions::new(PriceScaleMode::IndexedTo100),
    )
    .unwrap();
    let first_coordinate = scale.price_to_coordinate(55.0, &first).unwrap();
    let second_coordinate = scale.price_to_coordinate(110.0, &second).unwrap();

    assert_eq!(first_coordinate, second_coordinate);
    assert!((scale.coordinate_to_price(first_coordinate, &first).unwrap() - 55.0).abs() < 1e-10);
    assert!(
        (scale
            .coordinate_to_price(second_coordinate, &second)
            .unwrap()
            - 110.0)
            .abs()
            < 1e-10
    );
}

#[test]
fn one_shared_scale_uses_a_common_logarithmic_formula_for_all_series() {
    let raw_bounds = PriceRangeBounds::new(0.000_001, 0.000_009).unwrap();
    let formula = LogarithmicFormula::for_range(raw_bounds);
    let transform = PriceTransform::logarithmic(formula);
    let logical_bounds = transform.transform_bounds(raw_bounds).unwrap();
    let range = PriceScaleRange::from_bounds(logical_bounds).unwrap();
    let scale = PriceScale::new(
        100.0,
        range,
        PriceScaleOptions::new(PriceScaleMode::Logarithmic).with_logarithmic_formula(formula),
    )
    .unwrap();

    for price in [1.0, 2.5, 10.0, 100.0, 999.0, 1_000.0] {
        let coordinate = scale.price_to_coordinate(price, &transform).unwrap();
        let actual = scale.coordinate_to_price(coordinate, &transform).unwrap();
        assert!((actual - price).abs() / price.max(1.0) < 1e-10);
    }
}

#[test]
fn degenerate_transformed_bounds_must_be_expanded_before_coordinate_mapping() {
    let bounds = PriceScaleRangeBounds::new(100.0, 100.0).unwrap();

    assert!(bounds.is_degenerate());
    assert_eq!(
        PriceScaleRange::from_bounds(bounds),
        Err(PriceScaleError::InvalidPriceRange)
    );
}
#[test]
fn logarithmic_scale_requires_one_shared_formula() {
    let range = logical_range(-4.0, 4.0);

    assert_eq!(
        PriceScale::new(
            100.0,
            range,
            PriceScaleOptions::new(PriceScaleMode::Logarithmic)
        )
        .err(),
        Some(PriceScaleError::MissingLogarithmicFormula)
    );
}

#[test]
fn logarithmic_scale_rejects_a_different_series_formula() {
    let raw_bounds = PriceRangeBounds::new(0.000_001, 0.000_009).unwrap();
    let shared_formula = LogarithmicFormula::for_range(raw_bounds);
    let different_formula =
        LogarithmicFormula::for_range(PriceRangeBounds::new(0.000_001, 0.000_09).unwrap());
    let transform = PriceTransform::logarithmic(different_formula);
    let logical_bounds = PriceTransform::logarithmic(shared_formula)
        .transform_bounds(raw_bounds)
        .unwrap();
    let range = PriceScaleRange::from_bounds(logical_bounds).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic)
        .with_logarithmic_formula(shared_formula);
    let scale = PriceScale::new(100.0, range, options).unwrap();

    assert_eq!(
        scale.price_to_coordinate(0.000_002, &transform),
        Err(PriceScaleError::MismatchedLogarithmicFormula)
    );
}

#[test]
fn non_logarithmic_scale_rejects_logarithmic_formula_options() {
    let formula = LogarithmicFormula::for_range(PriceRangeBounds::new(1.0, 10.0).unwrap());
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_logarithmic_formula(formula);

    assert_eq!(
        PriceScale::new(100.0, logical_range(0.0, 100.0), options).err(),
        Some(PriceScaleError::UnexpectedLogarithmicFormula)
    );
}
#[test]
fn shared_scale_rejects_invalid_logical_ranges() {
    assert_eq!(
        PriceScaleRange::new(1.0, 1.0),
        Err(PriceScaleError::InvalidPriceRange)
    );
    assert_eq!(
        PriceScaleRange::new(2.0, 1.0),
        Err(PriceScaleError::InvalidPriceRange)
    );
    assert_eq!(
        PriceScaleRange::new(f64::NAN, 1.0),
        Err(PriceScaleError::NonFinitePrice)
    );
    assert_eq!(
        PriceScaleRange::new(-f64::MAX, f64::MAX),
        Err(PriceScaleError::NonFiniteRangeSpan)
    );
}

#[test]
fn shared_scale_rejects_invalid_heights_and_internal_geometry() {
    let range = logical_range(0.0, 100.0);

    assert_eq!(
        PriceScale::new(f64::NAN, range, PriceScaleOptions::default()).err(),
        Some(PriceScaleError::NonFiniteHeight)
    );
    assert_eq!(
        PriceScale::new(0.0, range, PriceScaleOptions::default()).err(),
        Some(PriceScaleError::NonPositiveHeight)
    );
    assert_eq!(
        PriceScale::new(1.0, range, PriceScaleOptions::default()).err(),
        Some(PriceScaleError::InsufficientInternalHeight)
    );
}

#[test]
fn shared_scale_rejects_source_margins_that_leave_no_internal_height() {
    let source_margins = PriceScalePixelMargins::new(40.0, 40.0).unwrap();
    let options =
        PriceScaleOptions::new(PriceScaleMode::Normal).with_source_margins(source_margins);

    assert_eq!(
        PriceScale::new(100.0, logical_range(0.0, 100.0), options).err(),
        Some(PriceScaleError::InsufficientInternalHeight)
    );
}
#[test]
fn shared_scale_rejects_non_finite_coordinates_and_results() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::normal();

    assert_eq!(
        PriceCoordinate::new(f64::INFINITY),
        Err(PriceScaleError::NonFiniteCoordinate)
    );
    assert_eq!(
        scale.price_to_coordinate(f64::NAN, &transform),
        Err(PriceScaleError::NonFinitePrice)
    );
    assert_eq!(
        scale.price_to_coordinate(f64::MAX, &transform),
        Err(PriceScaleError::NonFiniteResult)
    );
}

#[test]
fn shared_scale_rejects_transforms_from_a_different_mode() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::percentage(100.0).unwrap();

    assert_eq!(
        scale.price_to_coordinate(110.0, &transform),
        Err(PriceScaleError::TransformModeMismatch)
    );
    assert_eq!(
        scale.coordinate_to_price(coordinate(50.0), &transform),
        Err(PriceScaleError::TransformModeMismatch)
    );
}
#[test]
fn exposes_shared_geometry_configuration() {
    let margins = PriceScaleMargins::new(0.15, 0.05).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_margins(margins)
        .with_inverted(true);
    let scale = PriceScale::new(200.0, logical_range(0.0, 100.0), options).unwrap();

    assert_eq!(scale.range(), logical_range(0.0, 100.0));
    assert_eq!(scale.mode(), PriceScaleMode::Normal);
    assert_eq!(scale.height(), 200.0);
    assert_eq!(scale.margins(), margins);
    assert!(scale.is_inverted());
}

#[test]
fn coordinate_conversion_extrapolates_outside_plot_bounds() {
    let scale = scale(logical_range(0.0, 100.0));
    let transform = PriceTransform::normal();
    let price = scale
        .coordinate_to_price(coordinate(-10.0), &transform)
        .unwrap();

    assert!(price > 100.0);
}
