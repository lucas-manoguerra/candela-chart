use candela_chart::scale::{PriceTickSpanCalculator, PriceTickSpanError};

fn close(actual: f64, expected: f64) {
    let tolerance = expected.abs().max(1.0) * 1e-12;
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} != {expected}"
    );
}

#[test]
fn selects_the_decimal_nice_number_progression() {
    for (spacing, expected) in [
        (0.11, 0.2),
        (0.21, 0.25),
        (0.26, 0.5),
        (0.51, 1.0),
        (1.01, 2.0),
        (2.01, 2.5),
        (2.51, 5.0),
        (5.01, 10.0),
        (10.01, 20.0),
        (125.0, 200.0),
    ] {
        close(
            PriceTickSpanCalculator::calculate(spacing, 0.01).unwrap(),
            expected,
        );
    }
}

#[test]
fn never_selects_a_span_smaller_than_the_required_spacing() {
    for spacing in [1e-12, 1e-6, 0.03, 0.9, 3.7, 42.0, 1e12, 1e100] {
        let span = PriceTickSpanCalculator::calculate(spacing, 1e-14).unwrap();
        assert!(span.is_finite());
        assert!(span >= spacing);
    }
}

#[test]
fn respects_fractional_and_large_minimum_price_movements() {
    close(PriceTickSpanCalculator::calculate(0.1, 0.25).unwrap(), 0.25);
    close(PriceTickSpanCalculator::calculate(0.3, 0.25).unwrap(), 0.5);
    close(PriceTickSpanCalculator::calculate(1.0, 5.0).unwrap(), 5.0);
}

#[test]
fn selected_intervals_are_multiples_of_the_minimum_price_movement() {
    let span = PriceTickSpanCalculator::calculate(0.04, 0.03).unwrap();
    close(span, 0.06);
    close(span / 0.03, 2.0);
}

#[test]
fn handles_very_small_and_large_finite_spacings() {
    close(
        PriceTickSpanCalculator::calculate(1e-200, 1e-210).unwrap(),
        1e-200,
    );
    close(
        PriceTickSpanCalculator::calculate(1e200, 1e190).unwrap(),
        1e200,
    );
}

#[test]
fn rejects_non_finite_or_non_positive_constraints() {
    for spacing in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PriceTickSpanCalculator::calculate(spacing, 0.01),
            Err(PriceTickSpanError::InvalidMinimumSpacing)
        );
    }
    for min_move in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            PriceTickSpanCalculator::calculate(1.0, min_move),
            Err(PriceTickSpanError::InvalidMinMove)
        );
    }
}
