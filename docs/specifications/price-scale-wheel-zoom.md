# Price scale wheel zoom

## Purpose

Provide a renderer-independent operation for zooming a vertical price scale from wheel input. The chart/UI adapter owns event routing and normalizes platform wheel units; the chart model owns the resulting range.

## Input contract

`PriceScaleInteraction::zoom_by_wheel` accepts a finite `delta_y` measured in logical pixels and a plot-local `PriceCoordinate` anchor. Positive deltas zoom out; negative deltas zoom in. Adapters must normalize line/page wheel modes to logical pixels before calling the API. The core does not depend on browser, GPUI, or operating-system event types.

The response is exponential: `factor = exp(delta_y * 0.002)`. A single event is bounded to factors `[0.1, 10.0]`. A factor greater than one expands the visible range; a factor below one contracts it. This yields smooth response for small trackpad deltas while preventing a single large event from producing an unbounded range.

## Anchor preservation

The price-scale coordinate is converted to transformed logical price space using the current immutable `PriceScale`, including margins and inversion. The new endpoints are calculated relative to that logical anchor:

`new_endpoint = anchor + (old_endpoint - anchor) * factor`

Therefore the logical price under the cursor remains at the same plot-local coordinate after the caller rebuilds the scale with the returned range. The calculation works in normal and logarithmic logical spaces; it does not convert through raw prices.

## Mode and gesture rules

- Normal and logarithmic scales accept wheel zoom.
- Percentage and indexed-to-100 scales follow the existing manual scale restriction and return no update.
- A zero delta returns no update.
- Non-finite deltas return `PriceScaleError::NonFiniteWheelDelta`.
- Wheel zoom is ignored while a pointer scroll/scale gesture is active.
- `PriceScaleState` accepts an update only when the supplied scale range matches its current range. Stale geometry is ignored.
- A successful wheel update transitions the state to manual mode and stores the returned range. The caller rebuilds geometry for the next event.
- The operation does not mutate `PriceScale`, capture input, schedule rendering, or decide whether an event occurred over the price axis.

## Validation and limits

The exponential factor is bounded before applying it to the range. The resulting endpoints still pass through `PriceScaleRange::new`, preserving finite and strictly increasing range invariants. Extremely large finite wheel deltas saturate at the per-event factor limit; non-finite deltas are rejected.
