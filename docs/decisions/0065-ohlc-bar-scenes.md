# 0065: Generate renderer-neutral OHLC bar scenes

## Status

Accepted.

## Context

OHLC bar charts use the same validated observations, shared time-domain
mapping, and per-series price transforms as candlesticks. Their geometry is
simpler: a high/low stem with separate open and close ticks.

## Decision

Add BarSceneBuilder with configurable bullish/bearish strokes and tick width
ratio. Emit a vertical high/low line, a leftward open tick, and a rightward
close tick for each non-whitespace observation. Clip all segments to the
owning plot and append the result transactionally.

## Consequences

- OHLC bar charts share the existing series and scale infrastructure.
- Whitespace observations preserve logical spacing without rendering.
- No renderer or platform dependency is introduced.
