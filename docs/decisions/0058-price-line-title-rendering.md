# 0058: Render custom price-line titles in the plot

## Status

Accepted.

## Context

PriceLine stores an optional title, but the fixed price-axis marker only
renders the line and its axis label. The title must appear inside the plot,
anchored to the same source price coordinate, without introducing font
measurement or frontend dependencies into the chart crate.

## Decision

Add PriceLineTitle and PriceLineTitleStyle as renderer-neutral scene inputs,
plus PriceLineTitleSceneBuilder. The frontend supplies measured text width and
height, font size, text color, and horizontal padding. The builder places text
at the left plot edge and clamps only the text origin vertically within the
pane; the source price coordinate remains unchanged.

Add PriceLine::to_title to create optional scene input, returning None for an
empty title. Correct the axis-label color contract: unspecified colors inherit
PriceAxisMarkerStyle values.

## Consequences

- The stored title is now renderable through the existing native scene pipeline.
- Font metrics and theme styling remain frontend-owned.
- Title coordinates remain tied to the original price, even near pane edges.
- No GPUI, font, or platform dependency is introduced.
