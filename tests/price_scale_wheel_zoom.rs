use candela_chart::scale::{
    LogarithmicFormula, PriceCoordinate, PriceRangeBounds, PriceScale, PriceScaleError,
    PriceScaleInteraction, PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScaleRange,
    PriceTransform,
};

fn range(min: f64, max: f64) -> PriceScaleRange {
    PriceScaleRange::new(min, max).unwrap()
}

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

fn scale(mode: PriceScaleMode, inverted: bool) -> PriceScale {
    PriceScale::new(
        100.0,
        range(0.0, 100.0),
        PriceScaleOptions::new(mode)
            .with_margins(PriceScaleMargins::new(0.0, 0.0).unwrap())
            .with_inverted(inverted),
    )
    .unwrap()
}

#[test]
fn positive_wheel_delta_zooms_out_and_negative_delta_zooms_in() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();

    let zoomed_out = interaction
        .zoom_by_wheel(&scale, coordinate(49.5), 100.0)
        .unwrap()
        .unwrap();
    let zoomed_in = interaction
        .zoom_by_wheel(&scale, coordinate(49.5), -100.0)
        .unwrap()
        .unwrap();

    assert!(zoomed_out.span() > 100.0);
    assert!(zoomed_in.span() < 100.0);
}

#[test]
fn wheel_zoom_preserves_the_logical_price_under_an_off_center_cursor() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();
    let factor = (100.0_f64 * 0.002).exp();
    let anchor = 75.0;

    let zoomed = interaction
        .zoom_by_wheel(&scale, coordinate(24.75), 100.0)
        .unwrap()
        .unwrap();

    assert!((zoomed.min() - (anchor + (0.0 - anchor) * factor)).abs() < 1e-10);
    assert!((zoomed.max() - (anchor + (100.0 - anchor) * factor)).abs() < 1e-10);
}

#[test]
fn inverted_scale_uses_the_same_logical_anchor_contract() {
    let scale = scale(PriceScaleMode::Normal, true);
    let interaction = PriceScaleInteraction::new();

    let zoomed = interaction
        .zoom_by_wheel(&scale, coordinate(74.25), 100.0)
        .unwrap()
        .unwrap();

    assert!(zoomed.min() < 0.0);
    assert!(zoomed.max() > 100.0);
}

#[test]
fn zero_delta_is_a_noop() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();

    assert_eq!(
        interaction
            .zoom_by_wheel(&scale, coordinate(49.5), 0.0)
            .unwrap(),
        None
    );
}

#[test]
fn non_finite_delta_returns_a_specific_error() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();

    assert_eq!(
        interaction.zoom_by_wheel(&scale, coordinate(49.5), f64::NAN),
        Err(PriceScaleError::NonFiniteWheelDelta)
    );
}

#[test]
fn extreme_delta_is_bounded_to_a_finite_zoom_factor() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();

    let zoomed = interaction
        .zoom_by_wheel(&scale, coordinate(49.5), f64::MAX)
        .unwrap()
        .unwrap();

    assert!(zoomed.min().is_finite());
    assert!(zoomed.max().is_finite());
    assert!((zoomed.span() - 1_000.0).abs() < 1e-9);
}

#[test]
fn percentage_and_indexed_scales_ignore_wheel_zoom() {
    let interaction = PriceScaleInteraction::new();

    for mode in [PriceScaleMode::Percentage, PriceScaleMode::IndexedTo100] {
        assert_eq!(
            interaction
                .zoom_by_wheel(&scale(mode, false), coordinate(49.5), 100.0)
                .unwrap(),
            None
        );
    }
}

#[test]
fn wheel_zoom_is_ignored_during_an_active_pointer_gesture() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    assert!(interaction.start_scroll(&scale, coordinate(49.5), false));

    assert_eq!(
        interaction
            .zoom_by_wheel(&scale, coordinate(49.5), 100.0)
            .unwrap(),
        None
    );
}

#[test]
fn logarithmic_scale_preserves_the_raw_price_under_the_cursor() {
    let formula = LogarithmicFormula::for_range(PriceRangeBounds::new(1.0, 100.0).unwrap());
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic)
        .with_logarithmic_formula(formula)
        .with_margins(PriceScaleMargins::new(0.0, 0.0).unwrap());
    let scale = PriceScale::new(100.0, range(0.0, 100.0), options).unwrap();
    let transform = PriceTransform::logarithmic(formula);
    let anchor = coordinate(24.75);
    let price_before = scale.coordinate_to_price(anchor, &transform).unwrap();
    let interaction = PriceScaleInteraction::new();

    let zoomed = interaction
        .zoom_by_wheel(&scale, anchor, 100.0)
        .unwrap()
        .unwrap();
    let updated_scale = PriceScale::new(100.0, zoomed, options).unwrap();
    let price_after = updated_scale
        .coordinate_to_price(anchor, &transform)
        .unwrap();

    assert!((price_after - price_before).abs() < 1e-10);
}

#[test]
fn sub_precision_delta_does_not_create_a_manual_range_update() {
    let scale = scale(PriceScaleMode::Normal, false);
    let interaction = PriceScaleInteraction::new();

    assert_eq!(
        interaction
            .zoom_by_wheel(&scale, coordinate(49.5), f64::MIN_POSITIVE)
            .unwrap(),
        None
    );
}
