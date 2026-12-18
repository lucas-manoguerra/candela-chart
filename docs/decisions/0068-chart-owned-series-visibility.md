# ADR-0068: Chart-owned series visibility

- Status: Accepted
- Date: 2026-12-18

## Context

Series visibility is observable chart state in Lightweight Charts. Keeping it only in the renderer makes autoscaling and other chart behavior dependent on a potentially stale frame snapshot. It also prevents the chart model from providing a stable ordered list of visible series to renderers and interaction layers.

## Decision

Store a visibility flag in each chart-owned `SeriesDefinition`, defaulting to visible. Expose typed read/write methods and a visible-series iterator that preserves the chart's current series order.

The chart model remains authoritative during price autoscaling: the renderer's visible-handle snapshot is validated and intersected with chart-owned visibility. Existing autoscale cache membership then naturally invalidates only scales whose visible series set changed.

Visibility is not a data mutation. It does not advance the data-change revision, alter the shared time domain, detach the series, or clear its data.

## Consequences

- Renderer and chart behavior share one authoritative visibility state.
- Hidden series are excluded from autoscaling even when a stale renderer snapshot includes them.
- Showing a series again reuses its latest retained data and triggers autoscale through membership change.
- Drawing, hit testing, markers, and other visibility-dependent behavior can consume the same ordered visible-series contract in later integration work.
- The renderer still owns actual frame preparation and viewport culling.
