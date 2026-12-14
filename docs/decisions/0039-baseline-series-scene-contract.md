# ADR-0039: Baseline series scene contract

- Status: Accepted
- Date: 2026-12-14

## Context

The renderer-neutral scene layer now supports scalar line and area series, scalar histograms, OHLC bars, and candlesticks. A baseline series is the next scalar-series contract needed to represent price or indicator observations with distinct positive and negative regions around a reference value.

Implementing this as an application or GPUI feature would couple chart semantics to a frontend and make crossing, clipping, and gap behavior difficult to test independently.

## Decision

Define baseline rendering as a renderer-neutral scene builder over the existing `SeriesBuffer`, `SeriesIndexMap`, horizontal transform, `PriceScale`, `PriceTransform`, pane plot, and scene primitives.

Classify observations against the raw baseline value, split every crossing into positive and negative polygons, clip all geometry to the plot, and draw the line above the fills. Whitespace observations break both paths. Scene mutation is transactional.

The exact public input contract, crossing rule, clipping requirements, error cases, and acceptance tests are specified in [Baseline series scene generation](../specifications/baseline-series.md).

## Consequences

- Baseline semantics can be tested without GPUI or a concrete renderer.
- Positive/negative classification remains correct under inverted scales because it uses raw values.
- The implementation can reuse existing scene primitives and scale contracts.
- Autoscale inclusion of the baseline remains an explicit caller policy.
- Gradient fills, stepped baselines, and backend-specific rendering remain outside this increment.
