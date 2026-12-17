# Versioned chart data change notifications

## Purpose

Provide renderer-neutral, revisioned notifications after successful data mutations so native renderers and derived-data consumers can update only the affected state. The chart model remains the owner of data publication and event ordering; it does not depend on GPUI or a rendering backend.

## Event contract

ChartModel::data_revision returns the current monotonic revision. data_changes_since(revision) returns all retained changes newer than the supplied cursor, the current revision, and a history_truncated flag.

Each ChartDataChange contains:
- a strictly increasing revision,
- a semantic kind: full replacement, incremental update, historical correction, truncation or series removal,
- the affected chart-owned series handles,
- an optional inclusive logical range covering all changed observations.
- an optional `domain_change_index` identifying the earliest newly inserted coordinate. It is deliberately separate from the changed logical range because a heterogeneous historical batch may also replace an older observation before its first insertion.

A successful batch operation emits exactly one event, not one event per series. Failed operations and empty batch updates do not advance the revision or emit notifications.

## Logical range semantics

- Full replacement and truncation conservatively report the complete post-mutation shared logical domain.
- Incremental updates report the minimum and maximum logical coordinates represented by the changed observations.
- Historical replacements report their exact changed coordinates. If any correction inserts a historical point, the range begins at the earliest changed coordinate and extends through the end of the new domain because later logical positions may shift.
- Series removal reports the remaining shared domain because removing a series can remove shared coordinates and change index mappings.
- Empty shared domains produce no logical range.

## Retention and recovery

The journal retains the latest 256 changes. Consumers keep their own revision cursor. If a requested cursor predates retained history, history_truncated is true; consumers must rebuild derived state from the current chart snapshot and resume at current_revision. The journal stores compact metadata only, never data buffers or callbacks, and therefore does not retain renderer resources or subscriber closures.

## Scope boundaries

This is a pull-based change journal, not yet a callback subscription bus. It establishes mutation semantics and deterministic ordering before callback identity, reentrant unsubscribe, dispatch snapshots and host-thread scheduling are introduced. Viewport compensation and renderer cache invalidation remain consumer responsibilities until the chart viewport and renderer integration layers are coordinated.

## Tests

tests/chart_data_change_events.rs covers full replacement, exact incremental ranges, historical insertion tail invalidation, one-event batch publication, failure rollback, bounded-history truncation, historical batch publication and tail truncation classification.
