# 0050: Resolve custom price lines through the owning series scale

## Status

Accepted.

## Context

PriceLine stores its source price, while PriceScale owns the shared vertical
coordinate mapping and PriceTransform owns each series' raw-to-logical mapping.
Custom price lines must respect the transform of their owning series, including
when multiple series share a scale.

## Decision

Add PriceLine::coordinate(scale, transform). It delegates to
PriceScale::price_to_coordinate and preserves PriceScaleError through
PriceLineError. PriceLine does not cache coordinates or assume a transform mode.

## Consequences

- A custom price line resolves correctly for normal, logarithmic, percentage,
  and indexed series when supplied with the owning transform.
- Shared scales retain one coordinate mapping while each series keeps its own
  reference transform.
- Pixel resolution remains a frontend/layout-time operation, not stored state.
