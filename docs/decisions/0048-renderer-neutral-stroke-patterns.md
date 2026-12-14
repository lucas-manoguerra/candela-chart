# 0048: Renderer-neutral stroke patterns

## Status

Accepted.

## Context

The scene model represents line geometry, color, and width, but every stroke is
implicitly solid. Price lines and other chart annotations need consistent
solid, dotted, and dashed semantics without coupling the chart engine to a
specific renderer.

Lightweight Charts 5.3.0 defines five reusable line styles and expresses each
dash/gap length as a multiple of line width.

## Decision

Add StrokePattern with Solid, Dotted, Dashed, LargeDashed, and SparseDotted.
Keep Stroke::new source-compatible and make it construct a solid stroke. Add
Stroke::with_pattern, pattern, and dash_pattern APIs. dash_pattern returns an
optional fixed-size pair of logical-pixel lengths, avoiding allocations.

Use the established ratios: dotted (1w, 1w), dashed (2w, 2w), large dashed
(6w, 6w), and sparse dotted (1w, 4w).

## Consequences

- Existing solid stroke call sites retain their behavior.
- Native renderers receive deterministic dash/gap metadata.
- The scene remains independent of GPUI and platform drawing APIs.
- Cap, join, antialiasing, and actual rasterization remain renderer concerns.
