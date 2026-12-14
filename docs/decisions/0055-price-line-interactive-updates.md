# 0055: Update custom price lines from plot coordinates

## Status

Accepted.

## Context

Custom price lines need a domain-level update operation for interactive movement.
Replacing the whole PriceLine to change its price risks losing its style,
visibility, title, and identity. A pointer coordinate must also be converted
through the owning series transform to preserve percentage/indexed semantics.

## Decision

Add PriceLine::set_price, which validates finiteness before mutating only the
raw price. Add PriceLineCollection::set_price by stable handle and
set_price_from_coordinate, which converts through PriceScale::coordinate_to_price
using the owning PriceTransform before committing.

Missing handles return None. Conversion and validation errors leave existing
state unchanged. Pointer capture, drag gestures, and renderer invalidation
remain frontend responsibilities.

## Consequences

- Interactive price updates preserve all non-price options and stable identity.
- Coordinate-to-price conversion is consistent with rendering transforms.
- Updates are transactional on invalid values and scale/transform mismatches.
- No renderer or platform dependency is introduced.
