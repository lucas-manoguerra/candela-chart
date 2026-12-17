use super::{
    HorizontalViewport, PriceCoordinate, PriceScale, PriceScaleError, PriceScaleRange,
    PriceScaleState, ScreenCoordinate, ViewportError,
};
use thiserror::Error;

/// A pointer position expressed in plot-local logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartPointerPosition {
    pub x: ScreenCoordinate,
    pub y: PriceCoordinate,
}

/// Renderer-independent pointer events for panning the chart body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChartPanInputEvent {
    PointerDown {
        pointer_id: u64,
        position: ChartPointerPosition,
    },
    PointerMove {
        pointer_id: u64,
        position: ChartPointerPosition,
    },
    PointerUp {
        pointer_id: u64,
    },
    PointerCancel {
        pointer_id: u64,
    },
}

/// Errors produced while coordinating the horizontal and vertical viewport.
#[derive(Clone, Copy, Debug, Error, PartialEq)]
pub enum ChartPanInputError {
    #[error(transparent)]
    Viewport(#[from] ViewportError),
    #[error(transparent)]
    PriceScale(#[from] PriceScaleError),
}

/// The result of routing one chart-pan event.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChartPanInputOutcome {
    consumed: bool,
    viewport: Option<HorizontalViewport>,
    price_range: Option<PriceScaleRange>,
}

impl ChartPanInputOutcome {
    pub const fn is_consumed(self) -> bool {
        self.consumed
    }
    /// Returns the horizontal viewport to publish after this event.
    pub const fn viewport(self) -> Option<HorizontalViewport> {
        self.viewport
    }
    /// Returns the vertical range to publish and use to rebuild price-scale geometry.
    pub const fn price_range(self) -> Option<PriceScaleRange> {
        self.price_range
    }

    const fn consumed(
        viewport: Option<HorizontalViewport>,
        price_range: Option<PriceScaleRange>,
    ) -> Self {
        Self {
            consumed: true,
            viewport,
            price_range,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct PointerCapture {
    pointer_id: u64,
    start_position: ChartPointerPosition,
    start_viewport: HorizontalViewport,
    plot_height: f64,
    inverted: bool,
    mode: super::PriceScaleMode,
    margins: super::PriceScaleMargins,
    source_margins: super::PriceScalePixelMargins,
}

/// Coordinates both axes from one captured pointer and one pair of gesture snapshots.
///
/// The router computes horizontal movement from the original viewport and total X
/// displacement, while PriceScaleState computes vertical movement from the captured
/// gesture origin. Both results therefore describe the same pointer event, including
/// diagonal movement. Hit testing and applying the returned immutable snapshots remain
/// responsibilities of the host application.
#[derive(Debug, Default)]
pub struct ChartPanInputRouter {
    capture: Option<PointerCapture>,
}

impl ChartPanInputRouter {
    pub const fn new() -> Self {
        Self { capture: None }
    }

    pub const fn has_pointer_capture(&self) -> bool {
        self.capture.is_some()
    }

    pub fn route(
        &mut self,
        viewport: &HorizontalViewport,
        state: &mut PriceScaleState,
        scale: &PriceScale,
        event: ChartPanInputEvent,
    ) -> Result<ChartPanInputOutcome, ChartPanInputError> {
        match event {
            ChartPanInputEvent::PointerDown {
                pointer_id,
                position,
            } => {
                if self.capture.is_some() || !state.start_scroll(scale, position.y) {
                    return Ok(ChartPanInputOutcome::default());
                }
                self.capture = Some(PointerCapture {
                    pointer_id,
                    start_position: position,
                    start_viewport: *viewport,
                    plot_height: scale.height(),
                    inverted: scale.is_inverted(),
                    mode: scale.mode(),
                    margins: scale.margins(),
                    source_margins: scale.source_margins(),
                });
                Ok(ChartPanInputOutcome::consumed(None, None))
            }
            ChartPanInputEvent::PointerMove {
                pointer_id,
                position,
            } => {
                let Some(capture) = self.capture else {
                    return Ok(ChartPanInputOutcome::default());
                };
                if capture.pointer_id != pointer_id {
                    return Ok(ChartPanInputOutcome::default());
                }
                if !state.is_interacting() {
                    self.capture = None;
                    return Ok(ChartPanInputOutcome::default());
                }
                if !same_geometry(capture, viewport, scale) {
                    self.capture = None;
                    state.cancel_interaction();
                    return Ok(ChartPanInputOutcome::default());
                }

                let delta_x = position.x.get() - capture.start_position.x.get();
                let logical_delta = -delta_x / capture.start_viewport.bar_spacing();
                let mut next_viewport = capture.start_viewport;
                next_viewport.pan_by(logical_delta)?;

                let price_range = state.scroll_to(scale, position.y)?;
                Ok(ChartPanInputOutcome::consumed(
                    Some(next_viewport),
                    price_range,
                ))
            }
            ChartPanInputEvent::PointerUp { pointer_id } => {
                Ok(self.finish(state, pointer_id, false))
            }
            ChartPanInputEvent::PointerCancel { pointer_id } => {
                Ok(self.finish(state, pointer_id, true))
            }
        }
    }

    /// Releases capture on host lifecycle events such as lost pointer capture or unmount.
    pub fn cancel(&mut self, state: &mut PriceScaleState) -> bool {
        if self.capture.take().is_some() {
            state.cancel_interaction();
            true
        } else {
            false
        }
    }

    fn finish(
        &mut self,
        state: &mut PriceScaleState,
        pointer_id: u64,
        cancel: bool,
    ) -> ChartPanInputOutcome {
        let Some(_capture) = self.capture else {
            return ChartPanInputOutcome::default();
        };
        if _capture.pointer_id != pointer_id {
            return ChartPanInputOutcome::default();
        }
        self.capture = None;
        if cancel {
            state.cancel_interaction();
        } else {
            state.end_scroll();
        }
        ChartPanInputOutcome::consumed(None, None)
    }
}

fn same_geometry(
    capture: PointerCapture,
    viewport: &HorizontalViewport,
    scale: &PriceScale,
) -> bool {
    capture.start_viewport.plot_width() == viewport.plot_width()
        && capture.start_viewport.bar_spacing() == viewport.bar_spacing()
        && capture.start_viewport.base_index() == viewport.base_index()
        && capture.plot_height == scale.height()
        && capture.inverted == scale.is_inverted()
        && capture.mode == scale.mode()
        && capture.margins == scale.margins()
        && capture.source_margins == scale.source_margins()
}
