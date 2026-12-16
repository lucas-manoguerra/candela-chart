# Scalar line-series geometry

## Public API and defaults

LineSceneBuilder produces renderer-neutral line primitives from a scalar SeriesBuffer and its SeriesIndexMap.

The existing LineSceneBuilder::append method remains source-compatible and always uses LineInterpolation::Straight. Consumers that need a stepped path use the additive append_with_interpolation method and pass LineInterpolation::StepAfter.

LineStyle continues to own stroke appearance only. LineInterpolation owns path geometry; the two concerns remain independent.

## Interpolation modes

| Mode | Geometry |
|---|---|
| Straight | Connect each adjacent pair directly with one segment. This is the existing default and is unchanged. |
| StepAfter | For each adjacent pair, emit a horizontal segment from the previous point to the next x-coordinate at the previous y-value, then a vertical segment at the next x-coordinate to the next y-value. The previous value therefore remains active until the next observation. |

StepAfter is a trailing/step-after convention. It is not centered-step interpolation and does not emit a vertical transition at the midpoint.

A single observation emits no segment. When adjacent values are equal, StepAfter emits the horizontal segment and skips the zero-length vertical segment.

## Whitespace and shared time

Whitespace observations terminate the current path. The next non-whitespace observation starts a new run; neither Straight nor StepAfter may connect across the gap.

Whitespace still occupies its shared logical index. This preserves horizontal spacing and alignment with other series without inventing a value.

## Clipping, layers, and errors

- Every generated segment is clipped independently to PaneLayout::plot using the existing inclusive line-clipping routine.
- For StepAfter, the horizontal and vertical legs are clipped separately. One leg may be visible when the other is outside the plot.
- Generated primitives retain the caller-selected layer and are appended in path order: horizontal leg before vertical leg.
- Horizontal transform width, price scale height, index-map observation count, and coordinate conversions are validated before the destination scene is committed.
- Geometry is first accumulated in a temporary RenderScene. Any validation or conversion error leaves the destination scene unchanged.
- The builder returns the number of emitted primitives, not the number of observation pairs.

## Out of scope

Curved/Bezier interpolation, per-observation styles, point markers, hit testing, and frontend pointer/gesture lifecycle are separate capabilities and are not implied by this API.

## Upstream v5.3.0 comparison

Lightweight Charts v5.3.0 defines LineType.WithSteps and walks each pair by drawing to (current x, previous y) before drawing to (current x, current y). Candela adopts that step-after geometry while retaining its renderer-neutral scene output and independent clipping/validation boundary.

References:
- Upstream [LineType.WithSteps](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/renderers/draw-line.ts#L11-L22).
- Upstream [step path construction](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/renderers/walk-line.ts#L88-L104).
- Candela [LineSceneBuilder](../../src/render/line_scene.rs) and [public render exports](../../src/render/mod.rs).
