# ADR-0003: Time and series data contracts

- Status: Superseded by [ADR-0004](0004-specialized-dependencies.md)
- Date: 2026-12-07

## Context

Chart rendering, indicators, replay, and synchronized panes depend on consistent time coordinates and deterministic series updates. The reference API distinguishes full dataset replacement from incremental updates, permits replacement of the latest point, and models whitespace points as time coordinates without values.

A charting library must not silently mix date-only market sessions with UTC instants or accept non-finite values that can poison coordinate transforms.

## Decisions

1. Represent intraday and event timestamps as signed Unix milliseconds in UTC.
2. Represent date-only observations with a validated Gregorian calendar date. Do not coerce a date into midnight in an implicit timezone.
3. Require every individual series buffer to use one time domain. Different domains have no cross-domain ordering.
4. Use validated finite f64 chart values. This is a visualization representation only, not a financial ledger or exact P&L arithmetic type.
5. Validate OHLC invariants at construction: all values finite, high not below open/close/low, and low not above open/close.
6. Represent whitespace explicitly as an observation with no value, not as NaN, null-like numeric sentinels, or a fabricated zero.
7. Keep full replacement transactional and require strictly increasing time coordinates.
8. Make the hot-path update append a newer point or replace the latest point. Reject older updates unless the caller explicitly requests historical insertion/replacement.
9. Start with contiguous vector storage. Historical insertion is O(n); no tree, ring buffer, or data conflation optimization is justified without representative benchmarks.
10. Avoid a date/time dependency until timezone conversion, parsing, calendar arithmetic, or serialization requirements justify one.

## Alternatives considered

- **UTC milliseconds for every observation:** rejected because date-only market sessions would be assigned an implicit timezone.
- **Mix timestamp and date values in one ordered series:** rejected because no natural cross-domain ordering exists.
- **Floating-point sentinels for missing observations:** rejected because NaN and infinities make comparisons and autoscaling unsafe.
- **Always replace the full dataset for updates:** rejected because it makes the common append/update path unnecessarily expensive and can disrupt viewport state.
- **Adopt a specialized collection immediately:** rejected until workload benchmarks demonstrate a bottleneck.

## Consequences

- Public types make time-domain and data validity explicit.
- Consumers must choose an appropriate time domain for each series.
- Historical insertion is intentionally separate from the real-time update path.
- Chart values use f64; order, account, and P&L calculations must live in separate exact domain types.
- Future support for sub-millisecond event timestamps or non-time horizontal scales requires an explicit compatible design decision.

## References

- [Lightweight Charts v5.3 series API](https://tradingview.github.io/lightweight-charts/docs/5.3/api/interfaces/ISeriesApi)
- [Whitespace data example](https://tradingview.github.io/lightweight-charts/examples/data/whitespace)
- [v5.3.0 release notes](https://tradingview.github.io/lightweight-charts/docs/5.3/release-notes)
