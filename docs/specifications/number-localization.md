# Numeric localization

`candela_chart::formatting` provides deterministic numeric localization profiles for chart labels. The first implementation deliberately supports a small, explicit set of locale conventions rather than depending on host operating-system settings or claiming complete CLDR/ICU coverage.

## Built-in profiles

| Profile | Decimal | Grouping | Integer grouping pattern | Example |
|---|---:|---:|---:|---:|
| `en-US` | `.` | `,` | 3-3 | `1,234,567.89` |
| `es-AR` | `,` | `.` | 3-3 | `1.234.567,89` |
| `es-ES` | `,` | `.` | 3-3 | `1.234.567,89` |
| `de-DE` | `,` | `.` | 3-3 | `1.234.567,89` |
| `hi-IN` | `.` | `,` | 3-2 | `12,34,567.89` |

`LocaleProfile::from_tag` accepts these tags case-insensitively and accepts `_` as a separator (`es_AR`). It returns `None` for unsupported tags. There is no implicit fallback: the application decides whether an unsupported system locale should use a user preference or an explicit default. `LocaleProfile::default()` is `en-US`. Formatter constructors retain their existing symbol-only defaults; applying a profile is always explicit through `with_locale`.

These are numeric symbol/grouping profiles only. They do not format currencies, dates, times, percentages with locale-specific spacing, localized digits, or language-specific compact suffixes. `K`, `M`, `B`, and `T` remain the chart volume formatter's stable suffixes.

## Applying a profile

All built-in formatters accept the same profile through `with_locale`:

```rust
use candela_chart::formatting::{
    LocaleProfile, PercentageFormatter, PriceFormatter, VolumeFormatter,
};

let locale = LocaleProfile::EsAr;
let price = PriceFormatter::new(0.01)?.with_locale(locale);
let percentage = PercentageFormatter::new().with_locale(locale);
let volume = VolumeFormatter::new(3)?.with_locale(locale);

assert_eq!(price.format(1_234.5)?, "1.234,50");
assert_eq!(percentage.format(1_234.5)?, "1.234,50%");
assert_eq!(volume.format(5_500.0)?, "5,5K");
# Ok::<(), Box<dyn std::error::Error>>(())
```

`with_number_format` remains available and takes precedence when called after `with_locale`. This preserves the existing explicit-symbol API and allows callers to override one profile without inventing a locale tag.

## Grouping patterns

`NumberFormat::new` retains its original uniform grouping behavior. `NumberFormat::new_with_grouping_sizes` adds separate primary and secondary group widths. The primary group is the digits nearest the decimal separator; the secondary width repeats to the left. For example, primary `3` and secondary `2` render `123456789` as `12,34,56,789`.

Both group sizes must be in `1..=9`. Separators must be distinct, non-digit characters, and cannot be plus or minus signs. When grouping is disabled, the grouping widths have no effect.

## Scope and evolution

Profiles are immutable constants represented by `LocaleProfile`; they introduce no locale database, global state, environment lookup, or new runtime dependency. This is appropriate for the initial supported set and predictable chart rendering. Full locale negotiation, CLDR data, currency metadata, localized digits, plural rules, and ICU integration remain deferred until broader product requirements justify their binary-size and maintenance costs.

The application should resolve the user's locale once at its boundary, select a supported profile or an explicit fallback policy, and pass that value into chart formatters. The chart crate does not inspect the host locale.

## Tests

`tests/locale_formatting.rs` covers tag normalization, unsupported tags, the four requested Western profiles, Indian 3/2 grouping, explicit custom grouping, validation, backward-compatible uniform grouping, and consistent integration across price, percentage, and volume formatters.
