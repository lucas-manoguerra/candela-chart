use candela_chart::scale::{
    LogarithmicFormula, PriceRangeBounds, PriceScaleError, PriceScaleRangeBounds, PriceTransform,
};

fn formula(min: f64, max: f64) -> LogarithmicFormula {
    LogarithmicFormula::for_range(PriceRangeBounds::new(min, max).unwrap())
}

#[test]
fn normal_transform_is_identity() {
    let transform = PriceTransform::normal();

    for price in [-100.0, 0.0, 1.25, 100.0] {
        assert_eq!(transform.to_logical(price).unwrap(), price);
        assert_eq!(transform.from_logical(price).unwrap(), price);
    }
}

#[test]
fn percentage_transform_maps_its_reference_to_zero() {
    let transform = PriceTransform::percentage(100.0).unwrap();

    assert_eq!(transform.to_logical(100.0).unwrap(), 0.0);
    assert!((transform.to_logical(110.0).unwrap() - 10.0).abs() < 1e-10);
    assert!((transform.from_logical(10.0).unwrap() - 110.0).abs() < 1e-10);
}

#[test]
fn percentage_transform_supports_negative_reference_values() {
    let transform = PriceTransform::percentage(-100.0).unwrap();

    assert_eq!(transform.to_logical(-100.0).unwrap(), 0.0);
    assert!((transform.to_logical(-90.0).unwrap() - 10.0).abs() < 1e-10);
    assert!((transform.from_logical(10.0).unwrap() + 90.0).abs() < 1e-10);
}

#[test]
fn indexed_transform_maps_positive_reference_to_one_hundred() {
    let transform = PriceTransform::indexed_to_100(50.0).unwrap();

    assert_eq!(transform.to_logical(50.0).unwrap(), 100.0);
    assert!((transform.to_logical(55.0).unwrap() - 110.0).abs() < 1e-10);
    assert!((transform.from_logical(110.0).unwrap() - 55.0).abs() < 1e-10);
}

#[test]
fn indexed_transform_preserves_signed_origin_for_negative_reference() {
    let transform = PriceTransform::indexed_to_100(-100.0).unwrap();

    assert_eq!(transform.to_logical(-100.0).unwrap(), -100.0);
    assert!((transform.to_logical(-90.0).unwrap() + 90.0).abs() < 1e-10);
    assert!((transform.from_logical(-90.0).unwrap() + 90.0).abs() < 1e-10);
}

#[test]
fn logarithmic_transform_round_trips_positive_prices() {
    let transform = PriceTransform::logarithmic(formula(1.0, 1_000.0));

    for price in [1.0, 2.5, 10.0, 100.0, 999.0, 1_000.0] {
        let logical = transform.to_logical(price).unwrap();
        let actual = transform.from_logical(logical).unwrap();
        assert!((actual - price).abs() / price.max(1.0) < 1e-10);
    }
}

#[test]
fn logarithmic_transform_round_trips_negative_prices() {
    let transform = PriceTransform::logarithmic(formula(-1_000.0, -1.0));

    for price in [-1_000.0, -100.0, -10.0, -1.0] {
        let logical = transform.to_logical(price).unwrap();
        let actual = transform.from_logical(logical).unwrap();
        assert!((actual - price).abs() / price.abs() < 1e-10);
    }
}

#[test]
fn logarithmic_transform_supports_ranges_crossing_zero() {
    let transform = PriceTransform::logarithmic(formula(-100.0, 100.0));

    for price in [-100.0, -1.0, -0.000_001, 0.0, 0.000_001, 1.0, 100.0] {
        let logical = transform.to_logical(price).unwrap();
        let actual = transform.from_logical(logical).unwrap();
        assert!((actual - price).abs() < 1e-9);
    }
}

#[test]
fn logarithmic_transform_adapts_offsets_for_small_ranges() {
    let transform = PriceTransform::logarithmic(formula(0.000_001, 0.000_009));

    for price in [0.000_001, 0.000_002, 0.000_005, 0.000_009] {
        let logical = transform.to_logical(price).unwrap();
        let actual = transform.from_logical(logical).unwrap();
        assert!((actual - price).abs() / price < 1e-9);
    }
}

#[test]
fn logarithmic_transform_maps_near_zero_to_zero() {
    let transform = PriceTransform::logarithmic(formula(-1.0, 1.0));

    assert_eq!(transform.to_logical(1.0e-16).unwrap(), 0.0);
    assert_eq!(transform.to_logical(0.0).unwrap(), 0.0);
    assert_eq!(transform.from_logical(0.0).unwrap(), 0.0);
}

#[test]
fn logarithmic_formula_uses_default_offsets_for_wide_ranges() {
    let formula = formula(1.0, 1_000.0);

    assert_eq!(formula.logical_offset(), 4.0);
    assert_eq!(formula.coordinate_offset(), 0.0001);
}

#[test]
fn logarithmic_formula_adapts_offsets_for_narrow_ranges() {
    let formula = formula(0.000_001, 0.000_009);

    assert_eq!(formula.logical_offset(), 10.0);
    assert!((formula.coordinate_offset() - 1.0e-10).abs() < 1e-20);
}

#[test]
fn transform_bounds_preserves_order_for_all_modes() {
    let raw = PriceRangeBounds::new(80.0, 120.0).unwrap();
    let percentage = PriceTransform::percentage(100.0).unwrap();
    let indexed = PriceTransform::indexed_to_100(100.0).unwrap();
    let logarithmic = PriceTransform::logarithmic(formula(80.0, 120.0));

    for transform in [percentage, indexed, logarithmic, PriceTransform::normal()] {
        let bounds = transform.transform_bounds(raw).unwrap();
        assert!(bounds.min() < bounds.max());
    }
}

#[test]
fn transform_bounds_preserves_degenerate_ranges() {
    let raw = PriceRangeBounds::new(100.0, 100.0).unwrap();
    let transform = PriceTransform::percentage(100.0).unwrap();
    let bounds = transform.transform_bounds(raw).unwrap();

    assert_eq!(bounds.min(), 0.0);
    assert_eq!(bounds.max(), 0.0);
    assert!(bounds.is_degenerate());
}

#[test]
fn transformed_bounds_merge_across_series_in_logical_space() {
    let first = PriceScaleRangeBounds::new(-10.0, 5.0).unwrap();
    let second = PriceScaleRangeBounds::new(-2.0, 20.0).unwrap();
    let merged = first.merge(second).unwrap();

    assert_eq!(merged.min(), -10.0);
    assert_eq!(merged.max(), 20.0);
}

#[test]
fn transformed_bounds_reject_non_finite_and_overflowing_values() {
    assert_eq!(
        PriceScaleRangeBounds::new(f64::NAN, 1.0),
        Err(PriceScaleError::NonFiniteResult)
    );
    assert_eq!(
        PriceScaleRangeBounds::new(-f64::MAX, f64::MAX),
        Err(PriceScaleError::NonFiniteRangeSpan)
    );
}
#[test]
fn relative_transforms_reject_zero_and_non_finite_bases() {
    assert_eq!(
        PriceTransform::percentage(0.0),
        Err(PriceScaleError::InvalidBaseValue)
    );
    assert_eq!(
        PriceTransform::indexed_to_100(f64::NAN),
        Err(PriceScaleError::InvalidBaseValue)
    );
}

#[test]
fn transforms_reject_non_finite_prices_and_overflowing_results() {
    let normal = PriceTransform::normal();
    assert_eq!(
        normal.to_logical(f64::NAN),
        Err(PriceScaleError::NonFinitePrice)
    );

    let percentage = PriceTransform::percentage(1.0).unwrap();
    assert_eq!(
        percentage.to_logical(f64::MAX),
        Err(PriceScaleError::NonFiniteResult)
    );

    let logarithmic = PriceTransform::logarithmic(formula(1.0, 10.0));
    assert_eq!(
        logarithmic.from_logical(1.0e308),
        Err(PriceScaleError::NonFiniteResult)
    );
}
