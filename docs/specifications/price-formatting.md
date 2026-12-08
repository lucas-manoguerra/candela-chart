# Price formatting

`candela_chart::formatting` provides renderer-independent numeric formatting for chart price labels. It is intentionally separate from price-scale transforms, tick generation, and exact monetary/accounting arithmetic.

## PriceFormatter

Create a formatter with the smallest supported price movement:

```rust
use candela_chart::formatting::{NumberFormat, PriceFormatter};

let number_format = NumberFormat::new(',', Some('.'), 3)?;
let formatter = PriceFormatter::new(0.05)?
    .with_precision(3)?
    .with_number_format(number_format);

assert_eq!(formatter.format(1_234.56)?, "1.234,550");
# Ok::<(), Box<dyn std::error::Error>>(())
```

`min_move` is expressed in raw price units. Automatic precision is derived from its decimal representation, up to 16 fractional digits. Formatting rounds to the nearest minimum-movement multiple before producing fixed-width decimal output. An explicit precision may add trailing zeroes but cannot hide digits required to represent the minimum movement.

Negative values use the Unicode minus sign (U+2212), matching the chart reference's price-label convention. Non-finite inputs and invalid configuration return `PriceFormatError` rather than emitting ambiguous labels.

For magnitudes where the `f64` input cannot resolve individual minimum-movement steps (or the quotient would overflow), the formatter preserves the finite input instead of manufacturing precision through an overflowing intermediate. The resulting decimal string still uses the configured precision.

## NumberFormat

`NumberFormat` configures the decimal separator, optional integer grouping separator, and group width. For example, `('.', Some(','), 3)` renders `1234567.8` as `1,234,567.80`; `(',', Some('.'), 3)` renders it as `1.234.567,80`.

This is a symbol-level formatting policy, not a locale engine. Locale identifiers, CLDR rules, currency symbols, non-Western grouping patterns, and user-preference resolution belong to a later localization layer. The formatter has no dependency on GPUI or operating-system locale APIs.

## Precision and financial correctness

- `min_move` must be finite and greater than zero.
- Automatic precision supports at most 16 decimal places; smaller movements return `UnsupportedMinMovePrecision`.
- Explicit precision is limited to 0–16 and must be at least the automatic precision.
- The formatter uses `f64` because it formats chart values. It is not an accounting primitive and must not be used to calculate order quantities, execution prices, balances, or P&L.
- Exact decimal financial-domain values belong to the Candela desktop application and should be converted to chart values only at the chart boundary.

## Compatibility reference

Behavior was checked against the public formatter contract and regression cases in TradingView Lightweight Charts v5.3.0, pinned at commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`. The Rust implementation is independently authored; no upstream source code is copied. The upstream project is Apache-2.0 licensed.

## Tests

`tests/price_formatting.rs` covers inferred precision, minimum-movement rounding (including steps greater than one), explicit precision, grouping and decimal separators, negative and zero values, non-finite rejection, large finite magnitudes, invalid configuration, and property-generated finite prices.
