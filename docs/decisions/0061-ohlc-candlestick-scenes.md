# 0061: Generate renderer-neutral OHLC candlestick scenes

## Status

Accepted.

## Context

The chart crate already owns validated OHLC observations, shared logical time
indices, horizontal and vertical transforms, pane geometry, and renderer-neutral
scene primitives. Candlestick rendering should compose these contracts without
introducing a GPUI or GPU dependency.

## Decision

Add CandlestickSceneBuilder. It consumes a SeriesBuffer<Ohlc>, its
SeriesIndexMap, a HorizontalScaleTransform, a PriceScale, and the owning
PriceTransform. It emits wick lines and body rectangles in deterministic
series order, skips whitespace observations, clips geometry to the owning plot,
and uses separate bullish/bearish paint. Doji bodies receive a configurable
minimum height.

Require index-map observation count and plot/scale dimensions to match. Build
into a temporary scene and append only after all mappings and primitives
succeed.

## Consequences

- OHLC candles are renderable by any native frontend through RenderScene.
- Shared time-domain and per-series price-transform semantics are preserved.
- Candlestick geometry remains independent of GPUI, fonts, and GPU APIs.
- Volume and other series types remain separate milestones.
