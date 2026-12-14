//! Renderer-neutral price-axis baseline, tick, and text scene generation.

use thiserror::Error;

use crate::{
    layout::PaneLayout,
    scale::{PriceAxisLabel, PriceTickMark},
};

use super::{Color, Point, Primitive, RenderScene, SceneError, Stroke};

/// Styling and text geometry for one pane's price axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceAxisSceneStyle {
    baseline: Stroke,
    tick: Stroke,
    text_color: Color,
    font_size: f64,
    tick_length: f64,
    label_right_padding: f64,
}

impl PriceAxisSceneStyle {
    pub fn new(
        baseline: Stroke,
        tick: Stroke,
        text_color: Color,
        font_size: f64,
        tick_length: f64,
        label_right_padding: f64,
    ) -> Result<Self, PriceAxisSceneError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(PriceAxisSceneError::InvalidFontSize);
        }
        if !tick_length.is_finite() || tick_length <= 0.0 {
            return Err(PriceAxisSceneError::InvalidTickLength);
        }
        if !label_right_padding.is_finite() || label_right_padding < 0.0 {
            return Err(PriceAxisSceneError::InvalidLabelPadding);
        }
        Ok(Self {
            baseline,
            tick,
            text_color,
            font_size,
            tick_length,
            label_right_padding,
        })
    }
}

/// Borrowed inputs for building one pane's price-axis scene.
#[derive(Clone, Copy, Debug)]
pub struct PriceAxisSceneInput<'a> {
    pane: &'a PaneLayout,
    ticks: &'a [PriceTickMark],
    labels: &'a [PriceAxisLabel],
    label_texts: &'a [String],
    label_widths: &'a [f64],
}

impl<'a> PriceAxisSceneInput<'a> {
    /// Creates an input bundle. Text and measured widths must match the labels.
    pub const fn new(
        pane: &'a PaneLayout,
        ticks: &'a [PriceTickMark],
        labels: &'a [PriceAxisLabel],
        label_texts: &'a [String],
        label_widths: &'a [f64],
    ) -> Self {
        Self {
            pane,
            ticks,
            labels,
            label_texts,
            label_widths,
        }
    }
}

/// Appends one pane's price-axis baseline, ticks, and visible non-fixed labels.
///
/// Fixed price markers remain a separate overlay and are not collision-adjusted
/// by this builder.
pub struct PriceAxisSceneBuilder;

impl PriceAxisSceneBuilder {
    /// Appends the scene transactionally. Labels and formatted strings are
    /// parallel slices; every in-range label must refer to a supplied tick.
    /// Label widths are measured by the renderer and used for right alignment.
    pub fn append(
        scene: &mut RenderScene,
        input: PriceAxisSceneInput<'_>,
        style: PriceAxisSceneStyle,
        layer: i32,
    ) -> Result<usize, PriceAxisSceneError> {
        let PriceAxisSceneInput {
            pane,
            ticks,
            labels,
            label_texts,
            label_widths,
        } = input;
        if labels.len() != label_texts.len() || labels.len() != label_widths.len() {
            return Err(PriceAxisSceneError::TextCountMismatch);
        }
        validate_ticks(ticks)?;

        let axis = pane.price_axis();
        if style.tick_length + style.label_right_padding > axis.width() {
            return Err(PriceAxisSceneError::AxisTooNarrow);
        }
        validate_labels(ticks, labels, axis.height())?;
        validate_label_widths(
            labels,
            label_widths,
            axis.height(),
            axis.width() - style.tick_length - style.label_right_padding,
        )?;

        let mut pending = RenderScene::new();
        let left = axis.x();
        let top = axis.y();

        pending.push(
            layer,
            Primitive::Line {
                from: Point::new(left, top)?,
                to: Point::new(left, top + axis.height())?,
                stroke: style.baseline,
            },
        )?;

        for tick in ticks {
            let y = tick.coordinate().get();
            if !(0.0..=axis.height()).contains(&y) {
                continue;
            }
            let chart_y = top + y;
            pending.push(
                layer,
                Primitive::Line {
                    from: Point::new(left, chart_y)?,
                    to: Point::new(left + style.tick_length, chart_y)?,
                    stroke: style.tick,
                },
            )?;
        }

        for ((label, content), width) in labels.iter().zip(label_texts).zip(label_widths) {
            if !(0.0..=axis.height()).contains(&label.coordinate().get()) {
                continue;
            }
            let text_x = left + axis.width() - style.label_right_padding - width;
            let text_y = top + label.render_coordinate().get() - label.height() / 2.0;
            pending.push(
                layer,
                Primitive::Text {
                    origin: Point::new(text_x, text_y)?,
                    content: content.clone(),
                    size: style.font_size,
                    color: style.text_color,
                },
            )?;
        }

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

fn validate_ticks(ticks: &[PriceTickMark]) -> Result<(), PriceAxisSceneError> {
    for pair in ticks.windows(2) {
        if pair[0].logical() >= pair[1].logical() {
            return Err(PriceAxisSceneError::UnorderedTicks);
        }
    }
    Ok(())
}

fn validate_label_widths(
    labels: &[PriceAxisLabel],
    widths: &[f64],
    axis_height: f64,
    available_width: f64,
) -> Result<(), PriceAxisSceneError> {
    for (label, width) in labels.iter().zip(widths) {
        if !width.is_finite() || *width <= 0.0 {
            return Err(PriceAxisSceneError::InvalidLabelWidth);
        }
        if (0.0..=axis_height).contains(&label.coordinate().get()) && *width > available_width {
            return Err(PriceAxisSceneError::LabelTooWide);
        }
    }
    Ok(())
}

fn validate_labels(
    ticks: &[PriceTickMark],
    labels: &[PriceAxisLabel],
    axis_height: f64,
) -> Result<(), PriceAxisSceneError> {
    for label in labels {
        if !(0.0..=axis_height).contains(&label.coordinate().get()) {
            continue;
        }
        if !ticks
            .iter()
            .any(|tick| tick.coordinate() == label.coordinate())
        {
            return Err(PriceAxisSceneError::LabelWithoutTick);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceAxisSceneError {
    #[error("price-axis font size must be finite and greater than zero")]
    InvalidFontSize,
    #[error("price-axis tick length must be finite and greater than zero")]
    InvalidTickLength,
    #[error("price-axis label padding must be finite and non-negative")]
    InvalidLabelPadding,
    #[error("price-axis rectangle is too narrow for ticks and label padding")]
    AxisTooNarrow,
    #[error("price-axis labels, formatted text, and measured widths must have matching lengths")]
    TextCountMismatch,
    #[error("price-axis label widths must be finite and greater than zero")]
    InvalidLabelWidth,
    #[error("a price-axis label is wider than the available axis content area")]
    LabelTooWide,
    #[error("price-axis tick marks must be strictly ordered by logical value")]
    UnorderedTicks,
    #[error("a price-axis label does not reference a supplied tick")]
    LabelWithoutTick,
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
        scale::{
            PriceAxisLabelLayout, PriceCoordinate, PriceScale, PriceScaleMode, PriceScaleOptions,
            PriceScaleRange, PriceTickMarkBuilder, PriceTransform,
        },
    };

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

    fn scale() -> PriceScale {
        PriceScale::new(
            208.0,
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap()
    }

    fn style() -> PriceAxisSceneStyle {
        PriceAxisSceneStyle::new(
            Stroke::new(Color::rgba(70, 70, 70, 255), 1.0).unwrap(),
            Stroke::new(Color::rgba(90, 90, 90, 255), 1.0).unwrap(),
            Color::rgba(220, 220, 220, 255),
            12.0,
            4.0,
            4.0,
        )
        .unwrap()
    }

    #[test]
    fn appends_baseline_ticks_and_collision_adjusted_labels() {
        let scale = scale();
        let mut builder = PriceTickMarkBuilder::new();
        let ticks = builder
            .rebuild(&scale, &PriceTransform::normal(), 1.0, 40.0)
            .unwrap()
            .to_vec();
        let mut labels = ticks
            .iter()
            .take(2)
            .map(|tick| PriceAxisLabel::new(tick.coordinate(), 12.0, 18.0).unwrap())
            .collect::<Vec<_>>();
        PriceAxisLabelLayout::new()
            .layout(&mut labels, &scale, PriceCoordinate::new(104.0).unwrap())
            .unwrap();
        let texts = ticks
            .iter()
            .take(labels.len())
            .map(|tick| format!("{:.2}", tick.logical()))
            .collect::<Vec<_>>();
        let mut scene = RenderScene::new();

        let pane = pane();
        let widths = [24.0; 2];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &texts, &widths);
        let count = PriceAxisSceneBuilder::append(&mut scene, input, style(), 3).unwrap();

        assert_eq!(count, 1 + ticks.len() + labels.len());
        assert_eq!(scene.len(), 1 + ticks.len() + labels.len());
        assert!(
            matches!(scene.commands()[0].primitive(), Primitive::Line { from, to, .. } if from.x() == 360.0 && from.y() == 0.0 && to.x() == 360.0 && to.y() == 208.0)
        );
        assert!(scene.commands().iter().any(|command| matches!(
            command.primitive(),
            Primitive::Text { origin, .. } if origin.x() == 372.0
        )));
        assert!(scene.commands().iter().all(|command| command.layer() == 3));
    }

    #[test]
    fn rejects_mismatched_or_unmapped_labels_transactionally() {
        let scale = scale();
        let mut builder = PriceTickMarkBuilder::new();
        let ticks = builder
            .rebuild(&scale, &PriceTransform::normal(), 1.0, 40.0)
            .unwrap()
            .to_vec();
        let labels =
            [PriceAxisLabel::new(PriceCoordinate::new(50.0).unwrap(), 12.0, 12.0).unwrap()];
        let mut scene = RenderScene::new();

        let pane = pane();
        let empty_texts = [];
        let empty_widths = [];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &empty_texts, &empty_widths);
        assert_eq!(
            PriceAxisSceneBuilder::append(&mut scene, input, style(), 0),
            Err(PriceAxisSceneError::TextCountMismatch)
        );
        assert!(scene.is_empty());

        let unmapped_texts = ["unmapped".to_owned()];
        let widths = [20.0];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &unmapped_texts, &widths);
        assert_eq!(
            PriceAxisSceneBuilder::append(&mut scene, input, style(), 0),
            Err(PriceAxisSceneError::LabelWithoutTick)
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn rejects_invalid_or_overwide_measured_labels_transactionally() {
        let scale = scale();
        let mut builder = PriceTickMarkBuilder::new();
        let ticks = builder
            .rebuild(&scale, &PriceTransform::normal(), 1.0, 40.0)
            .unwrap()
            .to_vec();
        let labels = [PriceAxisLabel::new(ticks[0].coordinate(), 12.0, 12.0).unwrap()];
        let texts = ["price".to_owned()];
        let pane = pane();
        let mut scene = RenderScene::new();

        let invalid_widths = [f64::NAN];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &texts, &invalid_widths);
        assert_eq!(
            PriceAxisSceneBuilder::append(&mut scene, input, style(), 0),
            Err(PriceAxisSceneError::InvalidLabelWidth)
        );
        assert!(scene.is_empty());

        let overwide_widths = [33.0];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &texts, &overwide_widths);
        assert_eq!(
            PriceAxisSceneBuilder::append(&mut scene, input, style(), 0),
            Err(PriceAxisSceneError::LabelTooWide)
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn clips_ticks_and_labels_outside_the_axis() {
        let scale = scale();
        let mut builder = PriceTickMarkBuilder::new();
        let ticks = builder
            .rebuild(&scale, &PriceTransform::normal(), 1.0, 40.0)
            .unwrap()
            .to_vec();
        let outside =
            PriceAxisLabel::new(PriceCoordinate::new(-10.0).unwrap(), 12.0, 12.0).unwrap();
        let inside = PriceAxisLabel::new(ticks[0].coordinate(), 12.0, 12.0).unwrap();
        let labels = [outside, inside];
        let texts = vec!["outside".to_owned(), "inside".to_owned()];
        let mut scene = RenderScene::new();

        let pane = pane();
        let widths = [20.0; 2];
        let input = PriceAxisSceneInput::new(&pane, &ticks, &labels, &texts, &widths);
        let count = PriceAxisSceneBuilder::append(&mut scene, input, style(), 0).unwrap();

        assert_eq!(count, 1 + ticks.len() + 1);
        assert!(!scene.commands().iter().any(|command| matches!(
            command.primitive(),
            Primitive::Text { content, .. } if content == "outside"
        )));
    }
}
