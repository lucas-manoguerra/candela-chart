# 0044: Renderer-measured time-axis label collision layout

## Status

Accepted.

## Context

Time-axis labels are now formatted deterministically, but their actual text
width depends on the selected label granularity, font, scale factor, and
renderer. The chart engine must avoid horizontal collisions without owning
font measurement or a UI renderer.

## Decision

Add TimeAxisLabel and TimeAxisLabelLayout. The caller supplies measured label
widths, source tick coordinates, and TimeTickWeight. The layout clamps edge
labels, considers higher-priority weights first, then selects labels outward
from the plot center when their intervals do not overlap. Labels wider than
the plot are hidden.

Original tick coordinates remain immutable. Only visibility and render
coordinates change. The algorithm preserves input order and reuses scratch
buffers. It is separate from PriceAxisLabelLayout because horizontal time-axis
labels are hidden on collision rather than shifted away from their tick.

## Consequences

- No font or rendering dependency is introduced.
- The frontend owns text shaping and supplies measured widths.
- The chart engine owns deterministic collision policy and priority.
- Tick marks and hit testing continue to use original coordinates.
- Truncation, wrapping, localized shaping, and adaptive granularity remain
  separate future work.
