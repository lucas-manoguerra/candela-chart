//! Renderer-neutral fixed time-axis marker scene generation.

use thiserror::Error;

use crate::{layout::ChartLayout, scale::ScreenCoordinate};

use super::{Color, Point, Primitive, Rect, RenderScene, SceneError, Stroke};

/// Styling for a fixed time marker and its time-axis label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeAxisMarkerStyle {
    line: Option<Stroke>,
    label_fill: Color,
    label_border: Option<Stroke>,
    text_color: Color,
    font_size: f64,
    horizontal_padding: f64,
    vertical_padding: f64,
}

impl TimeAxisMarkerStyle {
    /// Replaces the vertical line stroke, or hides the line when None.
    pub const fn with_line(mut self, line: Option<Stroke>) -> Self {
        self.line = line;
        self
    }

    /// Overrides the label fill while preserving the remaining styling.
    pub const fn with_label_fill(mut self, fill: Color) -> Self {
        self.label_fill = fill;
        self
    }

    /// Overrides the label text color while preserving the remaining styling.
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
        vertical_padding: f64,
    ) -> Result<Self, TimeAxisMarkerError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(TimeAxisMarkerError::InvalidFontSize);
        }
        if !horizontal_padding.is_finite() || horizontal_padding < 0.0 {
            return Err(TimeAxisMarkerError::InvalidHorizontalPadding);
        }
        if !vertical_padding.is_finite() || vertical_padding < 0.0 {
            return Err(TimeAxisMarkerError::InvalidVerticalPadding);
        }
        Ok(Self {
            line,
            label_fill,
            label_border,
            text_color,
            font_size,
            horizontal_padding,
            vertical_padding,
        })
    }
}

/// A fixed time marker whose source coordinate is never collision-adjusted.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeAxisMarker {
    coordinate: ScreenCoordinate,
    text: String,
    text_width: f64,
    label_height: f64,
    label_visible: bool,
    style: TimeAxisMarkerStyle,
}

impl TimeAxisMarker {
    /// Creates a marker using text width and label height measured by the caller.
    pub fn new(
        coordinate: ScreenCoordinate,
        text: impl Into<String>,
        text_width: f64,
        label_height: f64,
        style: TimeAxisMarkerStyle,
    ) -> Result<Self, TimeAxisMarkerError> {
        let text = text.into();
        if text.is_empty() {
            return Err(TimeAxisMarkerError::EmptyText);
        }
        if !text_width.is_finite() || text_width <= 0.0 {
            return Err(TimeAxisMarkerError::InvalidTextWidth);
        }
        if !label_height.is_finite() || label_height < style.font_size {
            return Err(TimeAxisMarkerError::InvalidLabelHeight);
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

    /// Controls label visibility independently of the vertical line.
    pub const fn with_label_visible(mut self, visible: bool) -> Self {
        self.label_visible = visible;
        self
    }

    pub const fn label_visible(&self) -> bool {
        self.label_visible
    }

    pub const fn coordinate(&self) -> ScreenCoordinate {
        self.coordinate
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns the fixed label rectangle, clamped horizontally inside the time axis.
    ///
    /// Hidden labels have no bounds. The source coordinate is not adjusted.
    pub fn label_bounds(&self, layout: &ChartLayout) -> Result<Option<Rect>, TimeAxisMarkerError> {
        if !self.label_visible {
            return Ok(None);
        }

        let axis = layout.time_axis();
        let label_width = self.text_width + self.style.horizontal_padding * 2.0;
        let required_height = self.label_height + self.style.vertical_padding * 2.0;
        if required_height > axis.height() {
            return Err(TimeAxisMarkerError::LabelTooTall);
        }
        if label_width > axis.width() {
            return Err(TimeAxisMarkerError::LabelTooWide);
        }

        let center_x = axis.x() + self.coordinate.get();
        let label_x =
            (center_x - label_width / 2.0).clamp(axis.x(), axis.x() + axis.width() - label_width);
        let label_y = axis.y() + (axis.height() - self.label_height) / 2.0;
        Ok(Some(Rect::new(
            Point::new(label_x, label_y)?,
            label_width,
            self.label_height,
        )?))
    }
}

/// Appends fixed time lines and labels without moving them to avoid collisions.
///
/// Each pane receives its own vertical line segment, keeping the marker inside
/// plot rectangles. Labels are clamped to the shared time axis. Overlapping
/// markers retain their source coordinates and input order; callers own priority
/// and painter layers.
pub struct TimeAxisMarkerSceneBuilder;

impl TimeAxisMarkerSceneBuilder {
    /// Appends all visible markers transactionally.
    pub fn append(
        scene: &mut RenderScene,
        layout: &ChartLayout,
        markers: &[TimeAxisMarker],
        layer: i32,
    ) -> Result<usize, TimeAxisMarkerError> {
        let axis = layout.time_axis();
        let plot_width = layout
            .panes()
            .first()
            .map(|pane| pane.plot().width())
            .unwrap_or(0.0);
        let mut pending = RenderScene::new();

        for marker in markers {
            let x = marker.coordinate.get();
            if !(0.0..=plot_width).contains(&x) || !(0.0..=axis.width()).contains(&x) {
                continue;
            }

            if let Some(stroke) = marker.style.line {
                for pane in layout.panes() {
                    let plot = pane.plot();
                    let chart_x = plot.x() + x;
                    pending.push(
                        layer,
                        Primitive::Line {
                            from: Point::new(chart_x, plot.y())?,
                            to: Point::new(chart_x, plot.y() + plot.height())?,
                            stroke,
                        },
                    )?;
                }
            }

            if let Some(bounds) = marker.label_bounds(layout)? {
                let label_x = bounds.origin().x();
                let label_y = bounds.origin().y();
                pending.push(
                    layer,
                    Primitive::Rectangle {
                        bounds,
                        fill: Some(marker.style.label_fill),
                        stroke: marker.style.label_border,
                    },
                )?;
                let text_x = label_x + marker.style.horizontal_padding;
                let text_y = label_y;
                pending.push(
                    layer,
                    Primitive::Text {
                        origin: Point::new(text_x, text_y)?,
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
pub enum TimeAxisMarkerError {
    #[error("time-marker font size must be finite and greater than zero")]
    InvalidFontSize,
    #[error("time-marker horizontal padding must be finite and non-negative")]
    InvalidHorizontalPadding,
    #[error("time-marker vertical padding must be finite and non-negative")]
    InvalidVerticalPadding,
    #[error("time-marker text must not be empty")]
    EmptyText,
    #[error("time-marker text width must be finite and greater than zero")]
    InvalidTextWidth,
    #[error("time-marker label height must be finite and at least its font size")]
    InvalidLabelHeight,
    #[error("time-marker label is wider than the available time axis")]
    LabelTooWide,
    #[error("time-marker label is taller than the available time axis")]
    LabelTooTall,
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        layout::{LayoutOptions, PaneId, PaneSpec},
        scale::ScreenCoordinate,
    };

    fn layout() -> ChartLayout {
        ChartLayout::compute(
            400.0,
            240.0,
            &[
                PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap(),
                PaneSpec::new(PaneId::new(2), 1.0, 0.0).unwrap(),
            ],
            LayoutOptions::new(40.0, 32.0, 4.0).unwrap(),
        )
        .unwrap()
    }

    fn style() -> TimeAxisMarkerStyle {
        TimeAxisMarkerStyle::new(
            Some(Stroke::new(Color::rgba(255, 0, 0, 255), 1.0).unwrap()),
            Color::rgba(20, 30, 40, 255),
            None,
            Color::rgba(255, 255, 255, 255),
            12.0,
            4.0,
            2.0,
        )
        .unwrap()
    }

    fn marker(x: f64) -> TimeAxisMarker {
        TimeAxisMarker::new(
            ScreenCoordinate::new(x).unwrap(),
            "12:30",
            36.0,
            16.0,
            style(),
        )
        .unwrap()
    }

    #[test]
    fn appends_line_segments_for_each_pane_and_axis_label() {
        let mut scene = RenderScene::new();
        let appended =
            TimeAxisMarkerSceneBuilder::append(&mut scene, &layout(), &[marker(80.0)], 7).unwrap();

        assert_eq!(appended, 4);
        assert_eq!(scene.len(), 4);
        assert!(scene.commands().iter().all(|command| command.layer() == 7));
    }

    #[test]
    fn line_and_label_visibility_are_independent() {
        let mut scene = RenderScene::new();
        let line_only = marker(80.0).with_label_visible(false);
        assert_eq!(
            TimeAxisMarkerSceneBuilder::append(&mut scene, &layout(), &[line_only], 0).unwrap(),
            2
        );

        let mut label_only = marker(120.0);
        label_only.style = label_only.style.with_line(None);
        assert_eq!(
            TimeAxisMarkerSceneBuilder::append(&mut scene, &layout(), &[label_only], 0).unwrap(),
            2
        );
    }

    #[test]
    fn label_is_clamped_inside_time_axis_at_both_edges() {
        let layout = layout();
        let left = marker(0.0).label_bounds(&layout).unwrap().unwrap();
        let right = marker(360.0).label_bounds(&layout).unwrap().unwrap();
        let axis = layout.time_axis();

        assert_eq!(left.origin().x(), axis.x());
        assert_eq!(right.origin().x() + right.width(), axis.x() + axis.width());
    }

    #[test]
    fn out_of_range_markers_are_omitted_without_mutation() {
        let mut scene = RenderScene::new();
        assert_eq!(
            TimeAxisMarkerSceneBuilder::append(
                &mut scene,
                &layout(),
                &[marker(-1.0), marker(361.0)],
                0
            )
            .unwrap(),
            0
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn invalid_visible_label_does_not_partially_mutate_scene() {
        let mut scene = RenderScene::new();
        let too_wide = TimeAxisMarker::new(
            ScreenCoordinate::new(80.0).unwrap(),
            "wide",
            500.0,
            16.0,
            style(),
        )
        .unwrap();
        assert_eq!(
            TimeAxisMarkerSceneBuilder::append(&mut scene, &layout(), &[marker(80.0), too_wide], 0),
            Err(TimeAxisMarkerError::LabelTooWide)
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn rejects_invalid_style_and_label_dimensions() {
        assert_eq!(
            TimeAxisMarkerStyle::new(
                None,
                Color::rgba(0, 0, 0, 255),
                None,
                Color::rgba(0, 0, 0, 255),
                0.0,
                0.0,
                0.0
            ),
            Err(TimeAxisMarkerError::InvalidFontSize)
        );
        assert_eq!(
            TimeAxisMarker::new(
                ScreenCoordinate::new(10.0).unwrap(),
                "bad",
                20.0,
                8.0,
                style()
            ),
            Err(TimeAxisMarkerError::InvalidLabelHeight)
        );
    }

    #[test]
    fn hidden_labels_do_not_require_time_axis_height() {
        let compact = ChartLayout::compute(
            400.0,
            200.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 0.0, 0.0).unwrap(),
        )
        .unwrap();
        let mut scene = RenderScene::new();
        let line_only = marker(80.0).with_label_visible(false);
        assert_eq!(
            TimeAxisMarkerSceneBuilder::append(&mut scene, &compact, &[line_only], 0).unwrap(),
            1
        );
    }
}
