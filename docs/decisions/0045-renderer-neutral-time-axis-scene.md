# 0045: Renderer-neutral time-axis scene generation

## Status

Accepted.

## Context

The chart engine now generates calendar-aware ticks, formats labels, and
selects a collision-free label subset using renderer-measured widths. The
renderer-neutral scene supports lines and text, but there is no shared helper
to translate these time-axis outputs into chart-local scene geometry.

## Decision

Add TimeAxisSceneBuilder and TimeAxisSceneStyle in the render module. The
builder appends the shared time-axis baseline, in-range tick marks, and
visible text primitives. It consumes TimeTickMark and TimeAxisLabel values,
plus the formatted strings and font measurements supplied by the caller.

The builder verifies that each label maps to a tick with the same logical
index and original coordinate. It uses the label's collision-adjusted render
coordinate for text placement while preserving tick geometry. All primitives
are validated in a temporary scene before being appended to the destination.

## Consequences

- Time-axis rendering geometry is reusable across native renderers.
- Font measurement and shaping remain in the frontend.
- Tick marks and text labels share one source of truth for their logical index.
- Grid lines remain the responsibility of GridBuilder.
- Price-axis scene generation and GPUI renderer integration remain follow-up work.
