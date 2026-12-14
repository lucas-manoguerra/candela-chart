# Scalar histogram scene generation

## Contract

HistogramSceneBuilder renders a SeriesBuffer<FiniteValue> using its
SeriesIndexMap, a HorizontalScaleTransform, a value PriceScale, and the owning
series PriceTransform. A raw baseline value determines the start of each bar.
Values at or above the baseline use the positive fill; values below it use the
negative fill.

Whitespace observations preserve their logical time slots but emit no
primitives. Bars are centered in their horizontal slots, use a configurable
fraction of bar spacing, and are clipped to the owning plot. The horizontal
scale width and value-scale height must match the plot dimensions.

Scene generation is transactional. This generic scalar histogram supports
volume bars and positive/negative histograms; semantic validation of volume
values remains the data model's responsibility.
