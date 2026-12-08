# Per-series logical index mapping

- Status: Implemented baseline
- Related contracts: [Shared time domain](shared-time-domain.md), [Series data](series-data-contract.md)
- Related decision: [ADR-0007](../decisions/0007-per-series-index-mapping.md)

## Purpose

Each series stores only its own observations, while all series in a chart share one sorted time domain. A series can therefore have no observation at many shared coordinates. `SeriesIndexMap` provides constant-time exact lookups in both directions and logarithmic lower-bound/interval lookup without synthesizing values or whitespace observations.

## Mapping semantics

- `observation_to_logical[series_index]` returns the shared `LogicalIndex` for that observation.
- `logical_to_observation[logical_index]` returns the series-local observation index, or `None` when the series has no observation at that shared coordinate.
- Every actual observation is mapped, including whitespace observations.
- A shared coordinate absent from a series remains `None`; it is not a synthetic observation.
- The series and shared domain must use the same `TimeDomain`.
- Every series observation must exist in the shared domain. A missing coordinate is a construction error rather than an implicit fallback.
- Empty series are valid and map to `None` at every coordinate in a non-empty shared domain.

## Snapshot lifecycle

`SeriesIndexMap` is an immutable snapshot. Rebuild it whenever either the series observations or the shared domain changes. This is especially important after historical insertion: dense logical indices after the insertion point shift, while series-local observation indices may not.

Callers must coordinate replacement of the series/domain and corresponding maps at the chart-model level. This type does not provide synchronization or mutation orchestration.

## Complexity and storage

For `n` series observations and `m` shared coordinates:

- Construction: O(n + m), using a linear merge walk over the two already-sorted inputs.
- Observation index to logical index: O(1).
- Exact logical index to observation index: O(1).
- First observation at or after a logical index: O(log n).
- Inclusive logical interval to half-open observation range: O(log n).
- Storage: O(n + m), using two contiguous vectors.

The reverse vector uses `Option<usize>` so missing observations are explicit. The ordered forward mapping also supports lower-bound and upper-bound searches for visible-range resolution without allocating an intermediate index list. Whitespace observations remain mapped as coordinates, even though visible price aggregation skips their values. This baseline favors predictable lookup and simple ownership. Alternative compressed or sparse structures require representative benchmarks before adoption.

## API example

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer, SeriesIndexMap, SharedTimeDomain},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

let first = TimePoint::UtcTimestamp(
    UtcTimestamp::from_unix_milliseconds(1_735_689_600_000)?,
);
let third = TimePoint::UtcTimestamp(
    UtcTimestamp::from_unix_milliseconds(1_735_696_800_000)?,
);
let middle = TimePoint::UtcTimestamp(
    UtcTimestamp::from_unix_milliseconds(1_735_693_200_000)?,
);

let mut series = SeriesBuffer::new();
series.update(Observation::value(first, FiniteValue::new(10.0)?)?)?;
series.update(Observation::value(third, FiniteValue::new(30.0)?)?)?;
let domain = SharedTimeDomain::from_time_points([first, middle, third])?;
let map = SeriesIndexMap::new(&series, &domain)?;

assert_eq!(map.logical_index_for_observation(1).unwrap().get(), 2);
assert_eq!(map.observation_index_at(candela_chart::data::LogicalIndex::new(1)), None);
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

## Boundaries

This mapping does not define nearest-point crosshair selection, interpolation, viewport ranges, or behavior when a series has no point at the cursor time. Those policies belong to the interaction and time-scale contracts built on top of these exact mappings.
