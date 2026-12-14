# 0057: Resolve topmost custom price-line hits within plot bounds

## Status

Accepted.

## Context

PriceLine::hit_test_in_plot constrains the pointer to the plot, but callers
still need to iterate a collection and decide which overlapping line should
receive pointer capture. Off-screen lines must not be selected just because
their tolerance reaches into the visible plot.

## Decision

Add PriceLineCollection::hit_test_in_plot. It resolves each visible line with
the owning series transform and checks candidates in reverse insertion order,
matching the painter's order. It returns the first hit handle.

Also require the original line coordinate itself to lie within the vertical
plot extent before applying pointer tolerance.

## Consequences

- Pointer-down can select the visually topmost overlapping line.
- Hidden and off-screen lines are not selectable.
- Axis gutters and neighboring areas remain excluded.
- Hit testing remains renderer-independent and uses existing scale mappings.
