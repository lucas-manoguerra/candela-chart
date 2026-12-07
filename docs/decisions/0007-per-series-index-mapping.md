# ADR-0007: Per-series logical index mapping

- Status: Accepted
- Date: 2026-12-07

## Context

The chart uses one shared sorted time domain, but each series stores only its own observations. A candle series and a volume series can therefore have different observation counts and different timestamps. Rendering and interaction need to resolve between a series-local observation position and the common logical coordinate space without manufacturing values for missing times.

## Decision

- Introduce an immutable `SeriesIndexMap` built from a validated `SeriesBuffer` and `SharedTimeDomain`.
- Store both directions: series observation index to shared `LogicalIndex`, and shared logical index to optional series observation index.
- Represent absent observations explicitly as `None` in the reverse mapping.
- Include whitespace observations as real coordinates, since they occupy time even when they have no plotted value.
- Reject mixed time domains and any series observation absent from the shared domain.
- Treat the map as a snapshot. Rebuild it after either source changes, especially after historical insertion shifts dense logical indices.
- Start with two contiguous vectors. Construction is O(n + m), both lookups are O(1), and storage is O(n + m), for n observations and m shared coordinates.
- Do not implement nearest-point selection, interpolation, crosshair policy, or concurrent update orchestration in this data-layer type.

## Alternatives considered

- **Compute the shared index on every lookup:** rejected because it repeats binary search in frequently used render/interaction paths.
- **Synthesize whitespace observations for every absent shared coordinate:** rejected because it mutates series semantics and conflates absence with an explicit whitespace point.
- **Store only one mapping direction:** rejected because both series-to-chart and chart-to-series lookups are core operations; deriving the reverse direction would require scanning.
- **Use a hash map or tree:** rejected because the shared domain is sorted and dense logical indices are naturally represented by vectors.

## Consequences

- Series-local and shared logical coordinates can be translated in O(1) after map construction.
- Missing observations remain explicit and distinguishable from whitespace observations.
- The chart model must rebuild maps when data or the shared domain changes; coordinated snapshot publication remains a higher-level responsibility.
- The memory cost is linear in both the series size and shared domain size. Benchmark representative workloads before considering compressed alternatives.

## References

- [Shared time domain contract](../specifications/shared-time-domain.md)
- [Per-series logical index mapping contract](../specifications/series-index-map.md)
