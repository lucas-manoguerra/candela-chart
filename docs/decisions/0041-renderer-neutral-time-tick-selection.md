# ADR 0041: Renderer-neutral time tick selection

- Status: Accepted
- Date: 2026-12-14

## Context

Candela has a shared time domain, a renderer-neutral time-scale mapping, and
renderer-neutral grid generation. The time axis needs a separate density
selection contract so candidate calendar marks can be filtered without coupling
the time model to a renderer or font metrics.

Lightweight Charts v5.3.0 separates time mark priority and density from the
time-scale coordinate mapping. Candela should preserve that separation while
keeping date-only coordinates distinct from absolute timestamps.

## Decision

Introduce `TimeTickCandidate`, `TimeTickWeight`, `TimeTickMark`, and a
reusable `TimeTickMarkBuilder`.

- Candidate producers supply exact time values, logical indices, plot-local
  coordinates, and semantic calendar weights.
- The builder applies minimum pixel spacing, processing higher weights first.
- Uniform distribution accepts or rejects a complete weight group.
- Published marks are returned in logical-index order.
- Rebuilds are transactional and retain scratch allocations.
- The component remains independent of timezone, localization, font metrics,
  GPUI, and scene rendering.

No new dependencies are required. Jiff remains the calendar/timezone foundation
for the separate candidate-generation and formatting layers.

## Consequences

- Calendar policy can evolve without changing density selection.
- The renderer receives stable, already-filtered mark geometry and source time.
- Callers must provide monotonically ordered candidates and explicit weights.
- This decision does not claim calendar tick generation or label formatting.
