# Time tick mark selection

## Scope

`TimeTickMarkBuilder` is a renderer-neutral density filter. It consumes an
ordered set of candidate marks and selects those that fit a minimum horizontal
pixel spacing. It does not generate calendar boundaries, format text, measure
fonts, choose a display timezone, or depend on GPUI.

A candidate contains the shared-domain logical index, exact `TimePoint`,
plot-local `ScreenCoordinate`, and semantic `TimeTickWeight`. Date-only and
UTC timestamp values remain distinct and are returned unchanged.

## Priority and density

Weights are ordered from minor intraday marks through day, week, month, and
year boundaries. Higher-priority groups are considered first. A candidate is
accepted only when it is at least the configured pixel distance from every
already selected mark.

When uniform distribution is disabled, candidates within a weight group are
accepted independently. When enabled, the entire group is accepted only when
every candidate in that group satisfies the spacing constraint. This supports
the upstream uniform-distribution behavior without coupling the selector to a
particular calendar policy.

The output is always sorted by ascending logical index, independent of the
order in which priority groups were processed.

## Input invariants and failure behavior

- Candidate logical indices must be non-negative and strictly increasing.
- Candidate plot-local coordinates must be strictly increasing.
- Minimum pixel spacing must be finite and positive.
- Candidate input is bounded to 10,000 entries.
- An invalid rebuild leaves the previous published output unchanged.
- The builder reuses output and scratch allocations across successful calls.

The caller is responsible for constructing candidates from the visible time
range and the active time-axis policy. Candidate weights should represent
calendar significance in the selected display timezone; UTC timestamps must
not be reinterpreted as local civil dates without an explicit timezone.

## Deferred work

Calendar boundary generation, exchange sessions, timezone-aware label
formatting, DST transition tests, font-aware label collision layout, and
renderer integration remain separate components. The selector intentionally
does not infer any of these policies from timestamps.

## Reference behavior

The priority and density responsibilities were informed by Lightweight Charts
v5.3.0 `src/model/tick-marks.ts` and `src/model/time-scale.ts` at pinned
commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. This implementation is
independently authored in Rust.
