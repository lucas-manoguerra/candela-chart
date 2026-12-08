use candela_chart::scale::{
    LogarithmicFormula, PriceScale, PriceScaleMargins, PriceScaleMode, PriceScaleOptions,
    PriceScaleRange, PriceTickMarkBuilder, PriceTickMarkError, PriceTransform,
};

fn scale(mode: PriceScaleMode, min: f64, max: f64, height: f64, inverted: bool) -> PriceScale {
    let margins = PriceScaleMargins::new(0.0, 0.0).unwrap();
    let range = PriceScaleRange::new(min, max).unwrap();
    let options = PriceScaleOptions::new(mode)
        .with_margins(margins)
        .with_inverted(inverted);
    PriceScale::new(height, range, options).unwrap()
}

#[test]
fn builds_evenly_spaced_normal_price_ticks_inside_the_visible_range() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    let logical: Vec<_> = marks.iter().map(|mark| mark.logical()).collect();
    assert_eq!(logical, [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);

    let coordinates: Vec<_> = marks.iter().map(|mark| mark.coordinate().get()).collect();
    assert_eq!(coordinates, [100.0, 80.0, 60.0, 40.0, 20.0, 0.0]);
}

#[test]
fn inverted_scale_reverses_tick_coordinate_order_without_changing_values() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, true);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    let coordinates: Vec<_> = marks.iter().map(|mark| mark.coordinate().get()).collect();
    assert_eq!(coordinates, [0.0, 20.0, 40.0, 60.0, 80.0, 100.0]);
}

#[test]
fn percentage_ticks_are_generated_in_logical_space_and_mapped_to_raw_prices() {
    let transform = PriceTransform::percentage(100.0).unwrap();
    let scale = scale(PriceScaleMode::Percentage, -20.0, 20.0, 101.0, false);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    assert_eq!(
        marks.iter().map(|mark| mark.logical()).collect::<Vec<_>>(),
        [-20.0, -10.0, 0.0, 10.0, 20.0]
    );
    let zero = marks.iter().find(|mark| mark.logical() == 0.0).unwrap();
    assert!((zero.coordinate().get() - 50.0).abs() < 1e-10);
}

#[test]
fn indexed_ticks_support_a_negative_series_base() {
    let transform = PriceTransform::indexed_to_100(-50.0).unwrap();
    let scale = scale(PriceScaleMode::IndexedTo100, -120.0, -80.0, 101.0, false);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    assert!(
        marks
            .iter()
            .any(|mark| (mark.logical() + 100.0).abs() < 1e-10)
    );
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
}

#[test]
fn minimum_tick_spacing_controls_the_selected_interval() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    let dense = builder
        .rebuild(&scale, &transform, 1.0, 10.0)
        .unwrap()
        .len();
    let sparse = builder
        .rebuild(&scale, &transform, 1.0, 30.0)
        .unwrap()
        .len();
    assert!(dense > sparse);
}

#[test]
fn fractional_minimum_movement_is_respected_by_generated_values() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 1.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.25, 20.0).unwrap();
    assert!(marks.iter().all(|mark| {
        let units = mark.logical() / 0.25;
        (units - units.round()).abs() < 1e-10
    }));
}

#[test]
fn rebuild_is_deterministic_and_reset_clears_output() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    let previous = builder.marks().to_vec();
    builder.rebuild(&scale, &transform, 1.0, 20.0).unwrap();
    assert_eq!(builder.marks(), previous);
    assert_eq!(
        builder.rebuild(&scale, &transform, 1.0, 0.0),
        Err(PriceTickMarkError::InvalidMinimumPixelSpacing)
    );
    assert_eq!(builder.marks(), previous);
    builder.reset();
    assert!(builder.marks().is_empty());
}

#[test]
fn includes_decimal_ticks_that_fall_on_floating_point_range_boundaries() {
    let scale = scale(PriceScaleMode::Normal, 0.2, 0.3, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.1, 20.0).unwrap();
    assert_eq!(
        marks.iter().map(|mark| mark.logical()).collect::<Vec<_>>(),
        [0.2, 0.3]
    );
}

#[test]
fn rejects_invalid_spacing_and_logarithmic_mode() {
    let normal = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();
    assert_eq!(
        builder.rebuild(&normal, &transform, 1.0, 0.0),
        Err(PriceTickMarkError::InvalidMinimumPixelSpacing)
    );

    let formula = LogarithmicFormula::for_range(
        candela_chart::scale::PriceRangeBounds::new(1.0, 100.0).unwrap(),
    );
    let log_transform = PriceTransform::logarithmic(formula);
    let log_range = log_transform
        .transform_bounds(candela_chart::scale::PriceRangeBounds::new(1.0, 100.0).unwrap())
        .unwrap();
    let log_scale = PriceScale::new(
        101.0,
        PriceScaleRange::from_bounds(log_range).unwrap(),
        PriceScaleOptions::new(PriceScaleMode::Logarithmic).with_logarithmic_formula(formula),
    )
    .unwrap();
    assert_eq!(
        builder.rebuild(&log_scale, &log_transform, 1.0, 20.0),
        Err(PriceTickMarkError::UnsupportedLogarithmicMode)
    );
}

#[test]
fn interval_density_uses_the_drawable_height_after_scale_margins() {
    let margins = PriceScaleMargins::new(0.2, 0.1).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_margins(margins);
    let scale = PriceScale::new(101.0, PriceScaleRange::new(0.0, 100.0).unwrap(), options).unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder
        .rebuild(&scale, &PriceTransform::normal(), 1.0, 20.0)
        .unwrap();
    assert_eq!(
        marks.iter().map(|mark| mark.logical()).collect::<Vec<_>>(),
        [0.0, 50.0, 100.0]
    );
}

#[test]
fn rejects_a_transform_that_does_not_match_the_price_scale_mode() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 100.0, 101.0, false);
    let transform = PriceTransform::percentage(100.0).unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    assert_eq!(
        builder.rebuild(&scale, &transform, 1.0, 20.0),
        Err(PriceTickMarkError::Scale(
            candela_chart::scale::PriceScaleError::TransformModeMismatch
        ))
    );
}

#[test]
fn rejects_tick_index_ratios_that_overflow_f64() {
    let scale = scale(
        PriceScaleMode::Normal,
        1.0e6,
        1.0e6 + 1.0e-9,
        1.0e300,
        false,
    );
    let mut builder = PriceTickMarkBuilder::new();

    assert_eq!(
        builder.rebuild(&scale, &PriceTransform::normal(), 1e-310, 20.0),
        Err(PriceTickMarkError::TickIndexPrecisionExhausted)
    );
}

#[test]
fn rejects_tick_indices_that_cannot_be_incremented_exactly() {
    let scale = scale(
        PriceScaleMode::Normal,
        9.1e15,
        9.1e15 + 2048.0,
        101.0,
        false,
    );
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    assert_eq!(
        builder.rebuild(&scale, &transform, 1.0, 0.001),
        Err(PriceTickMarkError::TickIndexPrecisionExhausted)
    );
    assert!(builder.marks().is_empty());
}

#[test]
fn rejects_requests_that_would_generate_excessive_mark_counts() {
    let scale = scale(PriceScaleMode::Normal, 0.0, 1_000_000.0, 101.0, false);
    let transform = PriceTransform::normal();
    let mut builder = PriceTickMarkBuilder::new();

    assert_eq!(
        builder.rebuild(&scale, &transform, 1e-9, 1e-9),
        Err(PriceTickMarkError::TooManyMarks)
    );
    assert!(builder.marks().is_empty());
}
