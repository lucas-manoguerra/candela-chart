# Renderer-neutral stroke patterns

## Purpose

StrokePattern describes line dash semantics independently of any drawing API.
Stroke retains color and logical width while exposing an optional dash/gap pair
that native renderers can translate to their path APIs.

## Patterns

For stroke width w:

| Pattern | Dash | Gap |
| --- | ---: | ---: |
| Solid | — | — |
| Dotted | w | w |
| Dashed | 2w | 2w |
| LargeDashed | 6w | 6w |
| SparseDotted | w | 4w |

The ratios match the established Lightweight Charts line-style semantics.

## API

- Stroke::new continues to construct a solid stroke.
- Stroke::with_pattern constructs a stroke with an explicit StrokePattern.
- Stroke::pattern returns the semantic pattern.
- Stroke::dash_pattern returns None for solid or a fixed dash/gap pair for
  patterned strokes.

The representation is allocation-free and preserves the existing validation
for finite, positive stroke widths.

## Renderer boundary

The chart engine does not rasterize dashes, define cap/join behavior, or depend
on GPUI. Each renderer maps the returned logical-pixel dash/gap pair to its
native drawing primitive.
