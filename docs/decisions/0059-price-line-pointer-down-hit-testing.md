# 0059: Integrate price-line collection hit testing with pointer capture

## Status

Accepted.

## Context

PriceLineCollection can select the topmost visible line at a chart-local pointer,
and PriceLineInputRouter can capture a selected handle. Frontends currently
need to compose these calls manually, which risks inconsistent plot geometry
or selection rules.

## Decision

Add PointerDownAt to PriceLineInputEvent. It carries the owning plot rectangle
and chart-local pointer. The router delegates selection to
PriceLineCollection::hit_test_in_plot and captures the returned handle. Empty
plot space and adjacent axis regions are ignored. Keep the explicit handle
PointerDown variant for frontends that already perform their own equivalent
hit testing.

## Consequences

- Hit testing and pointer capture use one consistent scale/transform snapshot.
- The topmost visible line is selected deterministically.
- Axis gutters and empty plot space cannot start a drag.
- Frontends retain control over chart-local pointer coordinates and geometry.
