use crate::{
    annotations::{PriceLineCollection, PriceLineError, PriceLineHandle},
    layout::LayoutRect,
    render::Point,
    scale::{PriceCoordinate, PriceScale, PriceTransform},
};

/// Pointer events for dragging one custom price line.
///
/// The frontend performs plot hit testing first and supplies the selected
/// collection handle in PointerDown. The router owns pointer capture and
/// translates subsequent plot-local coordinates into the line's raw price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PriceLineInputEvent {
    PointerDown {
        pointer_id: u64,
        handle: PriceLineHandle,
    },
    /// Captures a line selected through its fixed price-axis label.
    PointerDownOnAxisLabel {
        pointer_id: u64,
        handle: PriceLineHandle,
    },
    /// Hit-tests the plot and captures its topmost visible price line.
    PointerDownAt {
        pointer_id: u64,
        plot: LayoutRect,
        pointer: Point,
    },
    PointerMove {
        pointer_id: u64,
        coordinate: PriceCoordinate,
    },
    PointerUp {
        pointer_id: u64,
    },
    PointerCancel {
        pointer_id: u64,
    },
}

/// Result of routing one custom price-line pointer event.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceLineInputOutcome {
    consumed: bool,
    handle: Option<PriceLineHandle>,
    price: Option<f64>,
}

impl PriceLineInputOutcome {
    pub const fn is_consumed(self) -> bool {
        self.consumed
    }

    pub const fn handle(self) -> Option<PriceLineHandle> {
        self.handle
    }

    /// Current raw price when a drag move or cancellation updated the line.
    pub const fn price(self) -> Option<f64> {
        self.price
    }

    const fn ignored() -> Self {
        Self {
            consumed: false,
            handle: None,
            price: None,
        }
    }

    const fn consumed(handle: PriceLineHandle, price: Option<f64>) -> Self {
        Self {
            consumed: true,
            handle: Some(handle),
            price,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum PointerDownTarget {
    PlotLine,
    AxisLabel,
}

#[derive(Clone, Copy, Debug)]
struct PointerCapture {
    pointer_id: u64,
    handle: PriceLineHandle,
    initial_price: f64,
}

/// Routes captured pointer gestures into a custom price-line collection.
///
/// Hit testing remains the frontend's responsibility. Once a visible line is
/// selected, this router captures its handle until pointer-up or cancellation.
/// Cancelling restores the original raw price.
#[derive(Debug, Default)]
pub struct PriceLineInputRouter {
    capture: Option<PointerCapture>,
}

impl PriceLineInputRouter {
    pub const fn new() -> Self {
        Self { capture: None }
    }

    pub const fn has_pointer_capture(&self) -> bool {
        self.capture.is_some()
    }

    pub fn route(
        &mut self,
        collection: &mut PriceLineCollection,
        scale: &PriceScale,
        transform: &PriceTransform,
        event: PriceLineInputEvent,
    ) -> Result<PriceLineInputOutcome, PriceLineError> {
        match event {
            PriceLineInputEvent::PointerDown { pointer_id, handle } => {
                self.pointer_down(collection, pointer_id, handle, PointerDownTarget::PlotLine)
            }
            PriceLineInputEvent::PointerDownOnAxisLabel { pointer_id, handle } => {
                self.pointer_down(collection, pointer_id, handle, PointerDownTarget::AxisLabel)
            }
            PriceLineInputEvent::PointerDownAt {
                pointer_id,
                plot,
                pointer,
            } => {
                let Some(handle) = collection.hit_test_in_plot(plot, pointer, scale, transform)?
                else {
                    return Ok(PriceLineInputOutcome::ignored());
                };
                self.pointer_down(collection, pointer_id, handle, PointerDownTarget::PlotLine)
            }
            PriceLineInputEvent::PointerMove {
                pointer_id,
                coordinate,
            } => self.pointer_move(collection, scale, transform, pointer_id, coordinate),
            PriceLineInputEvent::PointerUp { pointer_id } => {
                Ok(self.pointer_end(collection, pointer_id, false))
            }
            PriceLineInputEvent::PointerCancel { pointer_id } => {
                Ok(self.pointer_end(collection, pointer_id, true))
            }
        }
    }

    /// Releases capture and restores the initial price when a drag is active.
    ///
    /// This is useful when the owning window loses focus or the frontend
    /// receives a platform-level cancellation without a matching pointer event.
    pub fn cancel(&mut self, collection: &mut PriceLineCollection) -> bool {
        let Some(capture) = self.capture.take() else {
            return false;
        };
        let _ = collection.set_price(capture.handle, capture.initial_price);
        true
    }

    fn pointer_down(
        &mut self,
        collection: &PriceLineCollection,
        pointer_id: u64,
        handle: PriceLineHandle,
        target: PointerDownTarget,
    ) -> Result<PriceLineInputOutcome, PriceLineError> {
        if self.capture.is_some() {
            return Ok(PriceLineInputOutcome::ignored());
        }

        let Some(line) = collection.get(handle) else {
            return Ok(PriceLineInputOutcome::ignored());
        };
        let visible = match target {
            PointerDownTarget::PlotLine => line.line_visible(),
            PointerDownTarget::AxisLabel => line.axis_label_visible(),
        };
        if !visible {
            return Ok(PriceLineInputOutcome::ignored());
        }

        self.capture = Some(PointerCapture {
            pointer_id,
            handle,
            initial_price: line.price(),
        });
        Ok(PriceLineInputOutcome::consumed(handle, None))
    }

    fn pointer_move(
        &mut self,
        collection: &mut PriceLineCollection,
        scale: &PriceScale,
        transform: &PriceTransform,
        pointer_id: u64,
        coordinate: PriceCoordinate,
    ) -> Result<PriceLineInputOutcome, PriceLineError> {
        let Some(capture) = self.capture else {
            return Ok(PriceLineInputOutcome::ignored());
        };
        if capture.pointer_id != pointer_id {
            return Ok(PriceLineInputOutcome::ignored());
        }
        if collection.get(capture.handle).is_none() {
            self.capture = None;
            return Ok(PriceLineInputOutcome::ignored());
        }

        collection.set_price_from_coordinate(capture.handle, coordinate, scale, transform)?;
        let price = collection.get(capture.handle).map(|line| line.price());
        Ok(PriceLineInputOutcome::consumed(capture.handle, price))
    }

    fn pointer_end(
        &mut self,
        collection: &mut PriceLineCollection,
        pointer_id: u64,
        cancel: bool,
    ) -> PriceLineInputOutcome {
        let Some(capture) = self.capture else {
            return PriceLineInputOutcome::ignored();
        };
        if capture.pointer_id != pointer_id {
            return PriceLineInputOutcome::ignored();
        }

        self.capture = None;
        if cancel {
            let _ = collection.set_price(capture.handle, capture.initial_price);
        }
        let price = collection.get(capture.handle).map(|line| line.price());
        PriceLineInputOutcome::consumed(capture.handle, price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        annotations::PriceLine,
        scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange},
    };

    fn scale() -> (PriceScale, PriceTransform) {
        let scale = PriceScale::new(
            200.0,
            PriceScaleRange::new(-100.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Percentage),
        )
        .unwrap();
        (scale, PriceTransform::percentage(100.0).unwrap())
    }

    fn collection() -> (PriceLineCollection, PriceLineHandle) {
        let mut collection = PriceLineCollection::new();
        let handle = collection
            .insert(
                PriceLine::new(110.0)
                    .unwrap()
                    .with_id("entry")
                    .with_title("Entry"),
            )
            .unwrap();
        (collection, handle)
    }

    #[test]
    fn captures_matching_pointer_and_updates_price_through_series_transform() {
        let (mut collection, handle) = collection();
        let (scale, transform) = scale();
        let mut router = PriceLineInputRouter::new();

        let down = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDown {
                    pointer_id: 7,
                    handle,
                },
            )
            .unwrap();
        assert!(down.is_consumed());
        assert_eq!(down.handle(), Some(handle));
        assert!(router.has_pointer_capture());

        let coordinate = scale.price_to_coordinate(125.0, &transform).unwrap();
        let unrelated = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerMove {
                    pointer_id: 8,
                    coordinate,
                },
            )
            .unwrap();
        assert!(!unrelated.is_consumed());
        assert_eq!(collection.get(handle).unwrap().price(), 110.0);

        let moved = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerMove {
                    pointer_id: 7,
                    coordinate,
                },
            )
            .unwrap();
        assert!(moved.is_consumed());
        assert!((moved.price().unwrap() - 125.0).abs() < 1.0e-9);
        assert_eq!(collection.get(handle).unwrap().title(), "Entry");

        let up = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerUp { pointer_id: 7 },
            )
            .unwrap();
        assert!(up.is_consumed());
        assert!(!router.has_pointer_capture());
        assert!((collection.get(handle).unwrap().price() - 125.0).abs() < 1.0e-9);
    }

    #[test]
    fn cancellation_restores_original_price() {
        let (mut collection, handle) = collection();
        let (scale, transform) = scale();
        let mut router = PriceLineInputRouter::new();
        router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDown {
                    pointer_id: 1,
                    handle,
                },
            )
            .unwrap();

        let coordinate = scale.price_to_coordinate(140.0, &transform).unwrap();
        router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerMove {
                    pointer_id: 1,
                    coordinate,
                },
            )
            .unwrap();
        let cancelled = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerCancel { pointer_id: 1 },
            )
            .unwrap();

        assert!(cancelled.is_consumed());
        assert_eq!(cancelled.price(), Some(110.0));
        assert!(!router.has_pointer_capture());
        assert_eq!(collection.get(handle).unwrap().price(), 110.0);
    }

    #[test]
    fn hidden_or_missing_lines_cannot_start_a_drag() {
        let mut collection = PriceLineCollection::new();
        let hidden = collection
            .insert(PriceLine::new(10.0).unwrap().with_line_visible(false))
            .unwrap();
        let (scale, transform) = scale();
        let mut router = PriceLineInputRouter::new();

        let missing = collection.insert(PriceLine::new(20.0).unwrap()).unwrap();
        collection.remove(missing).unwrap();

        for handle in [hidden, missing] {
            let outcome = router
                .route(
                    &mut collection,
                    &scale,
                    &transform,
                    PriceLineInputEvent::PointerDown {
                        pointer_id: 1,
                        handle,
                    },
                )
                .unwrap();
            assert!(!outcome.is_consumed());
        }
        assert!(!router.has_pointer_capture());
    }

    #[test]
    fn pointer_down_at_hit_tests_and_captures_the_topmost_line() {
        use crate::{
            layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
            render::Point,
        };

        let mut collection = PriceLineCollection::new();
        let first = collection.insert(PriceLine::new(110.0).unwrap()).unwrap();
        let second = collection.insert(PriceLine::new(110.0).unwrap()).unwrap();
        let (scale, transform) = scale();
        let pane = ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0];
        let coordinate = scale.price_to_coordinate(110.0, &transform).unwrap();
        let pointer =
            Point::new(pane.plot().x() + 20.0, pane.plot().y() + coordinate.get()).unwrap();
        let mut router = PriceLineInputRouter::new();

        let down = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDownAt {
                    pointer_id: 4,
                    plot: pane.plot(),
                    pointer,
                },
            )
            .unwrap();

        assert!(down.is_consumed());
        assert_eq!(down.handle(), Some(second));
        assert_ne!(down.handle(), Some(first));

        let moved_coordinate = scale.price_to_coordinate(125.0, &transform).unwrap();
        router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerMove {
                    pointer_id: 4,
                    coordinate: moved_coordinate,
                },
            )
            .unwrap();
        assert_eq!(collection.get(first).unwrap().price(), 110.0);
        assert!((collection.get(second).unwrap().price() - 125.0).abs() < 1.0e-9);
    }

    #[test]
    fn pointer_down_at_ignores_axis_gutters_and_empty_plot_space() {
        use crate::{
            layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
            render::Point,
        };

        let (mut collection, _) = collection();
        let (scale, transform) = scale();
        let pane = ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0];
        let mut router = PriceLineInputRouter::new();
        let outside = Point::new(pane.price_axis().x(), pane.plot().y() + 80.0).unwrap();

        let outcome = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDownAt {
                    pointer_id: 5,
                    plot: pane.plot(),
                    pointer: outside,
                },
            )
            .unwrap();

        assert!(!outcome.is_consumed());
        assert!(!router.has_pointer_capture());
    }

    #[test]
    fn axis_label_pointer_down_can_capture_a_line_without_a_visible_plot_line() {
        let mut collection = PriceLineCollection::new();
        let handle = collection
            .insert(
                PriceLine::new(110.0)
                    .unwrap()
                    .with_line_visible(false)
                    .with_axis_label_visible(true),
            )
            .unwrap();
        let (scale, transform) = scale();
        let mut router = PriceLineInputRouter::new();

        let outcome = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDownOnAxisLabel {
                    pointer_id: 12,
                    handle,
                },
            )
            .unwrap();

        assert!(outcome.is_consumed());
        assert_eq!(outcome.handle(), Some(handle));
        assert!(router.has_pointer_capture());
    }

    #[test]
    fn hidden_axis_label_cannot_start_a_label_drag() {
        let mut collection = PriceLineCollection::new();
        let handle = collection
            .insert(
                PriceLine::new(110.0)
                    .unwrap()
                    .with_line_visible(false)
                    .with_axis_label_visible(false),
            )
            .unwrap();
        let (scale, transform) = scale();
        let mut router = PriceLineInputRouter::new();

        let outcome = router
            .route(
                &mut collection,
                &scale,
                &transform,
                PriceLineInputEvent::PointerDownOnAxisLabel {
                    pointer_id: 12,
                    handle,
                },
            )
            .unwrap();

        assert!(!outcome.is_consumed());
        assert!(!router.has_pointer_capture());
    }

    #[test]
    fn failed_coordinate_conversion_keeps_price_and_capture_unchanged() {
        let (mut collection, handle) = collection();
        let (scale, _) = scale();
        let wrong_transform = PriceTransform::normal();
        let mut router = PriceLineInputRouter::new();
        router
            .route(
                &mut collection,
                &scale,
                &wrong_transform,
                PriceLineInputEvent::PointerDown {
                    pointer_id: 3,
                    handle,
                },
            )
            .unwrap();

        assert_eq!(
            router.route(
                &mut collection,
                &scale,
                &wrong_transform,
                PriceLineInputEvent::PointerMove {
                    pointer_id: 3,
                    coordinate: PriceCoordinate::new(80.0).unwrap(),
                },
            ),
            Err(PriceLineError::PriceScale(
                crate::scale::PriceScaleError::TransformModeMismatch
            ))
        );
        assert_eq!(collection.get(handle).unwrap().price(), 110.0);
        assert!(router.has_pointer_capture());
    }
}
