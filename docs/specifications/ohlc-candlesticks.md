# OHLC candlestick scene generation

## Contract

CandlestickSceneBuilder consumes a validated SeriesBuffer<Ohlc>, its
SeriesIndexMap, a HorizontalScaleTransform, a shared PriceScale, and the
owning series PriceTransform. It emits renderer-neutral wick lines and body
rectangles into RenderScene.

The series index map must describe the supplied observation count. Whitespace
observations retain their logical time slots but emit no primitives. Bullish
candles use the bullish paint when close >= open; bearish candles use the
bearish paint when close < open.

Body width is a configured fraction of bar spacing. Equal open/close values
receive a minimum visible body height. Wicks and bodies are clipped to the
owning plot bounds. The horizontal transform width and price-scale height must
match the plot dimensions.

Scene generation is transactional: mapping, geometry, or primitive errors do
not partially mutate the destination scene. Font, GPUI, GPU, and platform
rendering remain outside this crate.

## Limitations

This milestone covers OHLC candlesticks only. Volume histograms, bar/line/area
series, custom series, and native GPUI drawing are separate follow-ups.
