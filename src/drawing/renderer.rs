use thiserror::Error;

use crate::{
    render::{Point, Primitive, RenderScene, SceneError},
    scale::{PriceScale, PriceScaleError, PriceTransform, TimeScale, TimeScaleError},
};

use super::{Drawing, DrawingTool};

/// Renderer-neutral projection of domain drawings into the shared scene.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawingRenderer;

impl DrawingRenderer {
    /// Appends one drawing to a scene using the chart's current scale snapshots.
    /// Rebuild after viewport, price range, or series transform changes.
    pub fn render(
        &self,
        drawing: &Drawing,
        time_scale: &TimeScale<'_>,
        price_scale: &PriceScale,
        price_transform: &PriceTransform,
        scene: &mut RenderScene,
    ) -> Result<(), DrawingRenderError> {
        if !drawing.is_visible() {
            return Ok(());
        }

        match drawing.tool() {
            DrawingTool::TrendLine => {
                let anchors = drawing.anchors();
                let first = project(anchors[0], time_scale, price_scale, price_transform)?;
                let second = project(anchors[1], time_scale, price_scale, price_transform)?;
                scene.push(
                    drawing.z_index(),
                    Primitive::Line {
                        from: first,
                        to: second,
                        stroke: drawing.style().stroke(),
                    },
                )?;
            }
        }

        Ok(())
    }
}

fn project(
    anchor: super::DrawingAnchor,
    time_scale: &TimeScale<'_>,
    price_scale: &PriceScale,
    transform: &PriceTransform,
) -> Result<Point, DrawingRenderError> {
    let x = time_scale
        .time_to_coordinate(anchor.time())?
        .ok_or(DrawingRenderError::AnchorTimeNotLoaded)?;
    let y = price_scale.price_to_coordinate(anchor.price(), transform)?;
    Ok(Point::new(x.get(), y.get())?)
}

#[derive(Debug, Error)]
pub enum DrawingRenderError {
    #[error("drawing anchor time is not present in the shared time domain")]
    AnchorTimeNotLoaded,
    #[error(transparent)]
    TimeScale(#[from] TimeScaleError),
    #[error(transparent)]
    PriceScale(#[from] PriceScaleError),
    #[error(transparent)]
    Scene(#[from] SceneError),
}
