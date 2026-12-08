# ADR-0032: Deterministic numeric localization profiles

- Status: Accepted
- Date: 2026-12-08

## Context

The chart's numeric formatters accept explicit decimal and grouping symbols, but callers must currently construct the same policy independently for prices, percentages, and volumes. The next capability requires common locale presets and non-Western grouping patterns without coupling the chart crate to GPUI, host locale APIs, or a large internationalization runtime.

## Decision

- Introduce `LocaleProfile` with deterministic built-in profiles for `en-US`, `es-AR`, `es-ES`, `de-DE`, and `hi-IN`.
- Resolve explicit tags case-insensitively, accepting hyphens or underscores. Return `None` for unsupported tags; never silently choose a fallback.
- Extend `NumberFormat` to support independent primary and secondary grouping sizes while retaining the existing `new` constructor and its uniform-grouping semantics.
- Add `with_locale` to price, percentage, and volume formatters. Keep `with_number_format` as the lower-level override.
- Keep locale resolution at the application boundary. Do not read environment variables or operating-system settings inside the chart crate.
- Do not add ICU4X, CLDR, or another dependency for this bounded initial profile set.

## Consequences

- All numeric chart formatters can share a single deterministic locale policy.
- Indian-style 3/2 grouping is supported without special-case formatting code.
- Unsupported locales require an explicit caller decision, avoiding an invisible or incorrect fallback.
- Currency, date/time, localized digits, locale negotiation, and full CLDR behavior remain out of scope. A broader locale database can be evaluated later against concrete product requirements.

## References

- [Numeric localization specification](../specifications/number-localization.md).
- [Price formatting specification](../specifications/price-formatting.md).
- [Lightweight Charts v5.3.0 localization options](https://github.com/tradingview/lightweight-charts/blob/0bad38a070220e6315aa779bb80483fe97cf6d1b/src/model/localization-options.ts).
