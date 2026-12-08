use candela_chart::{
    data::{LogicalIndex, SharedTimeDomain},
    scale::{HorizontalViewport, LogicalCoordinate, ScreenCoordinate, TimeScale, TimeScaleError},
    time::{CalendarDate, TimePoint, UtcTimestamp},
};

fn date(day: u8) -> TimePoint {
    TimePoint::CalendarDate(CalendarDate::new(2025, 1, day).unwrap())
}

fn domain() -> SharedTimeDomain {
    SharedTimeDomain::from_time_points([date(1), date(3), date(5)]).unwrap()
}

fn viewport(domain: &SharedTimeDomain) -> HorizontalViewport {
    HorizontalViewport::new(60.0, 6.0, 0.0, domain.last_index().unwrap()).unwrap()
}

fn logical(value: f64) -> LogicalCoordinate {
    LogicalCoordinate::new(value).unwrap()
}

fn screen_for(viewport: &HorizontalViewport, value: f64) -> ScreenCoordinate {
    viewport
        .transform()
        .logical_to_screen(logical(value))
        .unwrap()
}

#[test]
fn exact_time_and_index_conversions_round_trip() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    for (index, time) in domain.iter() {
        assert_eq!(scale.index_to_time(index), Some(time));
        assert_eq!(scale.time_to_index(time, false), Some(index));
    }
}

#[test]
fn time_to_index_uses_lower_bound_nearest_semantics() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(scale.time_to_index(date(2), false), None);
    assert_eq!(
        scale.time_to_index(date(2), true),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        scale.time_to_index(
            TimePoint::CalendarDate(CalendarDate::new(2024, 12, 31).unwrap()),
            true
        ),
        Some(LogicalIndex::new(0))
    );
    assert_eq!(
        scale.time_to_index(date(6), true),
        Some(LogicalIndex::new(2))
    );
    assert_eq!(scale.time_to_index(date(6), false), None);
}

#[test]
fn nearest_lookup_does_not_cross_between_date_and_timestamp_domains() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();
    let timestamp = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(1_000).unwrap());

    assert_eq!(scale.time_to_index(timestamp, false), None);
    assert_eq!(scale.time_to_index(timestamp, true), None);
}
#[test]
fn time_to_coordinate_requires_an_exact_time_point() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(scale.time_to_coordinate(date(2)).unwrap(), None);

    let coordinate = scale.time_to_coordinate(date(3)).unwrap().unwrap();
    let expected = viewport
        .transform()
        .logical_to_screen(logical(1.0))
        .unwrap();
    assert_eq!(coordinate, expected);
}

#[test]
fn logical_and_screen_conversion_preserve_fractional_coordinates() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();
    let expected = logical(1.25);

    let screen = scale.logical_to_coordinate(expected).unwrap().unwrap();
    let actual = scale
        .coordinate_to_logical_coordinate(screen)
        .unwrap()
        .unwrap();

    assert!((actual.get() - expected.get()).abs() < 1e-10);
}

#[test]
fn coordinate_to_logical_uses_ceil_to_select_the_bar_slot() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(
        scale
            .coordinate_to_logical(screen_for(&viewport, 1.25))
            .unwrap(),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        scale
            .coordinate_to_logical(screen_for(&viewport, 1.75))
            .unwrap(),
        Some(LogicalIndex::new(2))
    );
}
#[test]
fn coordinate_to_logical_matches_upstream_micro_precision_rounding() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(
        scale
            .coordinate_to_logical(screen_for(&viewport, 1.500_000_4))
            .unwrap(),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(
        scale
            .coordinate_to_logical(screen_for(&viewport, 1.500_000_6))
            .unwrap(),
        Some(LogicalIndex::new(2))
    );
}

#[test]
fn coordinate_to_time_returns_the_time_point_in_the_selected_slot() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(
        scale
            .coordinate_to_time(screen_for(&viewport, 1.25))
            .unwrap(),
        Some(date(3))
    );
    assert_eq!(
        scale
            .coordinate_to_time(screen_for(&viewport, 1.75))
            .unwrap(),
        Some(date(5))
    );
    assert_eq!(
        scale
            .coordinate_to_time(screen_for(&viewport, 3.0))
            .unwrap(),
        None
    );
}
#[test]
fn index_to_coordinate_supports_logical_positions_outside_loaded_data() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    let coordinate = scale
        .index_to_coordinate(LogicalIndex::new(-2))
        .unwrap()
        .unwrap();
    assert_eq!(
        coordinate,
        viewport
            .transform()
            .logical_to_screen(logical(-2.0))
            .unwrap()
    );
}

#[test]
fn coordinate_to_logical_rejects_positions_outside_precise_index_range() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    let extreme = ScreenCoordinate::new(1.0e100).unwrap();
    assert_eq!(
        scale.coordinate_to_logical(extreme),
        Err(TimeScaleError::LogicalIndexOutOfRange)
    );
}
#[test]
fn visible_time_range_uses_strict_range_and_clamps_to_data() {
    let domain = domain();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(scale.visible_time_range().unwrap().unwrap().from(), date(1));
    assert_eq!(scale.visible_time_range().unwrap().unwrap().to(), date(5));
    assert!(scale.visible_logical_range().unwrap().is_some());
}

#[test]
fn empty_domain_returns_none_for_data_dependent_conversions() {
    let domain = SharedTimeDomain::new();
    let viewport = HorizontalViewport::new(60.0, 6.0, 0.0, LogicalIndex::new(0)).unwrap();
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert!(scale.is_empty());
    assert_eq!(scale.len(), 0);
    assert_eq!(scale.index_to_time(LogicalIndex::new(0)), None);
    assert_eq!(
        scale
            .index_to_coordinate(LogicalIndex::new(i64::MAX))
            .unwrap(),
        None
    );
    assert_eq!(scale.time_to_index(date(1), true), None);
    assert_eq!(
        scale.index_to_coordinate(LogicalIndex::new(0)).unwrap(),
        None
    );
    assert_eq!(scale.logical_to_coordinate(logical(0.0)).unwrap(), None);
    assert_eq!(
        scale
            .coordinate_to_logical_coordinate(ScreenCoordinate::new(10.0).unwrap())
            .unwrap(),
        None
    );
    assert_eq!(
        scale
            .coordinate_to_logical(ScreenCoordinate::new(10.0).unwrap())
            .unwrap(),
        None
    );
    assert_eq!(
        scale
            .coordinate_to_time(ScreenCoordinate::new(10.0).unwrap())
            .unwrap(),
        None
    );
    assert_eq!(scale.visible_logical_range().unwrap(), None);
    assert_eq!(scale.visible_time_range().unwrap(), None);
}

#[test]
fn rejects_a_viewport_whose_base_index_does_not_match_the_domain() {
    let domain = domain();
    let viewport = HorizontalViewport::new(60.0, 6.0, 0.0, LogicalIndex::new(1)).unwrap();

    assert_eq!(
        TimeScale::new(&domain, &viewport).err(),
        Some(TimeScaleError::DomainViewportMismatch {
            domain_last_index: 2,
            viewport_base_index: 1,
        })
    );
}

#[test]
fn historical_domain_insertions_are_reflected_by_new_scale_views() {
    let mut domain = domain();
    domain
        .insert(TimePoint::CalendarDate(
            CalendarDate::new(2024, 12, 31).unwrap(),
        ))
        .unwrap();
    let viewport = HorizontalViewport::new(60.0, 6.0, 0.0, LogicalIndex::new(3)).unwrap();
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(
        scale.time_to_index(date(3), false),
        Some(LogicalIndex::new(2))
    );
    assert_eq!(scale.index_to_time(LogicalIndex::new(3)), Some(date(5)));
}

#[test]
fn timestamp_domains_use_the_same_mapping_contract() {
    let first = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(1_000).unwrap());
    let second = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(2_000).unwrap());
    let domain = SharedTimeDomain::from_time_points([first, second]).unwrap();
    let viewport = viewport(&domain);
    let scale = TimeScale::new(&domain, &viewport).unwrap();

    assert_eq!(
        scale.time_to_index(second, false),
        Some(LogicalIndex::new(1))
    );
    assert_eq!(scale.index_to_time(LogicalIndex::new(0)), Some(first));
}
