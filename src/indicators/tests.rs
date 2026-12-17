use super::*;
use crate::{
    data::{DataError, Observation},
    time::{TimePoint, UtcTimestamp},
    values::FiniteValue,
};

fn observations(values: &[Option<f64>]) -> Vec<Observation<FiniteValue>> {
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let time = TimePoint::UtcTimestamp(
                UtcTimestamp::from_unix_milliseconds(index as i64).unwrap(),
            );
            match value {
                Some(value) => Observation::value(time, FiniteValue::new(*value).unwrap()).unwrap(),
                None => Observation::whitespace(time),
            }
        })
        .collect()
}

fn values(result: &[Observation<FiniteValue>]) -> Vec<Option<f64>> {
    result
        .iter()
        .map(|item| item.value_ref().map(|value| value.get()))
        .collect()
}

#[test]
fn sma_preserves_warmup_and_resets_on_whitespace() {
    let input = observations(&[Some(1.0), Some(2.0), Some(3.0), None, Some(5.0), Some(7.0)]);
    let output = SimpleMovingAverage::new(2)
        .unwrap()
        .calculate(&input)
        .unwrap();
    assert_eq!(
        values(&output),
        vec![None, Some(1.5), Some(2.5), None, None, Some(6.0)]
    );
    assert_eq!(
        output.iter().map(Observation::time).collect::<Vec<_>>(),
        input.iter().map(Observation::time).collect::<Vec<_>>()
    );
}

#[test]
fn sma_rejects_zero_period_and_arithmetic_overflow() {
    assert_eq!(
        SimpleMovingAverage::new(0),
        Err(IndicatorError::InvalidPeriod)
    );
    let input = observations(&[Some(f64::MAX), Some(f64::MAX)]);
    assert_eq!(
        SimpleMovingAverage::new(2).unwrap().calculate(&input),
        Err(IndicatorError::NonFiniteCalculation)
    );

    let large_finite_window = observations(&[
        Some(f64::MAX / 2.0),
        Some(f64::MAX / 2.0),
        Some(f64::MAX / 2.0),
    ]);
    let output = SimpleMovingAverage::new(2)
        .unwrap()
        .calculate(&large_finite_window)
        .unwrap();
    assert_eq!(
        values(&output),
        vec![None, Some(f64::MAX / 2.0), Some(f64::MAX / 2.0)]
    );
}

#[test]
fn ema_uses_sma_seed_and_wilder_independent_alpha() {
    let input = observations(&[
        Some(1.0),
        Some(2.0),
        Some(3.0),
        None,
        Some(4.0),
        Some(5.0),
        Some(6.0),
    ]);
    let output = ExponentialMovingAverage::new(2)
        .unwrap()
        .calculate(&input)
        .unwrap();
    assert_eq!(
        values(&output),
        vec![None, Some(1.5), Some(2.5), None, None, Some(4.5), Some(5.5)]
    );
}

#[test]
fn ema_rejects_zero_period_and_overflowing_seed() {
    assert_eq!(
        ExponentialMovingAverage::new(0),
        Err(IndicatorError::InvalidPeriod)
    );
    let input = observations(&[Some(f64::MAX), Some(f64::MAX)]);
    assert_eq!(
        ExponentialMovingAverage::new(2).unwrap().calculate(&input),
        Err(IndicatorError::NonFiniteCalculation)
    );
}

#[test]
fn macd_outputs_are_aligned_and_histogram_is_difference() {
    let input = observations(&[Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)]);
    let output = MovingAverageConvergenceDivergence::new(1, 2, 2)
        .unwrap()
        .calculate(&input)
        .unwrap();
    assert_eq!(
        values(output.macd_line()),
        vec![None, Some(0.5), Some(0.5), Some(0.5), Some(0.5)]
    );
    assert_eq!(
        values(output.signal_line()),
        vec![None, None, Some(0.5), Some(0.5), Some(0.5)]
    );
    assert_eq!(
        values(output.histogram()),
        vec![None, None, Some(0.0), Some(0.0), Some(0.0)]
    );
    for series in [output.macd_line(), output.signal_line(), output.histogram()] {
        assert_eq!(
            series.iter().map(Observation::time).collect::<Vec<_>>(),
            input.iter().map(Observation::time).collect::<Vec<_>>()
        );
    }
}

#[test]
fn macd_rejects_invalid_periods_and_resets_after_whitespace() {
    assert_eq!(
        MovingAverageConvergenceDivergence::new(0, 2, 1),
        Err(IndicatorError::InvalidPeriod)
    );
    assert_eq!(
        MovingAverageConvergenceDivergence::new(2, 2, 1),
        Err(IndicatorError::InvalidMacdPeriods)
    );
    let input = observations(&[
        Some(1.0),
        Some(2.0),
        Some(3.0),
        None,
        Some(4.0),
        Some(5.0),
        Some(6.0),
    ]);
    let output = MovingAverageConvergenceDivergence::new(1, 2, 2)
        .unwrap()
        .calculate(&input)
        .unwrap();
    assert_eq!(
        values(output.macd_line()),
        vec![None, Some(0.5), Some(0.5), None, None, Some(0.5), Some(0.5)]
    );
    assert_eq!(
        values(output.signal_line()),
        vec![None, None, Some(0.5), None, None, None, Some(0.5)]
    );
}

#[test]
fn indicators_reject_non_increasing_timestamps() {
    let mut unordered = observations(&[Some(1.0), Some(2.0)]);
    unordered.swap(0, 1);
    assert_eq!(
        SimpleMovingAverage::new(1).unwrap().calculate(&unordered),
        Err(IndicatorError::Data(DataError::NonIncreasingTime))
    );
    assert_eq!(
        ExponentialMovingAverage::new(1)
            .unwrap()
            .calculate(&unordered),
        Err(IndicatorError::Data(DataError::NonIncreasingTime))
    );
}

#[test]
fn indicators_reject_mixed_time_domains() {
    use crate::time::CalendarDate;

    let first = TimePoint::UtcTimestamp(UtcTimestamp::from_unix_milliseconds(1).unwrap());
    let second = TimePoint::CalendarDate(CalendarDate::new(2026, 12, 17).unwrap());
    let input = vec![
        Observation::value(first, FiniteValue::new(10.0).unwrap()).unwrap(),
        Observation::value(second, FiniteValue::new(11.0).unwrap()).unwrap(),
    ];
    assert_eq!(
        SimpleMovingAverage::new(1).unwrap().calculate(&input),
        Err(IndicatorError::Data(DataError::MixedTimeDomains))
    );
    assert_eq!(
        ExponentialMovingAverage::new(1).unwrap().calculate(&input),
        Err(IndicatorError::Data(DataError::MixedTimeDomains))
    );
    assert_eq!(
        MovingAverageConvergenceDivergence::new(1, 2, 1)
            .unwrap()
            .calculate(&input),
        Err(IndicatorError::Data(DataError::MixedTimeDomains))
    );
}

#[test]
fn moving_averages_handle_flat_and_falling_series() {
    let flat = observations(&[Some(2.0), Some(2.0), Some(2.0)]);
    assert_eq!(
        values(
            &SimpleMovingAverage::new(2)
                .unwrap()
                .calculate(&flat)
                .unwrap()
        ),
        vec![None, Some(2.0), Some(2.0)]
    );
    assert_eq!(
        values(
            &ExponentialMovingAverage::new(2)
                .unwrap()
                .calculate(&flat)
                .unwrap()
        ),
        vec![None, Some(2.0), Some(2.0)]
    );

    let falling = observations(&[Some(3.0), Some(2.0), Some(1.0)]);
    assert_eq!(
        values(
            &SimpleMovingAverage::new(2)
                .unwrap()
                .calculate(&falling)
                .unwrap()
        ),
        vec![None, Some(2.5), Some(1.5)]
    );
    assert_eq!(
        values(
            &ExponentialMovingAverage::new(2)
                .unwrap()
                .calculate(&falling)
                .unwrap()
        ),
        vec![None, Some(2.5), Some(1.5)]
    );
}

#[test]
fn indicators_keep_short_inputs_as_timestamp_aligned_whitespace() {
    let input = observations(&[Some(1.0)]);
    let sma = SimpleMovingAverage::new(3)
        .unwrap()
        .calculate(&input)
        .unwrap();
    let ema = ExponentialMovingAverage::new(3)
        .unwrap()
        .calculate(&input)
        .unwrap();
    let macd = MovingAverageConvergenceDivergence::new(1, 3, 2)
        .unwrap()
        .calculate(&input)
        .unwrap();

    assert_eq!(values(&sma), vec![None]);
    assert_eq!(values(&ema), vec![None]);
    assert_eq!(values(macd.macd_line()), vec![None]);
    assert_eq!(values(macd.signal_line()), vec![None]);
    assert_eq!(values(macd.histogram()), vec![None]);
}

#[test]
fn macd_histogram_tracks_non_constant_macd_minus_signal() {
    let input = observations(&[
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(8.0),
        Some(16.0),
        Some(32.0),
    ]);
    let output = MovingAverageConvergenceDivergence::new(1, 3, 2)
        .unwrap()
        .calculate(&input)
        .unwrap();

    let mut has_non_zero_histogram = false;
    for ((macd, signal), histogram) in output
        .macd_line()
        .iter()
        .zip(output.signal_line())
        .zip(output.histogram())
    {
        match (macd.value_ref(), signal.value_ref(), histogram.value_ref()) {
            (Some(macd), Some(signal), Some(histogram)) => {
                let expected = macd.get() - signal.get();
                assert!((histogram.get() - expected).abs() < 1.0e-12);
                has_non_zero_histogram |= histogram.get() != 0.0;
            }
            (Some(_), None, None) | (None, None, None) => {}
            _ => panic!("MACD output components must share whitespace positions"),
        }
    }
    assert!(has_non_zero_histogram);
}
