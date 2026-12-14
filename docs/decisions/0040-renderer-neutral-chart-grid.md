# ADR 0040: Renderer-neutral chart grid generation

- Status: Accepted
- Date: 2026-12-14

## Context

The chart crate already provides renderer-neutral scene primitives, weighted
pane geometry, price tick marks, and horizontal time-coordinate transforms.
Grid generation should combine those contracts without introducing a UI or
rendering backend dependency.

## Decision

Add a small grid builder that consumes an existing chart layout and caller-
selected tick positions. It emits horizontal price lines and vertical time
lines as scene primitives, clipped to each pane's plot rectangle by excluding
out-of-bounds ticks. The caller owns tick selection, stroke styling, and layer
ordering.

The API remains independent of GPUI, GPU resources, windows, fonts, and
platform-specific drawing APIs. No additional geometry or charting dependency
is needed.

## Consequences

- Grid output is directly consumable by any renderer that supports the scene
  primitive contract.
- Price and time tick algorithms remain independently testable.
- Grid generation does not make assumptions about label formatting or tick
  density.
- A future renderer can select grid layers and styles without changing the
  chart model.
