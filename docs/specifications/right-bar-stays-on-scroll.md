# Right-bar-stays-on-scroll zoom policy

## Scope

HorizontalViewport exposes the v5.3.0 rightBarStaysOnScroll option. It controls whether zoom applies cursor-anchor correction or retains the current right-offset policy.

The option defaults to false.

## API

- set_right_bar_stays_on_scroll(enabled) changes the policy.
- right_bar_stays_on_scroll() returns the active setting.
- zoom(zoom_point, scale) applies the option-aware zoom behavior.
- zoom_about(anchor, range_factor) remains an explicit cursor-anchored operation and is not affected by the option.

The scale argument follows the v5.3.0 convention: each unit changes bar spacing by one tenth of its current value. Positive values zoom in; negative values zoom out. Non-finite values are rejected.

## Behavior

When rightBarStaysOnScroll is false, zoom preserves the logical coordinate beneath zoom_point by correcting the right offset after changing spacing.

When rightBarStaysOnScroll is true, zoom skips cursor-anchor correction and changes spacing through set_bar_spacing:
- Bars mode retains the current bar-based right offset.
- Pixels mode retains the current pixel distance.
- Active spacing, data-bound, and fixed-edge constraints still apply.

The option does not promise that an arbitrary hovered data point remains at an identical screen coordinate. It selects the upstream right-offset behavior instead of cursor anchoring.

## Boundaries

This is a viewport state transition only. Pointer gesture lifecycle, animation, kinetic scrolling, and GPUI event integration remain separate work.

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, method zoom and setBarSpacing.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
