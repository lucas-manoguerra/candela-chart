use candela_chart::formatting::{
    LocaleProfile, NumberFormat, PercentageFormatter, PriceFormatError, PriceFormatter,
    VolumeFormatter,
};

#[test]
fn resolves_supported_locale_tags_case_insensitively() {
    let cases = [
        ("en-US", LocaleProfile::EnUs),
        ("ES-ar", LocaleProfile::EsAr),
        ("es_ES", LocaleProfile::EsEs),
        ("de-de", LocaleProfile::DeDe),
        ("hi-IN", LocaleProfile::HiIn),
    ];

    for (tag, expected) in cases {
        assert_eq!(LocaleProfile::from_tag(tag), Some(expected));
        assert_eq!(LocaleProfile::from_tag(expected.tag()), Some(expected));
    }
}

#[test]
fn unsupported_locale_tags_do_not_fall_back_implicitly() {
    for tag in ["", "es", "en-GB", "pt-BR", "unknown"] {
        assert_eq!(LocaleProfile::from_tag(tag), None);
    }
}

#[test]
fn western_locale_profiles_format_decimal_and_grouping_symbols() {
    let cases = [
        (LocaleProfile::EnUs, "1,234,567.89"),
        (LocaleProfile::EsAr, "1.234.567,89"),
        (LocaleProfile::EsEs, "1.234.567,89"),
        (LocaleProfile::DeDe, "1.234.567,89"),
    ];

    for (locale, expected) in cases {
        let formatter = PriceFormatter::new(0.01).unwrap().with_locale(locale);
        assert_eq!(formatter.format(1_234_567.89).unwrap(), expected);
    }
}

#[test]
fn indian_locale_profile_uses_primary_three_secondary_two_grouping() {
    let formatter = PriceFormatter::new(0.01)
        .unwrap()
        .with_locale(LocaleProfile::HiIn);
    assert_eq!(formatter.format(123_456_789.25).unwrap(), "12,34,56,789.25");
    assert_eq!(
        formatter.format(-12_345_678.9).unwrap(),
        "\u{2212}1,23,45,678.90"
    );
}

#[test]
fn number_format_supports_independent_primary_and_secondary_group_sizes() {
    let format = NumberFormat::new_with_grouping_sizes('.', Some(','), 3, 2).unwrap();
    assert_eq!(format.grouping_size(), 3);
    assert_eq!(format.secondary_grouping_size(), 2);
    assert_eq!(
        PriceFormatter::new(0.01)
            .unwrap()
            .with_number_format(format)
            .format(12_345_678.9)
            .unwrap(),
        "1,23,45,678.90"
    );
}

#[test]
fn validates_both_group_sizes() {
    for (primary, secondary) in [(0, 3), (3, 0), (10, 2), (2, 10)] {
        assert_eq!(
            NumberFormat::new_with_grouping_sizes('.', Some(','), primary, secondary),
            Err(PriceFormatError::InvalidGroupingSize)
        );
    }
}

#[test]
fn locale_profiles_are_shared_by_price_percentage_and_volume_formatters() {
    let locale = LocaleProfile::EsAr;
    assert_eq!(
        PriceFormatter::new(0.01)
            .unwrap()
            .with_locale(locale)
            .format(1_234.5)
            .unwrap(),
        "1.234,50"
    );
    assert_eq!(
        PercentageFormatter::new()
            .with_locale(locale)
            .format(1_234.5)
            .unwrap(),
        "1.234,50%"
    );
    assert_eq!(
        VolumeFormatter::new(3)
            .unwrap()
            .with_locale(locale)
            .format(5_500.0)
            .unwrap(),
        "5,5K"
    );
}

#[test]
fn locale_formatters_preserve_volume_sign_and_tickmark_order() {
    let formatter = VolumeFormatter::new(2)
        .unwrap()
        .with_locale(LocaleProfile::DeDe);
    assert_eq!(
        formatter
            .format_tickmarks(&[1_000.0, -5_500.0, 1_250_000.0])
            .unwrap(),
        ["1K", "-5,5K", "1,25M"]
    );
}

#[test]
fn custom_number_format_keeps_legacy_uniform_grouping_behavior() {
    let format = NumberFormat::new(',', Some('.'), 3).unwrap();
    assert_eq!(format.grouping_size(), 3);
    assert_eq!(format.secondary_grouping_size(), 3);
    assert_eq!(
        PriceFormatter::new(0.01)
            .unwrap()
            .with_number_format(format)
            .format(1_234_567.8)
            .unwrap(),
        "1.234.567,80"
    );
}

#[test]
fn explicit_number_format_overrides_the_locale_when_applied_later() {
    let formatter = PriceFormatter::new(0.01)
        .unwrap()
        .with_locale(LocaleProfile::EsAr)
        .with_number_format(NumberFormat::new('.', Some('\u{202f}'), 3).unwrap());
    assert_eq!(
        formatter.format(1_234_567.89).unwrap(),
        "1\u{202f}234\u{202f}567.89"
    );
}

#[test]
fn locale_tag_resolution_trims_surrounding_whitespace() {
    assert_eq!(
        LocaleProfile::from_tag("  es_AR  "),
        Some(LocaleProfile::EsAr)
    );
}
