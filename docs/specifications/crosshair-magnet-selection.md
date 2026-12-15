# Crosshair magnet candidate selection

## Scope

This specification defines the renderer-independent vertical candidate-selection step for the existing `CrosshairMode::Magnet` and `CrosshairMode::MagnetOhlc` policies. It is intentionally separate from pointer input, series discovery, price-scale conversion, and crosshair state publication.

## Reference behavior

The pinned Lightweight Charts v5.3.0 `src/model/magnet.ts` implementation establishes:

- `Normal` preserves the pointer-derived price and does not magnetize.
- `Magnet` considers the value of single-value series and the close value of OHLC series.
- `MagnetOhlc` considers single-value series and each OHLC component: open, high, low, and close.
- Candidate positions are compared in screen-coordinate space, and the nearest eligible candidate is selected whenever at least one exists.
- Candidate discovery is limited to visible, non-overlay series in the active pane that contain an observation at the selected logical index.

## Candidate ownership

`CrosshairMagnetCandidate` represents one candidate already resolved by the caller. It contains:

- A finite raw price value.
- Its finite plot-local vertical screen coordinate after applying the relevant price-scale transform.
- A kind identifying a single-value observation or an OHLC component.
- A stable caller-defined order key used to resolve equal-distance candidates.

All candidates in one call must share the same active-pane coordinate space. The caller is responsible for selecting the pane, filtering visible non-overlay series, resolving the exact logical index, and converting values through the appropriate scale. The selector performs no series traversal, allocation, scale conversion, or renderer interaction.

## Selection

`select_crosshair_magnet_candidate` compares absolute vertical screen-coordinate distance from the pointer:

- `Normal` and `Hidden` return no selection.
- `Magnet` accepts `SingleValue` and `Close` candidates.
- `MagnetOhlc` accepts all candidate kinds.
- The nearest eligible candidate always wins; there is no snap-distance threshold.
- Equal distances are resolved by the stable caller order key, then by deterministic candidate fields as a defensive fallback. The result is independent of incidental slice order.
- An empty or wholly ineligible candidate set returns no selection.

The selected candidate exposes its source raw price and screen coordinate. The caller must map the selected coordinate back through the pane default price scale and its active transform before publishing the crosshair raw price; the candidate source price is not necessarily in that default raw-price domain when series transforms differ. The selector does not mutate crosshair state.

## Validation

`FiniteValue` and `PriceCoordinate` make non-finite inputs unrepresentable through the public constructor. A finite input pair whose subtraction overflows is reported as `CrosshairMagnetError::NonFiniteDistance`.

## Out of scope

- Pixel-to-logical-index conversion and optional horizontal snapping to visible series indices.
- Series storage traversal, visibility and overlay filtering, and candidate construction.
- Price-scale selection and price-to-coordinate conversion.
- Pointer lifecycle, pane routing, rendering, axis labels, and cross-chart synchronization.
