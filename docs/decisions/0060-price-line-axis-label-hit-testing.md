# 0060: Hit-test and drag fixed price-axis labels

## Status

Accepted.

## Context

Custom price lines support independent plot-line and axis-label visibility.
A line with its plot stroke hidden can still display a fixed axis label, but
the current pointer router only accepts visible plot lines. The label's actual
rendered bounds must be used for reliable interaction, including edge clamping.

## Decision

Add PriceAxisMarker::label_bounds and hit_test_label. Both use the same
geometry and validation as PriceAxisMarkerSceneBuilder. Hidden and off-pane
labels have no hit area.

Add PointerDownOnAxisLabel to PriceLineInputEvent. The router captures the
associated handle when the line's axis label is visible, regardless of plot
line visibility. Plot-line PointerDown and PointerDownAt continue to require
the plot line to be visible.

## Consequences

- Label-only price lines can be selected and dragged.
- Hit testing matches the actual rendered label bounds.
- Independent line/label visibility is preserved through interaction.
- No UI-framework dependency is introduced.
