use candela_chart::scale::{
    PriceAxisLabel, PriceAxisLabelLayout, PriceAxisLabelLayoutError, PriceCoordinate, PriceScale,
    PriceScaleMargins, PriceScaleMode, PriceScaleOptions, PriceScaleRange,
};

fn scale(align_labels: bool) -> PriceScale {
    let options = PriceScaleOptions::new(PriceScaleMode::Normal)
        .with_margins(PriceScaleMargins::new(0.0, 0.0).unwrap())
        .with_align_labels(align_labels);
    PriceScale::new(100.0, PriceScaleRange::new(0.0, 100.0).unwrap(), options).unwrap()
}

fn label(coordinate: f64, height: f64) -> PriceAxisLabel {
    label_with_second_line(coordinate, height, height)
}

fn label_with_second_line(
    coordinate: f64,
    height: f64,
    height_with_second_line: f64,
) -> PriceAxisLabel {
    PriceAxisLabel::new(
        PriceCoordinate::new(coordinate).unwrap(),
        height,
        height_with_second_line,
    )
    .unwrap()
}

fn render_positions(labels: &[PriceAxisLabel]) -> Vec<f64> {
    labels
        .iter()
        .map(|label| label.render_coordinate().get())
        .collect()
}

#[test]
fn non_overlapping_labels_keep_their_original_render_positions() {
    let mut labels = [label(20.0, 10.0), label(50.0, 10.0), label(80.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(render_positions(&labels), [20.0, 50.0, 80.0]);
}

#[test]
fn separates_overlapping_labels_above_the_center() {
    let mut labels = [label(20.0, 10.0), label(25.0, 10.0), label(30.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(render_positions(&labels), [10.0, 20.0, 30.0]);
    assert_eq!(
        labels
            .iter()
            .map(|label| label.coordinate().get())
            .collect::<Vec<_>>(),
        [20.0, 25.0, 30.0]
    );
}

#[test]
fn separates_overlapping_labels_below_the_center() {
    let mut labels = [label(80.0, 10.0), label(85.0, 10.0), label(90.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(render_positions(&labels), [75.0, 85.0, 95.0]);
}

#[test]
fn shares_the_center_label_between_top_and_bottom_groups() {
    let mut labels = [label(49.0, 10.0), label(51.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(render_positions(&labels), [49.0, 59.0]);
}

#[test]
fn clamps_labels_that_extend_beyond_the_top_and_bottom_edges() {
    let mut labels = [label(-1.0, 10.0), label(101.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(render_positions(&labels), [5.0, 95.0]);
}

#[test]
fn shifts_an_overlapping_group_toward_the_viewport_when_space_is_available() {
    let mut labels = [
        label(20.0, 10.0),
        label(25.0, 10.0),
        label(30.0, 10.0),
        label(35.0, 10.0),
        label(40.0, 10.0),
        label(45.0, 10.0),
    ];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(
        render_positions(&labels),
        [4.0, 14.0, 24.0, 34.0, 44.0, 54.0]
    );
}

#[test]
fn first_label_second_line_height_controls_group_edge_spacing() {
    let coordinates = [15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0];
    let mut regular: Vec<_> = coordinates
        .iter()
        .map(|value| label(*value, 10.0))
        .collect();
    let mut second_line: Vec<_> = coordinates
        .iter()
        .map(|value| {
            if *value == 45.0 {
                label_with_second_line(*value, 10.0, 30.0)
            } else {
                label(*value, 10.0)
            }
        })
        .collect();
    let mut layout = PriceAxisLabelLayout::new();
    let center = PriceCoordinate::new(50.0).unwrap();

    layout.layout(&mut regular, &scale(true), center).unwrap();
    layout
        .layout(&mut second_line, &scale(true), center)
        .unwrap();

    assert!(second_line[0].render_coordinate().get() > regular[0].render_coordinate().get());
    assert_eq!(regular[0].coordinate(), second_line[0].coordinate());
}

#[test]
fn disabled_alignment_resets_previous_render_adjustments() {
    let mut labels = [label(20.0, 10.0), label(25.0, 10.0), label(30.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();
    let center = PriceCoordinate::new(50.0).unwrap();

    layout.layout(&mut labels, &scale(true), center).unwrap();
    assert_eq!(render_positions(&labels), [10.0, 20.0, 30.0]);

    layout.layout(&mut labels, &scale(false), center).unwrap();
    assert_eq!(render_positions(&labels), [20.0, 25.0, 30.0]);
}

#[test]
fn preserves_the_callers_label_order() {
    let mut labels = [label(30.0, 10.0), label(20.0, 10.0), label(25.0, 10.0)];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();

    assert_eq!(
        labels
            .iter()
            .map(|label| label.coordinate().get())
            .collect::<Vec<_>>(),
        [30.0, 20.0, 25.0]
    );
}

#[test]
fn invalid_label_heights_are_rejected() {
    let coordinate = PriceCoordinate::new(50.0).unwrap();
    for (height, second_line) in [(0.0, 0.0), (-1.0, 2.0), (10.0, 9.0), (f64::NAN, 10.0)] {
        assert_eq!(
            PriceAxisLabel::new(coordinate, height, second_line),
            Err(PriceAxisLabelLayoutError::InvalidLabelHeight)
        );
    }
}

#[test]
fn overflowing_layout_is_transactional() {
    let mut labels = [
        label_with_second_line(f64::MAX / 2.0, f64::MAX, f64::MAX),
        label_with_second_line(f64::MAX, f64::MAX, f64::MAX),
    ];
    let original = render_positions(&labels);
    let mut layout = PriceAxisLabelLayout::new();

    assert_eq!(
        layout.layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap()
        ),
        Err(PriceAxisLabelLayoutError::NonFiniteRenderCoordinate)
    );
    assert_eq!(render_positions(&labels), original);
}

#[test]
fn empty_label_sets_are_valid() {
    let mut labels = [];
    let mut layout = PriceAxisLabelLayout::new();

    layout
        .layout(
            &mut labels,
            &scale(true),
            PriceCoordinate::new(50.0).unwrap(),
        )
        .unwrap();
    assert!(labels.is_empty());
}

#[test]
fn scale_label_alignment_defaults_to_enabled_and_can_be_disabled() {
    assert!(PriceScaleOptions::default().align_labels());
    assert!(PriceScaleOptions::new(PriceScaleMode::Normal).align_labels());
    assert!(
        !PriceScaleOptions::new(PriceScaleMode::Normal)
            .with_align_labels(false)
            .align_labels()
    );
    assert!(scale(true).align_labels());
    assert!(!scale(false).align_labels());
}
