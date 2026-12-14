# 0042: Calendar-aware time tick candidate generation

## Status

Accepted.

## Context

The renderer-neutral time tick density selector is implemented, but it
intentionally does not generate calendar candidates. Candidate generation
must understand explicit timezone policy, Gregorian boundaries, ISO week
semantics, and the distinction between absolute timestamps and date-only data.

## Decision

Add a dedicated generator that consumes ordered shared-domain points and
produces weighted time tick candidates. Use the existing Jiff dependency for
IANA timezone conversion and ISO week calculations.

UTC timestamps require an explicit timezone. CalendarDate values remain civil
dates and do not use timezone conversion. Classification compares local
calendar fields and prioritizes Gregorian year, Gregorian month, ISO week,
day, then intraday marks when the local hour changes. The generator filters output to an inclusive visible
pixel range while allowing off-screen input points to provide boundary
context.

The generator does not synthesize timestamps at calendar boundaries. It
selects observed points only; exchange calendars, session boundaries, label
formatting, and font-aware layout remain separate responsibilities.

## Consequences

- Jiff remains the only calendar/timezone dependency.
- DST transitions are classified by local dates, not fixed 24-hour durations.
- Date-only values cannot be accidentally reinterpreted as UTC instants.
- The existing density selector remains independent and reusable.
- Callers must provide an explicit IANA timezone for timestamp domains and
  should include a predecessor point when available for visible-range context.
