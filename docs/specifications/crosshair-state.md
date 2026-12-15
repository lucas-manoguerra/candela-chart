# Crosshair state

`CrosshairState` is the renderer-independent owner of the selected crosshair mode and its active data-domain location. It is intentionally separate from platform input events, hit testing, magnet candidate selection, and render-scene generation.

## Location contract

A `CrosshairLocation` contains two independent values:

- A `CrosshairPosition` identifying an exact discrete logical index and its shared time point. This is the anchor used by exact per-series data-at-cursor resolution.
- A validated `FiniteValue` containing the raw vertical price. A renderer maps this value through the selected price scale; the state never stores pixel coordinates.

Missing observations and whitespace remain distinct in `resolve_series_data`. The crosshair state does not perform nearest-point fallback or interpolation.

## Modes

- `Normal`: preserve the supplied pointer-derived price without magnet snapping.
- `Magnet`: policy marker for model-level snapping to an eligible visible series value.
- `MagnetOhlc`: policy marker for model-level snapping to eligible OHLC values.
- `Hidden`: no active location is exposed or retained.

Magnet candidate search and tie-breaking are deliberately outside this state type. A frontend/model adapter must apply the selected policy before updating the location.

## Transitions

- New/default state starts in `Normal` with no location.
- Updating a visible mode stores a validated location and reports whether it changed.
- Updating in `Hidden` is ignored.
- Entering `Hidden` clears the active location.
- Leaving `Hidden` does not restore an old location; a new update is required.
- `clear` removes the location without changing the selected mode and is idempotent.

The API has no dependency on GPUI, windowing, pointer devices, persistence, or data providers.
