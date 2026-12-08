# Manual price-scale interactions

`candela_chart::scale::PriceScaleInteraction` models the stateful vertical gestures used to manually scroll and scale a price axis. It is renderer-independent and does not mutate `PriceScale`; each update returns a validated `PriceScaleRange` for the chart model to apply.

## Ownership and lifecycle

The interaction controller owns at most one gesture snapshot at a time. A scroll or scale gesture captures the initial logical range and pointer coordinate. Every subsequent update is derived from that range snapshot rather than from the previous frame, preventing frame-rate-dependent drift and accumulated floating-point error. Current scale geometry (internal height, inversion, or total height) is read on each update so a resize or option change during a gesture follows the upstream behavior.

The controller does not own autoscale state, chart invalidation, pointer capture, or rendering. The caller must:

- Pass the current autoscale state to `start_scroll`; scrolling is rejected while autoscale is enabled.
- Apply each returned range to the chart model and rebuild the immutable `PriceScale` used for coordinate mapping.
- Disable autoscale when a scale update is first applied, matching the upstream manual-scaling behavior.
- Call the matching `end_scroll` or `end_scale` on gesture completion, or `cancel` when the gesture is aborted.

A second gesture cannot start while one is active. Ending a gesture of the wrong kind leaves the active snapshot untouched.

## Vertical scrolling

For a starting pointer coordinate `y0` and current coordinate `y`, the logical price movement per pixel is:

\[
q = \frac{R_{max} - R_{min}}{H_i - 1}
\]

where `H_i` is the scale's internal height after proportional and source pixel margins. The range shift is:

\[
\Delta p = (y-y_0)q
\]

For inverted scales, the current scale's inversion setting reverses the pixel delta. The new range is the original range shifted by `Delta p`. The operation is rejected if the resulting range is non-finite or no longer strictly increasing.

## Vertical scaling

Percentage and indexed-to-100 modes do not support manual axis scaling. The current mode is checked on every update, so changing to either mode during an active gesture pauses scaling. For other modes, the controller captures the inverted pointer position `s = H - y0`. For a current pointer coordinate `y`, it computes:

\[
c = \max\left(0.1, \frac{s + 0.2(H-1)}{\max(0,H-y) + 0.2(H-1)}\right)
\]

The original range is scaled around its center by `c`. The 0.1 minimum coefficient prevents an unbounded single-gesture zoom-in. The scale gesture uses total scale height, while scrolling uses internal height; this distinction matches the pinned upstream implementation.

## Error and allocation behavior

All range updates pass through `PriceScaleRange::new`, preserving finite, strictly increasing endpoints. Failed updates do not mutate the stored gesture snapshot, so a later valid pointer update can still succeed. The controller stores a small copyable enum and does not allocate during gesture updates.

## Tests

`tests/price_scale_interaction.rs` covers inactive calls, autoscale gating, snapshot-based scrolling, inversion, gesture exclusivity and lifecycle, centered scaling, unsupported modes, the minimum zoom coefficient, cancellation, and overflow rejection.

## Reference

Behavior was checked against Lightweight Charts v5.3.0 at commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`, specifically `PriceScale.startScale`, `scaleTo`, `startScroll`, `scrollTo`, `endScale`, and `endScroll` in [`src/model/price-scale.ts`](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/price-scale.ts). This is a behavioral reference; Candela's implementation is independently authored.
