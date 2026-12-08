use candela_chart::scale::{
    LogarithmicFormula, PriceRangeBounds, PriceScale, PriceScaleAutoRange, PriceScaleError,
    PriceScaleMargins, PriceScaleMode, PriceScalePixelMargins, PriceScaleSourceRange,
    PriceTransform,
};

fn bounds(min: f64, max: f64) -> PriceRangeBounds {
    PriceRangeBounds::new(min, max).unwrap()
}

fn source(
    min: f64,
    max: f64,
    base_value: Option<f64>,
    above: f64,
    below: f64,
) -> PriceScaleSourceRange {
    PriceScaleSourceRange::new(
        bounds(min, max),
        base_value,
        PriceScalePixelMargins::new(above, below).unwrap(),
    )
}

#[test]
fn normal_mode_merges_raw_ranges_and_maximum_source_margins() {
    let sources = [
        source(10.0, 20.0, None, 2.0, 5.0),
        source(-5.0, 40.0, None, 4.0, 3.0),
    ];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 0.01, 6.0)
        .unwrap()
        .unwrap();

    assert_eq!(result.range().min(), -5.0);
    assert_eq!(result.range().max(), 40.0);
    assert_eq!(
        result.source_margins(),
        PriceScalePixelMargins::new(6.0, 6.0).unwrap()
    );
    assert_eq!(
        result.transform_for_series(None).unwrap(),
        PriceTransform::normal()
    );
}

#[test]
fn percentage_mode_transforms_each_series_using_its_own_reference() {
    let sources = [
        source(80.0, 120.0, Some(100.0), 1.0, 2.0),
        source(160.0, 240.0, Some(200.0), 3.0, 1.0),
    ];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Percentage, &sources, 0.01, 0.0)
        .unwrap()
        .unwrap();

    assert_eq!(result.range().min(), -20.0);
    assert_eq!(result.range().max(), 20.0);
    assert_eq!(
        result.transform_for_series(Some(100.0)).unwrap(),
        PriceTransform::percentage(100.0).unwrap()
    );
    assert_eq!(
        result.transform_for_series(Some(200.0)).unwrap(),
        PriceTransform::percentage(200.0).unwrap()
    );
}

#[test]
fn indexed_mode_transforms_each_series_using_its_own_reference() {
    let sources = [
        source(40.0, 60.0, Some(50.0), 0.0, 0.0),
        source(80.0, 120.0, Some(100.0), 0.0, 0.0),
    ];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::IndexedTo100, &sources, 1.0, 0.0)
        .unwrap()
        .unwrap();

    assert_eq!(result.range().min(), 80.0);
    assert_eq!(result.range().max(), 120.0);
}

#[test]
fn logarithmic_mode_uses_one_formula_derived_from_the_combined_raw_range() {
    let sources = [
        source(0.000_001, 0.000_009, None, 0.0, 0.0),
        source(0.000_002, 0.000_09, None, 0.0, 0.0),
    ];
    let raw = bounds(0.000_001, 0.000_09);
    let expected_formula = LogarithmicFormula::for_range(raw);

    let result =
        PriceScaleAutoRange::calculate(PriceScaleMode::Logarithmic, &sources, 0.000_001, 0.0)
            .unwrap()
            .unwrap();

    assert_eq!(result.logarithmic_formula(), Some(expected_formula));
    assert_eq!(
        result
            .scale_options(PriceScaleMargins::default(), false)
            .logarithmic_formula(),
        Some(expected_formula)
    );
    assert_eq!(
        result.transform_for_series(None).unwrap(),
        PriceTransform::logarithmic(expected_formula)
    );
}

#[test]
fn degenerate_normal_range_expands_by_five_minimum_moves_on_each_side() {
    let sources = [source(100.0, 100.0, None, 0.0, 0.0)];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 0.01, 0.0)
        .unwrap()
        .unwrap();

    assert!((result.range().min() - 99.95).abs() < 1e-10);
    assert!((result.range().max() - 100.05).abs() < 1e-10);
}

#[test]
fn degenerate_normal_range_uses_relative_headroom_at_large_magnitudes() {
    let sources = [source(1.0e12, 1.0e12, None, 0.0, 0.0)];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 1.0e-8, 0.0)
        .unwrap()
        .unwrap();

    assert!((result.range().span() - 0.02).abs() < 0.001);
}

#[test]
fn degenerate_percentage_range_expands_in_logical_space() {
    let sources = [source(100.0, 100.0, Some(100.0), 0.0, 0.0)];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Percentage, &sources, 1.0, 0.0)
        .unwrap()
        .unwrap();

    assert_eq!(result.range().min(), -5.0);
    assert_eq!(result.range().max(), 5.0);
}

#[test]
fn degenerate_logarithmic_range_expands_in_raw_space_and_recomputes_formula() {
    let sources = [source(100.0, 100.0, None, 0.0, 0.0)];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Logarithmic, &sources, 0.01, 0.0)
        .unwrap()
        .unwrap();

    let expanded_raw = bounds(99.95, 100.05);
    let expected_formula = LogarithmicFormula::for_range(expanded_raw);
    let expected_bounds = PriceTransform::logarithmic(expected_formula)
        .transform_bounds(expanded_raw)
        .unwrap();

    assert_eq!(result.logarithmic_formula(), Some(expected_formula));
    assert_eq!(
        result
            .scale_options(PriceScaleMargins::default(), false)
            .logarithmic_formula(),
        Some(expected_formula)
    );
    assert!((result.range().min() - expected_bounds.min()).abs() < 1e-10);
    assert!((result.range().max() - expected_bounds.max()).abs() < 1e-10);
}

#[test]
fn source_and_edge_mark_margins_are_merged_by_maximum() {
    let sources = [
        source(10.0, 20.0, None, 2.0, 8.0),
        source(12.0, 25.0, None, 5.0, 3.0),
    ];

    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 0.01, 6.0)
        .unwrap()
        .unwrap();

    assert_eq!(
        result.source_margins(),
        PriceScalePixelMargins::new(6.0, 8.0).unwrap()
    );
}

#[test]
fn result_builds_matching_scale_options_and_source_transforms() {
    let sources = [source(80.0, 120.0, Some(100.0), 4.0, 6.0)];
    let result = PriceScaleAutoRange::calculate(PriceScaleMode::Percentage, &sources, 0.01, 0.0)
        .unwrap()
        .unwrap();

    let options = result.scale_options(PriceScaleMargins::default(), true);
    let scale = PriceScale::new(200.0, result.range(), options).unwrap();

    assert_eq!(scale.mode(), PriceScaleMode::Percentage);
    assert!(scale.is_inverted());
    assert_eq!(
        scale.source_margins(),
        PriceScalePixelMargins::new(4.0, 6.0).unwrap()
    );
}

#[test]
fn empty_sources_return_no_autoscale_result() {
    assert_eq!(
        PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &[], 0.01, 0.0).unwrap(),
        None
    );
}

#[test]
fn relative_modes_require_a_reference_value_for_every_source() {
    let sources = [source(80.0, 120.0, None, 0.0, 0.0)];

    assert_eq!(
        PriceScaleAutoRange::calculate(PriceScaleMode::Percentage, &sources, 0.01, 0.0),
        Err(PriceScaleError::InvalidBaseValue)
    );
}

#[test]
fn autoscale_rejects_invalid_min_move_and_edge_mark_padding() {
    let sources = [source(10.0, 20.0, None, 0.0, 0.0)];

    assert_eq!(
        PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 0.0, 0.0),
        Err(PriceScaleError::InvalidMinMove)
    );
    assert_eq!(
        PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, f64::NAN, 0.0),
        Err(PriceScaleError::InvalidMinMove)
    );
    assert_eq!(
        PriceScaleAutoRange::calculate(PriceScaleMode::Normal, &sources, 0.01, -1.0),
        Err(PriceScaleError::InvalidEdgeMarkPadding)
    );
}

#[test]
fn pixel_margins_validate_and_merge_independently() {
    let first = PriceScalePixelMargins::new(2.0, 8.0).unwrap();
    let second = PriceScalePixelMargins::new(5.0, 3.0).unwrap();

    assert_eq!(
        first.merge(second),
        PriceScalePixelMargins::new(5.0, 8.0).unwrap()
    );
    assert_eq!(
        PriceScalePixelMargins::new(-1.0, 0.0),
        Err(PriceScaleError::InvalidPixelMargins)
    );
    assert_eq!(
        PriceScalePixelMargins::new(f64::INFINITY, 0.0),
        Err(PriceScaleError::NonFiniteMargins)
    );
}
