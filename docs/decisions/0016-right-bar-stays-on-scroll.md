# ADR-0016: Right-bar-stays-on-scroll zoom policy

- Status: Accepted
- Date: 2026-12-08

## Context

The viewport supports cursor-anchored zoom and bar/pixel right-offset modes. Lightweight Charts v5.3.0 adds rightBarStaysOnScroll, which changes whether zoom restores the logical coordinate beneath the zoom point.

Its zoom operation changes bar spacing first. When the option is disabled, it corrects the right offset to preserve the zoom-point logical coordinate. When enabled, it leaves the right-offset behavior to setBarSpacing.

## Decision

Add a false-by-default right_bar_stays_on_scroll setting and an option-aware zoom(zoom_point, scale) operation.

- Disabled: calculate the constrained new spacing and use cursor-anchored zoom.
- Enabled: change spacing without cursor-anchor correction. Bar mode retains the current bar offset; pixel mode preserves the current pixel distance.

Keep zoom_about as an explicit cursor-anchored primitive independent of the setting. Use the v5.3.0 scale convention where one scale unit changes spacing by one tenth of its current value.

## Consequences

- The upstream zoom policy is available without coupling viewport state to gestures or GPUI.
- Existing cursor-anchored zoom remains the default.
- Fixed-edge, data-bound, and bar-spacing constraints apply in both modes.
- No new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
- [Right-bar-stays-on-scroll specification](../specifications/right-bar-stays-on-scroll.md).
