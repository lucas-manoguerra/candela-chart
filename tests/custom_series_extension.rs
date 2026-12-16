use candela_chart::{
    data::{DataError, Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    layout::{ChartLayout, LayoutOptions, PaneId, PaneLayout, PaneSpec},
    render::{Color, Point, Primitive, Rect, RenderScene, SceneError},
    scale::{
        HorizontalScaleTransform, HorizontalViewport, LogicalCoordinate, PriceScale,
        PriceScaleAutoRangeCoordinator, PriceScaleAutoRangeStatus, PriceScaleError, PriceScaleMode,
        PriceScaleOptions, PriceScalePixelMargins, PriceScaleRange, PriceTransform, ScaleError,
        SeriesPriceScaleSource, TimeScale,
    },
    time::{CalendarDate, TimePoint},
    values::{ChartValue, FiniteValue, PriceValue},
};

const GEOMETRY_EPSILON: f64 = 1.0e-6;

#[derive(Clone, Debug, PartialEq)]
struct RangeValue {
    low: FiniteValue,
    high: FiniteValue,
    current: FiniteValue,
}

impl RangeValue {
    fn new(low: f64, high: f64, current: f64) -> Result<Self, DataError> {
        let value = Self {
            low: FiniteValue::new(low)?,
            high: FiniteValue::new(high)?,
            current: FiniteValue::new(current)?,
        };
        value.validate()?;
        Ok(value)
    }
}

impl ChartValue for RangeValue {
    fn validate(&self) -> Result<(), DataError> {
        if self.low.get() > self.high.get()
            || self.current.get() < self.low.get()
            || self.current.get() > self.high.get()
        {
            return Err(DataError::InvalidOhlc);
        }
        Ok(())
    }
}

impl PriceValue for RangeValue {
    fn price_bounds(&self) -> (f64, f64) {
        (self.low.get(), self.high.get())
    }

    fn reference_value(&self) -> f64 {
        self.current.get()
    }
}

trait BandValue: ChartValue + PriceValue {
    fn low(&self) -> f64;
    fn high(&self) -> f64;
}

impl BandValue for RangeValue {
    fn low(&self) -> f64 {
        self.low.get()
    }

    fn high(&self) -> f64 {
        self.high.get()
    }
}

#[derive(Debug, PartialEq)]
enum CustomSceneError {
    IndexMapMismatch,
    HorizontalPlotWidthMismatch,
    PricePlotHeightMismatch,
    Scale(ScaleError),
    PriceScale(PriceScaleError),
    Scene(SceneError),
}

impl From<ScaleError> for CustomSceneError {
    fn from(error: ScaleError) -> Self {
        Self::Scale(error)
    }
}

impl From<PriceScaleError> for CustomSceneError {
    fn from(error: PriceScaleError) -> Self {
        Self::PriceScale(error)
    }
}

impl From<SceneError> for CustomSceneError {
    fn from(error: SceneError) -> Self {
        Self::Scene(error)
    }
}

/// Consumer-owned generic scene builder. It depends only on public candela-chart APIs.
#[allow(clippy::too_many_arguments)]
fn append_custom_range_series<T: BandValue>(
    scene: &mut RenderScene,
    pane: &PaneLayout,
    series: &SeriesBuffer<T>,
    index_map: &SeriesIndexMap,
    horizontal: HorizontalScaleTransform,
    price_scale: &PriceScale,
    price_transform: &PriceTransform,
    color: Color,
    layer: i32,
) -> Result<usize, CustomSceneError> {
    let plot = pane.plot();
    if (horizontal.plot_width() - plot.width()).abs() > GEOMETRY_EPSILON {
        return Err(CustomSceneError::HorizontalPlotWidthMismatch);
    }
    if (price_scale.height() - plot.height()).abs() > GEOMETRY_EPSILON {
        return Err(CustomSceneError::PricePlotHeightMismatch);
    }
    if index_map.observation_count() != series.len() {
        return Err(CustomSceneError::IndexMapMismatch);
    }

    let plot_right = plot.x() + plot.width();
    let plot_bottom = plot.y() + plot.height();
    let half_bar_width = horizontal.bar_spacing() * 0.35;
    let mut pending = RenderScene::new();

    for (observation_index, observation) in series.observations().iter().enumerate() {
        let Some(value) = observation.value_ref() else {
            // Whitespace keeps its logical slot but does not create a range bar.
            continue;
        };

        let logical_index = index_map
            .logical_index_for_observation(observation_index)
            .ok_or(CustomSceneError::IndexMapMismatch)?;
        let logical = LogicalCoordinate::from_index(logical_index)?;
        let center_x = plot.x() + horizontal.logical_to_screen(logical)?.get();

        let left = (center_x - half_bar_width).max(plot.x());
        let right = (center_x + half_bar_width).min(plot_right);
        if right <= left {
            continue;
        }

        let high_y = plot.y()
            + price_scale
                .price_to_coordinate(value.high(), price_transform)?
                .get();
        let low_y = plot.y()
            + price_scale
                .price_to_coordinate(value.low(), price_transform)?
                .get();
        let top = high_y.min(low_y).max(plot.y());
        let bottom = high_y.max(low_y).min(plot_bottom);
        if bottom <= top {
            continue;
        }

        let bounds = Rect::new(Point::new(left, top)?, right - left, bottom - top)?;
        pending.push(
            layer,
            Primitive::Rectangle {
                bounds,
                fill: Some(color),
                stroke: None,
            },
        )?;
    }

    let appended = pending.len();
    // Every pending command has already passed Primitive validation. Commit only
    // after all series mapping and geometry calculations have succeeded.
    for command in pending.commands() {
        scene.push(command.layer(), command.primitive().clone())?;
    }

    Ok(appended)
}

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn fixture() -> (
    PaneLayout,
    SharedTimeDomain,
    SeriesBuffer<RangeValue>,
    SeriesIndexMap,
    HorizontalScaleTransform,
    PriceScale,
) {
    let pane = ChartLayout::compute(
        240.0,
        160.0,
        &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
        LayoutOptions::new(0.0, 0.0, 0.0).unwrap(),
    )
    .unwrap()
    .panes()[0];

    let times = [date(1), date(2), date(3)];
    let domain = SharedTimeDomain::from_time_points(times).unwrap();
    let mut series = SeriesBuffer::new();
    series
        .replace_all(vec![
            Observation::value(times[0], RangeValue::new(4.0, 12.0, 8.0).unwrap()).unwrap(),
            Observation::whitespace(times[1]),
            Observation::value(times[2], RangeValue::new(6.0, 24.0, 18.0).unwrap()).unwrap(),
        ])
        .unwrap();
    let index_map = SeriesIndexMap::new(&series, &domain).unwrap();

    let last_index = domain.last_index().unwrap();
    let viewport = HorizontalViewport::new(pane.plot().width(), 30.0, 0.0, last_index).unwrap();
    let horizontal = viewport.transform();
    let price_scale = PriceScale::new(
        pane.plot().height(),
        PriceScaleRange::new(10.0, 20.0).unwrap(),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    )
    .unwrap();

    (pane, domain, series, index_map, horizontal, price_scale)
}

#[test]
fn custom_series_uses_public_data_autoscale_and_scene_apis() {
    let (pane, domain, series, index_map, horizontal, price_scale) = fixture();
    let viewport = HorizontalViewport::new(
        pane.plot().width(),
        horizontal.bar_spacing(),
        0.0,
        domain.last_index().unwrap(),
    )
    .unwrap();
    let time_scale = TimeScale::new(&domain, &viewport).unwrap();

    let source =
        SeriesPriceScaleSource::new(&series, &index_map, PriceScalePixelMargins::default());
    let mut coordinator = PriceScaleAutoRangeCoordinator::new();
    let autoscale = coordinator
        .recalculate(&time_scale, &[&source], PriceScaleMode::Normal, 0.01, 0.0)
        .unwrap();

    assert_eq!(autoscale.status(), PriceScaleAutoRangeStatus::Recalculated);
    assert!(autoscale.result().range().min() <= 4.0);
    assert!(autoscale.result().range().max() >= 24.0);

    let percentage_autoscale = coordinator
        .recalculate(
            &time_scale,
            &[&source],
            PriceScaleMode::Percentage,
            0.01,
            0.0,
        )
        .unwrap();
    assert!(percentage_autoscale.result().range().min() < 0.0);
    assert!(percentage_autoscale.result().range().max() > 0.0);

    let mut scene = RenderScene::new();
    let plot = pane.plot();
    scene
        .push(
            1,
            Primitive::Rectangle {
                bounds: Rect::new(Point::new(plot.x(), plot.y()).unwrap(), 1.0, 1.0).unwrap(),
                fill: Some(Color::rgba(1, 2, 3, 255)),
                stroke: None,
            },
        )
        .unwrap();

    let appended = append_custom_range_series(
        &mut scene,
        &pane,
        &series,
        &index_map,
        horizontal,
        &price_scale,
        &PriceTransform::normal(),
        Color::rgba(20, 120, 220, 180),
        7,
    )
    .unwrap();

    assert_eq!(appended, 2);
    assert_eq!(scene.len(), 3);
    assert_eq!(
        scene
            .commands()
            .iter()
            .map(|command| command.layer())
            .collect::<Vec<_>>(),
        [1, 7, 7]
    );

    let rectangles: Vec<_> = scene
        .commands()
        .iter()
        .skip(1)
        .map(|command| match command.primitive() {
            Primitive::Rectangle { bounds, .. } => *bounds,
            other => panic!("unexpected custom primitive: {other:?}"),
        })
        .collect();
    assert_eq!(rectangles.len(), 2);

    for bounds in &rectangles {
        assert!(bounds.origin().x() >= plot.x());
        assert!(bounds.origin().y() >= plot.y());
        assert!(bounds.origin().x() + bounds.width() <= plot.x() + plot.width());
        assert!(bounds.origin().y() + bounds.height() <= plot.y() + plot.height());
    }

    // The whitespace at logical index 1 leaves a full bar slot between bars 0 and 2.
    let first_right = rectangles[0].origin().x() + rectangles[0].width();
    let second_left = rectangles[1].origin().x();
    assert!(second_left - first_right > horizontal.bar_spacing() * 0.5);
}

#[test]
fn custom_builder_rejects_inconsistent_index_maps_without_mutating_scene() {
    let (pane, domain, series, _index_map, horizontal, price_scale) = fixture();
    let mut shorter_series = SeriesBuffer::new();
    shorter_series
        .replace_all(series.observations()[..2].to_vec())
        .unwrap();
    let stale_map = SeriesIndexMap::new(&shorter_series, &domain).unwrap();

    let mut scene = RenderScene::new();
    scene
        .push(
            3,
            Primitive::Rectangle {
                bounds: Rect::new(Point::new(1.0, 1.0).unwrap(), 2.0, 2.0).unwrap(),
                fill: Some(Color::rgba(1, 2, 3, 255)),
                stroke: None,
            },
        )
        .unwrap();
    let before = scene.clone();

    let result = append_custom_range_series(
        &mut scene,
        &pane,
        &series,
        &stale_map,
        horizontal,
        &price_scale,
        &PriceTransform::normal(),
        Color::rgba(20, 120, 220, 180),
        7,
    );

    assert_eq!(result, Err(CustomSceneError::IndexMapMismatch));
    assert_eq!(scene, before);
}
