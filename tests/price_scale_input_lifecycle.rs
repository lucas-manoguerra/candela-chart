use candela_chart::scale::{
    PriceCoordinate, PriceScale, PriceScaleInputEvent, PriceScaleInputRouter,
    PriceScaleInputTarget, PriceScaleMode, PriceScaleOptions, PriceScaleRange, PriceScaleState,
};

fn coordinate(value: f64) -> PriceCoordinate {
    PriceCoordinate::new(value).unwrap()
}

fn scale(range: PriceScaleRange) -> PriceScale {
    PriceScale::new(100.0, range, PriceScaleOptions::new(PriceScaleMode::Normal)).unwrap()
}

fn state() -> PriceScaleState {
    let mut state = PriceScaleState::new();
    state.set_manual_range(PriceScaleRange::new(0.0, 100.0).unwrap());
    state
}

#[test]
fn wheel_during_pointer_capture_is_consumed_without_changing_the_range() {
    let mut state = state();
    let mut router = PriceScaleInputRouter::new();
    let current = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &mut state,
            &current,
            PriceScaleInputEvent::PointerDown {
                pointer_id: 9,
                target: PriceScaleInputTarget::Body,
                coordinate: coordinate(50.0),
            },
        )
        .unwrap();

    let outcome = router
        .route(
            &mut state,
            &current,
            PriceScaleInputEvent::Wheel {
                target: PriceScaleInputTarget::Axis,
                coordinate: coordinate(50.0),
                delta_y: -100.0,
            },
        )
        .unwrap();

    assert!(outcome.is_consumed());
    assert_eq!(outcome.range(), None);
    assert_eq!(
        state.range(),
        Some(PriceScaleRange::new(0.0, 100.0).unwrap())
    );
    assert!(router.has_pointer_capture());
}

#[test]
fn stale_geometry_does_not_end_or_mutate_the_captured_gesture() {
    let mut state = state();
    let mut router = PriceScaleInputRouter::new();
    let current = scale(PriceScaleRange::new(0.0, 100.0).unwrap());
    router
        .route(
            &mut state,
            &current,
            PriceScaleInputEvent::PointerDown {
                pointer_id: 4,
                target: PriceScaleInputTarget::Body,
                coordinate: coordinate(50.0),
            },
        )
        .unwrap();

    let stale = scale(PriceScaleRange::new(10.0, 110.0).unwrap());
    let outcome = router
        .route(
            &mut state,
            &stale,
            PriceScaleInputEvent::PointerMove {
                pointer_id: 4,
                coordinate: coordinate(60.0),
            },
        )
        .unwrap();

    assert!(outcome.is_consumed());
    assert_eq!(outcome.range(), None);
    assert!(router.has_pointer_capture());
    assert!(state.is_interacting());
    assert_eq!(
        state.range(),
        Some(PriceScaleRange::new(0.0, 100.0).unwrap())
    );
}

#[test]
fn explicit_cancel_reports_released_capture_after_external_state_reset() {
    let mut state = state();
    let mut router = PriceScaleInputRouter::new();
    let current = scale(PriceScaleRange::new(0.0, 100.0).unwrap());
    router
        .route(
            &mut state,
            &current,
            PriceScaleInputEvent::PointerDown {
                pointer_id: 12,
                target: PriceScaleInputTarget::Axis,
                coordinate: coordinate(50.0),
            },
        )
        .unwrap();
    state.reset_auto_scale();

    assert!(router.cancel(&mut state));
    assert!(!router.has_pointer_capture());
    assert!(!router.cancel(&mut state));
}
