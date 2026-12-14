# 0046: Renderer-neutral price-axis scene generation

## Status

Accepted.

## Context

The chart engine already generates price tick marks, formats prices, and lays
out non-fixed labels using measured heights. The renderer-neutral scene needs
a matching helper to translate these outputs into chart-local geometry for
each pane's independent price axis.

## Decision

Add PriceAxisSceneBuilder and PriceAxisSceneStyle. The builder draws the
vertical axis baseline, in-range tick marks, and visible non-fixed labels.
It consumes PriceTickMark and PriceAxisLabel values plus formatted strings and measured widths bundled in PriceAxisSceneInput.
Text is right-aligned using those measured widths and the configured right padding.

The builder verifies strictly increasing logical tick order and requires each
label's source coordinate to match a supplied tick. It uses the label's
collision-adjusted render coordinate for text placement while preserving tick
geometry. All primitives are validated in a temporary scene before they are
appended to the destination.

Fixed current-price and last-value markers remain separate overlays. Their
priority and collision behavior must not be coupled to regular tick labels.

## Consequences

- Each pane can render its own independent price axis with shared geometry code.
- Font measurement, shaping, and price formatting remain frontend concerns.
- Source coordinates remain authoritative for data mapping and interaction.
- Fixed markers remain independently composable.
- Additional axes and GPUI renderer integration remain follow-up work.
