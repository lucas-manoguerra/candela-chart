# ADR-0014: Horizontal fixed-edge constraints

- Status: Accepted
- Date: 2026-12-07

## Context

The viewport now enforces default data-derived scroll bounds, but some chart configurations require the first or latest data edge to remain fixed. Lightweight Charts v5.3.0 exposes fixLeftEdge and fixRightEdge and adjusts minimum spacing when both are enabled.

## Decision

Add HorizontalEdgeConstraints with two independent flags, both disabled by default. HorizontalViewport.set_edge_constraints applies the new policy transactionally.

When fixLeftEdge is enabled, derive the minimum right offset from the full visible slot count. When fixRightEdge is enabled, set the maximum right offset to zero. When both are enabled, derive minimum spacing from plot width divided by point count so the complete domain fits when possible.

Keep effective scroll bounds ordered. If the raw fixed-edge bounds conflict, collapse the effective interval to the upper bound, matching the upstream correction order. For a one-point domain, use half the plot width as the minimum spacing so Candela retains a non-empty visible logical range.

## Consequences

- First-edge and latest-edge scrolling can be constrained independently.
- Both flags together keep the complete domain visible when spacing options permit.
- Edge policy changes are atomic and revalidate spacing and offset.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
- [Horizontal viewport fixed-edge specification](../specifications/horizontal-viewport-edge-constraints.md).
