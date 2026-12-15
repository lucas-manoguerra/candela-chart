# Crosshair data-resolution contract

## Scope

This specification defines the renderer-neutral data contract after a horizontal crosshair position has been resolved to a discrete shared logical index. It does not define pixel-to-index conversion, price snapping, rendering, pointer lifecycle, or synchronization transport.

## Position

**CrosshairPosition** stores:
- The selected **LogicalIndex** in the shared time domain.
- The exact **TimePoint** at that index.
- The shared-domain length used to create the position, for compatibility checks against a per-series index map.

A position can only be created for an index that exists in the shared domain. Negative and out-of-range indices resolve to **None**.

The time-scale interaction layer is responsible for converting a pointer coordinate into a logical index. The data layer must not infer a logical position from pixels.

## Per-series resolution

**resolve_series_data** performs an exact lookup through that series' **SeriesIndexMap**. It returns one of:

- **Value**: the series has an observation at this exact coordinate and it has a value.
- **Whitespace**: the series has an explicit observation at this coordinate but no plottable value.
- **Missing**: the series has no observation at this coordinate.

No nearest-before, nearest-after, interpolation, or cross-series value substitution is performed.

This preserves the distinction between an absent observation and an explicit whitespace point. A future public event adapter may choose to omit whitespace from a simplified series-data collection, matching Lightweight Charts' fulfilled-data event surface, while retaining this richer internal state.

## Snapshot compatibility

**SeriesIndexMap** is immutable. Callers must rebuild it whenever its series observations or shared time domain changes. Resolution checks the shared-domain length and verifies the selected observation time against the crosshair position, returning a typed error for detected incompatibilities.

The current snapshot does not carry a mutation generation. Callers remain responsible for publishing matching series, domain, and index-map snapshots atomically. A future chart model may add generation identifiers when it owns data mutation and publication.

## Explicitly deferred

- Pointer pixel coordinates and fractional logical positions.
- Crosshair visibility and lifecycle.
- Normal, magnet, magnet-OHLC, and hidden modes.
- Vertical price resolution and price-scale conversion.
- Horizontal snapping to visible-series indices is implemented as a separate policy in [crosshair visible-series index snapping](crosshair-visible-index-snap.md). The chart-model caller applies it before constructing `CrosshairPosition`.
- Pane selection and multi-pane crosshair behavior.
- Cross-chart synchronization.
- Rendering and labels.

These are separate contracts and must not be smuggled into exact per-series data lookup.

## Reference behavior

The pinned Lightweight Charts v5.3.0 implementation:
- Resolves the horizontal cursor coordinate to a time-scale index.
- Exposes both time and logical index in its mouse/crosshair event parameters.
- Queries each series at the selected index; a series without a row at that index is absent from the event's seriesData.
- Separates horizontal index selection from magnet price alignment.
- Supports optional snapping to visible series indices as a separate option.

References:
- src/gui/chart-widget.ts, getMouseEventParams
- src/model/chart-model.ts, setAndSaveCurrentPosition
- src/model/crosshair.ts, snapToVisibleSeriesIfNeeded
- src/model/magnet.ts, Magnet.align
- src/api/ichart-api.ts, MouseEventParams
