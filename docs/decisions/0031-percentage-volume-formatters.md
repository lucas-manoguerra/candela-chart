# ADR-0031: Percentage, volume, and batch tick formatting

- Status: Accepted
- Date: 2026-12-08

## Context

Price labels have a renderer-independent formatter with explicit numeric symbols. The chart also needs percentage labels, compact volume labels, and a batch API for rendering a consistent set of tick marks. Lightweight Charts v5.3.0 provides public `PercentageFormatter`, `VolumeFormatter`, and `FormatterBase::formatTickmarks` behavior to use as a compatibility reference.

## Decision

- Add `PercentageFormatter` as a small wrapper around `PriceFormatter` with a 0.01 default movement and `%` suffix. Values are percentage points and are not multiplied by 100.
- Add `VolumeFormatter` with explicit 0–16 decimal precision, compact K/M/B suffixes, and T for larger values. Preserve the upstream K/M/B thresholds and carry rounding; T extends the same magnitude progression.
- Trim trailing fractional zeroes from compact volume labels and preserve an ASCII minus sign for negative volume values.
- Add `format_tickmarks` to price, percentage, and volume formatters. Preserve order and apply the already-configured formatter uniformly, matching the upstream map-over-values contract. Do not silently infer precision from a batch.
- Reuse `NumberFormat` and `PriceFormatError`; add no dependencies and keep all formatters independent of rendering and GPUI.

## Consequences

- Percentage and volume axis labels can be formatted without renderer-specific logic.
- Batch formatting provides a stable, shared precision policy and deterministic error propagation.
- Locale resolution, CLDR grouping, currency formatting, adaptive precision selection, and axis collision management remain separate concerns.
- The T suffix is a documented extension beyond the upstream v5.3.0 B suffix.

## References

- [Lightweight Charts v5.3.0 percentage formatter](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/formatters/percentage-formatter.ts).
- [Lightweight Charts v5.3.0 volume formatter](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/formatters/volume-formatter.ts).
- [Lightweight Charts v5.3.0 formatter base](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/formatters/formatter-base.ts).
- [Price formatting specification](../specifications/price-formatting.md).
