//! Renderer-neutral OHLC candlestick scene generation.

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

use super::{Color, Point, Primitive, Rect, RenderScene, SceneError, Stroke};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

/// Fill, border, and wick styling for one candle direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandlePaint {
    body_fill: Color,
    body_border: Option<Stroke>,
    wick: Stroke,
}

impl CandlePaint {
    pub const fn new(body_fill: Color, body_border: Option<Stroke>, wick: Stroke) -> Self {
        Self {
            body_fill,
            body_border,
            wick,
        }
    }
}

/// Styling for bullish and bearish OHLC candles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CandlestickStyle {
    bullish: CandlePaint,
    bearish: CandlePaint,
    body_width_ratio: f64,
    minimum_body_height: f64,
}

impl CandlestickStyle {
    /// Creates candle styling using a fraction of each horizontal bar slot.
    ///
    /// The body width ratio must be in (0, 1]. Equal open/close values receive
    /// the configured minimum body height so doji candles remain visible.
    pub fn new(
        bullish: CandlePaint,
        bearish: CandlePaint,
        body_width_ratio: f64,
        minimum_body_height: f64,
    ) -> Result<Self, CandlestickSceneError> {
        if !body_width_ratio.is_finite() || body_width_ratio <= 0.0 || body_width_ratio > 1.0 {
            return Err(CandlestickSceneError::InvalidBodyWidthRatio);
        }
        if !minimum_body_height.is_finite() || minimum_body_height <= 0.0 {
            return Err(CandlestickSceneError::InvalidMinimumBodyHeight);
        }

        Ok(Self {
            bullish,
            bearish,
            body_width_ratio,
            minimum_body_height,
        })
    }

    fn paint(self, candle: Ohlc) -> CandlePaint {
        if candle.close() >= candle.open() {
            self.bullish
        } else {
            self.bearish
        }
    }
}

/// Builds OHLC candles from a series and its shared-domain index map.
///
/// The horizontal and vertical scales must describe the supplied pane's plot
/// dimensions. Whitespace observations occupy logical time but emit no
/// primitives. Candles are clipped to the plot bounds and appended
/// transactionally.
pub struct CandlestickSceneBuilder;

impl CandlestickSceneBuilder {
    #[allow(clippy::too_many_arguments)]
    pub fn append(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        series: &SeriesBuffer<Ohlc>,
        index_map: &SeriesIndexMap,
        horizontal: HorizontalScaleTransform,
        price_scale: &PriceScale,
        price_transform: &PriceTransform,
        style: CandlestickStyle,
        layer: i32,
    ) -> Result<usize, CandlestickSceneError> {
        let plot = pane.plot();
        if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
            return Err(CandlestickSceneError::HorizontalPlotWidthMismatch);
        }
        if (price_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
            return Err(CandlestickSceneError::PricePlotHeightMismatch);
        }
        if index_map.observation_count() != series.len() {
            return Err(CandlestickSceneError::IndexMapMismatch);
        }

        let mut pending = RenderScene::new();
        let right = plot.x() + plot.width();
        let bottom = plot.y() + plot.height();
        let body_width = (horizontal.bar_spacing() * style.body_width_ratio).min(plot.width());

        for (observation_index, observation) in series.observations().iter().enumerate() {
            let Some(candle) = observation.value_ref().copied() else {
                continue;
            };
            let logical_index = index_map
                .logical_index_for_observation(observation_index)
                .ok_or(CandlestickSceneError::IndexMapMismatch)?;
            let logical = LogicalCoordinate::from_index(logical_index)?;
            let center_x = plot.x() + horizontal.logical_to_screen(logical)?.get();
            let half_width = body_width / 2.0;
            let body_left = (center_x - half_width).max(plot.x());
            let body_right = (center_x + half_width).min(right);
            if body_right <= body_left {
                continue;
            }

            let open_y = plot.y()
                + price_scale
                    .price_to_coordinate(candle.open(), price_transform)?
                    .get();
            let high_y = plot.y()
                + price_scale
                    .price_to_coordinate(candle.high(), price_transform)?
                    .get();
            let low_y = plot.y()
                + price_scale
                    .price_to_coordinate(candle.low(), price_transform)?
                    .get();
            let close_y = plot.y()
                + price_scale
                    .price_to_coordinate(candle.close(), price_transform)?
                    .get();

            let paint = style.paint(candle);
            if center_x >= plot.x() && center_x < right {
                let wick_top = high_y.min(low_y).max(plot.y());
                let wick_bottom = high_y.max(low_y).min(bottom);
                if wick_bottom >= wick_top {
                    pending.push(
                        layer,
                        Primitive::Line {
                            from: Point::new(center_x, wick_top)?,
                            to: Point::new(center_x, wick_bottom)?,
                            stroke: paint.wick,
                        },
                    )?;
                }
            }

            let mut body_top = open_y.min(close_y);
            let mut body_bottom = open_y.max(close_y);
            if body_bottom - body_top < style.minimum_body_height {
                let center_y = (body_top + body_bottom) / 2.0;
                body_top = center_y - style.minimum_body_height / 2.0;
                body_bottom = center_y + style.minimum_body_height / 2.0;
            }
            body_top = body_top.max(plot.y());
            body_bottom = body_bottom.min(bottom);
            if body_bottom > body_top {
                pending.push(
                    layer,
                    Primitive::Rectangle {
                        bounds: Rect::new(
                            Point::new(body_left, body_top)?,
                            body_right - body_left,
                            body_bottom - body_top,
                        )?,
                        fill: Some(paint.body_fill),
                        stroke: paint.body_border,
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
pub enum CandlestickSceneError {
    #[error("candlestick body width ratio must be in (0, 1]")]
    InvalidBodyWidthRatio,
    #[error("candlestick minimum body height must be finite and greater than zero")]
    InvalidMinimumBodyHeight,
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
        data::{Observation, SharedTimeDomain},
        layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
        scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange},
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

    fn style() -> CandlestickStyle {
        let bullish = CandlePaint::new(
            Color::rgba(30, 180, 120, 255),
            None,
            Stroke::new(Color::rgba(30, 180, 120, 255), 1.0).unwrap(),
        );
        let bearish = CandlePaint::new(
            Color::rgba(220, 70, 80, 255),
            None,
            Stroke::new(Color::rgba(220, 70, 80, 255), 1.0).unwrap(),
        );
        CandlestickStyle::new(bullish, bearish, 0.7, 2.0).unwrap()
    }

    fn fixture() -> (
        PaneLayout,
        SeriesBuffer<Ohlc>,
        SeriesIndexMap,
        HorizontalScaleTransform,
        PriceScale,
        PriceTransform,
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
        let index_map = SeriesIndexMap::new(&series, &domain).unwrap();
        let horizontal = HorizontalScaleTransform::new(
            pane.plot().width(),
            20.0,
            0.0,
            domain.last_index().unwrap(),
        )
        .unwrap();
        let price_scale = PriceScale::new(
            pane.plot().height(),
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();

        (
            pane,
            series,
            index_map,
            horizontal,
            price_scale,
            PriceTransform::normal(),
        )
    }

    #[test]
    fn renders_bullish_and_bearish_candles_and_skips_whitespace() {
        let (pane, series, index_map, horizontal, scale, transform) = fixture();
        let mut scene = RenderScene::new();

        let count = CandlestickSceneBuilder::append(
            &mut scene,
            &pane,
            &series,
            &index_map,
            horizontal,
            &scale,
            &transform,
            style(),
            4,
        )
        .unwrap();

        assert_eq!(count, 4);
        assert_eq!(scene.len(), 4);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 309.0 && to.x() == 309.0
                    && stroke.color() == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Rectangle { bounds, fill: Some(color), .. }
                if bounds.width() == 14.0 && *color == Color::rgba(30, 180, 120, 255)
        ));
        assert!(matches!(
            scene.commands()[2].primitive(),
            Primitive::Line { from, to, stroke }
                if from.x() == 349.0 && to.x() == 349.0
                    && stroke.color() == Color::rgba(220, 70, 80, 255)
        ));
        assert!(matches!(
            scene.commands()[3].primitive(),
            Primitive::Rectangle { fill: Some(color), .. }
                if *color == Color::rgba(220, 70, 80, 255)
        ));
        assert!(scene.commands().iter().all(|command| command.layer() == 4));
    }

    #[test]
    fn doji_body_uses_the_configured_minimum_height() {
        let pane = pane();
        let date = CalendarDate::new(2025, 1, 2).unwrap();
        let mut series = SeriesBuffer::new();
        series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(date),
                    Ohlc::new(50.0, 55.0, 45.0, 50.0).unwrap(),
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
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let mut scene = RenderScene::new();

        CandlestickSceneBuilder::append(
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

        assert_eq!(scene.len(), 2);
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Rectangle { bounds, .. } if bounds.height() == 2.0
        ));
    }

    #[test]
    fn rejects_stale_index_maps_without_mutating_the_destination_scene() {
        let (pane, series, _, horizontal, scale, transform) = fixture();
        let other_date = CalendarDate::new(2025, 2, 1).unwrap();
        let mut other_series = SeriesBuffer::new();
        other_series
            .replace_all(vec![
                Observation::value(
                    TimePoint::CalendarDate(other_date),
                    Ohlc::new(1.0, 2.0, 0.5, 1.5).unwrap(),
                )
                .unwrap(),
            ])
            .unwrap();
        let domain =
            SharedTimeDomain::from_time_points([TimePoint::CalendarDate(other_date)]).unwrap();
        let stale_map = SeriesIndexMap::new(&other_series, &domain).unwrap();
        let mut scene = RenderScene::new();
        scene
            .push(
                0,
                Primitive::Line {
                    from: Point::new(1.0, 1.0).unwrap(),
                    to: Point::new(2.0, 2.0).unwrap(),
                    stroke: Stroke::new(Color::rgba(1, 2, 3, 255), 1.0).unwrap(),
                },
            )
            .unwrap();

        assert_eq!(
            CandlestickSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &stale_map,
                horizontal,
                &scale,
                &transform,
                style(),
                1,
            ),
            Err(CandlestickSceneError::IndexMapMismatch)
        );
        assert_eq!(scene.len(), 1);
    }

    #[test]
    fn rejects_incompatible_scale_geometry_and_transform() {
        let (pane, series, index_map, horizontal, scale, _) = fixture();
        let wrong_scale = PriceScale::new(
            scale.height() + 1.0,
            scale.range(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let mut scene = RenderScene::new();

        assert_eq!(
            CandlestickSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &index_map,
                horizontal,
                &wrong_scale,
                &PriceTransform::normal(),
                style(),
                0,
            ),
            Err(CandlestickSceneError::PricePlotHeightMismatch)
        );
        assert!(scene.is_empty());

        let percentage = PriceTransform::percentage(100.0).unwrap();
        assert!(matches!(
            CandlestickSceneBuilder::append(
                &mut scene,
                &pane,
                &series,
                &index_map,
                horizontal,
                &scale,
                &percentage,
                style(),
                0,
            ),
            Err(CandlestickSceneError::PriceScale(
                PriceScaleError::TransformModeMismatch
            ))
        ));
        assert!(scene.is_empty());
    }
}
