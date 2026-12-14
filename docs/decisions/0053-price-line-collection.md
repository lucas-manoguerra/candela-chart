# 0053: Ordered custom price-line collection lifecycle

## Status

Accepted.

## Context

PriceLine defines one custom annotation, but a chart series or pane needs to
manage multiple annotations with predictable creation, lookup, replacement,
and removal semantics. Scene generation should not depend on hash-map order.

## Decision

Add PriceLineCollection with insertion-ordered storage and opaque stable
PriceLineHandle values. Handles are monotonically allocated and never reused
within a collection, including after clear. Optional user-facing PriceLine IDs
must be unique within the collection.

Expose insert, get, get_by_id, replace, remove, clear, and ordered iter. Replacing
a line preserves its handle and insertion position. Duplicate IDs fail without
mutating the collection. Keep storage as a Vec because custom price-line counts
are expected to be small; do not introduce a hash map without profiling evidence.

The collection is series/pane-local domain state. It does not own series data,
resolve scale coordinates, or notify a renderer.

## Consequences

- Multiple price lines can be managed independently.
- Stable handles prevent stale interaction references from accidentally
  resolving to a newly inserted line.
- Deterministic insertion order supports stable scene generation and tests.
- Duplicate external IDs are rejected consistently on insert and replace.
- No dependency or renderer coupling is introduced.
