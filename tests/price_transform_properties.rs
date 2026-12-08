use candela_chart::scale::{LogarithmicFormula, PriceRangeBounds, PriceTransform};
use proptest::prelude::*;

const RELATIVE_TOLERANCE: f64 = 1.0e-10;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn relative_transforms_round_trip_signed_bases(
        base in -1.0e6_f64..1.0e6,
        percentage_change in -90.0_f64..500.0,
    ) {
        prop_assume!(base.abs() > 1.0e-6);
        let price = base + percentage_change / 100.0 * base.abs();

        for transform in [
            PriceTransform::percentage(base).unwrap(),
            PriceTransform::indexed_to_100(base).unwrap(),
        ] {
            let logical = transform.to_logical(price).unwrap();
            let actual = transform.from_logical(logical).unwrap();
            let tolerance = price.abs().max(base.abs()) * RELATIVE_TOLERANCE;
            prop_assert!((actual - price).abs() <= tolerance);
        }
    }

    #[test]
    fn signed_logarithmic_transform_round_trips_finite_prices(
        price in -1.0e6_f64..1.0e6,
    ) {
        prop_assume!(price.abs() >= 1.0e-3);
        let range = PriceRangeBounds::new(-1.0e6, 1.0e6).unwrap();
        let transform = PriceTransform::logarithmic(LogarithmicFormula::for_range(range));

        let logical = transform.to_logical(price).unwrap();
        let actual = transform.from_logical(logical).unwrap();
        let tolerance = price.abs() * 1.0e-10;
        prop_assert!((actual - price).abs() <= tolerance);
    }

    #[test]
    fn signed_logarithmic_transform_is_monotonic(
        first in -1.0e6_f64..1.0e6,
        second in -1.0e6_f64..1.0e6,
    ) {
        let range = PriceRangeBounds::new(-1.0e6, 1.0e6).unwrap();
        let transform = PriceTransform::logarithmic(LogarithmicFormula::for_range(range));
        let lower = first.min(second);
        let upper = first.max(second);

        let lower_logical = transform.to_logical(lower).unwrap();
        let upper_logical = transform.to_logical(upper).unwrap();
        prop_assert!(lower_logical <= upper_logical);
    }
}
