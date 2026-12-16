# Series data contract

- Status: Implemented baseline; further edge cases remain to be specified.
- Related ADRs: [ADR-0003](../decisions/0003-time-and-series-data-contracts.md), [ADR-0004](../decisions/0004-specialized-dependencies.md)
- Reference baseline: [Lightweight Charts v5.3.0 research](../research/lightweight-charts-v5.3-baseline.md)

## Time coordinates

A time-based series accepts exactly one coordinate domain:

- **UtcTimestamp(UtcTimestamp):** an absolute UTC instant with nanosecond precision. The public wrapper delegates validation and timestamp representation to Jiff without exposing Jiff types.
- **CalendarDate:** a validated Gregorian date-only value, independent of timezone. The public wrapper delegates calendar validation and ordering to Jiff without exposing Jiff types.

A date-only value is not converted to a timestamp at midnight. That conversion would require an explicit timezone and exchange-session policy. Values from different domains cannot be compared and cannot coexist in one SeriesBuffer.

The supported date year range is 1 through 9,999. Calendar dates and timezone-qualified timestamps support ISO/Temporal parsing and formatting through Candela-owned wrappers. UTC timestamps use Jiff's documented representable range and can be formatted in an IANA timezone using historical offsets and daylight-saving rules. Jiff does not model leap seconds; timestamps follow its Unix time scale.

## Values and observations

- FiniteValue wraps a finite f64. NaN and positive/negative infinity are rejected.
- Ohlc validates finite open/high/low/close values and enforces high/low consistency.
- Observation<T> contains a time coordinate and either a validated value or no value.
- An observation without a value is whitespace: it occupies the horizontal domain but contributes no plotted value.
- Zero is a valid value and is never used to represent missing data.

Custom value types may implement ChartValue and, when they contribute to vertical autoscaling, PriceValue. The renderer-neutral extension pattern is defined in the [custom series extension specification](custom-series-extension.md).

Floating-point chart values are intended for visualization and coordinate transforms. They must not be reused as exact monetary/accounting representations or as the basis of order, execution, or P&L calculations. Candela's financial application domain will use a dedicated decimal or integer representation for those operations.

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
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

let mut series = SeriesBuffer::new();

series.update(Observation::value(
    TimePoint::UtcTimestamp(
        UtcTimestamp::from_unix_milliseconds(1_735_689_600_000)?,
    ),
    FiniteValue::new(100.25)?,
)?)?;

series.update(Observation::whitespace(
    TimePoint::UtcTimestamp(
        UtcTimestamp::from_unix_milliseconds(1_735_693_200_000)?,
    ),
))?;
# Ok::<(), Box<dyn std::error::Error>>(())
~~~

## Verification strategy

Unit tests cover Gregorian leap years, invalid dates, nanosecond timestamp precision, timestamp range validation, time-domain separation, finite values, OHLC invariants, append/latest replacement, out-of-order rejection, historical insertion/replacement, whitespace, transactional replacement, and clearing. Property-based tests, serialization tests, shared cross-series time indexing, and performance benchmarks remain future work.
