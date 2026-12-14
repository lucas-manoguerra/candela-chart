# 0047: Renderer-neutral fixed price-axis marker scenes

## Status

Accepted.

## Context

Regular price-axis labels are collision-adjusted to preserve legibility. Fixed
current-price labels and user-defined price markers have different semantics:
their vertical position represents an exact price and must not be moved by the
regular label layout.

## Decision

Add PriceAxisMarker, PriceAxisMarkerStyle, and
PriceAxisMarkerSceneBuilder. A marker contains its source coordinate, formatted
text, renderer-measured text width and label height, and visual style. The
builder draws an optional horizontal line across the pane plot, then a filled
axis label background and its text.

Markers outside the plot are omitted. Visible markers retain their exact source
coordinates and input order. The builder does not resolve overlaps; the caller
owns marker priority and painter layers. All marker primitives are staged in a
temporary scene before being appended to the destination.

## Consequences

- Fixed marker labels remain independent of regular price-axis tick labels.
- Exact price-to-pixel mapping is preserved for marker geometry.
- Frontends retain control of formatting, text metrics, visibility, priority,
  and layer ordering.
- Price-line domain models, automatic marker selection, and renderer integration
  remain follow-up work.
