//! Renderer-neutral baseline-series scene generation.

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

#[derive(Clone, Copy)]
struct PlotBounds {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

/// Positive/negative fills and the series outline for a baseline series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BaselineStyle {
    positive_fill: Color,
    negative_fill: Color,
    line: Stroke,
}

impl BaselineStyle {
    pub const fn new(positive_fill: Color, negative_fill: Color, line: Stroke) -> Self {
        Self {
            positive_fill,
            negative_fill,
            line,
        }
    }
}

/// Builds a baseline series. Classification and crossing interpolation happen
/// in raw value space; all resulting geometry is then projected and clipped.
pub struct BaselineSceneBuilder;

impl BaselineSceneBuilder {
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
        style: BaselineStyle,
        layer: i32,
    ) -> Result<usize, BaselineSceneError> {
        if !baseline.is_finite() {
            return Err(BaselineSceneError::NonFiniteBaseline);
        }
        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(BaselineSceneError::HorizontalPlotWidthMismatch);
        }
        if (value_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(BaselineSceneError::ValuePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(BaselineSceneError::IndexMapMismatch);
        }

        let left = plot.x();
        let right = left + plot.width();
        let top = plot.y();
        let bottom = top + plot.height();
        let bounds = PlotBounds {
            left,
            right,
            top,
            bottom,
        };
        let baseline_y = top
            + value_scale
                .price_to_coordinate(baseline, value_transform)?
                .get();

        let mut fills = RenderScene::new();
        let mut lines = RenderScene::new();
        let mut previous: Option<(f64, Point)> = None;

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(value) = observation.value_ref() else {
                previous = None;
                continue;
            };
            let raw = value.scalar_value();
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(BaselineSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let x = left + horizontal.logical_to_screen(logical)?.get();
            let y = top + value_scale.price_to_coordinate(raw, value_transform)?.get();
            let current = Point::new(x, y)?;

            if let Some((previous_raw, previous_point)) = previous {
                if (previous_raw - baseline).abs() <= f64::EPSILON
                    && (raw - baseline).abs() <= f64::EPSILON
                {
                    // A baseline-coincident segment has no fill area.
                } else if (previous_raw < baseline && raw > baseline)
                    || (previous_raw > baseline && raw < baseline)
                {
                    let ratio = (baseline - previous_raw) / (raw - previous_raw);
                    let crossing = Point::new(
                        previous_point.x() + ratio * (current.x() - previous_point.x()),
                        baseline_y,
                    )?;
                    push_fill(
                        &mut fills,
                        layer,
                        vec![
                            previous_point,
                            crossing,
                            Point::new(previous_point.x(), baseline_y)?,
                        ],
                        if previous_raw >= baseline {
                            style.positive_fill
                        } else {
                            style.negative_fill
                        },
                        bounds,
                    )?;
                    push_fill(
                        &mut fills,
                        layer,
                        vec![crossing, current, Point::new(current.x(), baseline_y)?],
                        if raw >= baseline {
                            style.positive_fill
                        } else {
                            style.negative_fill
                        },
                        bounds,
                    )?;
                } else {
                    let fill = if previous_raw >= baseline && raw >= baseline {
                        style.positive_fill
                    } else {
                        style.negative_fill
                    };
                    push_fill(
                        &mut fills,
                        layer,
                        vec![
                            previous_point,
                            current,
                            Point::new(current.x(), baseline_y)?,
                            Point::new(previous_point.x(), baseline_y)?,
                        ],
                        fill,
                        bounds,
                    )?;
                }

                if let Some((from, to)) =
                    clip_segment(previous_point, current, left, right, top, bottom)
                {
                    if distance_squared(from, to) > GEOMETRY_EPSILON * GEOMETRY_EPSILON {
                        lines.push(
                            layer,
                            Primitive::Line {
                                from,
                                to,
                                stroke: style.line,
                            },
                        )?;
                    }
                }
            }
            previous = Some((raw, current));
        }

        let appended = fills.len() + lines.len();
        // Preserve painter's order: every fill is behind every series segment.
        for command in fills.commands().iter().chain(lines.commands()) {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

fn push_fill(
    scene: &mut RenderScene,
    layer: i32,
    polygon: Vec<Point>,
    fill: Color,
    bounds: PlotBounds,
) -> Result<(), BaselineSceneError> {
    let clipped = clip_polygon(
        polygon,
        bounds.left,
        bounds.right,
        bounds.top,
        bounds.bottom,
    )?;
    if clipped.len() < 3 || polygon_area(&clipped).abs() <= GEOMETRY_EPSILON {
        return Ok(());
    }
    scene.push(
        layer,
        Primitive::Polygon {
            points: clipped,
            fill: Some(fill),
            stroke: None,
        },
    )?;
    Ok(())
}

fn polygon_area(points: &[Point]) -> f64 {
    let mut area = 0.0;
    for index in 0..points.len() {
        let next = (index + 1) % points.len();
        area += points[index].x() * points[next].y() - points[next].x() * points[index].y();
    }
    area / 2.0
}

fn distance_squared(a: Point, b: Point) -> f64 {
    (a.x() - b.x()).powi(2) + (a.y() - b.y()).powi(2)
}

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
                points.push(polygon_intersection(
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

fn polygon_intersection(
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
pub enum BaselineSceneError {
    #[error("baseline must be finite")]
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
                Observation::value(
                    TimePoint::CalendarDate(dates[2]),
                    FiniteValue::new(40.0).unwrap(),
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

    fn style() -> BaselineStyle {
        BaselineStyle::new(
            Color::rgba(20, 180, 80, 120),
            Color::rgba(220, 60, 60, 120),
            Stroke::new(Color::rgba(30, 120, 220, 255), 2.0).unwrap(),
        )
    }

    #[test]
    fn splits_crossings_and_places_fills_before_lines() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        let count = BaselineSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            50.0,
            style(),
            7,
        )
        .unwrap();

        assert_eq!(count, 6);
        let commands = scene.commands();
        assert!(matches!(commands[0].primitive(),
            Primitive::Polygon { fill: Some(color), .. } if *color == style().negative_fill));
        assert!(matches!(commands[1].primitive(),
            Primitive::Polygon { fill: Some(color), .. } if *color == style().positive_fill));
        assert!(matches!(commands[2].primitive(),
            Primitive::Polygon { fill: Some(color), .. } if *color == style().positive_fill));
        assert!(matches!(commands[3].primitive(),
            Primitive::Polygon { fill: Some(color), .. } if *color == style().negative_fill));
        assert!(
            commands[..4]
                .iter()
                .all(|command| matches!(command.primitive(), Primitive::Polygon { .. }))
        );
        assert!(
            commands[4..]
                .iter()
                .all(|command| matches!(command.primitive(), Primitive::Line { .. }))
        );
        assert!(scene.commands().iter().all(|command| command.layer() == 7));
    }

    #[test]
    fn whitespace_breaks_fill_and_line_geometry() {
        let (pane, mut series, _, _, _) = fixture();
        let dates = [
            CalendarDate::new(2025, 1, 2).unwrap(),
            CalendarDate::new(2025, 1, 3).unwrap(),
            CalendarDate::new(2025, 1, 4).unwrap(),
        ];
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(dates[0]),
                    FiniteValue::new(20.0).unwrap(),
                )
                .unwrap(),
                Observation::whitespace(TimePoint::CalendarDate(dates[1])),
                Observation::value(
                    TimePoint::CalendarDate(dates[2]),
                    FiniteValue::new(80.0).unwrap(),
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
        let mut scene = RenderScene::new();
        let count = BaselineSceneBuilder::append(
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
        assert_eq!(count, 0);
        assert!(scene.is_empty());
    }

    #[test]
    fn rejects_non_finite_baseline_transactionally() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();
        assert!(matches!(
            BaselineSceneBuilder::append(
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
            Err(BaselineSceneError::NonFiniteBaseline)
        ));
        assert!(scene.is_empty());
    }
}
