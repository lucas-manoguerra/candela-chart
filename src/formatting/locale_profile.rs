use super::NumberFormat;

/// A deterministic, built-in numeric localization profile.
///
/// Profiles cover number symbols and integer grouping only. They do not imply
/// localized currency, date/time, collation, or grammatical formatting.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum LocaleProfile {
    /// English (United States): `1,234,567.89`.
    #[default]
    EnUs,
    /// Spanish (Argentina): `1.234.567,89`.
    EsAr,
    /// Spanish (Spain): `1.234.567,89`.
    EsEs,
    /// German (Germany): `1.234.567,89`.
    DeDe,
    /// Hindi (India): `12,34,567.89`.
    HiIn,
}

impl LocaleProfile {
    /// Resolves a supported BCP 47-style locale tag, case-insensitively.
    ///
    /// Underscores are accepted as separators for common system locale names.
    /// Unsupported tags return `None`; no implicit fallback is performed.
    pub fn from_tag(tag: &str) -> Option<Self> {
        let normalized = tag.trim().replace('_', "-").to_ascii_lowercase();
        match normalized.as_str() {
            "en-us" => Some(Self::EnUs),
            "es-ar" => Some(Self::EsAr),
            "es-es" => Some(Self::EsEs),
            "de-de" => Some(Self::DeDe),
            "hi-in" => Some(Self::HiIn),
            _ => None,
        }
    }

    /// Returns the canonical locale tag for this profile.
    pub const fn tag(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::EsAr => "es-AR",
            Self::EsEs => "es-ES",
            Self::DeDe => "de-DE",
            Self::HiIn => "hi-IN",
        }
    }

    /// Returns the deterministic numeric symbols and grouping policy.
    pub fn number_format(self) -> NumberFormat {
        let (decimal, grouping, primary, secondary) = match self {
            Self::EnUs | Self::HiIn => {
                ('.', ',', 3, if matches!(self, Self::HiIn) { 2 } else { 3 })
            }
            Self::EsAr | Self::EsEs | Self::DeDe => (',', '.', 3, 3),
        };
        NumberFormat::new_with_grouping_sizes(decimal, Some(grouping), primary, secondary)
            .expect("built-in locale profiles have valid numeric symbols")
    }
}
