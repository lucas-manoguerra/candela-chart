# ADR-0015: Pixel-based horizontal right offset

- Status: Accepted
- Date: 2026-12-07

## Context

The horizontal viewport initially represented its right margin only in bar widths. Lightweight Charts v5.3.0 also supports rightOffsetPixels, which takes priority over rightOffset during fit-content and maintains the current pixel distance when bar spacing changes.

## Decision

Add RightOffsetMode with Bars and Pixels variants. The viewport defaults to Bars(initial_right_offset) and exposes explicit setters for each mode.

In Pixels mode:
- fit_content derives spacing from (plot_width - pixels) / point_count and right_offset from pixels / bar_spacing.
- set_bar_spacing preserves the current pixel distance using current_right_offset * old_spacing / new_spacing.
- fit_content ignores its bar-margin argument because the configured pixel margin takes precedence.

Explicit visible-range replacement remains authoritative and does not apply the configured default margin. Pan and zoom update the actual offset while retaining the configured mode. Scroll and fixed-edge bounds may correct the resulting offset.

## Consequences

- Pixel and bar margins are explicit, typed modes.
- Pixel-based fit-content works independently of current bar spacing.
- Bar-spacing changes preserve the current pixel distance in Pixels mode.
- Resize continues to follow the separate lock-visible-range behavior and does not reapply the configured pixel margin.
- Non-finite pixel margins are rejected; no new dependencies are required.

## References

- Lightweight Charts v5.3.0 pinned source: src/model/time-scale.ts at commit 0bad38a070220e6315aa779bb80483fe97cf6d1b.
- Lightweight Charts v5.3.0 HorzScaleOptions documentation.
- [Horizontal viewport right-offset specification](../specifications/horizontal-viewport-right-offset.md).
