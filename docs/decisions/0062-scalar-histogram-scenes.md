# 0062: Generate renderer-neutral scalar histogram scenes

## Status

Accepted.

## Context

Volume and other scalar chart series share a common rendering shape: one
vertical bar per logical time slot, extending from a configurable baseline to
the observation value. The chart crate already provides validated finite
values, shared time-domain indices, horizontal transforms, price-scale
transforms, and renderer-neutral rectangles.

## Decision

Add HistogramSceneBuilder for SeriesBuffer<FiniteValue>. It consumes the
series index map, horizontal transform, value scale, owning transform, raw
baseline, and positive/negative paint. It skips whitespace and baseline-equal
values, clips bars to the plot, and appends transactionally.

## Consequences

- Volume-style histograms and positive/negative scalar histograms can be rendered.
- Shared time-domain and scale-transform semantics are reused.
- No volume-specific semantic constraints are imposed on generic finite values.
- A dedicated non-negative Volume value type remains a separate data-model task.
