//! Renderer-neutral crosshair lines clipped to a pane's plot area.

use thiserror::Error;

use crate::{
    layout::PaneLayout,
    scale::{PriceCoordinate, ScreenCoordinate},
};

use super::{Point, Primitive, RenderScene, SceneError, Stroke};

/// Independently optional strokes for the vertical and horizontal crosshair lines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrosshairSceneStyle {
    vertical: Option<Stroke>,
    horizontal: Option<Stroke>,
}

impl CrosshairSceneStyle {
    /// Creates a style with at least one visible crosshair axis.
    pub fn new(
        vertical: Option<Stroke>,
        horizontal: Option<Stroke>,
    ) -> Result<Self, CrosshairSceneError> {
        if vertical.is_none() && horizontal.is_none() {
            return Err(CrosshairSceneError::NoVisibleAxis);
        }
        Ok(Self {
            vertical,
            horizontal,
        })
    }

    pub const fn vertical(self) -> Option<Stroke> {
        self.vertical
    }

    pub const fn horizontal(self) -> Option<Stroke> {
        self.horizontal
    }
}

/// Appends crosshair lines using coordinates local to a pane's plot rectangle.
///
/// The caller converts the crosshair's data-domain location through the time
/// and price scales. This builder only clips those validated coordinates and
/// translates them into chart-local renderer-neutral primitives.
pub struct CrosshairSceneBuilder;

impl CrosshairSceneBuilder {
    /// Appends the visible crosshair axes transactionally.
    ///
    /// Coordinates on plot edges are included. An out-of-range coordinate omits
    /// only its corresponding axis, allowing the other axis to remain visible.
    /// The supplied painter layer is preserved for every emitted primitive.
    pub fn append(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        x: ScreenCoordinate,
        y: PriceCoordinate,
        style: CrosshairSceneStyle,
        layer: i32,
    ) -> Result<usize, CrosshairSceneError> {
        let plot = pane.plot();
        let x = x.get();
        let y = y.get();
        let mut pending = RenderScene::new();

        if let Some(stroke) = style.vertical {
            if (0.0..=plot.width()).contains(&x) {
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

        if let Some(stroke) = style.horizontal {
            if (0.0..=plot.height()).contains(&y) {
                let chart_y = plot.y() + y;
                pending.push(
                    layer,
                    Primitive::Line {
                        from: Point::new(plot.x(), chart_y)?,
                        to: Point::new(plot.x() + plot.width(), chart_y)?,
                        stroke,
                    },
                )?;
            }
        }

        let appended = pending.len();
        scene.append_scene(pending);
        Ok(appended)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum CrosshairSceneError {
    #[error("at least one crosshair axis must be visible")]
    NoVisibleAxis,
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

    fn style(vertical: bool, horizontal: bool) -> CrosshairSceneStyle {
        let stroke = Stroke::new(super::super::Color::rgba(180, 180, 180, 255), 1.0).unwrap();
        CrosshairSceneStyle::new(vertical.then_some(stroke), horizontal.then_some(stroke)).unwrap()
    }

    fn x(value: f64) -> ScreenCoordinate {
        ScreenCoordinate::new(value).unwrap()
    }

    fn y(value: f64) -> PriceCoordinate {
        PriceCoordinate::new(value).unwrap()
    }

    #[test]
    fn appends_both_axes_inside_the_plot_on_the_requested_layer() {
        let pane = pane();
        let plot = pane.plot();
        let mut scene = RenderScene::new();

        let count = CrosshairSceneBuilder::append(
            &mut scene,
            &pane,
            x(120.0),
            y(80.0),
            style(true, true),
            9,
        )
        .unwrap();

        assert_eq!(count, 2);
        assert!(
            matches!(scene.commands()[0].primitive(), Primitive::Line { from, to, .. }
            if from.x() == plot.x() + 120.0
                && from.y() == plot.y()
                && to.y() == plot.y() + plot.height())
        );
        assert!(
            matches!(scene.commands()[1].primitive(), Primitive::Line { from, to, .. }
            if from.y() == plot.y() + 80.0
                && from.x() == plot.x()
                && to.x() == plot.x() + plot.width())
        );
        assert!(scene.commands().iter().all(|command| command.layer() == 9));
    }

    #[test]
    fn supports_each_axis_independently() {
        let pane = pane();
        let mut vertical = RenderScene::new();
        assert_eq!(
            CrosshairSceneBuilder::append(
                &mut vertical,
                &pane,
                x(10.0),
                y(10.0),
                style(true, false),
                0
            )
            .unwrap(),
            1
        );
        assert!(
            matches!(vertical.commands()[0].primitive(), Primitive::Line { from, to, .. } if from.x() == to.x())
        );

        let mut horizontal = RenderScene::new();
        assert_eq!(
            CrosshairSceneBuilder::append(
                &mut horizontal,
                &pane,
                x(10.0),
                y(10.0),
                style(false, true),
                0
            )
            .unwrap(),
            1
        );
        assert!(
            matches!(horizontal.commands()[0].primitive(), Primitive::Line { from, to, .. } if from.y() == to.y())
        );
    }

    #[test]
    fn includes_plot_edges_and_omits_only_the_axis_outside_the_plot() {
        let pane = pane();
        let plot = pane.plot();
        let mut scene = RenderScene::new();

        let count = CrosshairSceneBuilder::append(
            &mut scene,
            &pane,
            x(plot.width()),
            y(plot.height() + 1.0),
            style(true, true),
            0,
        )
        .unwrap();

        assert_eq!(count, 1);
        assert!(
            matches!(scene.commands()[0].primitive(), Primitive::Line { from, to, .. }
            if from.x() == plot.x() + plot.width() && to.x() == from.x())
        );
    }

    #[test]
    fn fully_outside_coordinates_leave_scene_unchanged() {
        let pane = pane();
        let mut scene = RenderScene::new();
        let count = CrosshairSceneBuilder::append(
            &mut scene,
            &pane,
            x(-1.0),
            y(-1.0),
            style(true, true),
            0,
        )
        .unwrap();

        assert_eq!(count, 0);
        assert!(scene.is_empty());
    }

    #[test]
    fn rejects_a_style_without_visible_axes() {
        assert_eq!(
            CrosshairSceneStyle::new(None, None),
            Err(CrosshairSceneError::NoVisibleAxis)
        );
    }
}
