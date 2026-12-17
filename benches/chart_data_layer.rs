use candela_chart::{
    chart::{ChartModel, SeriesHandle, SeriesKind, SeriesValueKind},
    data::Observation,
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};
use divan::{AllocProfiler, Bencher, black_box};

const DATA_POINTS: usize = 1_024;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

type Fixture = (ChartModel, Vec<SeriesHandle>);

fn time_point(milliseconds: i64) -> TimePoint {
    TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(milliseconds).unwrap())
}

fn observation(milliseconds: i64, value: f64) -> Observation<FiniteValue> {
    Observation::value(time_point(milliseconds), FiniteValue::new(value).unwrap()).unwrap()
}

/// Builds each fixture before Divan starts timing the measured operation.
fn fixture(series_count: usize) -> Fixture {
    let mut chart = ChartModel::new().unwrap();
    let mut handles = Vec::with_capacity(series_count);

    for series_index in 0..series_count {
        let handle = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let data = (0..DATA_POINTS)
            .map(|index| {
                observation(
                    i64::try_from(index * 2).unwrap(),
                    index as f64 + series_index as f64,
                )
            })
            .collect();
        chart.set_scalar_data(handle, data).unwrap();
        handles.push(handle);
    }

    (chart, handles)
}


/// Builds a fixture where each series owns a disjoint time interval.
fn fixture_with_unique_coordinates(series_count: usize) -> Fixture {
    let mut chart = ChartModel::new().unwrap();
    let mut handles = Vec::with_capacity(series_count);

    for series_index in 0..series_count {
        let handle = chart
            .add_series(SeriesKind::Line, SeriesValueKind::Scalar)
            .unwrap();
        let series_offset = i64::try_from(series_index * DATA_POINTS * 2).unwrap();
        let data = (0..DATA_POINTS)
            .map(|index| {
                observation(
                    series_offset + i64::try_from(index * 2).unwrap(),
                    index as f64 + series_index as f64,
                )
            })
            .collect();
        chart.set_scalar_data(handle, data).unwrap();
        handles.push(handle);
    }

    (chart, handles)
}

#[divan::bench_group(sample_count = 30, sample_size = 50)]
mod chart_data_layer {
    use super::*;

    #[divan::bench(args = [1, 10, 50, 100])]
    fn append_new_tail(bencher: Bencher, series_count: usize) {
        bencher
            .with_inputs(|| fixture(series_count))
            .bench_local_refs(|(chart, handles)| {
                let result = chart.update_scalar(
                    handles[0],
                    observation(i64::try_from(DATA_POINTS * 2).unwrap(), 42.0),
                );
                black_box(result.unwrap());
            });
    }

    #[divan::bench(args = [1, 10, 50, 100])]
    fn replace_latest(bencher: Bencher, series_count: usize) {
        bencher
            .with_inputs(|| fixture(series_count))
            .bench_local_refs(|(chart, handles)| {
                let result = chart.update_scalar(
                    handles[0],
                    observation(i64::try_from((DATA_POINTS - 1) * 2).unwrap(), 42.0),
                );
                black_box(result.unwrap());
            });
    }

    #[divan::bench(args = [1, 10, 50, 100])]
    fn insert_historical(bencher: Bencher, series_count: usize) {
        bencher
            .with_inputs(|| fixture(series_count))
            .bench_local_refs(|(chart, handles)| {
                let result = chart.update_scalar_historical(
                    handles[0],
                    observation(i64::try_from((DATA_POINTS / 2) * 2 + 1).unwrap(), 42.0),
                );
                black_box(result.unwrap());
            });
    }

    #[divan::bench(args = [1, 10, 50, 100])]
    fn pop_tail(bencher: Bencher, series_count: usize) {
        bencher
            .with_inputs(|| fixture(series_count))
            .bench_local_refs(|(chart, handles)| {
                let removed = chart.pop_scalar(handles[0], 1).unwrap();
                black_box(removed.len());
            });
    }
}

#[divan::bench_group(sample_count = 10, sample_size = 10)]
mod chart_data_layer_unique_pop {
    use super::*;

    #[divan::bench(args = [1, 10, 50, 100])]
    fn pop_unique_tail(bencher: Bencher, series_count: usize) {
        bencher
            .with_inputs(|| fixture_with_unique_coordinates(series_count))
            .bench_local_refs(|(chart, handles)| {
                let removed = chart.pop_scalar(handles[0], 1).unwrap();
                black_box(removed.len());
            });
    }
}
