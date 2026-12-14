# 0051: Integrate custom price lines with fixed marker scenes

## Status

Accepted.

## Context

PriceLine now owns the source price, line stroke, independent line and label
visibility, and optional axis-label colors. PriceAxisMarkerSceneBuilder already
renders fixed markers without collision-adjusting their source coordinates.

## Decision

Add PriceLine::to_marker to combine the resolved plot-local coordinate,
frontend-measured label geometry, and theme-provided marker style. The custom
line's stroke overrides the theme line. Explicit label background/text colors
override theme defaults. Independent visibility is transferred to the marker.

Extend PriceAxisMarker with a label visibility flag. The scene builder validates
and emits label background/text only when visible, while still rendering the
horizontal line when enabled.

## Consequences

- Custom price lines reuse the existing fixed marker renderer.
- Line and axis label can be shown or hidden independently.
- Theme defaults remain the fallback for unspecified label colors.
- Fixed marker coordinates remain untouched; label clamping does not move lines.
- No renderer, GPUI, or platform dependency is introduced.
