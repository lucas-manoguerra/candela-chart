# ADR-0036: Coordinate automatic and manual price-scale state

- Status: Accepted
- Date: 2026-12-08

## Context

The library has independent, validated components for visible-source autoscaling (`PriceScaleAutoRangeCoordinator`) and renderer-independent manual pointer gestures (`PriceScaleInteraction`). Neither component owns the effective price range or prevents autoscale recalculation from replacing a user-selected range. UI-specific state must not be introduced into the scale primitives.

## Decision

Introduce `PriceScaleState` as a small renderer-independent orchestration boundary for one shared price scale.

- Keep the last automatic result inside `PriceScaleAutoRangeCoordinator` while storing manual overrides separately.
- Skip autoscale source traversal while manual mode is active.
- Transition to manual mode only after an explicit manual range or an accepted gesture start.
- Apply successful scroll/scale results as manual range overrides; keep gesture snapshot math inside `PriceScaleInteraction`.
- Require the supplied `PriceScale` geometry to match the current state range at gesture start and update time.
- Reset by cancelling gestures, clearing the manual override, and re-enabling autoscale while retaining the previous automatic result until the next calculation.
- Keep pointer routing, autoscale scheduling, range-to-geometry construction, invalidation, and rendering outside the state object.

## Consequences

Positive:
- Autoscale cannot overwrite an active manual range.
- Reset can restore the last automatic range without unnecessary initialization.
- The model/UI integration has one explicit state contract and can remain independent of GPUI.
- Stale render geometry cannot silently update the active manual range.

Trade-offs:
- The caller must rebuild `PriceScale` after applying each returned range before sending the next pointer update.
- The caller remains responsible for scheduling autoscale after reset and for applying returned ranges to rendering state.

## Alternatives considered

1. Merge gesture and autoscale logic into `PriceScaleAutoRangeCoordinator`: rejected because it combines source aggregation, retained autoscale results, and pointer lifecycle responsibilities.
2. Add mutable state to `PriceScale`: rejected because `PriceScale` is an immutable coordinate mapper and should remain cheap to copy and safe to share.
3. Put this state in the desktop/GPUI crate: rejected because the behavior is chart-domain state and should be reusable by other frontends.
