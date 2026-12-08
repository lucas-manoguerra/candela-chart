use super::{PriceCoordinate, PriceScale, PriceScaleError, PriceScaleMode, PriceScaleRange};

const MIN_SCALE_COEFFICIENT: f64 = 0.1;
const SCALE_ANCHOR_PADDING: f64 = 0.2;
const WHEEL_ZOOM_SENSITIVITY: f64 = 0.002;
const MAX_WHEEL_ZOOM_FACTOR: f64 = 10.0;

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
    },
    Scaling {
        start_point: f64,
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
        });
        true
    }

    /// Returns the snapshot range shifted using the current scale geometry.
    pub fn scroll_to(
        &self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
        auto_scale: bool,
    ) -> Result<Option<PriceScaleRange>, PriceScaleError> {
        if auto_scale {
            return Ok(None);
        }

        let Some(Gesture::Scrolling {
            start_coordinate,
            range,
        }) = self.gesture
        else {
            return Ok(None);
        };

        let mut pixel_delta = coordinate.get() - start_coordinate;
        if scale.is_inverted() {
            pixel_delta *= -1.0;
        }

        let price_units_per_pixel = scale.range().span() / (scale.internal_height() - 1.0);
        let price_delta = pixel_delta * price_units_per_pixel;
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
            range: scale.range(),
        });
        true
    }

    /// Returns the snapshot range scaled using the current scale height.
    pub fn scale_to(
        &self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
    ) -> Result<Option<PriceScaleRange>, PriceScaleError> {
        if matches!(
            scale.mode(),
            PriceScaleMode::Percentage | PriceScaleMode::IndexedTo100
        ) {
            return Ok(None);
        }

        let Some(Gesture::Scaling { start_point, range }) = self.gesture else {
            return Ok(None);
        };

        let height = scale.height();
        let current_point = (height - coordinate.get()).max(0.0);
        let anchor_padding = (height - 1.0) * SCALE_ANCHOR_PADDING;
        let denominator = current_point + anchor_padding;
        let coefficient = ((start_point + anchor_padding) / denominator).max(MIN_SCALE_COEFFICIENT);

        scale_range_around_center(range, coefficient).map(Some)
    }

    /// Applies one vertical wheel event as an anchored zoom operation.
    ///
    /// `delta_y` follows the conventional wheel direction: positive values zoom
    /// out and negative values zoom in. Its unit is a logical pixel. The
    /// exponential response keeps small trackpad deltas smooth and bounds a
    /// single event to a factor between 0.1 and 10.0. The logical price beneath
    /// the pointer remains fixed. Percentage and indexed-to-100 scales are not
    /// manually scalable. Wheel zoom is ignored while a pointer gesture is active.
    pub fn zoom_by_wheel(
        &self,
        scale: &PriceScale,
        coordinate: PriceCoordinate,
        delta_y: f64,
    ) -> Result<Option<PriceScaleRange>, PriceScaleError> {
        if !delta_y.is_finite() {
            return Err(PriceScaleError::NonFiniteWheelDelta);
        }
        if self.gesture.is_some()
            || delta_y == 0.0
            || matches!(
                scale.mode(),
                PriceScaleMode::Percentage | PriceScaleMode::IndexedTo100
            )
        {
            return Ok(None);
        }

        let exponent_limit = MAX_WHEEL_ZOOM_FACTOR.ln();
        let exponent = (delta_y * WHEEL_ZOOM_SENSITIVITY).clamp(-exponent_limit, exponent_limit);
        let factor = exponent.exp();
        let anchor = scale.coordinate_to_logical(coordinate)?;
        let range = scale_range_around_anchor(scale.range(), anchor, factor)?;
        if range == scale.range() {
            Ok(None)
        } else {
            Ok(Some(range))
        }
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

fn scale_range_around_anchor(
    range: PriceScaleRange,
    anchor: f64,
    factor: f64,
) -> Result<PriceScaleRange, PriceScaleError> {
    let min = anchor + (range.min() - anchor) * factor;
    let max = anchor + (range.max() - anchor) * factor;
    PriceScaleRange::new(min, max)
}
