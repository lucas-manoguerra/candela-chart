/// Mathematical representation used by a vertical price scale.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PriceScaleMode {
    /// Raw prices with a linear coordinate transform.
    #[default]
    Normal,
    /// Signed logarithmic transform with the v5.3.0 compatibility offsets.
    Logarithmic,
    /// Percentage change relative to the configured base value.
    Percentage,
    /// Relative performance indexed so the base value is 100.
    IndexedTo100,
}
