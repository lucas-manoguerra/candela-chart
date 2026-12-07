# ADR-0009: Continuous horizontal scale transform

- Status: Accepted
- Date: 2026-12-07

## Context

LogicalIndex is an integer positional key into SharedTimeDomain, but viewport boundaries and pointer positions are continuous. Reusing LogicalIndex for fractional values would weaken its data-domain contract. A screen coordinate also has a different unit and origin from a logical coordinate.

The v5.3.0 reference positions bar centers using plot width, bar spacing, right offset, and the latest logical index. It also maintains fractional logical visible ranges, while its discrete coordinate-to-index path applies a separate rounding rule.

## Decision

Add a renderer-neutral HorizontalScaleTransform with explicit LogicalCoordinate and ScreenCoordinate newtypes. The transform is immutable and validates its geometry inputs. It maps between the continuous coordinate domains using an affine transform that places each integer logical index at the center of its bar slot.

The inverse operation preserves fractional positions and does not clamp to the plot rectangle. Discrete index selection, viewport mutation, zoom/pan policy, and time lookup remain separate concerns.

Use f64 for screen geometry and continuous logical coordinates. Bound integer-to-f64 conversion so half-bar offsets around the base index remain representable. Return typed ScaleError values for invalid inputs and non-finite results.

## Consequences

- LogicalIndex remains an integer data-domain type.
- Fractional pointer and viewport positions have an explicit representation.
- Coordinate conversion is reversible within f64 precision.
- The transform can be tested without GPUI or a rendering backend.
- The transform is an immutable snapshot; viewport ownership and update policy are deferred.
- No geometry dependency is needed for this one-dimensional affine transform.

## References

- Lightweight Charts v5.3.0 src/model/time-scale.ts
- Lightweight Charts v5.3.0 src/api/time-scale-api.ts
- Lightweight Charts v5.3.0 Time scale documentation
- Lightweight Charts v5.3.0 HorzScaleOptions documentation