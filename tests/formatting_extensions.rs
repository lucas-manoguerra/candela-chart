use candela_chart::formatting::{
    NumberFormat, PercentageFormatter, PriceFormatError, VolumeFormatter,
};

#[test]
fn percentage_formatter_matches_default_upstream_behavior() {
    let formatter = PercentageFormatter::new();
    assert_eq!(formatter.format(1.5).unwrap(), "1.50%");
    assert_eq!(formatter.format(0.0).unwrap(), "0.00%");
    assert_eq!(formatter.format(-1.5).unwrap(), "\u{2212}1.50%");
    assert_eq!(formatter.precision(), 2);
}

#[test]
fn percentage_formatter_supports_precision_and_number_symbols() {
    let formatter = PercentageFormatter::new()
        .with_precision(3)
        .unwrap()
        .with_number_format(NumberFormat::new(',', Some('.'), 3).unwrap());
    assert_eq!(formatter.format(1234.5).unwrap(), "1.234,500%");
    assert_eq!(formatter.precision(), 3);
}

#[test]
fn percentage_formatter_rejects_non_finite_values() {
    let formatter = PercentageFormatter::default();
    assert_eq!(
        formatter.format(f64::NAN),
        Err(PriceFormatError::NonFiniteValue)
    );
}

#[test]
fn percentage_tickmarks_keep_order_and_configured_precision() {
    let formatter = PercentageFormatter::new();
    assert_eq!(
        formatter.format_tickmarks(&[1.5, 0.25, -2.0]).unwrap(),
        ["1.50%", "0.25%", "\u{2212}2.00%"]
    );
}

#[test]
fn volume_formatter_matches_upstream_examples() {
    let formatter = VolumeFormatter::new(3).unwrap();
    let cases = [
        (1.0, "1"),
        (10.0, "10"),
        (100.0, "100"),
        (1_000.0, "1K"),
        (5_500.0, "5.5K"),
        (1_155_000.0, "1.155M"),
    ];

    for (volume, expected) in cases {
        assert_eq!(formatter.format(volume).unwrap(), expected);
    }
}

#[test]
fn volume_formatter_preserves_sign_and_trims_fractional_zeroes() {
    let formatter = VolumeFormatter::new(3).unwrap();
    assert_eq!(formatter.format(-5_500.0).unwrap(), "-5.5K");
    assert_eq!(formatter.format(-0.0).unwrap(), "0");
    assert_eq!(formatter.format(1_200.0).unwrap(), "1.2K");
}

#[test]
fn volume_formatter_handles_compact_unit_boundaries() {
    let formatter = VolumeFormatter::new(3).unwrap();
    let cases = [
        (994.0, "994"),
        (995.0, "0.995K"),
        (999_994.0, "999.994K"),
        (999_995.0, "1M"),
        (999_999_994.0, "1000M"),
        (999_999_995.0, "1B"),
        (999_999_999_994.0, "1000B"),
        (999_999_999_995.0, "1T"),
        (1_000_000_000_000_000.0, "1000T"),
    ];

    for (volume, expected) in cases {
        assert_eq!(formatter.format(volume).unwrap(), expected);
    }
}

#[test]
fn volume_formatter_rounds_to_requested_precision() {
    let formatter = VolumeFormatter::new(2).unwrap();
    assert_eq!(formatter.format(1.236).unwrap(), "1.24");
    assert_eq!(formatter.format(1_234.567).unwrap(), "1.23K");
    assert_eq!(
        VolumeFormatter::new(0).unwrap().format(1_234.0).unwrap(),
        "1K"
    );
}

#[test]
fn volume_formatter_uses_configured_decimal_separator() {
    let formatter = VolumeFormatter::new(3)
        .unwrap()
        .with_number_format(NumberFormat::new(',', None, 3).unwrap());
    assert_eq!(formatter.format(5_500.0).unwrap(), "5,5K");
    assert_eq!(formatter.format(1.25).unwrap(), "1,25");
}

#[test]
fn volume_formatter_rejects_invalid_precision_and_non_finite_values() {
    assert_eq!(
        VolumeFormatter::new(17),
        Err(PriceFormatError::InvalidPrecision)
    );
    let formatter = VolumeFormatter::new(3).unwrap();
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            formatter.format(value),
            Err(PriceFormatError::NonFiniteValue)
        );
    }
}

#[test]
fn volume_tickmarks_keep_order_and_configured_precision() {
    let formatter = VolumeFormatter::new(2).unwrap();
    assert_eq!(
        formatter
            .format_tickmarks(&[1.0, 5_500.0, -1_000_000.0])
            .unwrap(),
        ["1", "5.5K", "-1M"]
    );
}

proptest::proptest! {
    #[test]
    fn finite_volumes_produce_parseable_compact_values(value in -1.0e15_f64..1.0e15_f64) {
        let formatter = VolumeFormatter::new(3).unwrap();
        let formatted = formatter.format(value).unwrap();
        let numeric = formatted.trim_start_matches('-').trim_end_matches(['K', 'M', 'B', 'T']);
        let parsed = numeric.parse::<f64>().unwrap();
        proptest::prop_assert!(parsed.is_finite());
        if let Some((_, fraction)) = numeric.split_once('.') {
            proptest::prop_assert!(fraction.len() <= 3);
            proptest::prop_assert!(!fraction.ends_with('0'));
        }
    }
}
