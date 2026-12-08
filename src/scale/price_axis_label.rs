use super::{PriceAxisLabelLayoutError, PriceCoordinate};

/// Geometry for one visible, non-fixed price-axis label.
///
/// The original coordinate is immutable. Layout only changes the render
/// coordinate, allowing hit testing and data mapping to keep using the source
/// position while the renderer avoids overlapping text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceAxisLabel {
    coordinate: PriceCoordinate,
    render_coordinate: PriceCoordinate,
    height: f64,
    height_with_second_line: f64,
}

impl PriceAxisLabel {
    /// Creates a label with its normal and optional second-line pixel heights.
    pub fn new(
        coordinate: PriceCoordinate,
        height: f64,
        height_with_second_line: f64,
    ) -> Result<Self, PriceAxisLabelLayoutError> {
        if !height.is_finite()
            || height <= 0.0
            || !height_with_second_line.is_finite()
            || height_with_second_line < height
        {
            return Err(PriceAxisLabelLayoutError::InvalidLabelHeight);
        }

        Ok(Self {
            coordinate,
            render_coordinate: coordinate,
            height,
            height_with_second_line,
        })
    }

    /// Returns the source coordinate before collision adjustment.
    pub const fn coordinate(self) -> PriceCoordinate {
        self.coordinate
    }

    /// Returns the coordinate where the renderer should draw this label.
    pub const fn render_coordinate(self) -> PriceCoordinate {
        self.render_coordinate
    }

    /// Returns the normal rendered label height in pixels.
    pub const fn height(self) -> f64 {
        self.height
    }

    /// Returns the first-label height when a second line is present.
    pub const fn height_with_second_line(self) -> f64 {
        self.height_with_second_line
    }

    pub(super) fn set_render_coordinate(&mut self, coordinate: PriceCoordinate) {
        self.render_coordinate = coordinate;
    }
}
