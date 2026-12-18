# ADR-0069: Independent series visibility invalidation journal

- Status: Accepted
- Date: 2026-12-18

## Context

Series visibility is chart-owned semantic state, but changing it does not mutate series data. Reusing the data revision would incorrectly couple render invalidation to observation history and would pollute data/autoscale change semantics. A renderer still needs a bounded, incremental way to discover visibility transitions.

## Decision

Maintain a separate monotonically increasing visibility revision and bounded transition journal in `ChartModel`. A transition is recorded only when the requested visibility differs from the current value. Expose a cursor query that reports whether history was truncated.

Translate the batch into a renderer-neutral `ChartVisibilityInvalidation`. Affected series geometry, price scales, grid labels and crosshair candidates are refreshed. Time-scale geometry is not invalidated because hiding a series does not remove its observations from the shared time domain.

If the bounded journal no longer covers a renderer cursor, request a conservative rebuild of all series geometry and visibility-dependent axes/interactions.

## Consequences

- Data revisions remain exclusively about data mutations.
- Renderers can independently acknowledge data and visibility cursors.
- Repeated visibility assignments are cheap no-ops.
- Bounded memory prevents unbounded event growth.
- Revision overflow is an explicit typed error and does not partially mutate series state.
