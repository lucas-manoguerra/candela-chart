use super::{
    PriceCoordinate, PriceScale, PriceScaleError, PriceScaleInputEvent, PriceScaleInputTarget,
    PriceScaleRange, PriceScaleState,
};

/// Result of routing one input event.
///
/// consumed indicates that the router accepted ownership of the event. A
/// returned range means the caller should apply it and rebuild scale geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceScaleInputOutcome {
    consumed: bool,
    range: Option<PriceScaleRange>,
}

impl PriceScaleInputOutcome {
    /// Returns whether the event belongs to this price-scale interaction.
    pub const fn is_consumed(self) -> bool {
        self.consumed
    }

    /// Returns a changed range that the caller should apply, if any.
    pub const fn range(self) -> Option<PriceScaleRange> {
        self.range
    }

    const fn consumed(range: Option<PriceScaleRange>) -> Self {
        Self {
            consumed: true,
            range,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum CapturedGesture {
    Scroll,
    Scale,
}

#[derive(Clone, Copy, Debug)]
struct PointerCapture {
    pointer_id: u64,
    gesture: CapturedGesture,
}

/// Routes normalized input events into the renderer-independent price-scale state.
///
/// The frontend remains responsible for hit testing, platform delta normalization,
/// applying returned ranges, rebuilding geometry, and scheduling rendering.
#[derive(Debug, Default)]
pub struct PriceScaleInputRouter {
    capture: Option<PointerCapture>,
}

impl PriceScaleInputRouter {
    /// Creates an idle router.
    pub const fn new() -> Self {
        Self { capture: None }
    }

    /// Routes one event and returns any range update produced by it.
    pub fn route(
        &mut self,
        state: &mut PriceScaleState,
        scale: &PriceScale,
        event: PriceScaleInputEvent,
    ) -> Result<PriceScaleInputOutcome, PriceScaleError> {
        match event {
            PriceScaleInputEvent::PointerDown {
                pointer_id,
                target,
                coordinate,
            } => self.pointer_down(state, scale, pointer_id, target, coordinate),
            PriceScaleInputEvent::PointerMove {
                pointer_id,
                coordinate,
            } => self.pointer_move(state, scale, pointer_id, coordinate),
            PriceScaleInputEvent::PointerUp { pointer_id } => {
                Ok(self.pointer_up(state, pointer_id, false))
            }
            PriceScaleInputEvent::PointerCancel { pointer_id } => {
                Ok(self.pointer_up(state, pointer_id, true))
            }
            PriceScaleInputEvent::Wheel {
                target,
                coordinate,
                delta_y,
            } => {
                if target != PriceScaleInputTarget::Axis {
                    return Ok(PriceScaleInputOutcome::default());
                }

                state
                    .zoom_by_wheel(scale, coordinate, delta_y)
                    .map(PriceScaleInputOutcome::consumed)
            }
        }
    }

    /// Returns whether this router currently owns a pointer.
    pub const fn has_pointer_capture(&self) -> bool {
        self.capture.is_some()
    }

    /// Releases local pointer capture and cancels the corresponding state gesture.
    ///
    /// Returns true when a pointer capture was released, even if the state gesture
    /// had already been cancelled independently.
    pub fn cancel(&mut self, state: &mut PriceScaleState) -> bool {
        if self.capture.take().is_some() {
            state.cancel_interaction();
            true
        } else {
            false
        }
    }

    fn pointer_down(
        &mut self,
        state: &mut PriceScaleState,
        scale: &PriceScale,
        pointer_id: u64,
        target: PriceScaleInputTarget,
        coordinate: PriceCoordinate,
    ) -> Result<PriceScaleInputOutcome, PriceScaleError> {
        if self.capture.is_some() {
            return Ok(PriceScaleInputOutcome::default());
        }

        let gesture = match target {
            PriceScaleInputTarget::Outside => return Ok(PriceScaleInputOutcome::default()),
            PriceScaleInputTarget::Body if state.start_scroll(scale, coordinate) => {
                CapturedGesture::Scroll
            }
            PriceScaleInputTarget::Axis if state.start_scale(scale, coordinate) => {
                CapturedGesture::Scale
            }
            PriceScaleInputTarget::Body | PriceScaleInputTarget::Axis => {
                return Ok(PriceScaleInputOutcome::default());
            }
        };

        self.capture = Some(PointerCapture {
            pointer_id,
            gesture,
        });
        Ok(PriceScaleInputOutcome::consumed(None))
    }

    fn pointer_move(
        &mut self,
        state: &mut PriceScaleState,
        scale: &PriceScale,
        pointer_id: u64,
        coordinate: PriceCoordinate,
    ) -> Result<PriceScaleInputOutcome, PriceScaleError> {
        let Some(capture) = self.capture else {
            return Ok(PriceScaleInputOutcome::default());
        };
        if capture.pointer_id != pointer_id {
            return Ok(PriceScaleInputOutcome::default());
        }
        if !state.is_interacting() {
            self.capture = None;
            return Ok(PriceScaleInputOutcome::default());
        }

        let range = match capture.gesture {
            CapturedGesture::Scroll => state.scroll_to(scale, coordinate)?,
            CapturedGesture::Scale => state.scale_to(scale, coordinate)?,
        };
        Ok(PriceScaleInputOutcome::consumed(range))
    }

    fn pointer_up(
        &mut self,
        state: &mut PriceScaleState,
        pointer_id: u64,
        cancel: bool,
    ) -> PriceScaleInputOutcome {
        let Some(capture) = self.capture else {
            return PriceScaleInputOutcome::default();
        };
        if capture.pointer_id != pointer_id {
            return PriceScaleInputOutcome::default();
        }

        self.capture = None;
        if cancel {
            state.cancel_interaction();
        } else {
            match capture.gesture {
                CapturedGesture::Scroll => {
                    state.end_scroll();
                }
                CapturedGesture::Scale => {
                    state.end_scale();
                }
            }
        }
        PriceScaleInputOutcome::consumed(None)
    }
}
