use super::PriceCoordinate;

/// Frontend hit-test result used to route price-scale pointer and wheel input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceScaleInputTarget {
    /// The pointer is outside the price-scale interaction region.
    Outside,
    /// The plot-facing body of the scale, used for vertical scrolling.
    Body,
    /// The price-axis gutter, used for vertical scaling and wheel zoom.
    Axis,
}

/// Platform-independent input events for one price scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PriceScaleInputEvent {
    /// Starts a pointer gesture using the caller's hit-test result.
    PointerDown {
        pointer_id: u64,
        target: PriceScaleInputTarget,
        coordinate: PriceCoordinate,
    },
    /// Updates the gesture captured by the matching pointer identifier.
    PointerMove {
        pointer_id: u64,
        coordinate: PriceCoordinate,
    },
    /// Ends the gesture captured by the matching pointer identifier.
    PointerUp { pointer_id: u64 },
    /// Cancels the gesture captured by the matching pointer identifier.
    PointerCancel { pointer_id: u64 },
    /// Applies wheel zoom when hit testing identifies the price-axis gutter.
    ///
    /// delta_y must already be normalized to logical pixels by the frontend.
    Wheel {
        target: PriceScaleInputTarget,
        coordinate: PriceCoordinate,
        delta_y: f64,
    },
}
