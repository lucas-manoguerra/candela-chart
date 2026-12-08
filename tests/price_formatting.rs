use candela_chart::formatting::{NumberFormat, PriceFormatError, PriceFormatter};

#[test]
fn infers_decimal_precision_from_minimum_movement() {
    let cases = [
        (1.0, 0),
        (5.0, 0),
        (0.5, 1),
        (0.05, 2),
        (0.25, 2),
        (0.125, 3),
    ];

    for (min_move, precision) in cases {
        assert_eq!(
            PriceFormatter::new(min_move).unwrap().precision(),
            precision
        );
    }
}

#[test]
fn rounds_prices_to_the_nearest_minimum_movement() {
    let formatter = PriceFormatter::new(0.05).unwrap();
    assert_eq!(formatter.format(1.126).unwrap(), "1.15");
    assert_eq!(formatter.format(1.124).unwrap(), "1.10");
    assert_eq!(formatter.format(-1.126).unwrap(), "\u{2212}1.15");

    let integer_step = PriceFormatter::new(5.0).unwrap();
    assert_eq!(integer_step.format(12.6).unwrap(), "15");
    assert_eq!(integer_step.format(-12.6).unwrap(), "\u{2212}15");
}

#[test]
fn precision_override_adds_trailing_zeroes() {
    let formatter = PriceFormatter::new(0.05)
        .unwrap()
        .with_precision(4)
        .unwrap();
    assert_eq!(formatter.format(12.3).unwrap(), "12.3000");
    assert_eq!(formatter.precision(), 4);
}

#[test]
fn rejects_precision_that_cannot_represent_minimum_movement() {
    let result = PriceFormatter::new(0.05).unwrap().with_precision(1);
    assert_eq!(result, Err(PriceFormatError::PrecisionBelowMinMove));
    assert_eq!(
        PriceFormatter::new(1e-17),
        Err(PriceFormatError::UnsupportedMinMovePrecision)
    );
}

#[test]
fn rejects_invalid_minimum_movement_and_non_finite_prices() {
    for min_move in [0.0, -0.01, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PriceFormatter::new(min_move),
            Err(PriceFormatError::InvalidMinMove)
        );
    }

    let formatter = PriceFormatter::new(0.01).unwrap();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            formatter.format(value),
            Err(PriceFormatError::NonFiniteValue)
        );
    }
}

#[test]
fn formats_zero_without_a_negative_sign() {
    let formatter = PriceFormatter::new(0.01).unwrap();
    assert_eq!(formatter.format(-0.0).unwrap(), "0.00");
    assert_eq!(formatter.format(-0.001).unwrap(), "0.00");
}

#[test]
fn applies_explicit_decimal_and_grouping_separators() {
    let number_format = NumberFormat::new(',', Some('.'), 3).unwrap();
    let formatter = PriceFormatter::new(0.01)
        .unwrap()
        .with_number_format(number_format);

    assert_eq!(formatter.format(1_234_567.8).unwrap(), "1.234.567,80");
    assert_eq!(formatter.format(-1_234.5).unwrap(), "\u{2212}1.234,50");
}

#[test]
fn validates_number_format_separators_and_grouping_size() {
    assert_eq!(
        NumberFormat::new('.', Some('.'), 3),
        Err(PriceFormatError::AmbiguousSeparators)
    );
    assert_eq!(
        NumberFormat::new('1', None, 3),
        Err(PriceFormatError::InvalidSeparator)
    );
    assert_eq!(
        NumberFormat::new('.', Some(','), 0),
        Err(PriceFormatError::InvalidGroupingSize)
    );
    assert_eq!(
        NumberFormat::new('.', Some('\u{2212}'), 3),
        Err(PriceFormatError::InvalidSeparator)
    );
    assert_eq!(
        PriceFormatter::new(0.01).unwrap().with_precision(17),
        Err(PriceFormatError::InvalidPrecision)
    );
}

#[test]
fn supports_large_finite_prices_without_integer_casts() {
    let formatter = PriceFormatter::new(0.01).unwrap();
    assert_eq!(formatter.format(1e20).unwrap(), "100000000000000000000.00");
}

#[test]
fn matches_upstream_minimum_movement_rounding_regressions() {
    let unit_step = PriceFormatter::new(1.0).unwrap();
    assert_eq!(unit_step.format(12.4).unwrap(), "12");
    assert_eq!(unit_step.format(12.6).unwrap(), "13");
    assert_eq!(unit_step.format(99.9).unwrap(), "100");
    assert_eq!(unit_step.format(-12.6).unwrap(), "\u{2212}13");

    let five_step = PriceFormatter::new(5.0).unwrap();
    assert_eq!(five_step.format(12.4).unwrap(), "10");
    assert_eq!(five_step.format(12.6).unwrap(), "15");
    assert_eq!(five_step.format(14.9).unwrap(), "15");

    let two_step = PriceFormatter::new(2.0).unwrap().with_precision(1).unwrap();
    assert_eq!(two_step.format(12.9).unwrap(), "12.0");
    assert_eq!(two_step.format(13.1).unwrap(), "14.0");
}

#[test]
fn formats_tickmarks_in_input_order_with_shared_precision() {
    let formatter = PriceFormatter::new(0.01).unwrap();
    assert_eq!(
        formatter.format_tickmarks(&[1.0, 1.5, -2.25]).unwrap(),
        ["1.00", "1.50", "\u{2212}2.25"]
    );
    assert_eq!(
        formatter.format_tickmarks(&[1.0, f64::NAN]),
        Err(PriceFormatError::NonFiniteValue)
    );
}

proptest::proptest! {
    #[test]
    fn finite_prices_format_to_values_on_the_minimum_movement_grid(value in -1.0e6_f64..1.0e6_f64) {
        let formatter = PriceFormatter::new(0.05).unwrap();
        let formatted = formatter.format(value).unwrap().replace('\u{2212}', "-");
        let parsed = formatted.parse::<f64>().unwrap();
        let movement_units = parsed / 0.05;
        proptest::prop_assert!(parsed.is_finite());
        proptest::prop_assert!((movement_units - movement_units.round()).abs() < 1.0e-3);
    }
}
