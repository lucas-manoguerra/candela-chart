use candela_chart::scale::{
    LogarithmicFormula, PriceRangeBounds, PriceScale, PriceScaleMode, PriceScaleOptions,
    PriceScaleRange, PriceTickMarkBuilder, PriceTransform,
};
use divan::{AllocProfiler, Bencher, black_box};

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}

fn normal_scale() -> (PriceScale, PriceTransform) {
    let scale = PriceScale::new(
        600.0,
        PriceScaleRange::new(0.0, 1_000.0).unwrap(),
        PriceScaleOptions::new(PriceScaleMode::Normal),
    )
    .unwrap();
    (scale, PriceTransform::normal())
}

fn logarithmic_scale() -> (PriceScale, PriceTransform) {
    let raw_range = PriceRangeBounds::new(-1_000_000.0, 1_000_000.0).unwrap();
    let formula = LogarithmicFormula::for_range(raw_range);
    let transform = PriceTransform::logarithmic(formula);
    let logical_range = transform.transform_bounds(raw_range).unwrap();
    let scale = PriceScale::new(
        600.0,
        PriceScaleRange::from_bounds(logical_range).unwrap(),
        PriceScaleOptions::new(PriceScaleMode::Logarithmic).with_logarithmic_formula(formula),
    )
    .unwrap();
    (scale, transform)
}

#[divan::bench_group(sample_count = 50, sample_size = 100)]
mod price_tick_marks {
    use super::*;

    #[divan::bench]
    fn normal_rebuild_reuses_buffers(bencher: Bencher) {
        let (scale, transform) = normal_scale();
        let mut builder = PriceTickMarkBuilder::new();
        builder.rebuild(&scale, &transform, 0.01, 8.0).unwrap();

        bencher.bench_local(|| {
            let marks = builder.rebuild(&scale, &transform, 0.01, 8.0).unwrap();
            black_box(marks.len());
        });
    }

    #[divan::bench]
    fn logarithmic_rebuild_reuses_buffers(bencher: Bencher) {
        let (scale, transform) = logarithmic_scale();
        let mut builder = PriceTickMarkBuilder::new();
        builder.rebuild(&scale, &transform, 0.01, 8.0).unwrap();

        bencher.bench_local(|| {
            let marks = builder.rebuild(&scale, &transform, 0.01, 8.0).unwrap();
            black_box(marks.len());
        });
    }

    #[divan::bench]
    fn normal_cold_builder(bencher: Bencher) {
        let (scale, transform) = normal_scale();

        bencher.bench_local(|| {
            let mut builder = PriceTickMarkBuilder::new();
            let marks = builder.rebuild(&scale, &transform, 0.01, 8.0).unwrap();
            black_box(marks.len());
        });
    }
}

#[divan::bench_group(sample_count = 50, sample_size = 100)]
mod coordinate_mapping {
    use super::*;

    fn prices() -> Vec<f64> {
        (0..1_024).map(|index| index as f64 - 512.0).collect()
    }

    #[divan::bench]
    fn normal_scale_1024_prices(bencher: Bencher) {
        let (scale, transform) = normal_scale();
        let prices = prices();

        bencher.bench_local(|| {
            let mut checksum = 0.0;
            for price in &prices {
                checksum += scale
                    .price_to_coordinate(black_box(*price), &transform)
                    .unwrap()
                    .get();
            }
            black_box(checksum);
        });
    }

    #[divan::bench]
    fn logarithmic_scale_1024_prices(bencher: Bencher) {
        let (scale, transform) = logarithmic_scale();
        let prices = prices();

        bencher.bench_local(|| {
            let mut checksum = 0.0;
            for price in &prices {
                checksum += scale
                    .price_to_coordinate(black_box(*price), &transform)
                    .unwrap()
                    .get();
            }
            black_box(checksum);
        });
    }
}
