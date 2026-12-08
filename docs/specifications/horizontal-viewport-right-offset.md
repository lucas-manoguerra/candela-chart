# Horizontal viewport right-offset modes

## Scope

The viewport supports a right margin measured either in bar widths or in pixels. RightOffsetMode records the configured mode:

- Bars(value): a margin measured in bar widths
- Pixels(value): a fixed pixel margin used when fitting content

The default mode is Bars(initial_right_offset).

## API

- set_right_offset_bars(value) selects bar-based mode and sets the right offset.
- set_right_offset_pixels(value) selects pixel-based mode and converts the pixel margin to bar widths using the current spacing.
- right_offset_mode() returns the configured mode.
- set_bar_spacing(value) changes spacing while preserving the bar margin in Bars mode or the current pixel distance in Pixels mode.

All configured offsets must be finite. Pixel values may be negative; data-derived and fixed-edge bounds still apply.

## Fit-content behavior

In Bars mode, fit_content(last_index, right_offset_bars) includes the supplied bar margin in the requested logical interval.

In Pixels mode, the configured pixel margin takes precedence and the right_offset_bars argument is ignored. For point_count = last_index + 1:

bar_spacing = (plot_width - right_offset_pixels) / point_count

right_offset = right_offset_pixels / bar_spacing

Spacing constraints and scroll bounds may adjust the requested values. The method returns the actual visible logical range.

## Spacing changes

When set_bar_spacing changes spacing in Pixels mode, the current pixel distance is preserved:

right_offset' = right_offset * old_bar_spacing / new_bar_spacing

The current offset is used, not necessarily the configured Pixels value. This matters after panning or setting an explicit visible range. In Bars mode, the right offset remains unchanged.

The viewport's resize operation follows its separate lock-visible-range policy: it changes spacing directly and then corrects scroll bounds. It does not independently restore the configured pixel margin.

## Range and interaction semantics

- set_visible_range uses the explicit logical interval and does not apply the configured default pixel margin.
- Pan and zoom update the actual right offset but retain the configured mode. The option-aware zoom behavior is specified in [right-bar-stays-on-scroll](right-bar-stays-on-scroll.md).
- A later set_bar_spacing in Pixels mode preserves the current pixel distance.
- fit_content in Pixels mode reapplies the configured pixel margin.
- Edge and data-derived scroll bounds take precedence over the requested offset.

## References

- Lightweight Charts v5.3.0 pinned source: time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b, particularly setVisibleRange, fitContent, setBarSpacing, and setWidth.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
