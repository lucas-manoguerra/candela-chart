# OHLC bar scene generation

## Contract

BarSceneBuilder consumes a validated SeriesBuffer<Ohlc>, its SeriesIndexMap,
a HorizontalScaleTransform, a PriceScale, and the owning PriceTransform. Each
non-whitespace observation emits a vertical high/low stem, a leftward open
tick, and a rightward close tick.

Bullish and bearish bars use separate strokes. Tick lengths are configured as
a fraction of bar spacing. All line segments are clipped to the owning plot,
and output is appended transactionally. The scale dimensions and index map
must match the pane and series.

The builder is renderer-neutral and shares the same data and scale contracts
as CandlestickSceneBuilder.
