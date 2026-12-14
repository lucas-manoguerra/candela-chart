//! Renderer-neutral time-axis baseline, tick, and text scene generation.

use thiserror::Error;

use crate::{
    layout::ChartLayout,
    scale::{TimeAxisLabel, TimeTickMark},
};

use super::{Color, Point, Primitive, RenderScene, SceneError, Stroke};

/// Styling and measured vertical geometry for the shared time axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeAxisSceneStyle {
    baseline: Stroke,
    tick: Stroke,
    text_color: Color,
    font_size: f64,
    tick_length: f64,
    label_top_padding: f64,
}

impl TimeAxisSceneStyle {
    pub fn new(
        baseline: Stroke,
        tick: Stroke,
        text_color: Color,
        font_size: f64,
        tick_length: f64,
        label_top_padding: f64,
    ) -> Result<Self, TimeAxisSceneError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(TimeAxisSceneError::InvalidFontSize);
        }
        if !tick_length.is_finite() || tick_length <= 0.0 {
            return Err(TimeAxisSceneError::InvalidTickLength);
        }
        if !label_top_padding.is_finite() || label_top_padding < tick_length {
            return Err(TimeAxisSceneError::InvalidLabelPadding);
        }
        Ok(Self {
            baseline,
            tick,
            text_color,
            font_size,
            tick_length,
            label_top_padding,
        })
    }

    pub const fn baseline(self) -> Stroke {
        self.baseline
    }

    pub const fn tick(self) -> Stroke {
        self.tick
    }

    pub const fn text_color(self) -> Color {
        self.text_color
    }

    pub const fn font_size(self) -> f64 {
        self.font_size
    }

    pub const fn tick_length(self) -> f64 {
        self.tick_length
    }

    pub const fn label_top_padding(self) -> f64 {
        self.label_top_padding
    }
}

/// Appends a shared time-axis baseline, tick marks, and visible text labels.
///
/// Tick and label coordinates are plot-local. The time-axis rectangle shares
/// the plot's horizontal coordinate space, so the builder translates them into
/// chart-local coordinates. Text widths are measured by the caller and are
/// reused to center text around its collision-adjusted render coordinate.
pub struct TimeAxisSceneBuilder;

impl TimeAxisSceneBuilder {
    /// Appends the time-axis scene in one transaction.
    ///
    /// label_texts must be parallel to labels. Each label must refer to a
    /// supplied tick with the same logical index and original coordinate.
    /// Out-of-range ticks are omitted; visible labels whose source tick is
    /// outside the axis are also omitted.
    pub fn append(
        scene: &mut RenderScene,
        layout: &ChartLayout,
        ticks: &[TimeTickMark],
        labels: &[TimeAxisLabel],
        label_texts: &[String],
        style: TimeAxisSceneStyle,
        layer: i32,
    ) -> Result<usize, TimeAxisSceneError> {
        if labels.len() != label_texts.len() {
            return Err(TimeAxisSceneError::TextCountMismatch);
        }

        validate_ticks(ticks)?;
        validate_labels(ticks, labels)?;

        let axis = layout.time_axis();
        if style.tick_length > axis.height()
            || style.label_top_padding + style.font_size > axis.height()
        {
            return Err(TimeAxisSceneError::AxisTooShort);
        }

        let mut pending = RenderScene::new();
        let left = axis.x();
        let right = left + axis.width();
        let top = axis.y();

        pending.push(
            layer,
            Primitive::Line {
                from: Point::new(left, top)?,
                to: Point::new(right, top)?,
                stroke: style.baseline,
            },
        )?;

        for tick in ticks {
            let x = tick.coordinate().get();
            if !(0.0..=axis.width()).contains(&x) {
                continue;
            }
            let chart_x = left + x;
            pending.push(
                layer,
                Primitive::Line {
                    from: Point::new(chart_x, top)?,
                    to: Point::new(chart_x, top + style.tick_length)?,
                    stroke: style.tick,
                },
            )?;
        }

        for (label, content) in labels.iter().zip(label_texts) {
            if !label.is_visible() {
                continue;
            }
            let Some(tick) = find_tick(ticks, label.index().get()) else {
                continue;
            };
            if !(0.0..=axis.width()).contains(&tick.coordinate().get()) {
                continue;
            }

            let text_x = left + label.render_coordinate().get() - label.width() / 2.0;
            let text_y = top + style.label_top_padding;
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

fn validate_ticks(ticks: &[TimeTickMark]) -> Result<(), TimeAxisSceneError> {
    for pair in ticks.windows(2) {
        if pair[0].index() >= pair[1].index()
            || pair[0].coordinate().get() >= pair[1].coordinate().get()
        {
            return Err(TimeAxisSceneError::UnorderedTicks);
        }
    }
    Ok(())
}

fn validate_labels(
    ticks: &[TimeTickMark],
    labels: &[TimeAxisLabel],
) -> Result<(), TimeAxisSceneError> {
    for pair in labels.windows(2) {
        if pair[0].index() >= pair[1].index()
            || pair[0].coordinate().get() >= pair[1].coordinate().get()
        {
            return Err(TimeAxisSceneError::UnorderedLabels);
        }
    }

    for label in labels {
        let Some(tick) = find_tick(ticks, label.index().get()) else {
            return Err(TimeAxisSceneError::LabelWithoutTick);
        };
        if tick.coordinate() != label.coordinate() {
            return Err(TimeAxisSceneError::LabelCoordinateMismatch);
        }
    }
    Ok(())
}

fn find_tick(ticks: &[TimeTickMark], index: i64) -> Option<&TimeTickMark> {
    ticks
        .binary_search_by_key(&index, |tick| tick.index().get())
        .ok()
        .map(|position| &ticks[position])
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeAxisSceneError {
    #[error("time-axis font size must be finite and greater than zero")]
    InvalidFontSize,
    #[error("time-axis tick length must be finite and greater than zero")]
    InvalidTickLength,
    #[error("time-axis label padding must be finite and at least the tick length")]
    InvalidLabelPadding,
    #[error("time-axis rectangle is too short for the configured ticks and labels")]
    AxisTooShort,
    #[error("time-axis labels and formatted text must have matching lengths")]
    TextCountMismatch,
    #[error("time-axis tick marks must be strictly ordered")]
    UnorderedTicks,
    #[error("time-axis labels must be strictly ordered")]
    UnorderedLabels,
    #[error("a time-axis label does not reference a supplied tick")]
    LabelWithoutTick,
    #[error("a time-axis label source coordinate differs from its tick coordinate")]
    LabelCoordinateMismatch,
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        layout::{LayoutOptions, PaneId, PaneSpec},
        scale::{
            LogicalIndex, ScreenCoordinate, TimeAxisLabelLayout, TimeTickCandidate,
            TimeTickMarkBuilder, TimeTickWeight,
        },
        time::{CalendarDate, TimePoint},
    };

    fn layout() -> ChartLayout {
        ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
    }

    fn style() -> TimeAxisSceneStyle {
        let baseline = Stroke::new(Color::rgba(70, 70, 70, 255), 1.0).unwrap();
        let tick = Stroke::new(Color::rgba(90, 90, 90, 255), 1.0).unwrap();
        TimeAxisSceneStyle::new(
            baseline,
            tick,
            Color::rgba(220, 220, 220, 255),
            12.0,
            4.0,
            8.0,
        )
        .unwrap()
    }

    fn tick(index: i64, x: f64) -> TimeTickMark {
        let date = CalendarDate::new(2024, 1, index as u8 + 1).unwrap();
        let candidate = TimeTickCandidate::new(
            LogicalIndex::new(index),
            TimePoint::CalendarDate(date),
            ScreenCoordinate::new(x).unwrap(),
            TimeTickWeight::Day,
        )
        .unwrap();
        let mut builder = TimeTickMarkBuilder::new();
        builder.rebuild(&[candidate], 1.0, false).unwrap()[0]
    }

    fn label(index: i64, x: f64, width: f64, visible: bool) -> TimeAxisLabel {
        let label = TimeAxisLabel::new(
            LogicalIndex::new(index),
            ScreenCoordinate::new(x).unwrap(),
            width,
            TimeTickWeight::Day,
        )
        .unwrap();
        if visible {
            let mut labels = [label];
            TimeAxisLabelLayout::new()
                .layout(&mut labels, 360.0, 0.0)
                .unwrap();
            labels[0]
        } else {
            label
        }
    }

    #[test]
    fn appends_baseline_ticks_and_only_visible_labels() {
        let ticks = [tick(0, 20.0), tick(1, 100.0)];
        let labels = [label(0, 20.0, 30.0, true), label(1, 100.0, 30.0, false)];
        let texts = ["Jan 01".to_owned(), "Jan 02".to_owned()];
        let mut scene = RenderScene::new();

        let count = TimeAxisSceneBuilder::append(
            &mut scene,
            &layout(),
            &ticks,
            &labels,
            &texts,
            style(),
            7,
        )
        .unwrap();

        assert_eq!(count, 4);
        assert_eq!(scene.len(), 4);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { from, to, .. }
                if from.y() == to.y() && from.x() == 0.0 && to.x() == 360.0
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Line { from, to, .. }
                if from.x() == 20.0 && to.x() == 20.0 && to.y() - from.y() == 4.0
        ));
        assert!(matches!(
            scene.commands()[3].primitive(),
            Primitive::Text { origin, content, .. }
                if origin.x() == 5.0 && content == "Jan 01"
        ));
        assert!(scene.commands().iter().all(|command| command.layer() == 7));
    }

    #[test]
    fn rejects_mismatched_or_unordered_inputs_without_mutating_scene() {
        let ticks = [tick(0, 20.0), tick(1, 100.0)];
        let labels = [label(0, 20.0, 30.0, true)];
        let mut scene = RenderScene::new();
        assert_eq!(
            TimeAxisSceneBuilder::append(
                &mut scene,
                &layout(),
                &ticks,
                &labels,
                &[],
                style(),
                0,
            ),
            Err(TimeAxisSceneError::TextCountMismatch)
        );
        assert!(scene.is_empty());

        let wrong_tick = label(0, 21.0, 30.0, true);
        assert_eq!(
            TimeAxisSceneBuilder::append(
                &mut scene,
                &layout(),
                &ticks,
                &[wrong_tick],
                &["label".to_owned()],
                style(),
                0,
            ),
            Err(TimeAxisSceneError::LabelCoordinateMismatch)
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn clips_out_of_range_ticks_and_labels() {
        let ticks = [tick(0, -10.0), tick(1, 20.0), tick(2, 500.0)];
        let labels = [
            label(0, -10.0, 20.0, true),
            label(1, 20.0, 20.0, true),
            label(2, 500.0, 20.0, true),
        ];
        let texts = ["left".to_owned(), "visible".to_owned(), "right".to_owned()];
        let mut scene = RenderScene::new();

        let count = TimeAxisSceneBuilder::append(
            &mut scene,
            &layout(),
            &ticks,
            &labels,
            &texts,
            style(),
            0,
        )
        .unwrap();

        assert_eq!(count, 3);
        assert!(scene.commands().iter().any(|command| matches!(
            command.primitive(),
            Primitive::Text { content, .. } if content == "visible"
        )));
        assert!(!scene.commands().iter().any(|command| matches!(
            command.primitive(),
            Primitive::Text { content, .. } if content == "left" || content == "right"
        )));
    }
}
