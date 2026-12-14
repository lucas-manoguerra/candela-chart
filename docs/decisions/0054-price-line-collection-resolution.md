# 0054: Resolve custom price-line collections through one series transform

## Status

Accepted.

## Context

A series-owned PriceLineCollection may contain multiple annotations. Frontends
need each line's plot-local coordinate and stable identity while preserving
collection order. Duplicating the scale/transform mapping loop across frontends
would invite inconsistent behavior for percentage and indexed series sharing a
scale.

## Decision

Add PriceLineCollection::resolve(scale, transform), returning borrowed
ResolvedPriceLine entries containing the stable handle, source PriceLine
reference, and resolved PriceCoordinate. Resolve all entries using the same
owning series transform and shared scale. Return an error rather than a partial
result if any mapping fails.

## Consequences

- Bulk coordinate mapping is consistent with PriceLine::coordinate.
- Handles and insertion order remain available for rendering and hit testing.
- Resolved values borrow source annotations and cannot outlive the collection.
- Pixel coordinates are recalculated and are not persisted.
- No renderer dependency or additional allocation beyond the result vector is introduced.
