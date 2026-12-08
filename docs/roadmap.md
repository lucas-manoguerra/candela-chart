# Initial roadmap

This roadmap is directional. Each milestone will be split into reviewable issues and pull requests after requirements and acceptance criteria are defined.

1. **Scope inventory:** define the full Supercharts capability matrix, identify what Lightweight Charts v5.3.0 covers and does not cover, and write observable acceptance criteria.
2. **Core data model:** validated time coordinates, chart values, ordered observations, whitespace points, and deterministic update semantics. Initial implementation is submitted in stacked PRs #3 and #4.
3. **Shared chart time domain:** sorted union of cross-series time coordinates and dense positional logical-index lookup. The initial implementation is in PR #5; per-series bidirectional index mapping is implemented in PR #7. Exact crosshair position and per-series data resolution are implemented in PR #8. The immutable horizontal pixel/logical transform is implemented in PR #9. A stateful horizontal viewport with visible-range replacement, pan, screen-anchored zoom, and resize behavior is implemented in PR #11. Fit-content and configurable bar-spacing limits are implemented in PR #12. Default data-derived horizontal scroll bounds are implemented in PR #13. Configurable fixed-edge constraints are implemented in PR #14. Pixel-based right-offset modes are implemented in PR #15. The right-bar-stays-on-scroll zoom policy is implemented in PR #16. Data-domain append compensation is implemented in PR #17. Renderer-neutral time/logical/coordinate mapping is implemented in PR #18. Time formatting, tick marks, gesture/animation compensation, magnet modes, and cross-chart synchronization remain follow-up work.
4. **Time and price scales:** renderer-neutral time/logical/coordinate mapping is implemented in PR #18. Normal/logarithmic/percentage/indexed price-coordinate mapping, margins, and inversion are implemented in PR #19. Data-driven autoscaling, tick marks, formatting, and vertical interaction remain.
5. **Layout and render scene:** renderer-neutral scene representation, pane layout, axes, grid, and layering contracts.
6. **Series and rendering:** candlestick, bar, line, area, baseline, histogram, and extensible custom-series contracts.
7. **Interaction and tools:** crosshair, hit testing, pan/zoom, touch input, annotations, and drawing-tool extension points.
8. **Advanced capabilities:** indicators, multiple panes, synchronization, markers, price lines, and real-time update paths.
9. **Performance and hardening:** profile representative workloads, add benchmarks and golden-image tests, validate memory behavior, and stabilize public APIs.

Feature parity is not claimed by the roadmap alone. Each capability requires explicit behavior specifications, independent implementation, and tests. Do not optimize speculatively; benchmark before adding complexity such as data conflation.
