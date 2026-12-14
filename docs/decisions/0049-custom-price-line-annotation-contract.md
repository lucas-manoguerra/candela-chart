# 0049: Custom price-line annotation contract

## Status

Accepted.

## Context

The chart scene can now render fixed price markers, and Stroke supports the
established dash patterns. A reusable domain object is needed to describe a
custom price line without binding it to a renderer or caching pixel positions.

Lightweight Charts 5.3.0 provides a mature custom price-line contract with a
required price, optional identifier, line/axis-label visibility, title,
axis-label colors, and hit-test tolerance.

## Decision

Add PriceLine under the annotations module. It stores a finite raw source
price, optional ID, Stroke, independent line and axis-label visibility,
optional title and axis-label colors, and a finite non-negative hit-test
tolerance.

Defaults follow the established custom price-line behavior: red dashed 1px
stroke, visible line and label, empty title, inherited axis-label colors, and
7px hit-test tolerance. Construction requires an explicit price.

PriceLine does not convert prices to pixels. The owning series supplies its
PriceTransform and PriceScale when creating a PriceAxisMarker scene input.

## Consequences

- Price-line semantics remain independent of GPUI and rendering.
- The same annotation can be resolved against the owning series' scale.
- Fixed marker rendering remains a separate reusable scene concern.
- Series lifecycle, mutable API notifications, and hit-test integration remain
  follow-up work.
