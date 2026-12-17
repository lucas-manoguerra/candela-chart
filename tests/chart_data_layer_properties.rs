use std::collections::BTreeMap;

use candela_chart::{
    chart::{ChartModel, SeriesKind, SeriesValueKind},
    data::{LogicalIndex, Observation},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};
use proptest::prelude::*;

fn timestamp(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn scalar(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(timestamp(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

fn assert_matches_reference(
    chart: &ChartModel,
    handles: &[candela_chart::chart::SeriesHandle; 2],
    reference: &[BTreeMap<i64, f64>; 2],
) -> Result<(), proptest::test_runner::TestCaseError> {
    let expected_domain = reference
        .iter()
        .flat_map(|series| series.keys().copied())
        .collect::<std::collections::BTreeSet<_>>();
    let actual_domain = chart
        .data()
        .shared_time_domain()
        .iter()
        .map(|(_, time)| match time {
            TimePoint::UtcTimestamp(value) => value.as_unix_milliseconds(),
            TimePoint::CalendarDate(_) => unreachable!("generated test data uses UTC timestamps"),
        })
        .collect::<Vec<_>>();

    prop_assert_eq!(
        actual_domain,
        expected_domain.iter().copied().collect::<Vec<_>>()
    );

    for (series_index, handle) in handles.iter().enumerate() {
        let expected = &reference[series_index];
        let actual = chart.data().scalar_data(handle.series_id()).unwrap();
        prop_assert_eq!(actual.len(), expected.len());

        let index = chart.data().index_map(handle.series_id()).unwrap();
        prop_assert_eq!(index.observation_count(), expected.len());
        prop_assert_eq!(index.shared_domain_len(), expected_domain.len());

        for (observation_index, (time, value)) in expected.iter().enumerate() {
            let observation = &actual[observation_index];
            prop_assert_eq!(observation.time(), timestamp(*time));
            let expected_value = FiniteValue::new(*value).unwrap();
            prop_assert_eq!(observation.value_ref(), Some(&expected_value));

            let logical_index = chart
                .data()
                .shared_time_domain()
                .index_of(timestamp(*time))
                .unwrap();
            prop_assert_eq!(
                index.logical_index_for_observation(observation_index),
                Some(logical_index)
            );
            prop_assert_eq!(
                index.observation_index_at(logical_index),
                Some(observation_index)
            );
        }

        for (logical_index, time) in chart.data().shared_time_domain().iter() {
            let expected_observation = expected
                .keys()
                .position(|candidate| timestamp(*candidate) == time);
            prop_assert_eq!(
                index.observation_index_at(logical_index),
                expected_observation
            );
        }

        prop_assert_eq!(index.observation_index_at(LogicalIndex::new(-1)), None);
        prop_assert_eq!(
            index.observation_index_at(LogicalIndex::new(expected_domain.len() as i64)),
            None
        );
    }

    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_multi_series_updates_and_pops_preserve_domain_and_index_invariants(
        operations in prop::collection::vec(
            (0usize..2, 0u8..3, -40i64..40, 0u16..8, 0u16..10),
            0..160
        )
    ) {
        let mut chart = ChartModel::new().unwrap();
        let handles = [
            chart.add_series(SeriesKind::Line, SeriesValueKind::Scalar).unwrap(),
            chart.add_series(SeriesKind::Area, SeriesValueKind::Scalar).unwrap(),
        ];
        let mut reference = [BTreeMap::<i64, f64>::new(), BTreeMap::<i64, f64>::new()];

        for (series_index, operation, time, raw_value, raw_pop) in operations {
            let handle = handles[series_index];
            let expected = &mut reference[series_index];

            match operation {
                0 | 1 => {
                    let value = f64::from(raw_value);
                    let observation = scalar(time, value);
                    let latest = expected.last_key_value().map(|(time, _)| *time);

                    if operation == 1 && latest.is_some_and(|latest| time >= latest) {
                        chart.update_scalar(handle, observation).unwrap();
                    } else {
                        chart.update_scalar_historical(handle, observation).unwrap();
                    }

                    expected.insert(time, value);
                }
                _ => {
                    let count = usize::from(raw_pop).min(expected.len());
                    let removed = chart.pop_scalar(handle, count).unwrap();
                    let expected_removed = expected
                        .iter()
                        .skip(expected.len() - count)
                        .map(|(time, _)| *time)
                        .collect::<Vec<_>>();

                    prop_assert_eq!(
                        removed.iter().map(|item| match item.time() {
                            TimePoint::UtcTimestamp(value) => value.as_unix_milliseconds(),
                            TimePoint::CalendarDate(_) => unreachable!(),
                        }).collect::<Vec<_>>(),
                        expected_removed
                    );

                    for _ in 0..count {
                        expected.pop_last();
                    }
                }
            }

            assert_matches_reference(&chart, &handles, &reference)?;
        }
    }
}
