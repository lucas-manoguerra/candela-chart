//! Renderer-neutral scalar area-series scene generation.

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

use super::{Color, Point, Primitive, RenderScene, SceneError, Stroke};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

/// Fill and optional outline for an area series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AreaStyle {
    fill: Color,
    outline: Option<Stroke>,
}

impl AreaStyle {
    pub const fn new(fill: Color, outline: Option<Stroke>) -> Self {
        Self { fill, outline }
    }
}

/// Builds filled polygons between contiguous scalar observations and a baseline.
///
/// Whitespace observations terminate the current area segment. Each segment is
/// clipped to the pane plot and appended transactionally.
pub struct AreaSceneBuilder;

impl AreaSceneBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn append<T: ScalarValue>(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        series: &SeriesBuffer<T>,
        index_map: &SeriesIndexMap,
        horizontal: HorizontalScaleTransform,
        value_scale: &PriceScale,
        value_transform: &PriceTransform,
        baseline: f64,
        style: AreaStyle,
        layer: i32,
    ) -> Result<usize, AreaSceneError> {
        if !baseline.is_finite() {
            return Err(AreaSceneError::NonFiniteBaseline);
        }
        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(AreaSceneError::HorizontalPlotWidthMismatch);
        }
        if (value_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(AreaSceneError::ValuePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(AreaSceneError::IndexMapMismatch);
        }

        let right = plot.x() + plot.width();
        let bottom = plot.y() + plot.height();
        let baseline_y = plot.y()
            + value_scale
                .price_to_coordinate(baseline, value_transform)?
                .get();
        let mut pending = RenderScene::new();
        let mut run = Vec::new();
        let mut previous_above_baseline: Option<bool> = None;

        let flush =
            |run: &mut Vec<Point>, pending: &mut RenderScene| -> Result<(), AreaSceneError> {
                if run.len() < 2 {
                    run.clear();
                    return Ok(());
                }
                let mut polygon = Vec::with_capacity(run.len() + 2);
                polygon.extend(run.iter().copied());
                polygon.push(Point::new(
                    run.last().expect("run has at least two points").x(),
                    baseline_y,
                )?);
                polygon.push(Point::new(run[0].x(), baseline_y)?);
                let clipped = clip_polygon(polygon, plot.x(), right, plot.y(), bottom)?;
                if clipped.len() >= 3 {
                    pending.push(
                        layer,
                        Primitive::Polygon {
                            points: clipped,
                            fill: Some(style.fill),
                            stroke: style.outline,
                        },
                    )?;
                }
                run.clear();
                Ok(())
            };

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(value) = observation.value_ref() else {
                flush(&mut run, &mut pending)?;
                previous_above_baseline = None;
                continue;
            };
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(AreaSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let x = plot.x() + horizontal.logical_to_screen(logical)?.get();
            let y = plot.y()
                + value_scale
                    .price_to_coordinate(value.scalar_value(), value_transform)?
                    .get();
            let current = Point::new(x, y)?;

            // An observation on the baseline is already the exact end/start
            // of both neighboring filled regions. Flush at that point rather
            // than treating equality as a side change and emitting a
            // zero-area duplicate segment.
            if (current.y() - baseline_y).abs() <= GEOMETRY_EPSILON {
                run.push(current);
                flush(&mut run, &mut pending)?;
                run.push(current);
                previous_above_baseline = None;
                continue;
            }

            let current_above_baseline = current.y() < baseline_y;

            if let (Some(previous), Some(previous_above)) =
                (run.last().copied(), previous_above_baseline)
            {
                if previous_above != current_above_baseline {
                    let denominator = current.y() - previous.y();
                    let ratio = if denominator.abs() <= f64::EPSILON {
                        0.0
                    } else {
                        (baseline_y - previous.y()) / denominator
                    };
                    let crossing = Point::new(
                        previous.x() + ratio * (current.x() - previous.x()),
                        baseline_y,
                    )?;
                    run.push(crossing);
                    flush(&mut run, &mut pending)?;
                    run.push(crossing);
                }
            }
            run.push(current);
            previous_above_baseline = Some(current_above_baseline);
        }
        flush(&mut run, &mut pending)?;

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

/// Clips a polygon against the four plot edges using Sutherland-Hodgman.
fn clip_polygon(
    mut points: Vec<Point>,
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
) -> Result<Vec<Point>, SceneError> {
    for edge in 0..4 {
        if points.is_empty() {
            break;
        }
        let input = std::mem::take(&mut points);
        let mut previous = *input.last().expect("non-empty polygon");
        let mut previous_inside = inside(previous, edge, left, right, top, bottom);
        for current in input {
            let current_inside = inside(current, edge, left, right, top, bottom);
            if current_inside != previous_inside {
                points.push(intersection(
                    previous, current, edge, left, right, top, bottom,
                )?);
            }
            if current_inside {
                points.push(current);
            }
            previous = current;
            previous_inside = current_inside;
        }
    }
    Ok(points)
}

fn inside(point: Point, edge: usize, left: f64, right: f64, top: f64, bottom: f64) -> bool {
    match edge {
        0 => point.x() >= left,
        1 => point.x() <= right,
        2 => point.y() >= top,
        _ => point.y() <= bottom,
    }
}

fn intersection(
    from: Point,
    to: Point,
    edge: usize,
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
) -> Result<Point, SceneError> {
    let (x, y) = match edge {
        0 | 1 => {
            let x = if edge == 0 { left } else { right };
            let dx = to.x() - from.x();
            let t = if dx.abs() <= f64::EPSILON {
                0.0
            } else {
                (x - from.x()) / dx
            };
            (x, from.y() + t * (to.y() - from.y()))
        }
        _ => {
            let y = if edge == 2 { top } else { bottom };
            let dy = to.y() - from.y();
            let t = if dy.abs() <= f64::EPSILON {
                0.0
            } else {
                (y - from.y()) / dy
            };
            (from.x() + t * (to.x() - from.x()), y)
        }
    };
    Point::new(x, y)
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum AreaSceneError {
    #[error("area baseline must be finite")]
    NonFiniteBaseline,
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

    fn style() -> AreaStyle {
        AreaStyle::new(Color::rgba(30, 120, 220, 100), None)
    }

    #[test]
    fn creates_one_filled_area_per_contiguous_run() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        let count = AreaSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            0.0,
            style(),
            2,
        )
        .unwrap();
        assert_eq!(count, 1);
        assert!(
            matches!(scene.commands()[0].primitive(), Primitive::Polygon { points, fill: Some(_), .. } if points.len() >= 3)
        );
        assert_eq!(scene.commands()[0].layer(), 2);
    }

    #[test]
    fn splits_area_when_series_crosses_the_baseline() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        let count = AreaSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            50.0,
            style(),
            0,
        )
        .unwrap();
        assert_eq!(count, 2);
        assert!(scene.commands().iter().all(|command|
            matches!(command.primitive(), Primitive::Polygon { points, .. } if points.len() >= 3)
        ));
    }

    #[test]
    fn observation_on_baseline_terminates_without_degenerate_polygon() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        let count = AreaSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            80.0,
            style(),
            0,
        )
        .unwrap();

        assert_eq!(count, 1);
        assert!(scene.commands().iter().all(|command|
            matches!(command.primitive(), Primitive::Polygon { points, .. } if points.len() >= 3)
        ));
    }

    #[test]
    fn rejects_non_finite_baseline_without_mutating_scene() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        assert_eq!(
            AreaSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &map,
                horizontal,
                &scale,
                &PriceTransform::normal(),
                f64::NAN,
                style(),
                0,
            ),
            Err(AreaSceneError::NonFiniteBaseline),
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn clips_area_to_plot_bounds() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        AreaSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            0.0,
            style(),
            0,
        )
        .unwrap();
        let plot = pane.plot();
        for command in scene.commands() {
            if let Primitive::Polygon { points, .. } = command.primitive() {
                assert!(points.iter().all(|point| point.x() >= plot.x()
                    && point.x() <= plot.x() + plot.width()
                    && point.y() >= plot.y()
                    && point.y() <= plot.y() + plot.height()));
            }
        }
    }
}
