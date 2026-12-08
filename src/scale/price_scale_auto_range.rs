use super::{
    LogarithmicFormula, PriceRangeAccumulator, PriceRangeBounds, PriceScaleError, PriceScaleMode,
    PriceScaleOptions, PriceScalePixelMargins, PriceScaleRange, PriceScaleRangeBounds,
    PriceScaleSourceRange, PriceTransform,
};

const LOG_RELATIVE_EXTENSION: f64 = 1.0e-8;
const LINEAR_RELATIVE_EXTENSION: f64 = 1.0e-14;

/// Computes a shared logical range from visible per-series raw-price bounds.
pub struct PriceScaleAutoRange;

impl PriceScaleAutoRange {
    pub(crate) fn validate_options(
        min_move: f64,
        edge_mark_padding: f64,
    ) -> Result<(), PriceScaleError> {
        validate_min_move(min_move)?;
        if !edge_mark_padding.is_finite() || edge_mark_padding < 0.0 {
            return Err(PriceScaleError::InvalidEdgeMarkPadding);
        }
        PriceScalePixelMargins::new(edge_mark_padding, edge_mark_padding)?;
        Ok(())
    }

    /// Aggregates source ranges, mode-specific transforms, and pixel margins.
    ///
    /// min_move is expressed in raw-price units for Logarithmic mode and in
    /// transformed logical units for all other modes. Sources must already be
    /// filtered to the visible interval and must exclude invisible series.
    pub fn calculate(
        mode: PriceScaleMode,
        sources: &[PriceScaleSourceRange],
        min_move: f64,
        edge_mark_padding: f64,
    ) -> Result<Option<PriceScaleAutoRangeResult>, PriceScaleError> {
        Self::validate_options(min_move, edge_mark_padding)?;
        let edge_margins = PriceScalePixelMargins::new(edge_mark_padding, edge_mark_padding)?;

        if sources.is_empty() {
            return Ok(None);
        }

        let mut raw_accumulator = PriceRangeAccumulator::default();
        let mut source_margins = edge_margins;
        for source in sources {
            raw_accumulator.include_bounds(source.bounds())?;
            source_margins = source_margins.merge(source.margins());
        }
        let raw_bounds = raw_accumulator
            .finish()
            .ok_or(PriceScaleError::NonFiniteResult)?;

        let mut logarithmic_formula = if mode == PriceScaleMode::Logarithmic {
            Some(LogarithmicFormula::for_range(raw_bounds))
        } else {
            None
        };

        let mut logical_bounds: Option<PriceScaleRangeBounds> = None;
        for source in sources {
            let transform = transform_for_source(mode, source.base_value(), logarithmic_formula)?;
            let transformed = transform.transform_bounds(source.bounds())?;
            logical_bounds = Some(match logical_bounds {
                Some(current) => current.merge(transformed)?,
                None => transformed,
            });
        }
        let mut logical_bounds = logical_bounds.ok_or(PriceScaleError::NonFiniteResult)?;

        if logical_bounds.is_degenerate() {
            if let Some(formula) = logarithmic_formula {
                let transform = PriceTransform::logarithmic(formula);
                let raw_price = transform.from_logical(logical_bounds.min())?;
                let extension =
                    extension_amount(min_move, raw_price.abs(), LOG_RELATIVE_EXTENSION)?;
                let expanded_raw =
                    PriceRangeBounds::new(raw_price - extension, raw_price + extension)?;
                let updated_formula = LogarithmicFormula::for_range(expanded_raw);
                logical_bounds =
                    PriceTransform::logarithmic(updated_formula).transform_bounds(expanded_raw)?;
                logarithmic_formula = Some(updated_formula);
            } else {
                let extension = extension_amount(
                    min_move,
                    logical_bounds.min().abs(),
                    LINEAR_RELATIVE_EXTENSION,
                )?;
                logical_bounds = PriceScaleRangeBounds::new(
                    logical_bounds.min() - extension,
                    logical_bounds.max() + extension,
                )?;
            }
        }

        Ok(Some(PriceScaleAutoRangeResult {
            mode,
            range: PriceScaleRange::from_bounds(logical_bounds)?,
            logarithmic_formula,
            source_margins,
        }))
    }
}

/// Result of mode-aware aggregation for one shared price scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceScaleAutoRangeResult {
    mode: PriceScaleMode,
    range: PriceScaleRange,
    logarithmic_formula: Option<LogarithmicFormula>,
    source_margins: PriceScalePixelMargins,
}

impl PriceScaleAutoRangeResult {
    /// Creates the default empty-scale range used before any visible data exists.
    ///
    /// Lightweight Charts v5.3.0 initializes an unset price range to [-0.5, 0.5].
    /// Existing ranges are retained by PriceScaleAutoRangeCoordinator when a
    /// recalculation has no visible source contributions.
    pub fn default_for_mode(mode: PriceScaleMode) -> Result<Self, PriceScaleError> {
        let bounds = PriceRangeBounds::new(-0.5, 0.5)?;
        let range = PriceScaleRange::new(-0.5, 0.5)?;
        let logarithmic_formula =
            (mode == PriceScaleMode::Logarithmic).then(|| LogarithmicFormula::for_range(bounds));

        Ok(Self {
            mode,
            range,
            logarithmic_formula,
            source_margins: PriceScalePixelMargins::default(),
        })
    }

    /// Returns the merged transformed logical range.
    pub const fn range(self) -> PriceScaleRange {
        self.range
    }

    /// Returns the shared price-scale mode.
    pub const fn mode(self) -> PriceScaleMode {
        self.mode
    }

    /// Returns the shared logarithmic formula, when applicable.
    pub const fn logarithmic_formula(self) -> Option<LogarithmicFormula> {
        self.logarithmic_formula
    }

    /// Returns the maximum source and edge-mark pixel margins.
    pub const fn source_margins(self) -> PriceScalePixelMargins {
        self.source_margins
    }

    /// Replaces the absolute pixel margins while preserving the calculated range.
    pub const fn with_source_margins(mut self, margins: PriceScalePixelMargins) -> Self {
        self.source_margins = margins;
        self
    }

    /// Builds the transform required by one source on this shared scale.
    pub fn transform_for_series(
        self,
        base_value: Option<f64>,
    ) -> Result<PriceTransform, PriceScaleError> {
        transform_for_source(self.mode, base_value, self.logarithmic_formula)
    }

    /// Creates matching options for the shared coordinate mapper.
    pub fn scale_options(
        self,
        margins: super::PriceScaleMargins,
        inverted: bool,
    ) -> PriceScaleOptions {
        let options = PriceScaleOptions::new(self.mode)
            .with_margins(margins)
            .with_source_margins(self.source_margins)
            .with_inverted(inverted);
        match self.logarithmic_formula {
            Some(formula) => options.with_logarithmic_formula(formula),
            None => options,
        }
    }
}

fn transform_for_source(
    mode: PriceScaleMode,
    base_value: Option<f64>,
    logarithmic_formula: Option<LogarithmicFormula>,
) -> Result<PriceTransform, PriceScaleError> {
    match mode {
        PriceScaleMode::Normal => Ok(PriceTransform::normal()),
        PriceScaleMode::Logarithmic => logarithmic_formula
            .map(PriceTransform::logarithmic)
            .ok_or(PriceScaleError::MissingLogarithmicFormula),
        PriceScaleMode::Percentage => {
            PriceTransform::percentage(base_value.ok_or(PriceScaleError::InvalidBaseValue)?)
        }
        PriceScaleMode::IndexedTo100 => {
            PriceTransform::indexed_to_100(base_value.ok_or(PriceScaleError::InvalidBaseValue)?)
        }
    }
}

fn validate_min_move(min_move: f64) -> Result<(), PriceScaleError> {
    if !min_move.is_finite() || min_move <= 0.0 {
        return Err(PriceScaleError::InvalidMinMove);
    }
    Ok(())
}

fn extension_amount(
    min_move: f64,
    absolute_min: f64,
    relative_extension: f64,
) -> Result<f64, PriceScaleError> {
    let extension = (5.0 * min_move).max(absolute_min * relative_extension);
    if extension.is_finite() && extension > 0.0 {
        Ok(extension)
    } else {
        Err(PriceScaleError::NonFiniteResult)
    }
}
