# Initial roadmap

This roadmap is directional. Each milestone will be split into reviewable issues and pull requests after requirements and acceptance criteria are defined.

1. **Foundation:** crate policy, CI, architecture documentation, licensing decision, and public API principles.
2. **Core data model:** validated time points, ordered observations, series identity, and deterministic update semantics.
3. **Time and price scales:** coordinate transforms, visible ranges, autoscaling, and numerical edge-case coverage.
4. **Layout and render scene:** renderer-neutral scene representation, pane layout, axes, and grid contracts.
5. **Rendering adapters:** evaluate native rendering backends against correctness, performance, portability, and license requirements.
6. **Interaction and tools:** hit testing, crosshair, pan/zoom, annotations, and drawing tools.
7. **Advanced capabilities:** indicators, multiple panes, series types, markers, and real-time update paths.

Feature parity is not claimed by the roadmap alone. Each capability requires explicit behavior specifications and tests.
