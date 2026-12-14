# 0063: Add a non-negative volume value type

## Status

Accepted.

## Context

The generic histogram renderer can draw scalar series, but FiniteValue also
permits negative values. Volume observations have a stricter domain contract:
they must be finite and non-negative.

## Decision

Add VolumeValue as a validated ChartValue and ScalarValue. Reject negative
values with DataError::NegativeVolume and non-finite values with the existing
NonFiniteValue error. Generalize HistogramSceneBuilder over ScalarValue so
both FiniteValue and VolumeValue can be rendered.

## Consequences

- Volume series cannot contain negative or non-finite observations.
- Generic histograms retain support for signed FiniteValue series.
- Volume uses the same shared time and histogram rendering infrastructure.
- No new dependency is introduced.
