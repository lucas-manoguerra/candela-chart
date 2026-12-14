# Calendar-aware time tick candidate generation

## Responsibilities

TimeTickCandidateGenerator converts ordered shared-domain points into
renderer-neutral TimeTickCandidate values for TimeTickMarkBuilder. The
generator identifies calendar boundaries and assigns semantic weights; the
downstream selector remains responsible for pixel-density filtering.

A point contains its logical index, exact TimePoint, and plot-local pixel
coordinate. Inputs must be strictly increasing in both logical index and
screen coordinate and must use one time domain.

## Timezone and calendar semantics

Absolute UtcTimestamp values require an explicit IANA timezone. Jiff converts
each instant into that timezone before extracting Gregorian date and ISO week
fields. No system-local timezone or UTC fallback is inferred.

Date-only CalendarDate values are already civil dates. They are classified
directly and never converted to midnight or assigned a timezone.

Classification priority is:

1. Gregorian year changed: Year.
2. Gregorian month changed: Month.
3. ISO week-year or ISO week changed: Week.
4. Gregorian day changed: Day.
5. Same local date but a different local hour in a timestamp domain: Intraday.

The ISO week-year is compared independently of the Gregorian year, so
week-year boundaries are detected correctly. Gregorian year/month boundaries
retain higher priority when they coincide with a week boundary.

## Visible range and context

The generator emits candidates only when their screen coordinate falls
inside the inclusive visible pixel range. Input may include off-screen points.
At least one point before the visible range should be supplied when available;
it provides the comparison context needed to classify the first visible point.
The generator does not synthesize calendar instants or extrapolate beyond
loaded data.

An empty input produces an empty candidate list. Invalid input or timezone
configuration preserves the previously published candidates.

## DST

Calendar classification is based on local calendar fields, not elapsed UTC
duration. A local day may therefore span 23 or 25 elapsed hours during daylight
saving transitions without changing the meaning of a day boundary. Tests cover
both transitions in America/New_York.

## Limits and non-goals

- At most 100,000 input points per rebuild.
- No calendar-boundary interpolation between observations.
- No exchange sessions, holidays, trading calendars, or market-open policy.
- No label formatting, locale policy, font measurement, or renderer dependency.
- No timezone inference or silent fallback.
