# ADR-0012: Horizontal viewport spacing constraints and fit-content

- Status: Accepted
- Date: 2026-12-07

## Context

A viewport can derive and mutate its logical range, but unconstrained spacing permits unusably large or small bar widths. The v5.3.0 model applies a configurable minimum spacing and a width-derived or explicit maximum. Its fitContent operation derives the target range from the first and last shared time-scale indices and the configured right margin, then passes through the same spacing correction path.

## Decision

Add BarSpacingConstraints with a default minimum of 0.5 pixels and a default maximum of half the plot width. Allow an explicit maximum after validating it is finite, positive, and no smaller than the minimum.

Apply the constraints to initial viewport construction, visible-range replacement, zoom, resize, and fit-content. Add fit_content(last_index, right_offset_bars), using the zero-based shared logical domain and returning the actual visible range after clamping.

For a one-point domain with no right margin, expand the requested interval to two bar slots so the default maximum spacing produces a valid positive visible range.

Do not add fixed-edge correction, right-offset limits, the minimum-visible-bars scroll policy, pixel offsets, or animation in this increment.

## Consequences

- Spacing remains within explicit, validated limits.
- Fit-content behavior is deterministic and independently testable.
- Requested ranges may be adjusted by spacing limits; callers can inspect the actual visible range.
- Data-bound scroll limits and edge policies remain a separate controller concern.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
