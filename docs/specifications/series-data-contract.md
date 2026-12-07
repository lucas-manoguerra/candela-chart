# Series data contract

- Status: Implemented baseline; further edge cases remain to be specified.
- Related ADR: [ADR-0003](../decisions/0003-time-and-series-data-contracts.md)
- Reference baseline: [Lightweight Charts v5.3.0 research](../research/lightweight-charts-v5.3-baseline.md)

## Time coordinates

A time-based series accepts exactly one coordinate domain:

- **UtcTimestampMillis(i64):** signed Unix epoch milliseconds, interpreted as UTC.
- **CalendarDate:** validated Gregorian year/month/day for date-only data such as daily exchange bars.

A date-only value is not converted to a timestamp at midnight. That conversion would require an explicit timezone/session policy. Values from different domains cannot be compared and cannot coexist in one SeriesBuffer.

The current model does not yet support sub-millisecond timestamps, tick sequence numbers, options/yield-curve numeric horizontal scales, exchange calendars, or timezone conversion.

## Values and observations

- FiniteValue wraps a finite f64. NaN and positive/negative infinity are rejected.
- Ohlc validates finite open/high/low/close values and enforces high/low consistency.
- Observation<T> contains a time coordinate and either a validated value or no value.
- An observation without a value is whitespace: it occupies the horizontal domain but contributes no plotted value.
- Zero is a valid value and is never used to represent missing data.

Floating-point chart values are intended for visualization and coordinate transforms. They must not be reused as exact monetary/accounting representations or as the basis of order, execution, or P&L calculations.

## SeriesBuffer behavior

| Operation | Contract | Complexity |
| --- | --- | --- |
| replace_all | Replaces the entire dataset only after all values, domains, and strict ordering are validated. On error, existing data remains unchanged. | O(n) |
| update, newer time | Appends one observation. | Amortized O(1) |
| update, equal latest time | Replaces the latest observation. | O(1) |
| update, older time | Returns OutOfOrder; does not mutate the buffer. | O(1) |
| update_historical, existing time | Replaces that observation. | O(log n) search + O(1) replace |
| update_historical, missing time | Inserts at the sorted position. | O(log n) search + O(n) shift |
| clear | Removes observations and resets the selected time domain. | O(1) logical clear |

A successful historical insertion or replacement is explicit. Consumers that ingest out-of-order feeds should normalize/reorder upstream or batch a validated replacement rather than repeatedly shifting the vector.

## Error behavior

- NonFiniteValue: a numeric chart value is NaN or infinite.
- InvalidOhlc: OHLC high/low relationships are inconsistent.
- MixedTimeDomains: one series attempts to mix timestamps and calendar dates.
- NonIncreasingTime: replacement data is duplicated or not strictly ascending.
- OutOfOrder: a normal incremental update is older than the latest observation.

All validation failures leave existing series state unchanged.

## Public API example

~~~rust
use candela_chart::{
    data::{Observation, SeriesBuffer},
    time::TimePoint,
    values::FiniteValue,
};

let mut series = SeriesBuffer::new();

series.update(Observation::value(
    TimePoint::UtcTimestampMillis(1_735_689_600_000),
    FiniteValue::new(100.25)?,
)?)?;

series.update(Observation::whitespace(
    TimePoint::UtcTimestampMillis(1_735_693_200_000),
))?;
# Ok::<(), candela_chart::data::DataError>(())
~~~

## Verification strategy

Unit tests cover Gregorian leap years, invalid dates, time-domain separation, finite values, OHLC invariants, append/latest replacement, out-of-order rejection, historical insertion/replacement, whitespace, transactional replacement, and clearing. Property-based tests, serialization tests, shared cross-series time indexing, and performance benchmarks remain future work.
