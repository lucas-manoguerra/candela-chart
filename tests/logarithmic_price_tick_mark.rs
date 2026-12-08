use candela_chart::scale::{
    LogarithmicFormula, PriceRangeBounds, PriceScale, PriceScaleMargins, PriceScaleMode,
    PriceScaleOptions, PriceScaleRange, PriceTickMarkBuilder, PriceTickMarkError, PriceTransform,
};
use proptest::prelude::*;

fn logarithmic_scale(
    raw_min: f64,
    raw_max: f64,
    height: f64,
    inverted: bool,
) -> (PriceScale, PriceTransform) {
    let raw_range = PriceRangeBounds::new(raw_min, raw_max).unwrap();
    let formula = LogarithmicFormula::for_range(raw_range);
    let transform = PriceTransform::logarithmic(formula);
    let logical_range = transform.transform_bounds(raw_range).unwrap();
    let margins = PriceScaleMargins::new(0.0, 0.0).unwrap();
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic)
        .with_logarithmic_formula(formula)
        .with_margins(margins)
        .with_inverted(inverted);
    let scale = PriceScale::new(
        height,
        PriceScaleRange::from_bounds(logical_range).unwrap(),
        options,
    )
    .unwrap();

    (scale, transform)
}

#[test]
fn positive_logarithmic_marks_adapt_intervals_and_preserve_pixel_density() {
    let (scale, transform) = logarithmic_scale(1.0, 1_000.0, 301.0, false);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.01, 30.0).unwrap();
    assert!(marks.len() >= 5);
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
    assert!(marks.windows(2).all(|pair| {
        (pair[1].coordinate().get() - pair[0].coordinate().get()).abs() >= 30.0 - 1e-9
    }));

    let intervals: Vec<_> = marks
        .windows(2)
        .map(|pair| pair[1].logical() - pair[0].logical())
        .collect();
    assert!(
        intervals
            .windows(2)
            .any(|pair| (pair[1] - pair[0]).abs() > 1e-9)
    );
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].coordinate().get() > pair[1].coordinate().get())
    );
}

#[test]
fn negative_logarithmic_prices_generate_ordered_marks() {
    let (scale, transform) = logarithmic_scale(-1_000.0, -1.0, 301.0, false);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.01, 30.0).unwrap();
    assert!(marks.len() >= 5);
    assert!(marks.iter().all(|mark| mark.logical() < 0.0));
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].coordinate().get() > pair[1].coordinate().get())
    );
}

#[test]
fn logarithmic_marks_cross_zero_without_losing_the_zero_tick() {
    let (scale, transform) = logarithmic_scale(-100.0, 100.0, 301.0, false);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.01, 30.0).unwrap();
    let zero = marks
        .iter()
        .find(|mark| mark.logical().abs() < 1e-12)
        .expect("zero is aligned to the logarithmic tick grid");

    assert!((zero.coordinate().get() - 150.0).abs() < 1e-9);
    assert!(marks.iter().any(|mark| mark.logical() < 0.0));
    assert!(marks.iter().any(|mark| mark.logical() > 0.0));
}

#[test]
fn inverted_logarithmic_scale_reverses_coordinates_but_not_logical_order() {
    let (scale, transform) = logarithmic_scale(1.0, 1_000.0, 301.0, true);
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder.rebuild(&scale, &transform, 0.01, 30.0).unwrap();
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].coordinate().get() < pair[1].coordinate().get())
    );
}

#[test]
fn failed_logarithmic_rebuild_preserves_the_previous_marks() {
    let (scale, transform) = logarithmic_scale(1.0, 1_000.0, 301.0, false);
    let mut builder = PriceTickMarkBuilder::new();
    builder.rebuild(&scale, &transform, 0.01, 30.0).unwrap();
    let previous = builder.marks().to_vec();

    assert_eq!(
        builder.rebuild(&scale, &transform, 0.0, 30.0),
        Err(PriceTickMarkError::Span(
            candela_chart::scale::PriceTickSpanError::InvalidMinMove
        ))
    );
    assert_eq!(builder.marks(), previous);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn generated_logarithmic_marks_preserve_order_density_and_orientation(
        raw_min in -1.0e6_f64..1.0e6,
        raw_span in 1.0e-4_f64..2.0e6,
        height in 101.0_f64..1_000.0,
        minimum_pixel_spacing in 5.0_f64..80.0,
        inverted in any::<bool>(),
    ) {
        let raw_range = PriceRangeBounds::new(raw_min, raw_min + raw_span).unwrap();
        let formula = LogarithmicFormula::for_range(raw_range);
        let transform = PriceTransform::logarithmic(formula);
        let logical_range = transform.transform_bounds(raw_range).unwrap();
        let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic)
            .with_logarithmic_formula(formula)
            .with_inverted(inverted);
        let scale = PriceScale::new(
            height,
            PriceScaleRange::from_bounds(logical_range).unwrap(),
            options,
        ).unwrap();
        let mut builder = PriceTickMarkBuilder::new();

        let marks = builder.rebuild(
            &scale,
            &transform,
            0.01,
            minimum_pixel_spacing,
        ).unwrap();

        let within_range = marks.iter().all(|mark| {
            mark.logical() >= logical_range.min() && mark.logical() <= logical_range.max()
        });
        let ordered = marks.windows(2).all(|pair| pair[0].logical() < pair[1].logical());
        let density_respected = marks.windows(2).all(|pair| {
            (pair[1].coordinate().get() - pair[0].coordinate().get()).abs()
                >= minimum_pixel_spacing - 1.0e-8
        });
        let orientation_respected = marks.windows(2).all(|pair| {
            if inverted {
                pair[0].coordinate().get() < pair[1].coordinate().get()
            } else {
                pair[0].coordinate().get() > pair[1].coordinate().get()
            }
        });

        prop_assert!(marks.len() <= 10_000);
        prop_assert!(within_range);
        prop_assert!(ordered);
        prop_assert!(density_respected);
        prop_assert!(orientation_respected);
    }
}
