use candela_chart::scale::{
    PriceCoordinate, PriceRange, PriceScale, PriceScaleError, PriceScaleMargins, PriceScaleMode,
    PriceScaleOptions,
};

fn range() -> PriceRange {
    PriceRange::new(0.0, 100.0).unwrap()
}

fn scale(mode: PriceScaleMode) -> PriceScale {
    PriceScale::new(100.0, range(), PriceScaleOptions::new(mode)).unwrap()
}

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

#[test]
fn price_range_accepts_finite_increasing_endpoints() {
    let range = PriceRange::new(-12.5, 42.0).unwrap();

    assert_eq!(range.min(), -12.5);
    assert_eq!(range.max(), 42.0);
    assert_eq!(range.span(), 54.5);
}

#[test]
fn price_range_rejects_non_finite_endpoints() {
    assert_eq!(
        PriceRange::new(f64::NAN, 1.0),
        Err(PriceScaleError::NonFinitePrice)
    );
    assert_eq!(
        PriceRange::new(0.0, f64::INFINITY),
        Err(PriceScaleError::NonFinitePrice)
    );
}

#[test]
fn price_range_rejects_reversed_equal_and_overflowing_spans() {
    assert_eq!(
        PriceRange::new(2.0, 1.0),
        Err(PriceScaleError::InvalidPriceRange)
    );
    assert_eq!(
        PriceRange::new(1.0, 1.0),
        Err(PriceScaleError::InvalidPriceRange)
    );
    assert_eq!(
        PriceRange::new(-f64::MAX, f64::MAX),
        Err(PriceScaleError::NonFiniteRangeSpan)
    );
}

#[test]
fn margins_accept_valid_proportions() {
    let margins = PriceScaleMargins::new(0.25, 0.15).unwrap();

    assert_eq!(margins.top(), 0.25);
    assert_eq!(margins.bottom(), 0.15);
}

#[test]
fn margins_reject_non_finite_negative_and_full_height_values() {
    assert_eq!(
        PriceScaleMargins::new(f64::NAN, 0.1),
        Err(PriceScaleError::NonFiniteMargins)
    );
    assert_eq!(
        PriceScaleMargins::new(-0.1, 0.1),
        Err(PriceScaleError::InvalidMargins)
    );
    assert_eq!(
        PriceScaleMargins::new(0.6, 0.4),
        Err(PriceScaleError::InvalidMargins)
    );
}

#[test]
fn default_options_use_normal_mode_and_standard_margins() {
    let options = PriceScaleOptions::default();

    assert_eq!(options.mode(), PriceScaleMode::Normal);
    assert_eq!(options.margins(), PriceScaleMargins::default());
    assert!(!options.is_inverted());
    assert_eq!(options.base_value(), None);
}

#[test]
fn normal_scale_maps_range_endpoints_into_margin_boundaries() {
    let scale = scale(PriceScaleMode::Normal);

    assert!((scale.price_to_coordinate(0.0).unwrap().get() - 89.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0).unwrap().get() - 20.0).abs() < 1e-10);
}

#[test]
fn normal_scale_round_trips_prices_inside_the_visible_range() {
    let scale = scale(PriceScaleMode::Normal);

    for price in [0.0, 1.0, 12.5, 50.0, 99.0, 100.0] {
        let coordinate = scale.price_to_coordinate(price).unwrap();
        let actual = scale.coordinate_to_price(coordinate).unwrap();
        assert!((actual - price).abs() < 1e-10);
    }
}

#[test]
fn normal_scale_extrapolates_prices_outside_the_visible_range() {
    let scale = scale(PriceScaleMode::Normal);

    let below = scale.price_to_coordinate(-10.0).unwrap();
    let above = scale.price_to_coordinate(110.0).unwrap();

    assert!(below.get() > 89.0);
    assert!(above.get() < 20.0);
    assert!((scale.coordinate_to_price(below).unwrap() + 10.0).abs() < 1e-10);
}

#[test]
fn inverted_scale_reverses_vertical_direction_and_swaps_margin_placement() {
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_inverted(true);
    let scale = PriceScale::new(100.0, range(), options).unwrap();

    assert!((scale.price_to_coordinate(0.0).unwrap().get() - 20.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0).unwrap().get() - 89.0).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(42.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() - 42.0).abs() < 1e-10);
    assert!(scale.is_inverted());
}

#[test]
fn custom_margins_are_applied_to_the_plot_height() {
    let margins = PriceScaleMargins::new(0.1, 0.2).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(margins);
    let scale = PriceScale::new(100.0, range(), options).unwrap();

    assert!((scale.price_to_coordinate(0.0).unwrap().get() - 79.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0).unwrap().get() - 10.0).abs() < 1e-10);
}

#[test]
fn custom_margins_can_remove_empty_space_from_both_edges() {
    let margins = PriceScaleMargins::new(0.0, 0.0).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(margins);
    let scale = PriceScale::new(101.0, range(), options).unwrap();

    assert!((scale.price_to_coordinate(0.0).unwrap().get() - 100.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(100.0).unwrap().get()).abs() < 1e-10);
}

#[test]
fn percentage_mode_uses_the_configured_reference_value() {
    let options = PriceScaleOptions::new(PriceScaleMode::Percentage).with_base_value(100.0);
    let scale = PriceScale::new(100.0, PriceRange::new(80.0, 120.0).unwrap(), options).unwrap();

    assert!((scale.logical_range().0 + 20.0).abs() < 1e-10);
    assert!((scale.logical_range().1 - 20.0).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(110.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() - 110.0).abs() < 1e-10);
}

#[test]
fn percentage_mode_supports_negative_reference_values() {
    let options = PriceScaleOptions::new(PriceScaleMode::Percentage).with_base_value(-100.0);
    let scale = PriceScale::new(100.0, PriceRange::new(-120.0, -80.0).unwrap(), options).unwrap();

    assert!((scale.logical_range().0 + 20.0).abs() < 1e-10);
    assert!((scale.logical_range().1 - 20.0).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(-90.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() + 90.0).abs() < 1e-10);
}

#[test]
fn indexed_mode_starts_at_positive_one_hundred() {
    let options = PriceScaleOptions::new(PriceScaleMode::IndexedTo100).with_base_value(50.0);
    let scale = PriceScale::new(100.0, PriceRange::new(40.0, 60.0).unwrap(), options).unwrap();

    assert!((scale.price_to_coordinate(50.0).unwrap().get() - 54.5).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(55.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() - 55.0).abs() < 1e-10);
}

#[test]
fn indexed_mode_preserves_negative_reference_value_sign_convention() {
    let options = PriceScaleOptions::new(PriceScaleMode::IndexedTo100).with_base_value(-100.0);
    let scale = PriceScale::new(100.0, PriceRange::new(-120.0, -80.0).unwrap(), options).unwrap();

    assert!((scale.logical_range().0 + 120.0).abs() < 1e-10);
    assert!((scale.logical_range().1 + 80.0).abs() < 1e-10);
    assert!((scale.price_to_coordinate(-100.0).unwrap().get() - 54.5).abs() < 1e-10);
    let coordinate = scale.price_to_coordinate(-90.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() + 90.0).abs() < 1e-10);
}

#[test]
fn logarithmic_mode_round_trips_positive_prices() {
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic);
    let scale = PriceScale::new(100.0, PriceRange::new(1.0, 1_000.0).unwrap(), options).unwrap();

    for price in [1.0_f64, 2.5, 10.0, 100.0, 999.0, 1_000.0] {
        let coordinate = scale.price_to_coordinate(price).unwrap();
        let actual = scale.coordinate_to_price(coordinate).unwrap();
        assert!((actual - price).abs() / price.max(1.0) < 1e-10);
    }
}

#[test]
fn logarithmic_mode_round_trips_negative_prices() {
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic);
    let scale = PriceScale::new(100.0, PriceRange::new(-1_000.0, -1.0).unwrap(), options).unwrap();

    for price in [-1_000.0_f64, -100.0, -10.0, -1.0] {
        let coordinate = scale.price_to_coordinate(price).unwrap();
        let actual = scale.coordinate_to_price(coordinate).unwrap();
        assert!((actual - price).abs() / price.abs() < 1e-10);
    }
}

#[test]
fn logarithmic_mode_supports_ranges_crossing_zero() {
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic);
    let scale = PriceScale::new(100.0, PriceRange::new(-100.0, 100.0).unwrap(), options).unwrap();

    for price in [-100.0, -1.0, -0.000_001, 0.0, 0.000_001, 1.0, 100.0] {
        let coordinate = scale.price_to_coordinate(price).unwrap();
        let actual = scale.coordinate_to_price(coordinate).unwrap();
        assert!((actual - price).abs() < 1e-9);
    }
}

#[test]
fn logarithmic_mode_adapts_offsets_for_small_price_ranges() {
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic);
    let scale = PriceScale::new(
        100.0,
        PriceRange::new(0.000_001, 0.000_009).unwrap(),
        options,
    )
    .unwrap();

    for price in [0.000_001, 0.000_002, 0.000_005, 0.000_009] {
        let coordinate = scale.price_to_coordinate(price).unwrap();
        let actual = scale.coordinate_to_price(coordinate).unwrap();
        assert!((actual - price).abs() / price < 1e-9);
    }
}

#[test]
fn logarithmic_mode_maps_near_zero_values_to_the_zero_logical_coordinate() {
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic);
    let scale = PriceScale::new(100.0, PriceRange::new(-1.0, 1.0).unwrap(), options).unwrap();

    assert_eq!(
        scale.price_to_coordinate(1.0e-16).unwrap(),
        scale.price_to_coordinate(0.0).unwrap()
    );
}

#[test]
fn logarithmic_inverse_rejects_exponent_overflow() {
    let scale = scale(PriceScaleMode::Logarithmic);

    assert_eq!(
        scale.coordinate_to_price(coordinate(1.0e308)),
        Err(PriceScaleError::NonFiniteResult)
    );
}
#[test]
fn coordinate_conversion_extrapolates_outside_plot_bounds() {
    let scale = scale(PriceScaleMode::Normal);
    let price = scale.coordinate_to_price(coordinate(-10.0)).unwrap();

    assert!(price > 100.0);
}

#[test]
fn rejects_missing_or_zero_base_values_for_relative_modes() {
    assert_eq!(
        PriceScale::new(
            100.0,
            range(),
            PriceScaleOptions::new(PriceScaleMode::Percentage)
        )
        .err(),
        Some(PriceScaleError::MissingBaseValue)
    );
    assert_eq!(
        PriceScale::new(
            100.0,
            range(),
            PriceScaleOptions::new(PriceScaleMode::IndexedTo100).with_base_value(0.0)
        )
        .err(),
        Some(PriceScaleError::InvalidBaseValue)
    );
}

#[test]
fn rejects_non_finite_base_values() {
    assert_eq!(
        PriceScale::new(
            100.0,
            range(),
            PriceScaleOptions::new(PriceScaleMode::Percentage).with_base_value(f64::NAN)
        )
        .err(),
        Some(PriceScaleError::InvalidBaseValue)
    );
}

#[test]
fn rejects_invalid_heights_and_insufficient_internal_height() {
    assert_eq!(
        PriceScale::new(f64::NAN, range(), PriceScaleOptions::default()).err(),
        Some(PriceScaleError::NonFiniteHeight)
    );
    assert_eq!(
        PriceScale::new(0.0, range(), PriceScaleOptions::default()).err(),
        Some(PriceScaleError::NonPositiveHeight)
    );
    assert_eq!(
        PriceScale::new(1.0, range(), PriceScaleOptions::default()).err(),
        Some(PriceScaleError::InsufficientInternalHeight)
    );
}

#[test]
fn rejects_non_finite_price_inputs_and_coordinates() {
    let scale = scale(PriceScaleMode::Normal);

    assert_eq!(
        scale.price_to_coordinate(f64::NAN),
        Err(PriceScaleError::NonFinitePrice)
    );
    assert_eq!(
        PriceCoordinate::new(f64::INFINITY),
        Err(PriceScaleError::NonFiniteCoordinate)
    );
}

#[test]
fn rejects_non_finite_transform_results() {
    let options = PriceScaleOptions::new(PriceScaleMode::Percentage).with_base_value(1.0);
    let scale = PriceScale::new(100.0, range(), options).unwrap();

    assert_eq!(
        scale.price_to_coordinate(f64::MAX),
        Err(PriceScaleError::NonFiniteResult)
    );
}

#[test]
fn exposes_immutable_scale_configuration() {
    let margins = PriceScaleMargins::new(0.15, 0.05).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_margins(margins)
        .with_inverted(true);
    let scale = PriceScale::new(200.0, range(), options).unwrap();

    assert_eq!(scale.range(), range());
    assert_eq!(scale.mode(), PriceScaleMode::Normal);
    assert_eq!(scale.height(), 200.0);
    assert_eq!(scale.margins(), margins);
    let coordinate = scale.price_to_coordinate(42.0).unwrap();
    assert!((scale.coordinate_to_price(coordinate).unwrap() - 42.0).abs() < 1e-10);
    assert!(scale.is_inverted());
}
