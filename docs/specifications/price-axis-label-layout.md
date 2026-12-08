# Price-axis label layout

`candela_chart::scale::PriceAxisLabelLayout` computes vertical render positions for visible, non-fixed price-axis labels. It is a geometry-only component: the caller supplies source coordinates and text heights, and the layout returns render coordinates without changing the original positions or owning any renderer, font, or UI state.

## Inputs and outputs

Each `PriceAxisLabel` contains:

- `coordinate`: the original plot-local vertical coordinate used for data semantics and hit testing.
- `height`: the normal rendered label height in pixels.
- `height_with_second_line`: the height used when the label is the first label in an alignment group, matching the upstream renderer's second-line measurement.
- `render_coordinate`: the coordinate at which the renderer should draw the label after layout.

Construct labels with `PriceAxisLabel::new`. Heights must be finite and positive, and the second-line height cannot be smaller than the normal height. Coordinates use `PriceCoordinate` to guarantee finite input values.

The caller passes only labels that are visible and do not have a fixed render coordinate. Fixed and invisible labels are not part of collision resolution, matching the v5.3.0 price-axis widget behavior. The caller retains the original label order; the layout uses reusable index buffers for internal ordering.

## Layout algorithm

`PriceAxisLabelLayout::layout(labels, scale, center)` follows the public Lightweight Charts v5.3.0 price-axis alignment strategy:

1. Reset every render coordinate to its original coordinate.
2. Split labels at the supplied center. Sort the upper group from center toward the top and the lower group from center toward the bottom.
3. Share the upper group's center-most label with the lower group as a common anchor when both groups exist.
4. Clamp labels that extend slightly beyond the top or bottom viewport edges using half their normal height.
5. Walk each group from its center outward. Move overlapping labels away from the previous label using the previous label's measured height.
6. When a moved label would leave the viewport and space exists before its current group, shift the whole group toward the center by the available amount.

The `center` is typically the first source label's coordinate. When no source provides a center, pass the scale midpoint (`scale.height() / 2`). The layout uses pixel coordinates and is independent of normal, inverted, percentage, indexed, or logarithmic price transforms.

## Configuration

`PriceScaleOptions::align_labels` defaults to `true`, matching the upstream default. Use `with_align_labels(false)` to disable collision adjustment. Calling `layout` with a disabled scale resets any previous render adjustments back to the original coordinates.

```rust
use candela_chart::scale::{
    PriceAxisLabel, PriceAxisLabelLayout, PriceCoordinate, PriceScale,
    PriceScaleMode, PriceScaleOptions, PriceScaleRange,
};

let scale = PriceScale::new(
    200.0,
    PriceScaleRange::new(0.0, 100.0)?,
    PriceScaleOptions::new(PriceScaleMode::Normal),
)?;
let mut labels = [
    PriceAxisLabel::new(PriceCoordinate::new(40.0)?, 12.0, 16.0)?,
    PriceAxisLabel::new(PriceCoordinate::new(44.0)?, 12.0, 16.0)?,
    PriceAxisLabel::new(PriceCoordinate::new(48.0)?, 12.0, 16.0)?,
];
let mut layout = PriceAxisLabelLayout::new();
layout.layout(
    &mut labels,
    &scale,
    PriceCoordinate::new(scale.height() / 2.0)?,
)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Transactionality and performance

The algorithm computes render positions in scratch storage and commits only after every result is finite. Invalid geometry therefore leaves the caller's label array unchanged. The layout object reuses top/bottom index buffers and coordinate scratch storage between calls. Sorting uses indices rather than reordering caller labels. No heap allocation is required after the buffers have reached their working capacity.

The layout does not measure text, localize labels, hide low-priority labels, or resolve horizontal collisions. Those remain responsibilities of the renderer or a higher-level axis policy. The caller should obtain heights from its actual font and renderer metrics.

## Tests

`tests/price_axis_label_layout.rs` covers top and bottom overlap, shared center anchors, edge clamping, group shifts, second-line height, disabled alignment, stable caller order, invalid heights, overflow transactionality, and empty inputs.
