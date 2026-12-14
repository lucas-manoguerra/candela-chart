use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
    render::{BaselineSceneBuilder, BaselineStyle, Color, Primitive, RenderScene, Stroke},
    scale::{
        HorizontalScaleTransform, LogarithmicFormula, PriceRangeBounds, PriceScale, PriceScaleMode,
        PriceScaleOptions, PriceScaleRange, PriceTransform,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn fixture(
    values: &[Option<f64>],
    range: (f64, f64),
    options: PriceScaleOptions,
) -> (
    candela_chart::layout::PaneLayout,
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

    let dates: Vec<_> = (1..=values.len())
        .map(|day| CalendarDate::new(2025, 1, day as u8).unwrap())
        .collect();
    let observations = values
        .iter()
        .zip(&dates)
        .map(|(value, date)| match value {
            Some(value) => Observation::value(
                TimePoint::CalendarDate(*date),
                FiniteValue::new(*value).unwrap(),
            )
            .unwrap(),
            None => Observation::whitespace(TimePoint::CalendarDate(*date)),
        })
        .collect();
    let mut series = SeriesBuffer::new();
    series.replace_all(observations).unwrap();

    let domain =
        SharedTimeDomain::from_time_points(dates.iter().copied().map(TimePoint::CalendarDate))
            .unwrap();
    let map = SeriesIndexMap::new(&series, &domain).unwrap();
    let horizontal =
        HorizontalScaleTransform::new(pane.plot().width(), 20.0, 0.0, domain.last_index().unwrap())
            .unwrap();
    let scale = PriceScale::new(
        pane.plot().height(),
        PriceScaleRange::new(range.0, range.1).unwrap(),
        options,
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

fn append(
    scene: &mut RenderScene,
    pane: &candela_chart::layout::PaneLayout,
    series: &SeriesBuffer<FiniteValue>,
    map: &SeriesIndexMap,
    horizontal: HorizontalScaleTransform,
    scale: &PriceScale,
    transform_and_baseline: (&PriceTransform, f64),
) -> Result<usize, candela_chart::render::BaselineSceneError> {
    let (transform, baseline) = transform_and_baseline;
    BaselineSceneBuilder::append(
        scene,
        pane,
        series,
        map,
        horizontal,
        scale,
        transform,
        baseline,
        style(),
        3,
    )
}

fn assert_geometry_is_finite_and_clipped(
    scene: &RenderScene,
    pane: &candela_chart::layout::PaneLayout,
) {
    let plot = pane.plot();
    let left = plot.x();
    let right = left + plot.width();
    let top = plot.y();
    let bottom = top + plot.height();

    for command in scene.commands() {
        match command.primitive() {
            Primitive::Polygon { points, .. } => {
                for point in points {
                    assert!(point.x().is_finite() && point.y().is_finite());
                    assert!((left - 1.0e-6..=right + 1.0e-6).contains(&point.x()));
                    assert!((top - 1.0e-6..=bottom + 1.0e-6).contains(&point.y()));
                }
            }
            Primitive::Line { from, to, .. } => {
                for point in [from, to] {
                    assert!(point.x().is_finite() && point.y().is_finite());
                    assert!((left - 1.0e-6..=right + 1.0e-6).contains(&point.x()));
                    assert!((top - 1.0e-6..=bottom + 1.0e-6).contains(&point.y()));
                }
            }
            other => panic!("unexpected primitive: {other:?}"),
        }
    }
}

#[test]
fn baseline_coincident_observations_emit_line_without_degenerate_fill() {
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(50.0), Some(50.0), Some(50.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&PriceTransform::normal(), 50.0)
        )
        .unwrap(),
        2
    );
    assert_eq!(scene.commands().len(), 2);
    assert!(
        scene
            .commands()
            .iter()
            .all(|command| { matches!(command.primitive(), Primitive::Line { .. }) })
    );
}

#[test]
fn multiple_crossings_keep_fills_behind_lines_and_clip_every_vertex() {
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&PriceTransform::normal(), 50.0)
        )
        .unwrap(),
        6
    );
    assert!(
        scene.commands()[..4]
            .iter()
            .all(|command| matches!(command.primitive(), Primitive::Polygon { .. }))
    );
    assert!(
        scene.commands()[4..]
            .iter()
            .all(|command| matches!(command.primitive(), Primitive::Line { .. }))
    );
    assert_geometry_is_finite_and_clipped(&scene, &pane);
}

#[test]
fn inverted_percentage_scale_preserves_crossing_geometry() {
    let transform = PriceTransform::percentage(50.0).unwrap();
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (-30.0, 30.0),
        PriceScaleOptions::new(PriceScaleMode::Percentage).with_inverted(true),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&transform, 50.0)
        )
        .unwrap(),
        6
    );
    assert_geometry_is_finite_and_clipped(&scene, &pane);
}

#[test]
fn baseline_outside_visible_range_is_clipped_to_plot_bounds() {
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    let mut scene = RenderScene::new();

    append(
        &mut scene,
        &pane,
        &series,
        &map,
        horizontal,
        &scale,
        (&PriceTransform::normal(), 200.0),
    )
    .unwrap();
    assert_geometry_is_finite_and_clipped(&scene, &pane);
}

#[test]
fn mismatched_index_map_does_not_partially_mutate_destination_scene() {
    let (pane, series, _, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    let (short_pane, short_series, short_map, _, _) = fixture(
        &[Some(40.0), Some(60.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    assert_eq!(pane.plot().width(), short_pane.plot().width());
    let mut scene = RenderScene::new();
    scene
        .push(
            9,
            Primitive::Line {
                from: candela_chart::render::Point::new(1.0, 1.0).unwrap(),
                to: candela_chart::render::Point::new(2.0, 2.0).unwrap(),
                stroke: Stroke::new(Color::rgba(30, 120, 220, 255), 2.0).unwrap(),
            },
        )
        .unwrap();
    let before = scene.clone();

    let error = append(
        &mut scene,
        &pane,
        &series,
        &short_map,
        horizontal,
        &scale,
        (&PriceTransform::normal(), 50.0),
    )
    .unwrap_err();

    assert_eq!(
        error,
        candela_chart::render::BaselineSceneError::IndexMapMismatch
    );
    assert_eq!(scene, before);
    assert_eq!(short_series.len(), 2);
}

#[test]
fn whitespace_breaks_fill_and_line_continuity() {
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), None, Some(60.0)],
        (0.0, 100.0),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&PriceTransform::normal(), 50.0)
        )
        .unwrap(),
        0
    );
    assert!(scene.is_empty());
}

#[test]
fn indexed_to_100_transform_preserves_crossing_geometry() {
    let transform = PriceTransform::indexed_to_100(50.0).unwrap();
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (60.0, 140.0),
        PriceScaleOptions::new(PriceScaleMode::IndexedTo100),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&transform, 50.0)
        )
        .unwrap(),
        6
    );
    assert_geometry_is_finite_and_clipped(&scene, &pane);
}

#[test]
fn logarithmic_transform_preserves_crossing_geometry() {
    let formula = LogarithmicFormula::for_range(PriceRangeBounds::new(10.0, 100.0).unwrap());
    let transform = PriceTransform::logarithmic(formula);
    let min = transform.to_logical(10.0).unwrap();
    let max = transform.to_logical(100.0).unwrap();
    let (pane, series, map, horizontal, scale) = fixture(
        &[Some(40.0), Some(60.0), Some(40.0)],
        (min, max),
        PriceScaleOptions::new(PriceScaleMode::Logarithmic).with_logarithmic_formula(formula),
    );
    let mut scene = RenderScene::new();

    assert_eq!(
        append(
            &mut scene,
            &pane,
            &series,
            &map,
            horizontal,
            &scale,
            (&transform, 50.0)
        )
        .unwrap(),
        6
    );
    assert_geometry_is_finite_and_clipped(&scene, &pane);
}
