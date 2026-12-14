use candela_chart::{
    data::LogicalIndex,
    scale::{
        ScreenCoordinate, TimeAxisLabel, TimeAxisLabelLayout, TimeAxisLabelLayoutError,
        TimeTickWeight,
    },
};

fn pixel(value: f64) -> ScreenCoordinate {
    ScreenCoordinate::new(value).unwrap()
}

fn label(index: i64, x: f64, width: f64, weight: TimeTickWeight) -> TimeAxisLabel {
    TimeAxisLabel::new(LogicalIndex::new(index), pixel(x), width, weight).unwrap()
}

#[test]
fn clamps_render_coordinates_without_moving_original_ticks() {
    let mut labels = [
        label(0, 2.0, 20.0, TimeTickWeight::Month),
        label(1, 98.0, 20.0, TimeTickWeight::Month),
    ];
    let mut layout = TimeAxisLabelLayout::new();

    layout.layout(&mut labels, 100.0, 4.0).unwrap();

    assert!(labels.iter().all(|item| item.is_visible()));
    assert_eq!(labels[0].coordinate().get(), 2.0);
    assert_eq!(labels[0].render_coordinate().get(), 10.0);
    assert_eq!(labels[1].coordinate().get(), 98.0);
    assert_eq!(labels[1].render_coordinate().get(), 90.0);
}

#[test]
fn higher_priority_labels_win_and_equal_priority_selection_starts_at_center() {
    let mut labels = [
        label(0, 50.0, 40.0, TimeTickWeight::Day),
        label(1, 55.0, 40.0, TimeTickWeight::Year),
        label(2, 10.0, 20.0, TimeTickWeight::Day),
        label(3, 90.0, 20.0, TimeTickWeight::Day),
    ];
    let mut layout = TimeAxisLabelLayout::new();

    layout.layout(&mut labels, 100.0, 0.0).unwrap();

    assert!(!labels[0].is_visible());
    assert!(labels[1].is_visible());
    assert!(labels[2].is_visible());
    assert!(labels[3].is_visible());
}

#[test]
fn hides_oversized_labels_and_enforces_minimum_gap() {
    let mut labels = [
        label(0, 50.0, 120.0, TimeTickWeight::Year),
        label(1, 20.0, 20.0, TimeTickWeight::Day),
        label(2, 45.0, 20.0, TimeTickWeight::Day),
        label(3, 80.0, 20.0, TimeTickWeight::Day),
    ];
    let mut layout = TimeAxisLabelLayout::new();

    layout.layout(&mut labels, 100.0, 12.0).unwrap();

    assert!(!labels[0].is_visible());
    let visible: Vec<_> = labels.iter().filter(|item| item.is_visible()).collect();
    assert_eq!(visible.len(), 2);
    for pair in visible.windows(2) {
        let left_edge = pair[0].render_coordinate().get() + pair[0].width() / 2.0;
        let right_edge = pair[1].render_coordinate().get() - pair[1].width() / 2.0;
        assert!(right_edge - left_edge >= 12.0);
    }
}

#[test]
fn preserves_caller_order_and_is_transactional_for_invalid_inputs() {
    let mut labels = [
        label(0, 20.0, 20.0, TimeTickWeight::Day),
        label(1, 50.0, 20.0, TimeTickWeight::Month),
        label(2, 80.0, 20.0, TimeTickWeight::Year),
    ];
    let mut layout = TimeAxisLabelLayout::new();
    layout.layout(&mut labels, 100.0, 2.0).unwrap();

    assert_eq!(
        labels.iter().map(|item| item.index().get()).collect::<Vec<_>>(),
        [0, 1, 2]
    );

    let previous = labels;
    assert_eq!(
        layout.layout(&mut labels, 100.0, f64::NAN),
        Err(TimeAxisLabelLayoutError::InvalidMinimumGap)
    );
    assert_eq!(labels, previous);

    let mut unordered = [previous[1], previous[0]];
    assert_eq!(
        layout.layout(&mut unordered, 100.0, 0.0),
        Err(TimeAxisLabelLayoutError::UnorderedLogicalIndices)
    );
    assert_eq!(unordered, [previous[1], previous[0]]);
}

#[test]
fn rejects_label_counts_above_the_documented_limit() {
    let mut labels: Vec<_> = (0..10_001)
        .map(|index| {
            label(
                index,
                index as f64,
                1.0,
                TimeTickWeight::Minor,
            )
        })
        .collect();
    let mut layout = TimeAxisLabelLayout::new();

    assert_eq!(
        layout.layout(&mut labels, 20_000.0, 0.0),
        Err(TimeAxisLabelLayoutError::TooManyLabels)
    );
}
