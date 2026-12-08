use super::{
    PriceCoordinate, PriceScale, PriceScaleError, PriceScaleMode, PriceTickMarkError,
    PriceTickMarkOptions, PriceTickSpanCalculator, PriceTransform,
};

pub(super) const MAX_PRICE_TICK_MARKS: usize = 10_000;
const MAX_PRICE_TICK_CANDIDATES: usize = 100_000;
const MAX_PRECISE_TICK_INDEX: f64 = 9_007_199_254_740_992.0;
const TICK_INDEX_EPSILON: f64 = 2.0 * f64::EPSILON;

/// One price-axis tick in transformed logical space and plot-local pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceTickMark {
    logical: f64,
    coordinate: PriceCoordinate,
}

impl PriceTickMark {
    pub(super) const fn new(logical: f64, coordinate: PriceCoordinate) -> Self {
        Self {
            logical,
            coordinate,
        }
    }
    /// Returns the tick value in the price scale's transformed logical space.
    pub const fn logical(self) -> f64 {
        self.logical
    }

    /// Returns the tick's vertical coordinate in plot-local pixels.
    pub const fn coordinate(self) -> PriceCoordinate {
        self.coordinate
    }
}

/// Reusable builder for linear and logarithmic price-axis tick marks.
///
/// The builder retains its output allocations between rebuilds and commits a
/// new set of marks only on success. Tick intervals use transformed logical
/// units and logarithmic intervals adapt as the range is traversed.
#[derive(Debug, Default)]
pub struct PriceTickMarkBuilder {
    marks: Vec<PriceTickMark>,
    scratch: Vec<PriceTickMark>,
}

impl PriceTickMarkBuilder {
    /// Creates an empty builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rebuilds marks for the supplied scale and returns them in ascending
    /// logical-value order.
    ///
    /// `min_move` is expressed in transformed logical units. For percentage
    /// and indexed scales this is normally one percentage/index point. For
    /// logarithmic scales it is the minimum movement in transformed logical
    /// space; `0.01` matches the reference builder's base-100 minimum movement.
    /// `minimum_pixel_spacing` controls the desired vertical distance between
    /// adjacent marks and is converted into logical units using the actual
    /// coordinate distance between the scale endpoints.
    pub fn rebuild(
        &mut self,
        scale: &PriceScale,
        transform: &PriceTransform,
        min_move: f64,
        minimum_pixel_spacing: f64,
    ) -> Result<&[PriceTickMark], PriceTickMarkError> {
        self.rebuild_with_options(
            scale,
            transform,
            min_move,
            minimum_pixel_spacing,
            PriceTickMarkOptions::default(),
        )
    }

    /// Rebuilds marks with optional top and bottom boundary marks.
    ///
    /// Edge marks are only added when the scale's visible range is within one
    /// selected tick interval of both plot boundaries. The caller enables them
    /// explicitly and must reserve matching pixel margins on the price scale.
    pub fn rebuild_with_options(
        &mut self,
        scale: &PriceScale,
        transform: &PriceTransform,
        min_move: f64,
        minimum_pixel_spacing: f64,
        options: PriceTickMarkOptions,
    ) -> Result<&[PriceTickMark], PriceTickMarkError> {
        self.scratch.clear();

        if !minimum_pixel_spacing.is_finite() || minimum_pixel_spacing <= 0.0 {
            return Err(PriceTickMarkError::InvalidMinimumPixelSpacing);
        }
        scale.validate_transform(transform)?;

        let range = scale.range();
        let min_coordinate = scale.logical_to_coordinate(range.min())?;
        let max_coordinate = scale.logical_to_coordinate(range.max())?;
        let coordinate_span = (max_coordinate.get() - min_coordinate.get()).abs();
        if !coordinate_span.is_finite() || coordinate_span <= 0.0 {
            return Err(PriceTickMarkError::InvalidCoordinateSpan);
        }

        let minimum_logical_spacing = range.span() * (minimum_pixel_spacing / coordinate_span);
        match scale.mode() {
            PriceScaleMode::Logarithmic => self.rebuild_logarithmic(
                scale,
                min_move,
                minimum_pixel_spacing,
                minimum_logical_spacing,
                coordinate_span,
            )?,
            _ => self.rebuild_linear(scale, range, min_move, minimum_logical_spacing)?,
        };

        if let Some(padding) = options.edge_mark_padding() {
            super::price_edge_tick_marks::apply_edge_marks(
                &mut self.scratch,
                scale,
                padding,
                min_move,
                minimum_pixel_spacing,
                minimum_logical_spacing,
                coordinate_span,
            )?;
        }

        std::mem::swap(&mut self.marks, &mut self.scratch);
        self.scratch.clear();
        Ok(&self.marks)
    }

    /// Returns the marks from the most recent successful rebuild.
    pub fn marks(&self) -> &[PriceTickMark] {
        &self.marks
    }

    /// Clears generated marks while retaining the allocated capacity.
    pub fn reset(&mut self) {
        self.marks.clear();
        self.scratch.clear();
    }

    fn rebuild_linear(
        &mut self,
        scale: &PriceScale,
        range: super::PriceScaleRange,
        min_move: f64,
        minimum_logical_spacing: f64,
    ) -> Result<(), PriceTickMarkError> {
        let tick_span = PriceTickSpanCalculator::calculate(minimum_logical_spacing, min_move)?;
        let minimum_index_ratio = range.min() / tick_span;
        let maximum_index_ratio = range.max() / tick_span;
        if !minimum_index_ratio.is_finite() || !maximum_index_ratio.is_finite() {
            return Err(PriceTickMarkError::TickIndexPrecisionExhausted);
        }

        let first_index = aligned_tick_index(minimum_index_ratio, true);
        let last_index = aligned_tick_index(maximum_index_ratio, false);
        let mark_count = (last_index - first_index + 1.0).max(0.0);
        if !mark_count.is_finite() || mark_count > MAX_PRICE_TICK_MARKS as f64 {
            return Err(PriceTickMarkError::TooManyMarks);
        }
        if mark_count > 1.0 && first_index.abs() >= MAX_PRECISE_TICK_INDEX {
            return Err(PriceTickMarkError::TickIndexPrecisionExhausted);
        }

        for offset in 0..(mark_count as usize) {
            let index = first_index + offset as f64;
            let logical = (index * tick_span).clamp(range.min(), range.max());
            if !logical.is_finite() {
                return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
            }
            let coordinate = scale.logical_to_coordinate(logical)?;
            self.scratch.push(PriceTickMark {
                logical,
                coordinate,
            });
        }
        Ok(())
    }

    fn rebuild_logarithmic(
        &mut self,
        scale: &PriceScale,
        min_move: f64,
        minimum_pixel_spacing: f64,
        initial_logical_spacing: f64,
        coordinate_span: f64,
    ) -> Result<(), PriceTickMarkError> {
        let range = scale.range();
        let low = range.min();
        let mut tick_span = PriceTickSpanCalculator::calculate_logarithmic(
            range.span(),
            initial_logical_spacing,
            min_move,
        )?;
        let mut remainder = range.max() % tick_span;
        if remainder < 0.0 {
            remainder += tick_span;
        }

        let mut logical = range.max() - remainder;
        let mut previous_coordinate = None;
        let mut candidates = 0;

        while logical > low {
            candidates += 1;
            if candidates > MAX_PRICE_TICK_CANDIDATES {
                return Err(PriceTickMarkError::TooManyMarks);
            }
            if !logical.is_finite() {
                return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
            }

            let coordinate = scale.logical_to_coordinate(logical)?;
            let coordinate_value = coordinate.get();
            let has_enough_spacing = previous_coordinate.is_none_or(|previous: f64| {
                (coordinate_value - previous).abs() >= minimum_pixel_spacing
            });

            if has_enough_spacing {
                if self.scratch.len() >= MAX_PRICE_TICK_MARKS {
                    return Err(PriceTickMarkError::TooManyMarks);
                }
                self.scratch.push(PriceTickMark {
                    logical,
                    coordinate,
                });
                previous_coordinate = Some(coordinate_value);

                let remaining_span = logical - low;
                if remaining_span > 0.0 {
                    let minimum_spacing =
                        remaining_span * (minimum_pixel_spacing / coordinate_span);
                    tick_span = PriceTickSpanCalculator::calculate_logarithmic(
                        remaining_span,
                        minimum_spacing,
                        min_move,
                    )?;
                }
            }

            let next_logical = logical - tick_span;
            if !next_logical.is_finite() {
                return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
            }
            if next_logical >= logical {
                return Err(PriceTickMarkError::TickIndexPrecisionExhausted);
            }
            logical = next_logical;
        }

        self.scratch.reverse();
        Ok(())
    }
}

fn aligned_tick_index(ratio: f64, round_up: bool) -> f64 {
    let nearest = ratio.round();
    let tolerance = TICK_INDEX_EPSILON * ratio.abs().max(1.0);
    if (ratio - nearest).abs() <= tolerance {
        nearest
    } else if round_up {
        ratio.ceil()
    } else {
        ratio.floor()
    }
}
