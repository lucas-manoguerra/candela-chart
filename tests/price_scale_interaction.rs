use candela_chart::scale::{
    PriceCoordinate, PriceScale, PriceScaleInteraction, PriceScaleMode, PriceScaleOptions,
    PriceScaleRange,
};
use proptest::prelude::*;

fn range(min: f64, max: f64) -> PriceScaleRange {
    PriceScaleRange::new(min, max).unwrap()
}

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

fn scale(mode: PriceScaleMode, inverted: bool) -> PriceScale {
    let options = PriceScaleOptions::new(mode).with_inverted(inverted);
    PriceScale::new(100.0, range(0.0, 100.0), options).unwrap()
}

#[test]
fn scroll_is_inactive_until_a_gesture_starts() {
    let interaction = PriceScaleInteraction::new();
    let scale = scale(PriceScaleMode::Normal, false);
    assert_eq!(
        interaction
            .scroll_to(&scale, coordinate(60.0), false)
            .unwrap(),
        None
    );
    assert!(!interaction.is_active());
}

#[test]
fn autoscaled_price_scales_reject_manual_scroll_start() {
    let mut interaction = PriceScaleInteraction::new();
    assert!(!interaction.start_scroll(
        &scale(PriceScaleMode::Normal, false),
        coordinate(50.0),
        true
    ));
    assert!(!interaction.is_active());
}

#[test]
fn scrolling_shifts_the_original_range_by_logical_units_per_pixel() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    assert!(interaction.start_scroll(&scale, coordinate(50.0), false));

    let moved = interaction
        .scroll_to(&scale, coordinate(60.0), false)
        .unwrap()
        .unwrap();
    let expected_delta = 10.0 * (100.0 / 69.0);
    assert!((moved.min() - expected_delta).abs() < 1e-10);
    assert!((moved.max() - (100.0 + expected_delta)).abs() < 1e-10);
}

#[test]
fn scroll_updates_are_derived_from_the_gesture_snapshot_not_previous_frames() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scroll(&scale, coordinate(50.0), false);

    let first = interaction
        .scroll_to(&scale, coordinate(60.0), false)
        .unwrap()
        .unwrap();
    let second = interaction
        .scroll_to(&scale, coordinate(70.0), false)
        .unwrap()
        .unwrap();
    assert!((second.min() - 2.0 * first.min()).abs() < 1e-10);
    assert!((second.max() - (100.0 + 2.0 * first.min())).abs() < 1e-10);
}

#[test]
fn inverted_scales_reverse_the_scroll_direction() {
    let scale = scale(PriceScaleMode::Normal, true);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scroll(&scale, coordinate(50.0), false);

    let moved = interaction
        .scroll_to(&scale, coordinate(60.0), false)
        .unwrap()
        .unwrap();
    assert!(moved.min() < 0.0);
    assert!(moved.max() < 100.0);
}

#[test]
fn scrolling_uses_current_scale_geometry_after_resize() {
    let initial = scale(PriceScaleMode::Normal, false);
    let resized = PriceScale::new(
        200.0,
        range(0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    )
    .unwrap();
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scroll(&initial, coordinate(50.0), false);

    let moved = interaction
        .scroll_to(&resized, coordinate(60.0), false)
        .unwrap()
        .unwrap();
    let expected_delta = 10.0 * (100.0 / 139.0);
    assert!((moved.min() - expected_delta).abs() < 1e-10);
}

#[test]
fn scroll_updates_pause_while_autoscale_is_enabled() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scroll(&scale, coordinate(50.0), false);

    assert_eq!(
        interaction
            .scroll_to(&scale, coordinate(60.0), true)
            .unwrap(),
        None
    );
    assert!(
        interaction
            .scroll_to(&scale, coordinate(60.0), false)
            .unwrap()
            .is_some()
    );
}
#[test]
fn ending_scroll_releases_the_snapshot() {
    let mut interaction = PriceScaleInteraction::new();
    let scale = scale(PriceScaleMode::Normal, false);
    interaction.start_scroll(&scale, coordinate(50.0), false);

    assert!(interaction.end_scroll());
    assert!(!interaction.is_active());
    assert_eq!(
        interaction
            .scroll_to(&scale, coordinate(60.0), false)
            .unwrap(),
        None
    );
    assert!(!interaction.end_scroll());
}

#[test]
fn a_controller_never_owns_two_gestures_at_once() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    assert!(interaction.start_scroll(&scale, coordinate(50.0), false));
    assert!(!interaction.start_scale(&scale, coordinate(50.0)));
    assert!(!interaction.end_scale());
    assert!(interaction.end_scroll());
}

#[test]
fn scaling_uses_the_original_range_and_scales_around_its_center() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    assert!(interaction.start_scale(&scale, coordinate(50.0)));

    let zoomed = interaction
        .scale_to(&scale, coordinate(40.0))
        .unwrap()
        .unwrap();
    assert!(zoomed.span() < 100.0);
    assert!((zoomed.min() + zoomed.max() - 100.0).abs() < 1e-10);

    let zoomed_out = interaction
        .scale_to(&scale, coordinate(60.0))
        .unwrap()
        .unwrap();
    assert!(zoomed_out.span() > 100.0);
    assert!((zoomed_out.min() + zoomed_out.max() - 100.0).abs() < 1e-10);
}

#[test]
fn scaling_uses_current_scale_height_after_resize() {
    let initial = scale(PriceScaleMode::Normal, false);
    let resized = PriceScale::new(
        200.0,
        range(0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    )
    .unwrap();
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&initial, coordinate(50.0));

    let moved = interaction
        .scale_to(&resized, coordinate(40.0))
        .unwrap()
        .unwrap();
    let coefficient = (50.0 + 199.0 * 0.2) / (160.0 + 199.0 * 0.2);
    assert!((moved.span() - 100.0 * coefficient).abs() < 1e-10);
}

#[test]
fn scaling_updates_stop_if_the_scale_changes_to_a_relative_mode() {
    let normal = scale(PriceScaleMode::Normal, false);
    let percentage = scale(PriceScaleMode::Percentage, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&normal, coordinate(50.0));

    assert_eq!(
        interaction.scale_to(&percentage, coordinate(40.0)).unwrap(),
        None
    );
    assert!(interaction.is_active());
    assert!(interaction.end_scale());
}
#[test]
fn scale_updates_do_not_accumulate_rounding_from_previous_frames() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&scale, coordinate(50.0));

    let first = interaction
        .scale_to(&scale, coordinate(40.0))
        .unwrap()
        .unwrap();
    let repeated = interaction
        .scale_to(&scale, coordinate(40.0))
        .unwrap()
        .unwrap();
    assert_eq!(first, repeated);
}

#[test]
fn ending_scale_releases_the_snapshot() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&scale, coordinate(50.0));
    assert!(interaction.end_scale());
    assert!(!interaction.is_active());
    assert_eq!(
        interaction.scale_to(&scale, coordinate(60.0)).unwrap(),
        None
    );
    assert!(!interaction.end_scale());
}

#[test]
fn percentage_and_indexed_scales_reject_manual_scaling() {
    for mode in [PriceScaleMode::Percentage, PriceScaleMode::IndexedTo100] {
        let mut interaction = PriceScaleInteraction::new();
        assert!(!interaction.start_scale(&scale(mode, false), coordinate(50.0)));
        assert!(!interaction.is_active());
    }
}

#[test]
fn scaling_coefficient_has_the_upstream_minimum() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&scale, coordinate(50.0));

    let minimum = interaction
        .scale_to(&scale, coordinate(-1.0e100))
        .unwrap()
        .unwrap();
    assert!((minimum.span() - 10.0).abs() < 1e-10);
}

#[test]
fn cancel_releases_any_active_gesture() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scale(&scale, coordinate(50.0));

    assert!(interaction.cancel());
    assert!(!interaction.is_active());
    assert!(!interaction.cancel());
    assert_eq!(
        interaction.scale_to(&scale, coordinate(60.0)).unwrap(),
        None
    );
}

#[test]
fn overflowing_scroll_is_rejected_without_mutating_the_snapshot() {
    let scale = scale(PriceScaleMode::Normal, false);
    let mut interaction = PriceScaleInteraction::new();
    interaction.start_scroll(&scale, coordinate(50.0), false);

    assert!(
        interaction
            .scroll_to(&scale, coordinate(f64::MAX), false)
            .is_err()
    );
    let valid = interaction
        .scroll_to(&scale, coordinate(60.0), false)
        .unwrap()
        .unwrap();
    assert!(valid.min().is_finite());
    assert!(valid.max().is_finite());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn scrolling_preserves_range_span_and_applies_signed_pixel_delta(
        min in -1.0e5_f64..1.0e5,
        span in 1.0e-2_f64..1.0e5,
        pixel_delta in -100.0_f64..100.0,
        inverted in any::<bool>(),
    ) {
        let original = range(min, min + span);
        let options = PriceScaleOptions::new(PriceScaleMode::Normal).with_inverted(inverted);
        let scale = PriceScale::new(100.0, original, options).unwrap();
        let mut interaction = PriceScaleInteraction::new();
        prop_assert!(interaction.start_scroll(&scale, coordinate(50.0), false));

        let moved = interaction.scroll_to(&scale, coordinate(50.0 + pixel_delta), false).unwrap().unwrap();
        let direction = if inverted { -1.0 } else { 1.0 };
        let delta = pixel_delta * span / 69.0 * direction;
        let tolerance = (min.abs() + span + delta.abs()).max(1.0) * 1.0e-10;

        prop_assert!((moved.span() - span).abs() <= tolerance);
        prop_assert!((moved.min() - (min + delta)).abs() <= tolerance);
        prop_assert!((moved.max() - (min + span + delta)).abs() <= tolerance);
    }

    #[test]
    fn manual_scaling_preserves_the_original_range_center(
        min in -1.0e5_f64..1.0e5,
        span in 1.0e-2_f64..1.0e5,
        start_y in 1.0_f64..99.0,
        current_y in -1.0e3_f64..1.0e3,
    ) {
        let original = range(min, min + span);
        let scale = PriceScale::new(
            100.0,
            original,
            PriceScaleOptions::new(PriceScaleMode::Normal),
        ).unwrap();
        let mut interaction = PriceScaleInteraction::new();
        prop_assert!(interaction.start_scale(&scale, coordinate(start_y)));

        let moved = interaction.scale_to(&scale, coordinate(current_y)).unwrap().unwrap();
        let original_center = min + span / 2.0;
        let moved_center = moved.min() + moved.span() / 2.0;
        let tolerance = (original_center.abs() + span).max(1.0) * 1.0e-10;

        prop_assert!(moved.span().is_finite());
        prop_assert!(moved.span() > 0.0);
        prop_assert!((moved_center - original_center).abs() <= tolerance);
    }
}
