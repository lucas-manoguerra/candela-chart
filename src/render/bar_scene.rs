//! Renderer-neutral OHLC bar scene generation.

use thiserror::Error;

use crate::{
    data::{SeriesBuffer, SeriesIndexMap},
    layout::PaneLayout,
    scale::{
        HorizontalScaleTransform, LogicalCoordinate, PriceScale, PriceScaleError, PriceTransform,
        ScaleError,
    },
    values::Ohlc,
};

use super::{Point, Primitive, RenderScene, SceneError, Stroke};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

/// Bullish/bearish stroke styling and open/close tick width for OHLC bars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarStyle {
    bullish: Stroke,
    bearish: Stroke,
    tick_width_ratio: f64,
}

impl BarStyle {
    /// Creates a bar style. Each open/close tick extends by the configured
    /// fraction of one horizontal bar slot; ratios must be in (0, 0.5].
    pub fn new(
        bullish: Stroke,
        bearish: Stroke,
        tick_width_ratio: f64,
    ) -> Result<Self, BarSceneError> {
        if !tick_width_ratio.is_finite() || tick_width_ratio <= 0.0 || tick_width_ratio > 0.5 {
            return Err(BarSceneError::InvalidTickWidthRatio);
        }
        Ok(Self {
            bullish,
            bearish,
            tick_width_ratio,
        })
    }

    const fn stroke(self, bullish: bool) -> Stroke {
        if bullish { self.bullish } else { self.bearish }
    }
}

/// Builds OHLC bars using a vertical high/low stem and horizontal open/close ticks.
pub struct BarSceneBuilder;

impl BarSceneBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn append(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        series: &SeriesBuffer<Ohlc>,
        index_map: &SeriesIndexMap,
        horizontal: HorizontalScaleTransform,
        price_scale: &PriceScale,
        price_transform: &PriceTransform,
        style: BarStyle,
        layer: i32,
    ) -> Result<usize, BarSceneError> {
        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(BarSceneError::HorizontalPlotWidthMismatch);
        }
        if (price_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(BarSceneError::PricePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(BarSceneError::IndexMapMismatch);
        }

        let right = plot.x() + plot.width();
        let bottom = plot.y() + plot.height();
        let tick_width = horizontal.bar_spacing() * style.tick_width_ratio;
        let mut pending = RenderScene::new();

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(bar) = observation.value_ref().copied() else {
                continue;
            };
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(BarSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let center_x = plot.x() + horizontal.logical_to_screen(logical)?.get();
            let open_y = plot.y()
                + price_scale
                    .price_to_coordinate(bar.open(), price_transform)?
                    .get();
            let high_y = plot.y()
                + price_scale
                    .price_to_coordinate(bar.high(), price_transform)?
                    .get();
            let low_y = plot.y()
                + price_scale
                    .price_to_coordinate(bar.low(), price_transform)?
                    .get();
            let close_y = plot.y()
                + price_scale
                    .price_to_coordinate(bar.close(), price_transform)?
                    .get();
            let stroke = style.stroke(bar.close() >= bar.open());

            append_vertical(
                &mut pending,
                layer,
                center_x,
                high_y.min(low_y),
                high_y.max(low_y),
                plot.x(),
                right,
                plot.y(),
                bottom,
                stroke,
            )?;
            append_horizontal(
                &mut pending,
                layer,
                center_x - tick_width,
                center_x,
                open_y,
                plot.x(),
                right,
                plot.y(),
                bottom,
                stroke,
            )?;
            append_horizontal(
                &mut pending,
                layer,
                center_x,
                center_x + tick_width,
                close_y,
                plot.x(),
                right,
                plot.y(),
                bottom,
                stroke,
            )?;
        }

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

#[allow(clippy::too_many_arguments)]
fn append_vertical(
    scene: &mut RenderScene,
    layer: i32,
    x: f64,
    from_y: f64,
    to_y: f64,
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    stroke: Stroke,
) -> Result<(), BarSceneError> {
    if x < left || x >= right {
        return Ok(());
    }
    let from_y = from_y.max(top);
    let to_y = to_y.min(bottom);
    if to_y < from_y {
        return Ok(());
    }
    scene.push(
        layer,
        Primitive::Line {
            from: Point::new(x, from_y)?,
            to: Point::new(x, to_y)?,
            stroke,
        },
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_horizontal(
    scene: &mut RenderScene,
    layer: i32,
    from_x: f64,
    to_x: f64,
    y: f64,
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    stroke: Stroke,
) -> Result<(), BarSceneError> {
    if y < top || y > bottom {
        return Ok(());
    }
    let from_x = from_x.max(left);
    let to_x = to_x.min(right);
    if to_x <= from_x {
        return Ok(());
    }
    scene.push(
        layer,
        Primitive::Line {
            from: Point::new(from_x, y)?,
            to: Point::new(to_x, y)?,
            stroke,
        },
    )?;
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum BarSceneError {
    #[error("OHLC bar tick width ratio must be in (0, 0.5]")]
    InvalidTickWidthRatio,
    #[error("series index map does not match the supplied observations")]
    IndexMapMismatch,
    #[error("horizontal scale width does not match the pane plot width")]
    HorizontalPlotWidthMismatch,
    #[error("price scale height does not match the pane plot height")]
    PricePlotHeightMismatch,
    #[error(transparent)]
    HorizontalScale(#[from] ScaleError),
    #[error(transparent)]
    PriceScale(#[from] PriceScaleError),
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::{LogicalIndex, Observation, SharedTimeDomain},
        layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
        scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange},
        render::Color,
        time::{CalendarDate, TimePoint},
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
        SeriesBuffer<Ohlc>,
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
                    Ohlc::new(40.0, 70.0, 30.0, 60.0).unwrap(),
                )
                .unwrap(),
                Observation::whitespace(TimePoint::CalendarDate(second)),
                Observation::value(
                    TimePoint::CalendarDate(third),
                    Ohlc::new(60.0, 75.0, 25.0, 40.0).unwrap(),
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

    fn style() -> BarStyle {
        BarStyle::new(
            Stroke::new(Color::rgba(30, 180, 120, 255), 1.0).unwrap(),
            Stroke::new(Color::rgba(220, 70, 80, 255), 1.0).unwrap(),
            0.3,
        )
        .unwrap()
    }

    #[test]
    fn renders_bullish_and_bearish_ohlc_bars_and_skips_whitespace() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();

        let count = BarSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            &PriceTransform::normal(),
            style(),
            3,
        )
        .unwrap();

        assert_eq!(count, 6);
        assert_eq!(scene.len(), 6);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 309.0 && to.x() == 309.0
                    && stroke.color() == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 303.0 && to.x() == 309.0
                    && stroke.color() == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[2].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 309.0 && to.x() == 315.0
                    && stroke.color() == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[3].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 349.0 && to.x() == 349.0
                    && stroke.color() == Color::rgba(220, 70, 80, 255)
        ));
        assert!(scene.commands().iter().all(|command| command.layer() == 3));
    }

    #[test]
    fn clips_open_and_close_ticks_to_plot_edges() {
        let (pane, series, map, _, scale) = fixture();
        let horizontal =
            HorizontalScaleTransform::new(
                pane.plot().width(),
                20.0,
                17.5,
                LogicalIndex::new(2),
            )
            .unwrap();
        let mut scene = RenderScene::new();

        BarSceneBuilder::append(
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

        assert!(!scene.is_empty());
        assert!(
            scene
                .commands()
                .iter()
                .all(|command| match command.primitive() {
                    Primitive::Line { from, to, .. } => {
                        from.x() >= pane.plot().x()
                            && from.x() <= pane.plot().x() + pane.plot().width()
                            && to.x() >= pane.plot().x()
                            && to.x() <= pane.plot().x() + pane.plot().width()
                    }
                    _ => false,
                })
        );
    }

    #[test]
    fn rejects_transform_mismatch_without_mutating_destination_scene() {
        let (pane, series, map, horizontal, scale) = fixture();
        let mut scene = RenderScene::new();

        assert!(matches!(
            BarSceneBuilder::append(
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
            Err(BarSceneError::PriceScale(
                PriceScaleError::TransformModeMismatch
            ))
        ));
        assert!(scene.is_empty());
    }
}
