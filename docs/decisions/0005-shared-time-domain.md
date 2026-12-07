# ADR-0005: Shared time domain representation

- Status: Accepted
- Date: 2026-12-07

## Context

A financial chart commonly displays several series with different observation times. Rendering them against separate horizontal coordinate spaces would make crosshair, pane synchronization, and time-scale behavior inconsistent. The chart therefore needs one sorted union of all coordinates currently present across its series.

The implementation must preserve explicit timestamp/date domains, deduplicate coordinates, support efficient lookup, and make the consequences of historical insertion clear.

## Decisions

1. Represent the shared domain as a sorted, unique Vec<TimePoint>.
2. Require every coordinate in a shared domain to use the same TimeDomain. Mixing date-only values with UTC instants is an error.
3. Assign dense, zero-based discrete LogicalIndex values based on the current sorted union. A future visible logical range is a separate floating-point interval that can represent partially visible bars.
4. Treat logical indices as positional coordinates, not stable IDs. Historical insertion shifts later indices.
5. Anchor persisted viewport state and cross-chart synchronization to TimePoint values, then resolve logical indices after data changes.
6. Include whitespace coordinates in the union; never synthesize observations for a series that lacks a value at a coordinate.
7. Provide batch construction and transactional extension for initial loads/rebuilds, plus a single-coordinate insertion path for incremental updates.
8. Start with Vec and binary search. Historical insertion is O(n); do not add tree/hash indexes or complex incremental multi-series structures without benchmark evidence.
9. Keep per-series lookup caches, crosshair resolution, viewport anchoring, and concurrent feed coordination outside this initial implementation.

## Alternatives considered

- **One independent time scale per series:** rejected because it cannot provide a consistent horizontal coordinate system across panes.
- **Use a global timestamp as a stable integer index:** rejected because calendar-date domains are distinct and a numeric time axis does not preserve irregular exchange sessions.
- **Use BTreeMap as the primary storage:** rejected until workloads demonstrate that historical insertion dominates and a tree improves end-to-end performance.
- **Treat logical indices as stable IDs:** rejected because historical insertions necessarily change the dense sorted positions.

## Consequences

- Every series in a chart can resolve its time coordinates through a shared horizontal domain.
- Logical indices must be recomputed after historical insertions; consumers must not persist them as stable identifiers.
- The initial API provides sorted union, deduplication, exact lookup, insertion, and batch rebuild semantics.
- Crosshair and viewport behavior still require additional specifications and tests.

## References

- [Series data contract](../specifications/series-data-contract.md)
- [Lightweight Charts v5.3.0 research baseline](../research/lightweight-charts-v5.3-baseline.md)
