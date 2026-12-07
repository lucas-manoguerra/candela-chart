# Shared time domain contract

- Status: Implemented baseline; per-series lookup maps are implemented separately in [series-index-map.md](series-index-map.md).
- Related ADRs: [ADR-0003](../decisions/0003-time-and-series-data-contracts.md), [ADR-0004](../decisions/0004-specialized-dependencies.md), [ADR-0005](../decisions/0005-shared-time-domain.md)

## Purpose

A chart can contain multiple independent series (for example, candles, volume, and indicators) whose observations do not necessarily occur at the same time coordinates. The shared time domain is the sorted, unique union of all coordinates present in those series.

The domain provides one common horizontal logical index space. It does not synthesize observations or values for a series that has no point at a particular coordinate.

## Coordinate rules

- All coordinates in one shared domain must belong to the same TimeDomain.
- Date-only coordinates and absolute UTC timestamps cannot be mixed.
- Duplicate coordinates across series collapse into one shared coordinate.
- Whitespace observations contribute their time coordinate exactly like valued observations.
- Timestamp identity and ordering preserve nanosecond precision.
- An empty shared domain has no selected time domain.

**Compatibility question:** Lightweight Charts exposes timestamp and business-day time forms, with a consistent form required within each series. This implementation conservatively rejects mixed forms across a chart until the v5.3.0 behavior for heterogeneous series is verified. Do not coerce a date-only session to midnight UTC or a local timezone without an explicit compatibility decision.

## Logical indices

- LogicalIndex is a signed, zero-based discrete positional coordinate.
- The first coordinate has index 0; subsequent coordinates are contiguous.
- A future visible logical range is a separate floating-point interval so it can represent partially visible bars; it must not be conflated with this discrete point index.
- The signed type can represent negative or out-of-range positions for range calculations, but time_at returns None when no coordinate exists at that position.
- Logical indices are not stable identifiers. Inserting a historical coordinate shifts all later indices.
- Viewport persistence and synchronization must anchor to a TimePoint (or another stable domain key), then resolve the current logical index after data changes.

## Operations and complexity

| Operation | Contract | Complexity |
| --- | --- | --- |
| from_time_points | Validates one time domain, sorts all coordinates, and removes duplicates. | O(n log n) |
| replace_all | Builds and validates a replacement before mutating existing state. | O(n log n) |
| extend | Transactionally rebuilds from existing and new coordinates. Intended for batches. | O((n + m) log(n + m)) |
| insert, new latest | Appends a new coordinate. | Amortized O(1) after O(log n) search |
| insert, historical | Inserts at the sorted position. | O(log n) search + O(n) shift |
| insert, duplicate | Leaves the domain unchanged. | O(log n) |
| index_of | Resolves an exact coordinate to its current logical index. | O(log n) |
| time_at | Resolves a non-negative logical index to a coordinate. | O(1) |
| clear | Removes coordinates and resets the selected domain. | O(1) logical clear |

The initial representation is a contiguous Vec. No tree, hash index, or specialized collection is justified before representative multi-series workloads are benchmarked.

## API example

~~~rust
use candela_chart::{
    data::{LogicalIndex, SharedTimeDomain},
    time::{TimePoint, UtcTimestamp},
};

let first = TimePoint::UtcTimestamp(
    UtcTimestamp::from_unix_milliseconds(1_735_689_600_000)?,
);
let second = TimePoint::UtcTimestamp(
    UtcTimestamp::from_unix_milliseconds(1_735_693_200_000)?,
);

let domain = SharedTimeDomain::from_time_points([second, first, first])?;
assert_eq!(domain.len(), 2);
assert_eq!(domain.index_of(first), Some(LogicalIndex::new(0)));
assert_eq!(domain.time_at(LogicalIndex::new(1)), Some(second));
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

## Current boundaries

The shared domain does not itself own per-series maps, define crosshair lookup behavior, preserve viewport anchors, or synchronize updates from multiple concurrent feeds. Per-series maps are immutable snapshots built separately; interaction and synchronization remain separate contracts.
