# Volume data values

## Contract

VolumeValue represents one finite, non-negative volume observation. Zero is
valid and renders no histogram bar at a zero baseline. Negative values and
non-finite values are rejected at construction and series validation.

VolumeValue implements ScalarValue so it can be consumed by the generic
HistogramSceneBuilder without conflating volume semantics with OHLC prices.
The volume axis uses its own PriceScale in normal mode and a zero baseline.


## Vertical-scale autoscaling

VolumeValue implements PriceValue so SeriesPriceScaleSource and
VisibleSeriesPriceRange can contribute its non-negative bounds to an independent
volume scale. Volume charts should use PriceScaleMode::Normal with a zero
histogram baseline; percentage and indexed-to-100 transforms are intended for
relative price series, not volume.
