# Horizontal scale transform

## Scope

This specification defines a renderer-neutral affine transform between continuous logical bar coordinates and local horizontal plot coordinates. It does not own viewport state, input events, zoom gestures, scroll physics, clipping, tick generation, time formatting, or rendering.

## Coordinate domains

- LogicalIndex identifies a discrete point in the shared time domain. It remains an integer positional index.
- LogicalCoordinate is a finite f64 value and may be fractional or outside the loaded data range.
- ScreenCoordinate is a finite f64 local to the plot area's horizontal axis. It is not a window-global coordinate.

These types are intentionally distinct. A pointer may lie between bar centers; the scale must preserve that continuous position. Converting a logical coordinate to a data index, snapping to a bar, or resolving a timestamp is a separate policy.

## Transform parameters

HorizontalScaleTransform is an immutable snapshot of:
- plot_width: positive finite plot-area width in pixels
- bar_spacing: positive finite distance between adjacent bar centers
- right_offset: finite offset measured in bar widths
- base_index: non-negative latest logical index in the current shared time domain

Positive right_offset reserves empty space on the right and shifts data to the left. The transform does not clamp coordinates to the plot rectangle or the loaded data range.

## Mapping

Let:
- W be plot_width
- S be bar_spacing
- R be right_offset
- B be base_index
- L be a continuous logical coordinate
- X be a local screen coordinate

The center of the allocated bar slot is:

X = W - 1 - (B + R - L + 0.5) * S

The inverse is:

L = B + R + 0.5 + (X - (W - 1)) / S

The two operations are mathematical inverses within f64 precision. No rounding, interpolation of time values, nearest-index selection, or clamping occurs.

## Precision and validation

All externally supplied floating-point parameters and coordinates must be finite. Plot width and bar spacing must be greater than zero. The base index must be non-negative and bounded so its half-bar center offset remains representable by f64. Arithmetic overflow or non-finite transform output returns a typed ScaleError.

f64 is appropriate for screen geometry and continuous viewport positions. It is not a financial arithmetic type. Exact integer logical positions remain represented by LogicalIndex; conversion to LogicalCoordinate is checked for the supported precision range.

## Reference behavior and compatibility boundary

The pinned Lightweight Charts v5.3.0 source uses the same bar-center placement formula in TimeScale.indexToCoordinate, based on width, baseIndex, rightOffset, and barSpacing. Its internal coordinate-to-index path separately computes a floating index and applies ceil when selecting a discrete TimePointIndex. Candela deliberately exposes the continuous mathematical inverse as a separate transform operation. Discrete index selection and optional snapping will be specified independently rather than hidden inside a coordinate conversion.

The upstream source also preserves the logical range as a continuous range with fractional endpoints. Its public documentation describes fractional values as partial-bar visibility.

## Explicitly deferred

- Mutable viewport state and visible logical range.
- Fit-content and set-visible-range operations.
- Pan, scroll, zoom, and cursor-anchored zoom.
- Minimum/maximum bar-spacing policy.
- Fixed left/right edges and right-offset pixel mode.
- Mapping between logical coordinates and TimePoint values.
- Discrete coordinate-to-index rounding and crosshair snapping.
- Time-axis tick generation and formatting.
- Device-pixel ratio and backend-specific coordinate conversion.

## References

- Lightweight Charts v5.3.0 src/model/time-scale.ts: indexToCoordinate, coordinateToIndex, _coordinateToFloatIndex, setBarSpacing, setLogicalRange.
- Lightweight Charts v5.3.0 src/api/time-scale-api.ts: logicalToCoordinate, coordinateToLogical.
- Lightweight Charts v5.3.0 documentation: Time scale and HorzScaleOptions.