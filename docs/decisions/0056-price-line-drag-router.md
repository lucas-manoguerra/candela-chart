# 0056: Route pointer-captured custom price-line drags

## Status

Accepted.

## Context

PriceLineCollection can update a line from a plot-local coordinate while
preserving its stable handle and visual options. Interactive movement still
needs deterministic pointer ownership and cancellation semantics independent
of GPUI or any other frontend.

## Decision

Add PriceLineInputRouter with pointer-down, move, up, and cancel events.
Pointer-down receives the handle selected by frontend plot hit testing and
captures only an existing visible line. Matching pointer moves convert
coordinates through the owning PriceScale and PriceTransform. Other pointer
IDs are ignored.

Pointer-up commits the current price. Pointer cancellation and explicit router
cancellation restore the original raw price. If the captured line is removed,
the router releases stale capture. Scale conversion errors leave the line
unchanged and retain capture so a later valid move can continue.

## Consequences

- Drag lifecycle and pointer capture are testable without a UI framework.
- Percentage/indexed/logarithmic series use their owning transforms.
- Cancellation restores the original domain value.
- The frontend still owns hit testing, window capture, and redraw scheduling.
