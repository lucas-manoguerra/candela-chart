# ADR-0030: Renderer-independent price formatting

- Status: Accepted
- Date: 2026-12-08

## Context

Price tick generation now produces logical price marks and plot-local coordinates, but labels need a separate formatting policy. Formatting must honor each instrument's minimum price movement, support an explicit precision override, and allow decimal/grouping symbols without coupling the chart library to a desktop UI or host locale.

The functional reference is the public price formatter behavior in TradingView Lightweight Charts v5.3.0 (commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`). The upstream regression suite specifically covers minimum movements of one and greater, including the truncation bug fixed in v5.3.0. The implementation here is independently authored.

## Decision

- Introduce a top-level `formatting` module, separate from scale math and rendering.
- Implement `PriceFormatter` using a positive finite raw-price `min_move`; infer the required decimal precision up to 16 places.
- Round to the nearest minimum-movement multiple before formatting. Explicit precision can add trailing zeroes but cannot be less than the precision required by `min_move`.
- Reject non-finite values and invalid options with typed `PriceFormatError` values.
- Implement `NumberFormat` as an explicit decimal/grouping symbol policy. Do not add a locale/CLDR dependency or consult OS locale APIs at this layer.
- Keep chart display values as `f64`; exact money, execution, and accounting calculations remain in the desktop financial domain.
- Do not copy upstream implementation code. Use documented behavior and regression cases as compatibility references.

## Consequences

- Price label formatting can be tested and evolved independently from scale transforms, tick marks, and GPUI.
- The API supports common decimal movements and grouping conventions without a new dependency.
- Decimal movements requiring more than 16 places are rejected for now. An explicit integer `base` mode can be considered separately for extreme tick sizes.
- Locale resolution, percentage formatting, compact volume formatting, and context-aware batch tick-label precision remain separate follow-up work.

## References

- [Lightweight Charts v5.3.0 price formatter](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/formatters/price-formatter.ts).
- [Lightweight Charts v5.3.0 formatter regression tests](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/tests/unittests/formatters.spec.ts).
- [Price formatting specification](../specifications/price-formatting.md).
