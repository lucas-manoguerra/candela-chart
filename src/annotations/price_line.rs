//! Renderer-independent custom price-line annotation contract.

use crate::{
    layout::LayoutRect,
    render::{
        Color, Point, PriceAxisMarker, PriceAxisMarkerError, PriceAxisMarkerStyle, PriceLineTitle,
        PriceLineTitleError, Stroke,
        StrokePattern,
    },
    scale::{PriceCoordinate, PriceScale, PriceScaleError, PriceTransform},
};

/// A custom horizontal price line attached to a series or chart pane.
///
/// The raw price remains in the source series' price domain. A frontend uses
/// the owning series' PriceTransform and PriceScale to resolve its pixel
/// coordinate, then builds the visual overlay with PriceAxisMarker.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceLine {
    id: Option<String>,
    price: f64,
    stroke: Stroke,
    line_visible: bool,
    axis_label_visible: bool,
    title: String,
    axis_label_background: Option<Color>,
    axis_label_text_color: Option<Color>,
    hit_test_tolerance: f64,
}

impl PriceLine {
    /// Creates a price line with defaults aligned with Lightweight Charts 5.3.0.
    ///
    /// Defaults: dashed 1px red line, visible line and axis label, empty title,
    /// inherited axis-label background/text colors, and 7px hit-test tolerance.
    pub fn new(price: f64) -> Result<Self, PriceLineError> {
        if !price.is_finite() {
            return Err(PriceLineError::NonFinitePrice);
        }
        let stroke = Stroke::with_pattern(Color::rgba(255, 0, 0, 255), 1.0, StrokePattern::Dashed)
            .expect("the default stroke width is valid");
        Ok(Self {
            id: None,
            price,
            stroke,
            line_visible: true,
            axis_label_visible: true,
            title: String::new(),
            axis_label_background: None,
            axis_label_text_color: None,
            hit_test_tolerance: 7.0,
        })
    }

    /// Sets an optional stable identifier for API and interaction lookup.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Replaces the visual line stroke.
    pub const fn with_stroke(mut self, stroke: Stroke) -> Self {
        self.stroke = stroke;
        self
    }

    /// Controls visibility of the horizontal line in the plot.
    pub const fn with_line_visible(mut self, visible: bool) -> Self {
        self.line_visible = visible;
        self
    }

    /// Controls visibility of the fixed price-axis label.
    pub const fn with_axis_label_visible(mut self, visible: bool) -> Self {
        self.axis_label_visible = visible;
        self
    }

    /// Sets optional text displayed in the pane alongside the price marker.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// Overrides the label background and text colors independently.
    ///
    /// None leaves the corresponding value from PriceAxisMarkerStyle unchanged.
    pub const fn with_axis_label_colors(
        mut self,
        background: Option<Color>,
        text: Option<Color>,
    ) -> Self {
        self.axis_label_background = background;
        self.axis_label_text_color = text;
        self
    }

    /// Sets the extra pointer hit-test tolerance on each side of the line.
    pub fn with_hit_test_tolerance(mut self, tolerance: f64) -> Result<Self, PriceLineError> {
        if !tolerance.is_finite() {
            return Err(PriceLineError::NonFiniteHitTestTolerance);
        }
        if tolerance < 0.0 {
            return Err(PriceLineError::NegativeHitTestTolerance);
        }
        self.hit_test_tolerance = tolerance;
        Ok(self)
    }

    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// Resolves the source price into plot-local pixels using its owning scale.
    ///
    /// The transform is supplied by the owning series, so percentage, indexed,
    /// logarithmic, and normal series can share a price scale safely.
    pub fn coordinate(
        &self,
        scale: &PriceScale,
        transform: &PriceTransform,
    ) -> Result<PriceCoordinate, PriceLineError> {
        Ok(scale.price_to_coordinate(self.price, transform)?)
    }

    /// Builds a fixed-axis marker using this line's independent visibility and style.
    ///
    /// The supplied marker style provides theme defaults. Explicit axis-label
    /// colors on this price line override those defaults; the line's own stroke
    /// always takes precedence over the theme line.
    pub fn to_marker(
        &self,
        coordinate: PriceCoordinate,
        text: impl Into<String>,
        text_width: f64,
        label_height: f64,
        style: PriceAxisMarkerStyle,
    ) -> Result<PriceAxisMarker, PriceAxisMarkerError> {
        let line = self.line_visible.then_some(self.stroke);
        let mut style = style.with_line(line);
        if let Some(background) = self.axis_label_background {
            style = style.with_label_fill(background);
        }
        if let Some(text_color) = self.axis_label_text_color {
            style = style.with_text_color(text_color);
        }

        Ok(
            PriceAxisMarker::new(coordinate, text, text_width, label_height, style)?
                .with_label_visible(self.axis_label_visible),
        )
    }

    /// Builds the optional plot title using renderer-measured text geometry.
    ///
    /// Empty titles produce no scene input. The frontend supplies theme styling
    /// separately through PriceLineTitleStyle.
    pub fn to_title(
        &self,
        coordinate: PriceCoordinate,
        text_width: f64,
        height: f64,
    ) -> Result<Option<PriceLineTitle>, PriceLineTitleError> {
        if self.title.is_empty() {
            return Ok(None);
        }
        Ok(Some(PriceLineTitle::new(
            coordinate,
            self.title.clone(),
            text_width,
            height,
        )?))
    }

    /// Tests whether a pointer is within this visible line's vertical hit area.
    ///
    /// The tolerance extends equally above and below the original plot-local
    /// line coordinate. Axis-label hit testing is a separate frontend concern.
    pub fn hit_test(
        &self,
        line_coordinate: PriceCoordinate,
        pointer_coordinate: PriceCoordinate,
    ) -> bool {
        self.line_visible
            && (pointer_coordinate.get() - line_coordinate.get()).abs() <= self.hit_test_tolerance
    }

    /// Tests a chart-local pointer against the line within its owning plot.
    ///
    /// The plot rectangle constrains both axes. The line coordinate remains
    /// plot-local, while the pointer is chart-local; the plot origin is removed
    /// before comparing vertical distance. The right and bottom plot edges are
    /// exclusive so axis gutters do not count as plot hits.
    pub fn hit_test_in_plot(
        &self,
        plot: LayoutRect,
        line_coordinate: PriceCoordinate,
        pointer: Point,
    ) -> bool {
        if !self.line_visible {
            return false;
        }

        let local_x = pointer.x() - plot.x();
        let local_y = pointer.y() - plot.y();
        let line_y = line_coordinate.get();
        local_x >= 0.0
            && local_x < plot.width()
            && local_y >= 0.0
            && local_y < plot.height()
            && line_y >= 0.0
            && line_y < plot.height()
            && (local_y - line_y).abs() <= self.hit_test_tolerance
    }

    /// Updates the raw source price without changing the line's other options.
    pub fn set_price(&mut self, price: f64) -> Result<(), PriceLineError> {
        if !price.is_finite() {
            return Err(PriceLineError::NonFinitePrice);
        }
        self.price = price;
        Ok(())
    }

    pub const fn price(&self) -> f64 {
        self.price
    }

    pub const fn stroke(&self) -> Stroke {
        self.stroke
    }

    pub const fn line_visible(&self) -> bool {
        self.line_visible
    }

    pub const fn axis_label_visible(&self) -> bool {
        self.axis_label_visible
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub const fn axis_label_background(&self) -> Option<Color> {
        self.axis_label_background
    }

    pub const fn axis_label_text_color(&self) -> Option<Color> {
        self.axis_label_text_color
    }

    pub const fn hit_test_tolerance(&self) -> f64 {
        self.hit_test_tolerance
    }
}

#[derive(Clone, Copy, Debug, Eq, thiserror::Error, PartialEq)]
pub enum PriceLineError {
    #[error("price-line price must be finite")]
    NonFinitePrice,
    #[error("price-line hit-test tolerance must be finite")]
    NonFiniteHitTestTolerance,
    #[error("price-line hit-test tolerance must be non-negative")]
    NegativeHitTestTolerance,
    #[error(transparent)]
    PriceScale(#[from] PriceScaleError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_established_custom_price_line_contract() {
        let line = PriceLine::new(42.5).unwrap();

        assert_eq!(line.price(), 42.5);
        assert_eq!(line.stroke().color(), Color::rgba(255, 0, 0, 255));
        assert_eq!(line.stroke().width(), 1.0);
        assert_eq!(line.stroke().pattern(), StrokePattern::Dashed);
        assert!(line.line_visible());
        assert!(line.axis_label_visible());
        assert_eq!(line.title(), "");
        assert_eq!(line.axis_label_background(), None);
        assert_eq!(line.axis_label_text_color(), None);
        assert_eq!(line.hit_test_tolerance(), 7.0);
        assert_eq!(line.id(), None);
    }

    #[test]
    fn builder_options_preserve_independent_line_and_axis_visibility() {
        let stroke =
            Stroke::with_pattern(Color::rgba(20, 80, 180, 255), 3.0, StrokePattern::Dotted)
                .unwrap();
        let background = Color::rgba(20, 80, 180, 255);
        let text = Color::rgba(255, 255, 255, 255);
        let line = PriceLine::new(12.0)
            .unwrap()
            .with_id("risk-stop")
            .with_stroke(stroke)
            .with_line_visible(false)
            .with_axis_label_visible(true)
            .with_title("Stop loss")
            .with_axis_label_colors(Some(background), Some(text))
            .with_hit_test_tolerance(2.5)
            .unwrap();

        assert_eq!(line.id(), Some("risk-stop"));
        assert_eq!(line.stroke(), stroke);
        assert!(!line.line_visible());
        assert!(line.axis_label_visible());
        assert_eq!(line.title(), "Stop loss");
        assert_eq!(line.axis_label_background(), Some(background));
        assert_eq!(line.axis_label_text_color(), Some(text));
        assert_eq!(line.hit_test_tolerance(), 2.5);
    }

    #[test]
    fn resolves_price_through_the_owning_series_transform() {
        use crate::scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange};

        let scale = PriceScale::new(
            200.0,
            PriceScaleRange::new(-100.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Percentage),
        )
        .unwrap();
        let transform = PriceTransform::percentage(100.0).unwrap();
        let line = PriceLine::new(110.0).unwrap();

        assert_eq!(
            line.coordinate(&scale, &transform).unwrap(),
            scale.price_to_coordinate(110.0, &transform).unwrap()
        );
    }

    #[test]
    fn rejects_a_series_transform_that_does_not_match_the_shared_scale() {
        use crate::scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange};

        let scale = PriceScale::new(
            200.0,
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let line = PriceLine::new(50.0).unwrap();
        let transform = PriceTransform::percentage(100.0).unwrap();

        assert_eq!(
            line.coordinate(&scale, &transform),
            Err(PriceLineError::PriceScale(
                PriceScaleError::TransformModeMismatch
            ))
        );
    }

    #[test]
    fn maps_independent_visibility_and_custom_colors_into_fixed_marker_scene() {
        use crate::{
            layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
            render::{PriceAxisMarkerSceneBuilder, Primitive, RenderScene},
            scale::PriceCoordinate,
        };

        let pane = ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0];
        let theme = PriceAxisMarkerStyle::new(
            None,
            Color::rgba(20, 20, 20, 255),
            None,
            Color::rgba(255, 255, 255, 255),
            12.0,
            4.0,
        )
        .unwrap();
        let coordinate = PriceCoordinate::new(80.0).unwrap();

        let line_only = PriceLine::new(10.0)
            .unwrap()
            .with_axis_label_visible(false)
            .to_marker(coordinate, "10.00", 30.0, 18.0, theme)
            .unwrap();
        let mut scene = RenderScene::new();
        assert_eq!(
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane, &[line_only], 0).unwrap(),
            1
        );
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { .. }
        ));

        scene.clear();
        let label_only = PriceLine::new(10.0)
            .unwrap()
            .with_line_visible(false)
            .with_axis_label_visible(true)
            .with_axis_label_colors(
                Some(Color::rgba(10, 90, 140, 255)),
                Some(Color::rgba(255, 255, 255, 255)),
            )
            .to_marker(coordinate, "10.00", 30.0, 18.0, theme)
            .unwrap();
        assert_eq!(
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane, &[label_only], 0).unwrap(),
            2
        );
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Rectangle { fill: Some(color), .. }
                if *color == Color::rgba(10, 90, 140, 255)
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Text { .. }
        ));

        scene.clear();
        let hidden = PriceLine::new(10.0)
            .unwrap()
            .with_line_visible(false)
            .with_axis_label_visible(false)
            .to_marker(coordinate, "10.00", 30.0, 18.0, theme)
            .unwrap();
        assert_eq!(
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane, &[hidden], 0).unwrap(),
            0
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn hit_testing_uses_symmetric_tolerance_and_respects_line_visibility() {
        use crate::scale::PriceCoordinate;

        let line = PriceLine::new(10.0)
            .unwrap()
            .with_hit_test_tolerance(3.5)
            .unwrap();
        let source = PriceCoordinate::new(80.0).unwrap();

        assert!(line.hit_test(source, PriceCoordinate::new(76.5).unwrap()));
        assert!(line.hit_test(source, PriceCoordinate::new(83.5).unwrap()));
        assert!(line.hit_test(source, PriceCoordinate::new(80.0).unwrap()));
        assert!(!line.hit_test(source, PriceCoordinate::new(83.5001).unwrap()));
        assert!(!line.hit_test(source, PriceCoordinate::new(76.4999).unwrap()));

        let hidden = line.with_line_visible(false);
        assert!(!hidden.hit_test(source, source));
    }

    #[test]
    fn plot_hit_testing_constrains_pointer_to_the_owning_plot() {
        use crate::{
            layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
            render::Point,
            scale::PriceCoordinate,
        };

        let layout = ChartLayout::compute(
            400.0,
            300.0,
            &[
                PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap(),
                PaneSpec::new(PaneId::new(2), 1.0, 0.0).unwrap(),
            ],
            LayoutOptions::new(40.0, 32.0, 8.0).unwrap(),
        )
        .unwrap();
        let plot = layout.panes()[1].plot();
        let line = PriceLine::new(10.0)
            .unwrap()
            .with_hit_test_tolerance(4.0)
            .unwrap();
        let line_y = 60.0;

        assert!(line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() + 20.0, plot.y() + line_y + 4.0).unwrap(),
        ));
        assert!(!line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() + plot.width(), plot.y() + line_y).unwrap(),
        ));
        assert!(!line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() - 0.01, plot.y() + line_y).unwrap(),
        ));
        assert!(!line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() + 20.0, plot.y() - 0.01).unwrap(),
        ));
        assert!(!line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() + 20.0, plot.y() + plot.height()).unwrap(),
        ));

        let hidden = line.with_line_visible(false);
        assert!(!hidden.hit_test_in_plot(
            plot,
            PriceCoordinate::new(line_y).unwrap(),
            Point::new(plot.x() + 20.0, plot.y() + line_y).unwrap(),
        ));
    }

    #[test]
    fn set_price_preserves_options_and_rejects_non_finite_values_transactionally() {
        let mut line = PriceLine::new(42.5)
            .unwrap()
            .with_id("entry")
            .with_title("Entry")
            .with_line_visible(false)
            .with_hit_test_tolerance(3.0)
            .unwrap();

        line.set_price(45.0).unwrap();
        assert_eq!(line.price(), 45.0);
        assert_eq!(line.id(), Some("entry"));
        assert_eq!(line.title(), "Entry");
        assert!(!line.line_visible());
        assert_eq!(line.hit_test_tolerance(), 3.0);

        assert_eq!(
            line.set_price(f64::NAN),
            Err(PriceLineError::NonFinitePrice)
        );
        assert_eq!(line.price(), 45.0);
    }

    #[test]
    fn plot_hit_testing_rejects_lines_outside_the_visible_vertical_range() {
        use crate::{
            layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
            render::Point,
        };

        let plot = ChartLayout::compute(
            240.0,
            120.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 20.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0]
            .plot();
        let line = PriceLine::new(10.0).unwrap();
        let pointer = Point::new(plot.x() + 20.0, plot.y()).unwrap();

        assert!(!line.hit_test_in_plot(plot, PriceCoordinate::new(-2.0).unwrap(), pointer));
        assert!(!line.hit_test_in_plot(
            plot,
            PriceCoordinate::new(plot.height()).unwrap(),
            pointer
        ));
    }

    #[test]
    fn rejects_non_finite_price_and_invalid_hit_test_tolerance() {
        assert_eq!(
            PriceLine::new(f64::NAN),
            Err(PriceLineError::NonFinitePrice)
        );
        let line = PriceLine::new(1.0).unwrap();
        assert_eq!(
            line.clone().with_hit_test_tolerance(f64::INFINITY),
            Err(PriceLineError::NonFiniteHitTestTolerance)
        );
        assert_eq!(
            line.with_hit_test_tolerance(-0.1),
            Err(PriceLineError::NegativeHitTestTolerance)
        );
    }
}
