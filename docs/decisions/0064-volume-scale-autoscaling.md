# 0064: Include volume values in vertical-scale autoscaling

## Status

Accepted.

## Context

VolumeValue can be rendered by HistogramSceneBuilder, but the shared vertical
autoscaling pipeline consumes PriceValue through SeriesPriceScaleSource. Volume
series need an independent scale range calculated from visible volume
observations.

## Decision

Implement PriceValue for VolumeValue, contributing the scalar value as both
minimum and maximum and as the reference value. Clarify that PriceValue is a
legacy name for values contributing to a vertical scale. Volume charts use an
independent PriceScale in Normal mode with a zero histogram baseline; relative
percentage/indexed transforms remain intended for price series.

## Consequences

- VolumeValue series can use the existing visible-range and autoscale coordinator.
- Volume scales reuse shared-domain indexing, margins, and range aggregation.
- No duplicate volume-specific autoscale implementation is introduced.
- No new dependency is added.
