# Series visibility invalidation

## Purpose

Chart-owned series visibility changes affect rendering, autoscaling, grid labels and crosshair candidate sets without changing observations or the shared time domain. Renderers need an incremental cursor independent of the data-change journal.

## Contract

- `ChartModel::visibility_revision()` returns a monotonically increasing semantic visibility revision.
- `ChartModel::visibility_changes_since(revision)` returns the bounded transition journal after that cursor.
- Each transition records its revision, stable chart-local series handle and resulting visibility value.
- Repeated assignment to the current value is a no-op and consumes no revision.
- Visibility revisions are independent of data revisions.
- The journal is bounded to 256 transitions. A cursor older than retained history is marked truncated.
- Revision exhaustion is reported as `ChartError::VisibilityRevisionExhausted`; series state remains unchanged.
- Series removal remains covered by the data/lifecycle invalidation path.

## Renderer invalidation

`ChartVisibilityInvalidation::from_visibility_changes` coalesces transitions into an incremental work plan:

- Rebuild geometry for affected series only.
- Recalculate price scales and dependent grid labels.
- Refresh crosshair candidates and data presentation.
- Do not rebuild the time scale: hidden series retain their observations and shared-domain membership.
- Preserve first-seen handle order while deduplicating repeated transitions.

When history is truncated, request a conservative full geometry, price-scale, grid and crosshair rebuild. The time scale remains valid because visibility never changes the shared time domain.

## Integration

A frontend stores `visibility_revision()` alongside its render cursor, polls `visibility_changes_since(cursor)`, converts the result to a `ChartVisibilityInvalidation`, applies the requested work, and advances its cursor only after successful application. Data and visibility cursors remain separate.
