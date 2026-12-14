//! Renderer-neutral line-series scene generation.

use thiserror::Error;

use crate::{
    data::{SeriesBuffer, SeriesIndexMap},
    layout::PaneLayout,
    scale::{
        HorizontalScaleTransform, LogicalCoordinate, PriceScale, PriceScaleError, PriceTransform,
        ScaleError,
    },
    values::ScalarValue,
};

use super::{Point, Primitive, RenderScene, SceneError, Stroke};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

/// Styling for a scalar line series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineStyle {
    stroke: Stroke,
}

impl LineStyle {
    pub const fn new(stroke: Stroke) -> Self {
        Self { stroke }
    }

    pub const fn stroke(self) -> Stroke {
        self.stroke
    }
}

/// Builds clipped, renderer-neutral line segments from a scalar series.
///
/// Whitespace observations break the path; the builder never bridges gaps.
/// Segments are clipped to the owning plot before being appended. Destination
/// mutation is transactional: validation or geometry errors leave it unchanged.
pub struct LineSceneBuilder;

impl LineSceneBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn append<T: ScalarValue>(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        series: &SeriesBuffer<T>,
        index_map: &SeriesIndexMap,
        horizontal: HorizontalScaleTransform,
        value_scale: &PriceScale,
        value_transform: &PriceTransform,
        style: LineStyle,
        layer: i32,
    ) -> Result<usize, LineSceneError> {
        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(LineSceneError::HorizontalPlotWidthMismatch);
        }
        if (value_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(LineSceneError::ValuePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(LineSceneError::IndexMapMismatch);
        }

        let right = plot.x() + plot.width();
        let bottom = plot.y() + plot.height();
        let mut pending = RenderScene::new();
        let mut previous: Option<Point> = None;

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(value) = observation.value_ref() else {
                previous = None;
                continue;
            };
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(LineSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let x = plot.x() + horizontal.logical_to_screen(logical)?.get();
            let y = plot.y()
                + value_scale
                    .price_to_coordinate(value.scalar_value(), value_transform)?
                    .get();
            let current = Point::new(x, y)?;

            if let Some(from) = previous {
                if let Some((clipped_from, clipped_to)) =
                    clip_segment(from, current, plot.x(), right, plot.y(), bottom)
                {
                    pending.push(
                        layer,
                        Primitive::Line {
                            from: clipped_from,
                            to: clipped_to,
                            stroke: style.stroke,
                        },
                    )?;
                }
            }
            previous = Some(current);
        }

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

/// Liang-Barsky clipping against an inclusive axis-aligned rectangle.
fn clip_segment(
    from: Point,
    to: Point,
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
) -> Option<(Point, Point)> {
    let dx = to.x() - from.x();
    let dy = to.y() - from.y();
    let p = [-dx, dx, -dy, dy];
    let q = [
        from.x() - left,
        right - from.x(),
        from.y() - top,
        bottom - from.y(),
    ];
    let mut lower: f64 = 0.0;
    let mut upper: f64 = 1.0;

    for index in 0..4 {
        if p[index] == 0.0 {
            if q[index] < 0.0 {
                return None;
            }
            continue;
        }
        let ratio = q[index] / p[index];
        if p[index] < 0.0 {
            lower = lower.max(ratio);
        } else {
            upper = upper.min(ratio);
        }
        if lower > upper {
            return None;
        }
    }

    Some((
        Point::new(from.x() + lower * dx, from.y() + lower * dy).ok()?,
        Point::new(from.x() + upper * dx, from.y() + upper * dy).ok()?,
    ))
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum LineSceneError {
    #[error("series index map does not match the supplied observations")]
    IndexMapMismatch,
    #[error("horizontal scale width does not match the pane plot width")]
    HorizontalPlotWidthMismatch,
    #[error("value scale height does not match the pane plot height")]
    ValuePlotHeightMismatch,
    #[error(transparent)]
    HorizontalScale(#[from] ScaleError),
    #[error(transparent)]
    ValueScale(#[from] PriceScaleError),
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::{Observation, SharedTimeDomain},
        layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
        render::Color,
        scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange},
        time::{CalendarDate, TimePoint},
        values::FiniteValue,
    };

    fn fixture() -> (
        PaneLayout,
        SeriesBuffer<FiniteValue>,
        SeriesIndexMap,
        HorizontalScaleTransform,
        PriceScale,
    ) {
        let pane = ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0];
        let dates = [
            CalendarDate::new(2025, 1, 2).unwrap(),
            CalendarDate::new(2025, 1, 3).unwrap(),
            CalendarDate::new(2025, 1, 4).unwrap(),
            CalendarDate::new(2025, 1, 5).unwrap(),
        ];
        let mut series = SeriesBuffer::new();
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(dates[0]),
                    FiniteValue::new(20.0).unwrap(),
                )
                .unwrap(),
                Observation::value(
                    TimePoint::CalendarDate(dates[1]),
                    FiniteValue::new(80.0).unwrap(),
                )
                .unwrap(),
                Observation::whitespace(TimePoint::CalendarDate(dates[2])),
                Observation::value(
                    TimePoint::CalendarDate(dates[3]),
                    FiniteValue::new(50.0).unwrap(),
                )
                .unwrap(),
            ])
            .unwrap();
        let domain =
            SharedTimeDomain::from_time_points(dates.map(TimePoint::CalendarDate)).unwrap();
        let map = SeriesIndexMap::new(&series, &domain).unwrap();
        let horizontal = HorizontalScaleTransform::new(
            pane.plot().width(),
            20.0,
            0.0,
            domain.last_index().unwrap(),
        )
        .unwrap();
        let scale = PriceScale::new(
            pane.plot().height(),
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        (pane, series, map, horizontal, scale)
    }

    fn style() -> LineStyle {
        LineStyle::new(Stroke::new(Color::rgba(30, 120, 220, 255), 2.0).unwrap())
    }

    #[test]
    fn connects_adjacent_values_and_breaks_at_whitespace() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        let count = LineSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            style(),
            4,
        )
        .unwrap();

        assert_eq!(count, 1);
        assert_eq!(scene.len(), 1);
        assert!(
            matches!(scene.commands()[0].primitive(), Primitive::Line { from, to, .. }
                if from.x() == 309.0 && to.x() == 329.0
                    && from.y() > to.y())
        );
        assert_eq!(scene.commands()[0].layer(), 4);
    }

    #[test]
    fn clips_segments_at_plot_edges() {
        let (pane, series, map, _, scale) = fixture();
        let horizontal = HorizontalScaleTransform::new(
            pane.plot().width(),
            20.0,
            18.0,
            crate::data::LogicalIndex::new(3),
        )
        .unwrap();
        let mut scene = RenderScene::new();
        LineSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            style(),
            0,
        )
        .unwrap();
        assert!(
            scene
                .commands()
                .iter()
                .all(|command| match command.primitive() {
                    Primitive::Line { from, to, .. } =>
                        from.x() >= pane.plot().x()
                            && from.x() <= pane.plot().x() + pane.plot().width()
                            && to.x() >= pane.plot().x()
                            && to.x() <= pane.plot().x() + pane.plot().width()
                            && from.y() >= pane.plot().y()
                            && from.y() <= pane.plot().y() + pane.plot().height()
                            && to.y() >= pane.plot().y()
                            && to.y() <= pane.plot().y() + pane.plot().height(),
                    _ => false,
                })
        );
    }

    #[test]
    fn rejects_transform_mismatch_without_mutating_destination() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        assert!(matches!(
            LineSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &map,
                horizontal,
                &scale,
                &PriceTransform::percentage(100.0).unwrap(),
                style(),
                0,
            ),
            Err(LineSceneError::ValueScale(
                PriceScaleError::TransformModeMismatch
            ))
        ));
        assert!(scene.is_empty());
    }
}
