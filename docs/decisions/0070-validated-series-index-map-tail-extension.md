# Decision 0070: Validated tail extension for series index maps

- Status: Accepted
- Date: 2026-12-18

## Context

`SeriesIndexMap` snapshots map series-local observation positions to a shared logical time domain in both directions. Rebuilding a snapshot is linear in the domain and series sizes. Streaming chart updates commonly append a new shared coordinate and/or append an observation at an already-existing sparse coordinate, so rebuilding every map for each tail update is avoidable.

Logical indices are positional. Historical insertion can shift existing coordinates and must continue to use a full rebuild. The append path must reject skipped, duplicate, out-of-range, or non-monotonic updates without partially mutating the map.

## Decision

Expose two validated operations:

- `try_append_shared_coordinate` appends exactly the next shared logical index, initially unmapped for this series.
- `try_append_observation` appends the next series-local observation at an existing unmapped logical coordinate strictly later than the previous observation.

Both return `DataError::InvalidSeriesIndexMapAppend` on invalid input and leave the map unchanged. The operations support sparse series: a shared coordinate may be appended without an observation, and a series may later map an existing coordinate.

Historical insertions, corrections that alter ordering, and truncations continue to rebuild the map.

## Consequences

- Valid tail updates are amortized O(1) per operation.
- Callers can incrementally maintain each series map as the shared domain grows.
- The API makes append preconditions explicit and testable.
- Callers remain responsible for coordinating the shared domain and all series maps as one higher-level transaction.
