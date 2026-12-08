use candela_chart::scale::{
    PriceCoordinate, PriceScale, PriceScaleInputEvent, PriceScaleInputRouter,
    PriceScaleInputTarget, PriceScaleMode, PriceScaleOptions, PriceScaleRange, PriceScaleState,
};

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

fn range(min: f64, max: f64) -> PriceScaleRange {
    PriceScaleRange::new(min, max).unwrap()
}

fn scale(range: PriceScaleRange) -> PriceScale {
    PriceScale::new(100.0, range, PriceScaleOptions::new(PriceScaleMode::Normal)).unwrap()
}

fn manual_state() -> PriceScaleState {
    let mut state = PriceScaleState::new();
    state.set_manual_range(range(0.0, 100.0));
    state
}

fn route(
    router: &mut PriceScaleInputRouter,
    state: &mut PriceScaleState,
    scale: &PriceScale,
    event: PriceScaleInputEvent,
) -> candela_chart::scale::PriceScaleInputOutcome {
    router.route(state, scale, event).unwrap()
}

#[test]
fn body_pointer_sequence_scrolls_and_releases_capture() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let initial = scale(range(0.0, 100.0));

    assert!(
        route(
            &mut router,
            &mut state,
            &initial,
            PriceScaleInputEvent::PointerDown {
                pointer_id: 7,
                target: PriceScaleInputTarget::Body,
                coordinate: coordinate(50.0),
            },
        )
        .is_consumed()
    );
    assert!(router.has_pointer_capture());

    let moved = route(
        &mut router,
        &mut state,
        &initial,
        PriceScaleInputEvent::PointerMove {
            pointer_id: 7,
            coordinate: coordinate(60.0),
        },
    )
    .range()
    .unwrap();
    assert!(moved.min() > 0.0);

    let refreshed = scale(moved);
    let moved_again = route(
        &mut router,
        &mut state,
        &refreshed,
        PriceScaleInputEvent::PointerMove {
            pointer_id: 7,
            coordinate: coordinate(70.0),
        },
    )
    .range()
    .unwrap();
    assert!(moved_again.min() > moved.min());

    assert!(
        route(
            &mut router,
            &mut state,
            &refreshed,
            PriceScaleInputEvent::PointerUp { pointer_id: 7 },
        )
        .is_consumed()
    );
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
}

#[test]
fn axis_pointer_sequence_scales_the_range() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let initial = scale(range(0.0, 100.0));

    route(
        &mut router,
        &mut state,
        &initial,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 1,
            target: PriceScaleInputTarget::Axis,
            coordinate: coordinate(50.0),
        },
    );
    let scaled = route(
        &mut router,
        &mut state,
        &initial,
        PriceScaleInputEvent::PointerMove {
            pointer_id: 1,
            coordinate: coordinate(40.0),
        },
    )
    .range()
    .unwrap();

    assert!(scaled.span() < 100.0);
    assert!(
        route(
            &mut router,
            &mut state,
            &initial,
            PriceScaleInputEvent::PointerUp { pointer_id: 1 },
        )
        .is_consumed()
    );
}

#[test]
fn pointer_events_outside_hit_region_are_ignored() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));

    let outcome = route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 1,
            target: PriceScaleInputTarget::Outside,
            coordinate: coordinate(50.0),
        },
    );

    assert!(!outcome.is_consumed());
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
}

#[test]
fn only_captured_pointer_can_update_or_release_a_gesture() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));
    route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 10,
            target: PriceScaleInputTarget::Body,
            coordinate: coordinate(50.0),
        },
    );

    assert!(
        !route(
            &mut router,
            &mut state,
            &scale,
            PriceScaleInputEvent::PointerMove {
                pointer_id: 11,
                coordinate: coordinate(60.0),
            },
        )
        .is_consumed()
    );
    assert!(
        !route(
            &mut router,
            &mut state,
            &scale,
            PriceScaleInputEvent::PointerUp { pointer_id: 11 },
        )
        .is_consumed()
    );
    assert!(router.has_pointer_capture());
    assert!(state.is_interacting());
}

#[test]
fn second_pointer_cannot_replace_active_capture() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));
    route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 1,
            target: PriceScaleInputTarget::Body,
            coordinate: coordinate(50.0),
        },
    );

    assert!(
        !route(
            &mut router,
            &mut state,
            &scale,
            PriceScaleInputEvent::PointerDown {
                pointer_id: 2,
                target: PriceScaleInputTarget::Axis,
                coordinate: coordinate(50.0),
            },
        )
        .is_consumed()
    );
    assert!(router.has_pointer_capture());
}

#[test]
fn pointer_cancel_releases_capture_and_preserves_last_range() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let initial = scale(range(0.0, 100.0));
    route(
        &mut router,
        &mut state,
        &initial,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 3,
            target: PriceScaleInputTarget::Body,
            coordinate: coordinate(50.0),
        },
    );
    let moved = route(
        &mut router,
        &mut state,
        &initial,
        PriceScaleInputEvent::PointerMove {
            pointer_id: 3,
            coordinate: coordinate(60.0),
        },
    )
    .range()
    .unwrap();

    assert!(
        route(
            &mut router,
            &mut state,
            &initial,
            PriceScaleInputEvent::PointerCancel { pointer_id: 3 },
        )
        .is_consumed()
    );
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
    assert_eq!(state.range(), Some(moved));
}

#[test]
fn explicit_router_cancel_releases_capture() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));
    route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 3,
            target: PriceScaleInputTarget::Axis,
            coordinate: coordinate(50.0),
        },
    );

    assert!(router.cancel(&mut state));
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
    assert!(!router.cancel(&mut state));
}

#[test]
fn wheel_zoom_is_routed_only_from_the_price_axis() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));

    let ignored = route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::Wheel {
            target: PriceScaleInputTarget::Body,
            coordinate: coordinate(50.0),
            delta_y: -100.0,
        },
    );
    assert!(!ignored.is_consumed());
    assert_eq!(state.range(), Some(range(0.0, 100.0)));

    let zoomed = route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::Wheel {
            target: PriceScaleInputTarget::Axis,
            coordinate: coordinate(50.0),
            delta_y: -100.0,
        },
    )
    .range()
    .unwrap();
    assert!(zoomed.span() < 100.0);
    assert_eq!(state.range(), Some(zoomed));
}

#[test]
fn wheel_events_outside_the_scale_ignore_non_finite_deltas() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));

    let outcome = route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::Wheel {
            target: PriceScaleInputTarget::Outside,
            coordinate: coordinate(50.0),
            delta_y: f64::NAN,
        },
    );
    assert!(!outcome.is_consumed());
}

#[test]
fn wheel_events_on_the_axis_reject_non_finite_deltas() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));

    let result = router.route(
        &mut state,
        &scale,
        PriceScaleInputEvent::Wheel {
            target: PriceScaleInputTarget::Axis,
            coordinate: coordinate(50.0),
            delta_y: f64::INFINITY,
        },
    );
    assert!(result.is_err());
}

#[test]
fn external_state_cancellation_drops_stale_pointer_capture() {
    let mut state = manual_state();
    let mut router = PriceScaleInputRouter::new();
    let scale = scale(range(0.0, 100.0));
    route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerDown {
            pointer_id: 5,
            target: PriceScaleInputTarget::Body,
            coordinate: coordinate(50.0),
        },
    );
    state.reset_auto_scale();

    let outcome = route(
        &mut router,
        &mut state,
        &scale,
        PriceScaleInputEvent::PointerMove {
            pointer_id: 5,
            coordinate: coordinate(60.0),
        },
    );
    assert!(!outcome.is_consumed());
    assert!(!router.has_pointer_capture());
}
