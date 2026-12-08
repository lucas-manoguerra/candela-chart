use super::{LogarithmicFormula, PriceScaleMargins, PriceScaleMode, PriceScalePixelMargins};

/// Configuration shared by all series attached to one vertical price scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PriceScaleOptions {
    mode: PriceScaleMode,
    margins: PriceScaleMargins,
    inverted: bool,
    logarithmic_formula: Option<LogarithmicFormula>,
    source_margins: PriceScalePixelMargins,
}

impl PriceScaleOptions {
    /// Creates geometry and transform-mode options.
    pub fn new(mode: PriceScaleMode) -> Self {
        Self {
            mode,
            margins: PriceScaleMargins::default(),
            inverted: false,
            logarithmic_formula: None,
            source_margins: PriceScalePixelMargins::default(),
        }
    }

    /// Sets the logarithmic formula shared by every series on this scale.
    pub const fn with_logarithmic_formula(mut self, formula: LogarithmicFormula) -> Self {
        self.logarithmic_formula = Some(formula);
        self
    }

    /// Sets additional pixel margins contributed by visible data sources.
    pub const fn with_source_margins(mut self, margins: PriceScalePixelMargins) -> Self {
        self.source_margins = margins;
        self
    }

    /// Sets proportional top and bottom margins.
    pub const fn with_margins(mut self, margins: PriceScaleMargins) -> Self {
        self.margins = margins;
        self
    }

    /// Reverses the vertical direction of the scale.
    pub const fn with_inverted(mut self, inverted: bool) -> Self {
        self.inverted = inverted;
        self
    }

    /// Returns the transform mode shared by the scale's series.
    pub const fn mode(self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the shared logarithmic formula, when logarithmic mode is selected.
    pub const fn logarithmic_formula(self) -> Option<LogarithmicFormula> {
        self.logarithmic_formula
    }

    /// Returns the additional source-provided pixel margins.
    pub const fn source_margins(self) -> PriceScalePixelMargins {
        self.source_margins
    }

    /// Returns the proportional top and bottom margins.
    pub const fn margins(self) -> PriceScaleMargins {
        self.margins
    }

    /// Returns whether the vertical direction is inverted.
    pub const fn is_inverted(self) -> bool {
        self.inverted
    }
}
