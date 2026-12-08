use candela_chart::scale::{
    LogarithmicFormula, PriceRangeBounds, PriceScale, PriceScaleMargins, PriceScaleMode,
    PriceScaleOptions, PriceScalePixelMargins, PriceScaleRange, PriceTickMarkBuilder,
    PriceTickMarkError, PriceTickMarkOptions, PriceTransform,
};
fn scale_with_pixel_margins(inverted: bool, above: f64, below: f64) -> PriceScale {
    let options = PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_margins(PriceScaleMargins::new(0.0, 0.0).unwrap())
        .with_source_margins(PriceScalePixelMargins::new(above, below).unwrap())
        .with_inverted(inverted);
    PriceScale::new(101.0, PriceScaleRange::new(0.0, 100.0).unwrap(), options).unwrap()
}

#[test]
fn edge_marks_replace_ticks_that_would_overlap_boundary_labels() {
    let scale = scale_with_pixel_margins(false, 10.0, 10.0);
    let options = PriceTickMarkOptions::new()
        .with_edge_mark_padding(5.0)
        .unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder
        .rebuild_with_options(&scale, &PriceTransform::normal(), 1.0, 20.0, options)
        .unwrap();
    let logical: Vec<_> = marks.iter().map(|mark| mark.logical()).collect();
    assert_eq!(logical, [-2.0, 25.0, 50.0, 75.0, 102.0]);
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
    assert!((marks[0].coordinate().get() - 91.6).abs() < 1e-10);
    assert!((marks[4].coordinate().get() - 8.4).abs() < 1e-10);
}

#[test]
fn inverted_scale_keeps_edge_marks_in_ascending_logical_order() {
    let scale = scale_with_pixel_margins(true, 10.0, 10.0);
    let options = PriceTickMarkOptions::new()
        .with_edge_mark_padding(5.0)
        .unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder
        .rebuild_with_options(&scale, &PriceTransform::normal(), 1.0, 20.0, options)
        .unwrap();
    assert_eq!(
        marks.iter().map(|mark| mark.logical()).collect::<Vec<_>>(),
        [-2.0, 25.0, 50.0, 75.0, 102.0]
    );
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].coordinate() < pair[1].coordinate())
    );
}

#[test]
fn edge_marks_are_disabled_by_default_and_match_the_existing_rebuild_api() {
    let scale = scale_with_pixel_margins(false, 10.0, 10.0);
    let mut builder = PriceTickMarkBuilder::new();
    let existing = builder
        .rebuild(&scale, &PriceTransform::normal(), 1.0, 20.0)
        .unwrap()
        .to_vec();
    let configured_default = builder
        .rebuild_with_options(
            &scale,
            &PriceTransform::normal(),
            1.0,
            20.0,
            PriceTickMarkOptions::default(),
        )
        .unwrap();
    assert_eq!(configured_default, existing);
}

#[test]
fn edge_marks_are_skipped_when_the_data_range_is_far_from_both_edges() {
    let scale = scale_with_pixel_margins(false, 30.0, 30.0);
    let options = PriceTickMarkOptions::new()
        .with_edge_mark_padding(5.0)
        .unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder
        .rebuild_with_options(&scale, &PriceTransform::normal(), 1.0, 20.0, options)
        .unwrap();
    assert_eq!(
        marks.iter().map(|mark| mark.logical()).collect::<Vec<_>>(),
        [0.0, 50.0, 100.0]
    );
}

#[test]
fn edge_mark_configuration_rejects_invalid_padding() {
    for padding in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PriceTickMarkOptions::new().with_edge_mark_padding(padding),
            Err(PriceTickMarkError::InvalidEdgeMarkPadding)
        );
    }
}

#[test]
fn edge_mark_padding_must_leave_room_for_both_boundaries() {
    let scale = scale_with_pixel_margins(false, 10.0, 10.0);
    let options = PriceTickMarkOptions::new()
        .with_edge_mark_padding(25.0)
        .unwrap();
    let mut builder = PriceTickMarkBuilder::new();
    let previous = builder
        .rebuild(&scale, &PriceTransform::normal(), 1.0, 20.0)
        .unwrap()
        .to_vec();

    assert_eq!(
        builder.rebuild_with_options(&scale, &PriceTransform::normal(), 1.0, 20.0, options),
        Err(PriceTickMarkError::EdgeMarkPaddingExceedsScaleHeight)
    );
    assert_eq!(builder.marks(), previous);
}

#[test]
fn logarithmic_edge_marks_preserve_transformed_logical_order() {
    let formula = LogarithmicFormula::for_range(PriceRangeBounds::new(-100.0, 100.0).unwrap());
    let options = PriceScaleOptions::new(PriceScaleMode::Logarithmic)
        .with_logarithmic_formula(formula)
        .with_margins(PriceScaleMargins::new(0.0, 0.0).unwrap())
        .with_source_margins(PriceScalePixelMargins::new(10.0, 10.0).unwrap());
    let scale = PriceScale::new(101.0, PriceScaleRange::new(-2.0, 2.0).unwrap(), options).unwrap();
    let edge_options = PriceTickMarkOptions::new()
        .with_edge_mark_padding(5.0)
        .unwrap();
    let mut builder = PriceTickMarkBuilder::new();

    let marks = builder
        .rebuild_with_options(
            &scale,
            &PriceTransform::logarithmic(formula),
            0.01,
            20.0,
            edge_options,
        )
        .unwrap();
    assert!(marks.len() >= 2);
    assert!(marks[0].logical() < scale.range().min());
    assert!(marks[marks.len() - 1].logical() > scale.range().max());
    assert!(
        marks
            .windows(2)
            .all(|pair| pair[0].logical() < pair[1].logical())
    );
}
