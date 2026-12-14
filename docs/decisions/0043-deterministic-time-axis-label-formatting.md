# 0043: Deterministic time-axis label formatting

## Status

Accepted.

## Context

Calendar-aware time tick candidates are generated and density-filtered, but
the engine still needs a renderer-neutral way to format selected points.
Formatting must preserve the distinction between civil dates and absolute
timestamps and must use the same explicit IANA timezone policy as candidate
generation.

## Decision

Add TimeAxisLabelFormatter in the existing formatting module and reuse Jiff's
strftime implementation. Provide fixed numeric patterns for year, month, ISO
week, day, intraday hour/minute, and minor second labels.

Absolute timestamps require an explicit IANA timezone. CalendarDate values remain
timezone-independent and reject intraday granularities. Patterns are internal
constants, not arbitrary caller input.

## Consequences

- No additional date/time dependency is introduced.
- Labels are deterministic and independent of host locale settings.
- Full localized labels and CLDR/ICU integration remain deferred.
- Font-aware label collision layout remains a separate presentation concern.
- Repeated fall-back clock labels are not disambiguated in the initial formatter;
  detailed crosshair output can retain the exact timestamp and offset.
