# ADR-0018: Renderer-neutral time-scale coordinate mapping

- Status: Accepted
- Date: 2026-12-08

## Context

Candela already has a sorted shared time domain and an immutable horizontal pixel/logical transform, plus a stateful viewport. Callers need a single read-only contract to translate between exact time points, logical indices, fractional logical positions, and plot coordinates without coupling scale logic to data mutation or GPUI.

The pinned Lightweight Charts v5.3.0 implementation has observable conversion details that must be preserved: exact time-to-coordinate lookup, lower-bound nearest time lookup, coordinate-to-index rounding and ceil, and strict visible-time-range boundaries.

## Decision

Introduce a borrowed TimeScale view over SharedTimeDomain and HorizontalViewport.

- Validate that a non-empty domain's last logical index matches the viewport base index.
- Expose exact index/time lookup and optional lower-bound nearest lookup.
- Expose integer index and fractional logical coordinate conversions.
- Match upstream six-decimal coordinate rounding and ceil-to-slot semantics.
- Expose exact time-to-coordinate and coordinate-to-time mapping.
- Expose fractional visible logical range and clamped inclusive visible time endpoints.
- Return absent values for empty domains and out-of-domain time lookups.
- Preserve CalendarDate and UtcTimestamp as separate time domains.

Add O(log n) lower-bound lookup to SharedTimeDomain using slice partition_point. Keep TimeScale read-only and independent of rendering, formatting, events, and data updates.

## Consequences

- The application can use one tested mapping contract for crosshair, annotations, axis hit testing, and viewport readback.
- The TimeScale view cannot outlive or mutate its borrowed domain and viewport.
- Callers must rebuild the view after mutating either input.
- The API does not interpolate time between irregular observations.
- Formatting, tick marks, whitespace snapping, events, and gesture lifecycle remain separate work.
- No new dependencies are introduced.

## References

- Lightweight Charts v5.3.0 pinned source commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- docs/specifications/time-scale-coordinate-mapping.md.
- docs/research/lightweight-charts-v5.3-baseline.md.