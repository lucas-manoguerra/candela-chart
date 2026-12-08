use super::{PriceCoordinate, PriceScale, PriceScaleError, PriceScaleMode, PriceScaleRange};

const MIN_SCALE_COEFFICIENT: f64 = 0.1;
const SCALE_ANCHOR_PADDING: f64 = 0.2;

/// Stateful vertical gestures that produce new immutable price-scale ranges.
///
/// The interaction object owns only gesture snapshots. The chart/model layer
/// remains responsible for applying returned ranges and disabling autoscale
/// after a manual scale gesture.
#[derive(Debug, Default)]
pub struct PriceScaleInteraction {
    gesture: Option<Gesture>,
}

#[derive(Clone, Copy, Debug)]
enum Gesture {
    Scrolling {
        start_coordinate: f64,
        range: PriceScaleRange,
        internal_height: f64,
        inverted: bool,
    },
    Scaling {
        start_point: f64,
        height: f64,
        range: PriceScaleRange,
    },
}

impl PriceScaleInteraction {
    /// Creates an idle interaction controller.
    pub const fn new() -> Self {
        Self { gesture: None }
    }

    /// Begins manual scrolling unless autoscale is active or another gesture owns the controller.
    pub fn start_scroll(
        &mut self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
        auto_scale: bool,
    ) -> bool {
        if auto_scale || self.gesture.is_some() {
            return false;
        }

        self.gesture = Some(Gesture::Scrolling {
            start_coordinate: coordinate.get(),
            range: scale.range(),
            internal_height: scale.internal_height(),
            inverted: scale.is_inverted(),
        });
        true
    }

    /// Returns the range shifted from the gesture's original snapshot.
    pub fn scroll_to(
        &self,
        coordinate: PriceCoordinate,
    ) -> Result<Option<PriceScaleRange>, PriceScaleError> {
        let Some(Gesture::Scrolling {
            start_coordinate,
            range,
            internal_height,
            inverted,
        }) = self.gesture
        else {
            return Ok(None);
        };

        let mut pixel_delta = coordinate.get() - start_coordinate;
        if inverted {
            pixel_delta *= -1.0;
        }

        let price_delta = pixel_delta * (range.span() / (internal_height - 1.0));
        PriceScaleRange::new(range.min() + price_delta, range.max() + price_delta).map(Some)
    }

    /// Ends a scroll gesture and releases its snapshot.
    pub fn end_scroll(&mut self) -> bool {
        self.end_gesture(GestureKind::Scroll)
    }

    /// Begins vertical scaling. Percentage and indexed-to-100 scales are not manually scalable.
    pub fn start_scale(&mut self, scale: &PriceScale, coordinate: PriceCoordinate) -> bool {
        if self.gesture.is_some()
            || matches!(
                scale.mode(),
                PriceScaleMode::Percentage | PriceScaleMode::IndexedTo100
            )
        {
            return false;
        }

        self.gesture = Some(Gesture::Scaling {
            start_point: scale.height() - coordinate.get(),
            height: scale.height(),
            range: scale.range(),
        });
        true
    }

    /// Returns the range scaled around its center using the original gesture snapshot.
    pub fn scale_to(
        &self,
        coordinate: PriceCoordinate,
    ) -> Result<Option<PriceScaleRange>, PriceScaleError> {
        let Some(Gesture::Scaling {
            start_point,
            height,
            range,
        }) = self.gesture
        else {
            return Ok(None);
        };

        let current_point = (height - coordinate.get()).max(0.0);
        let anchor_padding = (height - 1.0) * SCALE_ANCHOR_PADDING;
        let denominator = current_point + anchor_padding;
        let coefficient = ((start_point + anchor_padding) / denominator).max(MIN_SCALE_COEFFICIENT);

        scale_range_around_center(range, coefficient).map(Some)
    }

    /// Ends a scale gesture and releases its snapshot.
    pub fn end_scale(&mut self) -> bool {
        self.end_gesture(GestureKind::Scale)
    }

    /// Cancels whichever gesture is active, if any.
    pub fn cancel(&mut self) -> bool {
        self.gesture.take().is_some()
    }

    /// Returns whether a scroll or scale gesture is active.
    pub const fn is_active(&self) -> bool {
        self.gesture.is_some()
    }

    fn end_gesture(&mut self, kind: GestureKind) -> bool {
        let matches = matches!(
            (self.gesture, kind),
            (Some(Gesture::Scrolling { .. }), GestureKind::Scroll)
                | (Some(Gesture::Scaling { .. }), GestureKind::Scale)
        );
        if matches {
            self.gesture = None;
        }
        matches
    }
}

#[derive(Clone, Copy)]
enum GestureKind {
    Scroll,
    Scale,
}

fn scale_range_around_center(
    range: PriceScaleRange,
    coefficient: f64,
) -> Result<PriceScaleRange, PriceScaleError> {
    let half_span = range.span() * coefficient / 2.0;
    let center = range.min() + range.span() / 2.0;
    PriceScaleRange::new(center - half_span, center + half_span)
}
