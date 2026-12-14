//! Renderer-neutral scalar histogram scene generation.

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

use super::{Color, Point, Primitive, Rect, RenderScene, SceneError, Stroke};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

/// Positive and negative histogram styling.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HistogramStyle {
    positive_fill: Color,
    negative_fill: Color,
    border: Option<Stroke>,
    bar_width_ratio: f64,
}

impl HistogramStyle {
    /// Creates histogram styling using a fraction of each horizontal bar slot.
    pub fn new(
        positive_fill: Color,
        negative_fill: Color,
        border: Option<Stroke>,
        bar_width_ratio: f64,
    ) -> Result<Self, HistogramSceneError> {
        if !bar_width_ratio.is_finite() || bar_width_ratio <= 0.0 || bar_width_ratio > 1.0 {
            return Err(HistogramSceneError::InvalidBarWidthRatio);
        }
        Ok(Self {
            positive_fill,
            negative_fill,
            border,
            bar_width_ratio,
        })
    }
}

/// Builds renderer-neutral bars for a scalar series around a configurable baseline.
///
/// This supports volume histograms as well as positive/negative scalar series.
/// The caller supplies the owning series transform and the raw baseline value.
pub struct HistogramSceneBuilder;

impl HistogramSceneBuilder {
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
        style: HistogramStyle,
        layer: i32,
    ) -> Result<usize, HistogramSceneError> {
        if !baseline.is_finite() {
            return Err(HistogramSceneError::NonFiniteBaseline);
        }

        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(HistogramSceneError::HorizontalPlotWidthMismatch);
        }
        if (value_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(HistogramSceneError::ValuePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(HistogramSceneError::IndexMapMismatch);
        }

        let baseline_y = plot.y()
            + value_scale
                .price_to_coordinate(baseline, value_transform)?
                .get();
        let right = plot.x() + plot.width();
        let bottom = plot.y() + plot.height();
        let bar_width = (horizontal.bar_spacing() * style.bar_width_ratio).min(plot.width());
        let half_width = bar_width / 2.0;
        let mut pending = RenderScene::new();

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(value) = observation.value_ref() else {
                continue;
            };
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(HistogramSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let center_x = plot.x() + horizontal.logical_to_screen(logical)?.get();
            let left = (center_x - half_width).max(plot.x());
            let right_edge = (center_x + half_width).min(right);
            if right_edge <= left {
                continue;
            }

            let value_y = plot.y()
                + value_scale
                    .price_to_coordinate(value.scalar_value(), value_transform)?
                    .get();
            let top = value_y.min(baseline_y).max(plot.y());
            let bar_bottom = value_y.max(baseline_y).min(bottom);
            if bar_bottom <= top {
                continue;
            }

            let fill = if value.scalar_value() >= baseline {
                style.positive_fill
            } else {
                style.negative_fill
            };
            pending.push(
                layer,
                Primitive::Rectangle {
                    bounds: Rect::new(Point::new(left, top)?, right_edge - left, bar_bottom - top)?,
                    fill: Some(fill),
                    stroke: style.border,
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

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum HistogramSceneError {
    #[error("histogram bar width ratio must be in (0, 1]")]
    InvalidBarWidthRatio,
    #[error("histogram baseline must be finite")]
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

    fn fixture() -> (
        PaneLayout,
        SeriesBuffer<FiniteValue>,
        SeriesIndexMap,
        HorizontalScaleTransform,
        PriceScale,
    ) {
        let pane = pane();
        let first = CalendarDate::new(2025, 1, 2).unwrap();
        let second = CalendarDate::new(2025, 1, 3).unwrap();
        let third = CalendarDate::new(2025, 1, 4).unwrap();
        let mut series = SeriesBuffer::new();
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(first),
                    FiniteValue::new(50.0).unwrap(),
                )
                .unwrap(),
                Observation::whitespace(TimePoint::CalendarDate(second)),
                Observation::value(
                    TimePoint::CalendarDate(third),
                    FiniteValue::new(-50.0).unwrap(),
                )
                .unwrap(),
            ])
            .unwrap();
        let domain = SharedTimeDomain::from_time_points([
            TimePoint::CalendarDate(first),
            TimePoint::CalendarDate(second),
            TimePoint::CalendarDate(third),
        ])
        .unwrap();
        let index_map = SeriesIndexMap::new(&series, &domain).unwrap();
        let horizontal = HorizontalScaleTransform::new(
            pane.plot().width(),
            20.0,
            0.0,
            domain.last_index().unwrap(),
        )
        .unwrap();
        let scale = PriceScale::new(
            pane.plot().height(),
            PriceScaleRange::new(-100.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();

        (pane, series, index_map, horizontal, scale)
    }

    fn style() -> HistogramStyle {
        HistogramStyle::new(
            Color::rgba(30, 180, 120, 255),
            Color::rgba(220, 70, 80, 255),
            None,
            0.7,
        )
        .unwrap()
    }

    #[test]
    fn renders_positive_and_negative_bars_and_skips_whitespace() {
        let (pane, series, index_map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();

        let count = HistogramSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &index_map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            0.0,
            style(),
            5,
        )
        .unwrap();

        assert_eq!(count, 2);
        assert_eq!(scene.len(), 2);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Rectangle { bounds, fill: Some(color), .. }
                if bounds.origin().x() == 302.0
                    && bounds.width() == 14.0
                    && *color == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Rectangle { bounds, fill: Some(color), .. }
                if bounds.origin().x() == 342.0
                    && bounds.width() == 14.0
                    && *color == Color::rgba(220, 70, 80, 255)
        ));
        assert!(scene.commands().iter().all(|command| command.layer() == 5));
    }

    #[test]
    fn renders_non_negative_volume_values_with_the_generic_histogram_builder() {
        use crate::values::VolumeValue;

        let pane = pane();
        let first = CalendarDate::new(2025, 2, 1).unwrap();
        let second = CalendarDate::new(2025, 2, 2).unwrap();
        let mut series = SeriesBuffer::new();
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(first),
                    VolumeValue::new(1_000.0).unwrap(),
                )
                .unwrap(),
                Observation::value(
                    TimePoint::CalendarDate(second),
                    VolumeValue::new(2_000.0).unwrap(),
                )
                .unwrap(),
            ])
            .unwrap();
        let domain = SharedTimeDomain::from_time_points([
            TimePoint::CalendarDate(first),
            TimePoint::CalendarDate(second),
        ])
        .unwrap();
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
            PriceScaleRange::new(0.0, 2_000.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let mut scene = RenderScene::new();

        let count = HistogramSceneBuilder::append(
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

        assert_eq!(count, 2);
        assert!(scene.commands().iter().all(|command| matches!(
            command.primitive(),
            Primitive::Rectangle { fill: Some(color), .. }
                if *color == Color::rgba(30, 180, 120, 255)
        )));
    }

    #[test]
    fn zero_baseline_values_emit_no_bar() {
        let pane = pane();
        let date = CalendarDate::new(2025, 1, 2).unwrap();
        let mut series = SeriesBuffer::new();
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(date),
                    FiniteValue::new(0.0).unwrap(),
                )
                .unwrap(),
            ])
            .unwrap();
        let domain = SharedTimeDomain::from_time_points([TimePoint::CalendarDate(date)]).unwrap();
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
            PriceScaleRange::new(0.0, 10.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let mut scene = RenderScene::new();

        assert_eq!(
            HistogramSceneBuilder::append(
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
            .unwrap(),
            0
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn rejects_mismatched_geometry_without_mutating_scene() {
        let (pane, series, map, horizontal, scale) = fixture();
        let wrong_scale = PriceScale::new(
            scale.height() + 1.0,
            scale.range(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let mut scene = RenderScene::new();

        assert_eq!(
            HistogramSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &map,
                horizontal,
                &wrong_scale,
                &PriceTransform::normal(),
                0.0,
                style(),
                0,
            ),
            Err(HistogramSceneError::ValuePlotHeightMismatch)
        );
        assert!(scene.is_empty());
    }
}
