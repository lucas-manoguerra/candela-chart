use super::PriceTickSpanError;

/// Selects a readable interval from a decimal 1-2-2.5-5 progression.
///
/// The input spacing is the smallest interval permitted by the available plot
/// height and desired label density. `min_move` is the smallest representable
/// price movement and acts as the interval's unit, including for fractional markets.
#[derive(Clone, Copy, Debug, Default)]
pub struct PriceTickSpanCalculator;

impl PriceTickSpanCalculator {
    /// Returns the first nice interval not smaller than the requested spacing.
    ///
    /// The progression repeats by powers of ten in units of `min_move`:
    /// `..., 1, 2, 2.5, 5, 10, 20, ...`. If the minimum movement is larger
    /// than the requested spacing, it is returned unchanged.
    ///
    /// # Examples
    ///
    /// ```
    /// use candela_chart::scale::PriceTickSpanCalculator;
    ///
    /// let span = PriceTickSpanCalculator::calculate(0.42, 0.01)?;
    /// assert_eq!(span, 0.5);
    /// # Ok::<(), candela_chart::scale::PriceTickSpanError>(())
    /// ```
    pub fn calculate(minimum_spacing: f64, min_move: f64) -> Result<f64, PriceTickSpanError> {
        if !minimum_spacing.is_finite() || minimum_spacing <= 0.0 {
            return Err(PriceTickSpanError::InvalidMinimumSpacing);
        }
        if !min_move.is_finite() || min_move <= 0.0 {
            return Err(PriceTickSpanError::InvalidMinMove);
        }
        if minimum_spacing <= min_move {
            return Ok(min_move);
        }

        let required_tick_units = minimum_spacing / min_move;
        if !required_tick_units.is_finite() {
            // At this ratio, f64 cannot reliably represent the min-move grid.
            return Ok(minimum_spacing);
        }

        let exponent = required_tick_units.log10().floor();
        let magnitude = 10.0_f64.powf(exponent);
        if !magnitude.is_finite() || magnitude == 0.0 {
            return Ok(minimum_spacing);
        }

        for multiplier in [1.0, 2.0, 2.5, 5.0, 10.0] {
            let tick_units = magnitude * multiplier;
            let candidate = tick_units * min_move;
            if tick_units.is_finite()
                && candidate.is_finite()
                && tick_units >= 1.0
                && candidate >= minimum_spacing
            {
                return Ok(candidate);
            }
        }

        // At the upper edge of f64, the next conventional interval may overflow.
        // Returning the finite requested spacing is preferable to producing infinity.
        Ok(minimum_spacing)
    }
}
