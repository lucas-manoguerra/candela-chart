use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
    render::{
        Color, HistogramSceneBuilder, HistogramStyle, LineSceneBuilder, LineStyle, Primitive,
        RenderScene, Stroke,
    },
    scale::{
        HorizontalScaleTransform, PriceScale, PriceScaleMode, PriceScaleOptions, PriceScaleRange,
        PriceTransform,
    },
    time::{CalendarDate, TimePoint},
    values::FiniteValue,
};

fn fixture() -> (
    candela_chart::layout::PaneLayout,
    SeriesBuffer<FiniteValue>,
    SeriesIndexMap,
    SeriesBuffer<FiniteValue>,
    SeriesIndexMap,
    HorizontalScaleTransform,
    PriceScale,
) {
    let pane = ChartLayout::compute(
        480.0,
        280.0,
        &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
        LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
    )
    .unwrap()
    .panes()[0];

    let first = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 2).unwrap());
    let second = TimePoint::CalendarDate(CalendarDate::new(2025, 1, 3).unwrap());
    let domain = SharedTimeDomain::from_time_points([first, second]).unwrap();

    let mut line = SeriesBuffer::new();
    line.replace_all(vec![
        Observation::value(first, FiniteValue::new(20.0).unwrap()).unwrap(),
        Observation::value(second, FiniteValue::new(80.0).unwrap()).unwrap(),
    ])
    .unwrap();
    let line_map = SeriesIndexMap::new(&line, &domain).unwrap();

    let mut histogram = SeriesBuffer::new();
    histogram
        .replace_all(vec![
            Observation::value(first, FiniteValue::new(30.0).unwrap()).unwrap(),
            Observation::value(second, FiniteValue::new(60.0).unwrap()).unwrap(),
        ])
        .unwrap();
    let histogram_map = SeriesIndexMap::new(&histogram, &domain).unwrap();

    let horizontal = HorizontalScaleTransform::new(
        pane.plot().width(),
        24.0,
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
        line,
        line_map,
        histogram,
        histogram_map,
        horizontal,
        price_scale,
    )
}

#[test]
fn distinct_series_builders_append_to_one_scene_and_keep_their_layers() {
    let (pane, line, line_map, histogram, histogram_map, horizontal, price_scale) = fixture();
    let transform = PriceTransform::normal();
    let mut scene = RenderScene::new();

    let line_count = LineSceneBuilder::append(
        &mut scene,
        &pane,
        &line,
        &line_map,
        horizontal,
        &price_scale,
        &transform,
        LineStyle::new(
            Stroke::new(Color::rgba(30, 120, 220, 255), 2.0).unwrap(),
        ),
        20,
    )
    .unwrap();

    assert_eq!(line_count, 1);
    assert_eq!(scene.len(), 1);
    assert_eq!(scene.commands()[0].layer(), 20);

    let histogram_count = HistogramSceneBuilder::append(
        &mut scene,
        &pane,
        &histogram,
        &histogram_map,
        horizontal,
        &price_scale,
        &transform,
        0.0,
        HistogramStyle::new(
            Color::rgba(30, 180, 120, 255),
            Color::rgba(220, 70, 80, 255),
            None,
            0.7,
        )
        .unwrap(),
        10,
    )
    .unwrap();

    assert_eq!(histogram_count, 2);
    assert_eq!(scene.len(), 3);
    assert_eq!(
        scene
            .commands()
            .iter()
            .map(|command| command.layer())
            .collect::<Vec<_>>(),
        [20, 10, 10]
    );
    assert!(matches!(
        scene.commands()[0].primitive(),
        Primitive::Line { .. }
    ));
    assert!(scene.commands()[1..]
        .iter()
        .all(|command| matches!(command.primitive(), Primitive::Rectangle { .. })));
}

#[test]
fn sorting_composed_series_is_stable_within_each_layer() {
    let (pane, line, line_map, histogram, histogram_map, horizontal, price_scale) = fixture();
    let transform = PriceTransform::normal();
    let mut scene = RenderScene::new();

    LineSceneBuilder::append(
        &mut scene,
        &pane,
        &line,
        &line_map,
        horizontal,
        &price_scale,
        &transform,
        LineStyle::new(
            Stroke::new(Color::rgba(30, 120, 220, 255), 2.0).unwrap(),
        ),
        20,
    )
    .unwrap();

    HistogramSceneBuilder::append(
        &mut scene,
        &pane,
        &histogram,
        &histogram_map,
        horizontal,
        &price_scale,
        &transform,
        0.0,
        HistogramStyle::new(
            Color::rgba(30, 180, 120, 255),
            Color::rgba(220, 70, 80, 255),
            None,
            0.7,
        )
        .unwrap(),
        10,
    )
    .unwrap();

    scene.sort_by_layer();

    assert_eq!(
        scene
            .commands()
            .iter()
            .map(|command| command.layer())
            .collect::<Vec<_>>(),
        [10, 10, 20]
    );

    let first_histogram_x = match scene.commands()[0].primitive() {
        Primitive::Rectangle { bounds, .. } => bounds.origin().x(),
        other => panic!("expected histogram rectangle, got {other:?}"),
    };
    let second_histogram_x = match scene.commands()[1].primitive() {
        Primitive::Rectangle { bounds, .. } => bounds.origin().x(),
        other => panic!("expected histogram rectangle, got {other:?}"),
    };

    assert!(first_histogram_x < second_histogram_x);
    assert!(matches!(
        scene.commands()[2].primitive(),
        Primitive::Line { .. }
    ));
}
