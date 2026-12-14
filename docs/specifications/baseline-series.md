# Baseline series scene generation

## Purpose

A baseline series visualizes one scalar observation series relative to a configurable reference value. The region above the reference and the region below it have independent fills, while the observed values are connected by one continuous line. This is a renderer-neutral scene builder; it does not own data, axes, pane layout, or backend resources.

## Inputs and ownership

The builder consumes:

- a destination `RenderScene`;
- the owning `PaneLayout`;
- a `SeriesBuffer<T>` where `T: ScalarValue`;
- the matching `SeriesIndexMap`;
- a `HorizontalScaleTransform` whose plot width matches the pane plot;
- a `PriceScale` whose height matches the pane plot;
- the series' `PriceTransform`;
- a finite raw baseline value;
- a style containing positive fill, negative fill, and line stroke;
- a caller-selected painter layer.

The builder does not calculate autoscale ranges or mutate the series, index map, scales, or viewport. Callers remain responsible for including the baseline in the visible price range when the desired product behavior requires it.

## Value classification and crossing

Positive and negative regions are classified in the raw scalar domain:

- positive: observation value is greater than or equal to the baseline;
- negative: observation value is less than the baseline.

The baseline itself belongs to the positive region. This rule is independent of screen-space inversion and of the selected price transform.

Adjacent valid observations on opposite sides of the baseline are split at one interpolated crossing. For raw values (v_0), (v_1), and baseline (b), the interpolation fraction is ((b-v_0)/(v_1-v_0)). The crossing's x coordinate is interpolated between the projected observation x coordinates; its y coordinate is exactly the projected baseline coordinate. This makes the split stable for normal, logarithmic, percentage, indexed, and inverted price transforms.

An observation exactly equal to the baseline terminates the current filled run and begins the next run at that same point. It must not create a zero-area polygon or a duplicate crossing.

## Gaps and logical time

Whitespace observations terminate both the current line path and the current fill run. No line or polygon may bridge a whitespace gap.

Every valid observation is positioned using its observation-to-logical-index mapping. Missing observations therefore retain their time slots in the shared domain without generating geometry. The builder rejects an index map whose observation count differs from the supplied series.

## Clipping and geometry

All emitted geometry is clipped to the owning pane plot rectangle, including when the baseline is outside the visible plot. A segment or filled region that does not intersect the plot emits no primitive. Degenerate clipped polygons with fewer than three distinct vertices or zero area are omitted.

Line segments are clipped independently. Fill polygons are clipped after splitting at baseline crossings, so no polygon spans both semantic regions. Polygon winding must be deterministic for both positive and negative runs; renderers must not infer the fill side from winding.

All coordinates are chart-local logical pixels. The horizontal transform width and price-scale height must match the plot dimensions within the existing renderer-neutral geometry tolerance.

## Transactionality and return value

Scene generation is transactional: all input validation and geometry construction happen in temporary storage. On any error, the destination scene remains unchanged. On success, the builder appends the complete set of fill polygons and line segments in deterministic painter order and returns the number of appended primitives.

Within one call, fill polygons are appended before the line segments so the line remains visible over the fills. The caller's layer is applied to every primitive; ordering relative to other series remains the caller's responsibility.

## Errors

The builder reports typed errors for:

- non-finite baseline;
- index-map/series mismatch;
- horizontal plot-width mismatch;
- value-scale plot-height mismatch;
- coordinate/scale conversion failures;
- invalid scene primitives.

Style constructors reject invalid stroke widths through the existing `Stroke` contract. Colors are supplied by the caller and are not interpreted by the chart core.

## Acceptance criteria

1. A series entirely above the baseline emits positive fill and a continuous line, with no negative fill.
2. A series entirely below the baseline emits negative fill and a continuous line, with no positive fill.
3. A crossing between observations produces two polygons that meet at the same interpolated crossing and do not overlap.
4. An observation exactly on the baseline does not produce a zero-area polygon.
5. Multiple crossings alternate fill regions without self-intersecting polygons.
6. Whitespace breaks both fill and line geometry; no primitive bridges the gap.
7. Inverted price scales preserve positive/negative classification.
8. Normal, logarithmic, percentage, and indexed transforms map the baseline and observations through the supplied `PriceTransform`.
9. A baseline outside the plot is clipped correctly; fully off-screen geometry is omitted.
10. Mismatched dimensions, non-finite baseline, and mismatched index maps return errors without changing the destination scene.
11. Empty and single-observation series succeed without emitting fill polygons; a single visible observation emits no line segment.
12. Output ordering is deterministic: fills precede line segments, and observation order is preserved within each category.

## Non-goals

- Automatic baseline selection or autoscale policy.
- Gradient fills, per-point colors, stepped baselines, markers, and area outlines.
- Animation, GPU batching, tessellation, and backend-specific antialiasing.
- Multiple baselines in one series.
- Financial decimal arithmetic; the chart value model remains finite floating-point presentation data.
