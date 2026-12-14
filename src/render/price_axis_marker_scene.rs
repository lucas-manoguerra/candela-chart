//! Renderer-neutral fixed price-marker scene generation.

use thiserror::Error;

use crate::{layout::PaneLayout, scale::PriceCoordinate};

use super::{Color, Point, Primitive, Rect, RenderScene, SceneError, Stroke};

/// Styling for a fixed price marker and its axis label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceAxisMarkerStyle {
    line: Option<Stroke>,
    label_fill: Color,
    label_border: Option<Stroke>,
    text_color: Color,
    font_size: f64,
    horizontal_padding: f64,
}

impl PriceAxisMarkerStyle {
    /// Replaces the horizontal line stroke, or hides the line when None.
    pub const fn with_line(mut self, line: Option<Stroke>) -> Self {
        self.line = line;
        self
    }

    /// Overrides the label fill while preserving the remaining theme styling.
    pub const fn with_label_fill(mut self, fill: Color) -> Self {
        self.label_fill = fill;
        self
    }

    /// Overrides the label text color while preserving the remaining theme styling.
    pub const fn with_text_color(mut self, color: Color) -> Self {
        self.text_color = color;
        self
    }

    pub fn new(
        line: Option<Stroke>,
        label_fill: Color,
        label_border: Option<Stroke>,
        text_color: Color,
        font_size: f64,
        horizontal_padding: f64,
    ) -> Result<Self, PriceAxisMarkerError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(PriceAxisMarkerError::InvalidFontSize);
        }
        if !horizontal_padding.is_finite() || horizontal_padding < 0.0 {
            return Err(PriceAxisMarkerError::InvalidPadding);
        }
        Ok(Self {
            line,
            label_fill,
            label_border,
            text_color,
            font_size,
            horizontal_padding,
        })
    }
}

/// A fixed price marker whose source coordinate is never collision-adjusted.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceAxisMarker {
    coordinate: PriceCoordinate,
    text: String,
    text_width: f64,
    label_height: f64,
    label_visible: bool,
    style: PriceAxisMarkerStyle,
}

impl PriceAxisMarker {
    /// Creates a marker using text width and label height measured by the frontend.
    pub fn new(
        coordinate: PriceCoordinate,
        text: impl Into<String>,
        text_width: f64,
        label_height: f64,
        style: PriceAxisMarkerStyle,
    ) -> Result<Self, PriceAxisMarkerError> {
        let text = text.into();
        if text.is_empty() {
            return Err(PriceAxisMarkerError::EmptyText);
        }
        if !text_width.is_finite() || text_width <= 0.0 {
            return Err(PriceAxisMarkerError::InvalidTextWidth);
        }
        if !label_height.is_finite() || label_height < style.font_size {
            return Err(PriceAxisMarkerError::InvalidLabelHeight);
        }
        Ok(Self {
            coordinate,
            text,
            text_width,
            label_height,
            label_visible: true,
            style,
        })
    }

    /// Controls whether the fixed axis label is emitted independently of its line.
    pub const fn with_label_visible(mut self, visible: bool) -> Self {
        self.label_visible = visible;
        self
    }

    pub const fn label_visible(&self) -> bool {
        self.label_visible
    }

    /// Returns the exact fixed-label rectangle used by scene generation.
    ///
    /// Labels outside the pane or explicitly hidden have no hit area. Invalid
    /// visible geometry returns the same width/height errors as scene building.
    pub fn label_bounds(&self, pane: &PaneLayout) -> Result<Option<Rect>, PriceAxisMarkerError> {
        if !self.label_visible {
            return Ok(None);
        }

        let plot = pane.plot();
        let axis = pane.price_axis();
        let coordinate = self.coordinate.get();
        if !(0.0..=plot.height()).contains(&coordinate) {
            return Ok(None);
        }
        if self.label_height > axis.height() {
            return Err(PriceAxisMarkerError::LabelTooTall);
        }

        let available_width = axis.width() - self.style.horizontal_padding * 2.0;
        if available_width < 0.0 || self.text_width > available_width {
            return Err(PriceAxisMarkerError::LabelTooWide);
        }

        let chart_y = plot.y() + coordinate;
        let label_y = (chart_y - self.label_height / 2.0)
            .clamp(axis.y(), axis.y() + axis.height() - self.label_height);
        Ok(Some(Rect::new(
            Point::new(axis.x(), label_y)?,
            axis.width(),
            self.label_height,
        )?))
    }

    /// Tests a chart-local pointer against the fixed price-axis label.
    pub fn hit_test_label(
        &self,
        pane: &PaneLayout,
        pointer: Point,
    ) -> Result<bool, PriceAxisMarkerError> {
        let Some(bounds) = self.label_bounds(pane)? else {
            return Ok(false);
        };
        let origin = bounds.origin();
        let local_x = pointer.x() - origin.x();
        let local_y = pointer.y() - origin.y();
        Ok(local_x >= 0.0
            && local_x < bounds.width()
            && local_y >= 0.0
            && local_y < bounds.height())
    }

    pub const fn coordinate(&self) -> PriceCoordinate {
        self.coordinate
    }

    pub fn text(&self) -> &str {
        &self.text
    }
}

/// Appends fixed price lines and labels without moving them to avoid collisions.
///
/// Markers outside the pane are omitted. Overlapping markers retain their exact
/// source coordinates and input order; callers own priority and painter layers.
pub struct PriceAxisMarkerSceneBuilder;

impl PriceAxisMarkerSceneBuilder {
    /// Appends all visible markers transactionally.
    pub fn append(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        markers: &[PriceAxisMarker],
        layer: i32,
    ) -> Result<usize, PriceAxisMarkerError> {
        let plot = pane.plot();
        let axis = pane.price_axis();

        let mut pending = RenderScene::new();
        for marker in markers {
            let y = marker.coordinate.get();
            if !(0.0..=plot.height()).contains(&y) {
                continue;
            }

            let chart_y = plot.y() + y;
            if let Some(stroke) = marker.style.line {
                pending.push(
                    layer,
                    Primitive::Line {
                        from: Point::new(plot.x(), chart_y)?,
                        to: Point::new(plot.x() + plot.width(), chart_y)?,
                        stroke,
                    },
                )?;
            }

            if let Some(bounds) = marker.label_bounds(pane)? {
                let label_y = bounds.origin().y();
                pending.push(
                    layer,
                    Primitive::Rectangle {
                        bounds,
                        fill: Some(marker.style.label_fill),
                        stroke: marker.style.label_border,
                    },
                )?;

                let text_x =
                    axis.x() + axis.width() - marker.style.horizontal_padding - marker.text_width;
                pending.push(
                    layer,
                    Primitive::Text {
                        origin: Point::new(text_x, label_y)?,
                        content: marker.text.clone(),
                        size: marker.style.font_size,
                        color: marker.style.text_color,
                    },
                )?;
            }
        }

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceAxisMarkerError {
    #[error("price-marker font size must be finite and greater than zero")]
    InvalidFontSize,
    #[error("price-marker horizontal padding must be finite and non-negative")]
    InvalidPadding,
    #[error("price-marker text must not be empty")]
    EmptyText,
    #[error("price-marker text width must be finite and greater than zero")]
    InvalidTextWidth,
    #[error("price-marker label height must be finite and at least its font size")]
    InvalidLabelHeight,
    #[error("price-marker label is wider than the available price axis")]
    LabelTooWide,
    #[error("price-marker label is taller than its price axis")]
    LabelTooTall,
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec};

    fn pane() -> PaneLayout {
        ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0]
    }

    fn style() -> PriceAxisMarkerStyle {
        PriceAxisMarkerStyle::new(
            Some(Stroke::new(Color::rgba(40, 180, 120, 255), 1.0).unwrap()),
            Color::rgba(40, 120, 90, 255),
            Some(Stroke::new(Color::rgba(40, 180, 120, 255), 1.0).unwrap()),
            Color::rgba(255, 255, 255, 255),
            12.0,
            4.0,
        )
        .unwrap()
    }

    fn marker(coordinate: f64, text: &str) -> PriceAxisMarker {
        PriceAxisMarker::new(
            PriceCoordinate::new(coordinate).unwrap(),
            text,
            30.0,
            18.0,
            style(),
        )
        .unwrap()
    }

    #[test]
    fn appends_fixed_line_label_background_and_text() {
        let mut scene = RenderScene::new();
        let count =
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane(), &[marker(80.0, "125.50")], 9)
                .unwrap();

        assert_eq!(count, 3);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { from, to, .. }
                if from.x() == 0.0 && to.x() == 360.0 && from.y() == 80.0 && to.y() == 80.0
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Rectangle { bounds, .. }
                if bounds.origin().x() == 360.0 && bounds.origin().y() == 71.0
                    && bounds.width() == 40.0 && bounds.height() == 18.0
        ));
        assert!(matches!(
            scene.commands()[2].primitive(),
            Primitive::Text { origin, content, .. }
                if origin.x() == 366.0 && origin.y() == 71.0 && content == "125.50"
        ));
        assert!(scene.commands().iter().all(|command| command.layer() == 9));
    }

    #[test]
    fn label_hit_testing_uses_the_rendered_bounds_and_respects_visibility() {
        let pane = pane();
        let marker = marker(80.0, "125.50");
        let bounds = marker.label_bounds(&pane).unwrap().unwrap();
        assert_eq!(bounds.origin().x(), 360.0);
        assert_eq!(bounds.origin().y(), 71.0);
        assert_eq!(bounds.width(), 40.0);
        assert_eq!(bounds.height(), 18.0);

        assert!(
            marker
                .hit_test_label(&pane, Point::new(370.0, 80.0).unwrap())
                .unwrap()
        );
        assert!(
            !marker
                .hit_test_label(&pane, Point::new(359.0, 80.0).unwrap())
                .unwrap()
        );
        assert!(
            !marker
                .hit_test_label(&pane, Point::new(370.0, 70.0).unwrap())
                .unwrap()
        );

        let hidden = marker.with_label_visible(false);
        assert_eq!(hidden.label_bounds(&pane).unwrap(), None);
        assert!(
            !hidden
                .hit_test_label(&pane, Point::new(370.0, 80.0).unwrap())
                .unwrap()
        );
    }

    #[test]
    fn overlapping_fixed_markers_keep_their_source_coordinates_and_order() {
        let mut scene = RenderScene::new();
        let markers = [marker(40.0, "A"), marker(44.0, "B")];

        PriceAxisMarkerSceneBuilder::append(&mut scene, &pane(), &markers, 2).unwrap();

        let text_origins = scene
            .commands()
            .iter()
            .filter_map(|command| match command.primitive() {
                Primitive::Text {
                    origin, content, ..
                } => Some((origin.y(), content.as_str())),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(text_origins, [(31.0, "A"), (35.0, "B")]);
    }

    #[test]
    fn clips_markers_outside_the_pane() {
        let mut scene = RenderScene::new();
        let count =
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane(), &[marker(-1.0, "off")], 0)
                .unwrap();

        assert_eq!(count, 0);
        assert!(scene.is_empty());
    }

    #[test]
    fn clamps_fixed_label_background_to_axis_edges_without_moving_its_line() {
        let mut scene = RenderScene::new();
        PriceAxisMarkerSceneBuilder::append(
            &mut scene,
            &pane(),
            &[marker(0.0, "top"), marker(208.0, "bottom")],
            0,
        )
        .unwrap();

        let rectangles = scene
            .commands()
            .iter()
            .filter_map(|command| match command.primitive() {
                Primitive::Rectangle { bounds, .. } => Some(bounds.origin().y()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(rectangles, [0.0, 190.0]);

        let lines = scene
            .commands()
            .iter()
            .filter_map(|command| match command.primitive() {
                Primitive::Line { from, .. } => Some(from.y()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(lines, [0.0, 208.0]);
    }

    #[test]
    fn rejects_overwide_visible_labels_without_mutating_scene() {
        let mut scene = RenderScene::new();
        let wide = PriceAxisMarker::new(
            PriceCoordinate::new(80.0).unwrap(),
            "wide",
            33.0,
            18.0,
            style(),
        )
        .unwrap();

        assert_eq!(
            PriceAxisMarkerSceneBuilder::append(&mut scene, &pane(), &[wide], 0),
            Err(PriceAxisMarkerError::LabelTooWide)
        );
        assert!(scene.is_empty());
    }
}
