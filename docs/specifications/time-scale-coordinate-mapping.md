# Time-scale coordinate mapping

## Scope

TimeScale composes SharedTimeDomain and HorizontalViewport into a renderer-neutral, read-only mapping API. It does not own data, mutate viewport state, format labels, generate tick marks, publish events, or depend on GPUI.

The view borrows both inputs. A non-empty shared domain must end at the viewport base index; mismatched state is rejected at construction. Rebuild the view after changing either input.

## Coordinate mappings

- index_to_time returns the exact time point stored at an integer logical index.
- time_to_index(time, false) returns an index only for an exact time point.
- time_to_index(time, true) uses lower-bound semantics: an in-between time maps to the next newer point, a time before the first point maps to index zero, and a time after the latest point maps to the latest index.
- index_to_coordinate maps integer logical positions to bar-center coordinates. Positions outside loaded data remain transformable while the domain is non-empty.
- logical_to_coordinate and coordinate_to_logical_coordinate preserve fractional logical positions and are mathematical inverses within floating-point precision.
- coordinate_to_logical subtracts half a bar from the center-based continuous position, rounds that slot coordinate to six decimal places, and applies ceil, selecting the bar slot that occupies the coordinate.
- time_to_coordinate requires an exact time match.
- coordinate_to_time uses the bar-slot index selected by coordinate_to_logical and returns None outside the loaded domain.

The six-decimal rounding and ceil behavior follow the pinned v5.3.0 coordinateToIndex implementation. Rust reproduces JavaScript Math.round tie behavior with floor(value + 0.5).

## Visible ranges

visible_logical_range returns the viewport's continuous fractional interval.

visible_time_range applies the upstream strict-range convention: floor the logical left endpoint, ceil the right endpoint, then clamp both endpoints to the loaded shared domain. The result is an inclusive pair of actual TimePoint values. Empty domains or viewports with no overlap return None.

## Empty and incompatible state

- Empty domains are valid. Data-dependent conversions and visible ranges return None.
- CalendarDate and UtcTimestamp remain distinct domains. Nearest lookup never crosses between them.
- A non-empty domain whose last logical index differs from the viewport base index is rejected.
- Conversion does not clamp coordinates to plot bounds. A coordinate can map to a logical position outside loaded data; time lookup then returns None if no point exists there.
- Logical-index conversion rejects values outside the representable i64 range.

## Complexity

- Exact and lower-bound time lookup: O(log n).
- Index-to-time lookup: O(1).
- Coordinate transforms: O(1).
- Visible time-range mapping: O(1).

No new dependencies are required.

## Deferred behavior

Time formatting, tick-mark generation, calendar/session-aware label layout, configurable whitespace-index snapping, visible-range subscriptions, gesture state, kinetic scrolling, and animation compensation remain separate components.

## References

- Lightweight Charts v5.3.0, pinned commit 0bad38a070220e6315aa779bb80483fe97cf6d1b:
  - src/model/time-scale.ts: indexToTime, timeToIndex, indexToCoordinate, coordinateToIndex, visibleStrictRange, visibleTimeRange, timeRangeForLogicalRange, and _coordinateToFloatIndex.
  - src/model/time-scale-visible-range.ts: strictRange floor/ceil behavior.
  - src/api/time-scale-api.ts: logicalToCoordinate, coordinateToLogical, timeToCoordinate, and coordinateToTime.