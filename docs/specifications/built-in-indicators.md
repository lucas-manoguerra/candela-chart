# Built-in indicator calculations

The indicators module contains deterministic, renderer-neutral calculations. It consumes ordered observations and returns timestamp-aligned observations; it does not own market data, chart panes, scales, rendering, UI configuration, or persistence.

## Input and output contract

- Input observations must use one time domain and strictly increasing timestamps.
- Every output contains exactly one observation for each input timestamp.
- Warm-up positions are explicit whitespace observations.
- An input whitespace observation resets the active calculation window. No calculation bridges a gap.
- Invalid periods, invalid MACD ordering, non-finite intermediate arithmetic, and data validation failures return typed errors.
- The existing Wilder RSI API and semantics remain unchanged.

## Simple moving average

SimpleMovingAverage::new(period) requires a positive period. A value is emitted after period consecutive non-whitespace inputs and equals the arithmetic mean of that rolling window. The first period - 1 positions after a reset are whitespace.

## Exponential moving average

ExponentialMovingAverage::new(period) requires a positive period. The initial EMA is seeded with the arithmetic mean of the first period consecutive non-whitespace inputs. Subsequent values use alpha 2 / (period + 1) and the recurrence previous + alpha * (current - previous). Warm-up and reset behavior match SMA.

## Moving Average Convergence Divergence

MovingAverageConvergenceDivergence::new(fast, slow, signal) requires all periods to be positive and fast < slow.

- MACD line is fast EMA minus slow EMA.
- Signal line is an EMA of the defined MACD line values, seeded using the configured signal period.
- Histogram is MACD line minus signal line.
- The three outputs preserve the original input timestamps and explicit whitespace positions. A source gap resets fast, slow, and signal calculations.

The output exposes borrowed slices for each aligned component. It does not prescribe colors, pane placement, histogram styling, or axis ranges; those are presentation and application responsibilities.