use candela_chart::{
    data::LogicalIndex,
    scale::{
        ChartPanInputEvent, ChartPanInputRouter, ChartPointerPosition, HorizontalViewport,
        PriceCoordinate, PriceScale, PriceScaleMode, PriceScaleOptions, PriceScaleRange,
        PriceScaleState, ScreenCoordinate,
    },
};

fn x(value: f64) -> ScreenCoordinate {
    ScreenCoordinate::new(value).unwrap()
}

fn y(value: f64) -> PriceCoordinate {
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

fn viewport() -> HorizontalViewport {
    HorizontalViewport::new(600.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap()
}

fn position(x_value: f64, y_value: f64) -> ChartPointerPosition {
    ChartPointerPosition {
        x: x(x_value),
        y: y(y_value),
    }
}

#[test]
fn diagonal_pointer_move_updates_both_axes_from_the_same_gesture() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let initial_viewport = viewport();
    let initial_scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    let down = router
        .route(
            &initial_viewport,
            &mut state,
            &initial_scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 7,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    assert!(down.is_consumed());
    assert!(router.has_pointer_capture());

    let moved = router
        .route(
            &initial_viewport,
            &mut state,
            &initial_scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 7,
                position: position(130.0, 60.0),
            },
        )
        .unwrap();

    let horizontal = moved.viewport().unwrap();
    let vertical = moved.price_range().unwrap();
    assert_ne!(horizontal.right_offset(), initial_viewport.right_offset());
    assert!(vertical.min() > 0.0);
    assert!(vertical.max() > 100.0);
}

#[test]
fn horizontal_only_move_does_not_change_price_range() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 1,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    let moved = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 1,
                position: position(130.0, 50.0),
            },
        )
        .unwrap();

    assert!(moved.viewport().is_some());
    assert_eq!(
        moved.price_range(),
        Some(PriceScaleRange::new(0.0, 100.0).unwrap())
    );
}

#[test]
fn wrong_pointer_cannot_move_or_release_capture() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 1,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    let moved = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 2,
                position: position(130.0, 60.0),
            },
        )
        .unwrap();
    let released = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerUp { pointer_id: 2 },
        )
        .unwrap();

    assert!(!moved.is_consumed());
    assert!(!released.is_consumed());
    assert!(router.has_pointer_capture());
    assert!(state.is_interacting());
}

#[test]
fn geometry_change_cancels_capture_without_publishing_partial_updates() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 3,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();

    let resized = HorizontalViewport::new(500.0, 6.0, 2.0, LogicalIndex::new(99)).unwrap();
    let moved = router
        .route(
            &resized,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 3,
                position: position(130.0, 60.0),
            },
        )
        .unwrap();

    assert!(!moved.is_consumed());
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
    assert_eq!(
        state.range(),
        Some(PriceScaleRange::new(0.0, 100.0).unwrap())
    );
}

#[test]
fn cancellation_releases_pointer_and_preserves_current_manual_range() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 9,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 9,
                position: position(110.0, 55.0),
            },
        )
        .unwrap();

    assert!(router.cancel(&mut state));
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
    assert!(state.range().unwrap().min() > 0.0);
    assert!(!router.cancel(&mut state));
}

#[test]
fn vertical_only_move_does_not_change_horizontal_viewport() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 2,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    let moved = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 2,
                position: position(100.0, 60.0),
            },
        )
        .unwrap();

    assert_eq!(moved.viewport(), Some(viewport));
    let range = moved.price_range().unwrap();
    assert!(range.min() > 0.0);
    assert!(range.max() > 100.0);
}

#[test]
fn pointer_cancel_ends_capture_without_reverting_the_last_published_range() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 5,
                position: position(100.0, 50.0),
            },
        )
        .unwrap();
    let moved = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerMove {
                pointer_id: 5,
                position: position(120.0, 55.0),
            },
        )
        .unwrap();
    let range = moved.price_range().unwrap();

    let cancelled = router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerCancel { pointer_id: 5 },
        )
        .unwrap();

    assert!(cancelled.is_consumed());
    assert!(!router.has_pointer_capture());
    assert!(!state.is_interacting());
    assert_eq!(state.range(), Some(range));
}

#[test]
fn failed_horizontal_preflight_does_not_advance_vertical_state() {
    let mut state = state();
    let mut router = ChartPanInputRouter::new();
    let viewport = viewport();
    let scale = scale(PriceScaleRange::new(0.0, 100.0).unwrap());

    router
        .route(
            &viewport,
            &mut state,
            &scale,
            ChartPanInputEvent::PointerDown {
                pointer_id: 11,
                position: position(-1.0e308, 50.0),
            },
        )
        .unwrap();

    let result = router.route(
        &viewport,
        &mut state,
        &scale,
        ChartPanInputEvent::PointerMove {
            pointer_id: 11,
            position: position(1.0e308, 70.0),
        },
    );

    assert!(matches!(
        result,
        Err(candela_chart::scale::ChartPanInputError::Viewport(_))
    ));
    assert_eq!(
        state.range(),
        Some(PriceScaleRange::new(0.0, 100.0).unwrap())
    );
    assert!(router.has_pointer_capture());
    assert!(state.is_interacting());
}
