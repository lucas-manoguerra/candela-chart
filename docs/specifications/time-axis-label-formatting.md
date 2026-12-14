# Time-axis label formatting

## Responsibilities

TimeAxisLabelFormatter converts an exact TimePoint and a caller-selected
TimeLabelGranularity into a deterministic label string. Candidate generation
and density selection remain separate; the caller maps the selected tick's
semantic weight to a label granularity.

## Patterns

| Granularity | Jiff pattern | Example |
|---|---|---|
| Year | %Y | 2024 |
| Month | %Y-%m | 2024-06 |
| Week | %G-W%V | 2024-W25 |
| Day | %Y-%m-%d | 2024-06-19 |
| Intraday | %H:%M | 15:22 |
| Minor | %H:%M:%S | 15:22:45 |

The initial formatter uses numeric Gregorian/ISO labels and a 24-hour clock.
It does not claim locale-aware month names, localized digits, 12-hour clock
preferences, or CLDR/ICU coverage. Patterns are internal constants, not
caller-provided format strings.

## Timezone semantics

Absolute UtcTimestamp values require a configured IANA timezone. Jiff applies
the timezone database's historical and daylight-saving rules before formatting.
No system-local timezone or UTC fallback is inferred.

CalendarDate values are already civil dates. They are formatted directly and
never converted to midnight or assigned a timezone. Intraday and minor
granularities are invalid for date-only values.

A timezone is validated when an absolute timestamp is formatted. An invalid
timezone is an explicit error; it never silently falls back.

## API behavior

- TimeAxisLabelFormatter is immutable-by-use and can be cloned for chart panes.
- with_time_zone configures the IANA identifier for absolute timestamps.
- format accepts a TimePoint and TimeLabelGranularity.
- A timestamp without a configured timezone returns MissingTimeZone.
- An unknown timezone returns InvalidTimeZone.
- Date-only intraday requests return UnsupportedDateGranularity.

## DST and ambiguity

Formatting operates on the exact instant after conversion into the configured
timezone, so local date and clock values follow DST transitions. The initial
intraday label is HH:MM and does not append an offset during a repeated fall-back
hour. Consumers that need to disambiguate repeated local clock labels should
show the full timestamp/offset in crosshair details; a later presentation layer
may add collision-aware disambiguation.

## Non-goals

- Locale negotiation or localized month/day names.
- CLDR/ICU data and localized digits.
- Exchange sessions, holidays, or trading-calendar labels.
- Font measurement, collision resolution, ellipsis, or renderer integration.
- Automatic mapping from tick weights to label granularities.
