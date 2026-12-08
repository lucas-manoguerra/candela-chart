use super::PriceTickSpanError;

const LOGARITHMIC_TICK_SPAN_EPSILON: f64 = 1.0e-14;
const LOGARITHMIC_TICK_DIVIDERS: [f64; 3] = [2.0, 2.5, 2.0];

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

    /// Selects a dynamically adapted interval for a logarithmic scale.
    ///
    /// The divider cycle mirrors the v5.3.0 logarithmic tick-span strategy.
    /// `range_span` is the logical distance remaining below the current mark;
    /// `minimum_spacing` is its pixel-density-derived lower bound.
    pub(crate) fn calculate_logarithmic(
        range_span: f64,
        minimum_spacing: f64,
        min_move: f64,
    ) -> Result<f64, PriceTickSpanError> {
        if !range_span.is_finite() || range_span <= 0.0 {
            return Err(PriceTickSpanError::InvalidRangeSpan);
        }
        if !minimum_spacing.is_finite() || minimum_spacing <= 0.0 {
            return Err(PriceTickSpanError::InvalidMinimumSpacing);
        }
        if !min_move.is_finite() || min_move <= 0.0 {
            return Err(PriceTickSpanError::InvalidMinMove);
        }

        let exponent = range_span.log10().ceil().max(0.0);
        let mut span = 10.0_f64.powf(exponent);
        if !span.is_finite() || span == 0.0 {
            return Ok(range_span);
        }

        let mut divider_index = 0;
        while greater_or_equal(
            span,
            minimum_spacing * LOGARITHMIC_TICK_DIVIDERS[divider_index],
        ) && span > min_move + LOGARITHMIC_TICK_SPAN_EPSILON
            && greater_or_equal(span, 1.0)
        {
            span /= LOGARITHMIC_TICK_DIVIDERS[divider_index];
            divider_index = (divider_index + 1) % LOGARITHMIC_TICK_DIVIDERS.len();
        }

        if span <= min_move + LOGARITHMIC_TICK_SPAN_EPSILON {
            span = min_move;
        }
        span = span.max(1.0);

        if (span - 1.0).abs() <= LOGARITHMIC_TICK_SPAN_EPSILON {
            divider_index = 0;
            while greater_or_equal(
                span,
                minimum_spacing * LOGARITHMIC_TICK_DIVIDERS[divider_index],
            ) && span > min_move + LOGARITHMIC_TICK_SPAN_EPSILON
            {
                span /= LOGARITHMIC_TICK_DIVIDERS[divider_index];
                divider_index = (divider_index + 1) % LOGARITHMIC_TICK_DIVIDERS.len();
            }
        }

        Ok(span.max(min_move))
    }
}

fn greater_or_equal(value: f64, threshold: f64) -> bool {
    if !threshold.is_finite() {
        return false;
    }

    let tolerance = LOGARITHMIC_TICK_SPAN_EPSILON * value.abs().max(threshold.abs()).max(1.0);
    value >= threshold - tolerance
}

#[cfg(test)]
mod tests {
    use super::PriceTickSpanCalculator;

    #[test]
    fn logarithmic_intervals_use_the_upstream_divider_cycle() {
        assert_eq!(
            PriceTickSpanCalculator::calculate_logarithmic(3.0, 0.12, 0.01).unwrap(),
            0.2
        );
        assert_eq!(
            PriceTickSpanCalculator::calculate_logarithmic(3.0, 0.04, 0.01).unwrap(),
            0.05
        );
    }

    #[test]
    fn logarithmic_interval_rejects_invalid_range_spans() {
        assert_eq!(
            PriceTickSpanCalculator::calculate_logarithmic(0.0, 0.1, 0.01),
            Err(super::PriceTickSpanError::InvalidRangeSpan)
        );
    }

    #[test]
    fn logarithmic_intervals_never_fall_below_minimum_movement() {
        let span = PriceTickSpanCalculator::calculate_logarithmic(3.0, 0.01, 0.1).unwrap();
        assert!(span >= 0.1);
    }
}
