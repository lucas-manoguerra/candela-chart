# Lightweight Charts v5.3.0 - upstream documentation, examples and test behavior audit

- Reference: `tradingview/lightweight-charts@v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- Purpose: extract observable contracts and edge cases from public upstream tests, documentation and examples. Current audit covers **73 pinned files** across public tests, e2e graphics/coverage, type checks, source landmarks, documentation and examples. This is a paraphrased research record; no upstream test or example implementation is copied.
- Each source is identified by its path and pinned blob SHA. Scenario IDs refer to the local [conformance catalog](lightweight-charts-v5.3-conformance-catalog.md). The pinned repository tree contains 69 e2e coverage cases; 18 are individually inspected in this audit and 51 remain to triage. Graphics snapshots and interaction suites are additional sources beyond that coverage directory.
- This audit supplements, but does not replace, the 190-scenario catalog or the assertion-level Rust test mapping required by G-002.

## 1. Data-layer behavior

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/unittests/data-layer.spec.ts` (lines 65-1341) | `1723241aa16d9050bf3233c52ef90a6f1f6178d8` | New series can be added with or without changing the shared time scale; removing a series may or may not change the shared domain; append at end, replace latest point, historical correction, and insertion in the middle are distinct cases. Business-day and timestamp domains must remain consistent across set/update. OHLC updates ignore a generic `value` field. Updating/removing one series can require index/time-scale reconciliation in other series. Custom values are preserved/removed consistently. Whitespace points occupy the time scale without drawing; update can append/replace whitespace or replace whitespace with a bar; historical updates can target whitespace or another series' time point; trailing whitespace must not cause the last actual bar to move backward. Popping returns removed items and updates the shared time scale across multiple series. | SR-001..013, SR-026..028, TS-028, PF-009..012 |
| `tests/type-checks/series.ts` (lines 22-151) | `e9dda86de28ac62dee34b5b2ff2d1550b4bff05d` | Compile-time examples cover all built-in series constructors/data shapes, series-specific options, valid/invalid option values, and null/undefined distinctions for autoscale providers and custom options. | SR-001, SR-017, SR-026, SR-029 |
| `tests/unittests/conflation.spec.ts` (lines 80-422) | `54405eb17186fcdf498b5756dc155dc3be44f7cd` | Conflation uses power-of-two levels, a maximum level, device-pixel-ratio and smoothing thresholds; tests cover empty/single data, exact multiples, remainders, recursive-vs-direct parity, custom-series reducers, streaming remainder merges, merge-range parity, OHLC integrity and defensive handling when a custom price-value builder is absent. | SR-032..035, EX-019, PF-021..023 |
| `tests/unittests/conflation-integration.spec.ts` (lines 50-137) | `1a459f99ccef15137f2860a432de97fbe8e643f8` | With conflation enabled, historical updates are rejected for Line and Bar; latest-bar changes use an efficient conflated-chunk update, new bars use the ordinary append path, rapid updates to one bar remain efficient, and enabled state is queryable. | SR-034, PF-022..023 |
| `src/model/data-conflater.ts` (pinned source, 531 lines) | `e50c86d71e692417cfbc931edd57c9dbe1b515e7` | Source inspection confirms cached level results keyed by original data identity, recursive construction from prior levels, last-chunk incremental update, pairwise aggregation and explicit remainder handling; custom series use a reducer and price-value builder. This is implementation evidence, not a copied implementation. | SR-032..035, EX-019, PF-021..023 |
| `src/model/conflation/constants.ts` (lines 1-22) | `d1b86f01fd42093e93f93c2c213b2df1fff0a01a` | Supported levels are `[2,4,8,16,32,64,128,256,512]`, maximum 512; the source threshold constant is 1 divided by device pixel ratio. | PF-021 |

## 2. Horizontal scale, scrolling and viewport compensation

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/unittests/time-scale.spec.ts` (lines 41-207) | `4b51074e847175b9c9f70a7c3fef24787ba84f5b` | Index/coordinate conversions are inverse within the scale; all conversions to coordinate for the same index agree. A requested logical range is applied even when fewer bars are visible than the configured minimum. `fitContent` remains usable with very large bar spacing and few bars. `timeToIndex` returns null for empty scale, absent time and time between points; nearest lookup handles before-first, after-last and between-point values distinctly. Animated scrolling has explicit start-time, final-frame and pre-start-frame behavior. | TS-001..007, TS-025..027 |
| `tests/unittests/chart-model-scroll.spec.ts` (lines 32-294) | `8574debec913b9eb22f3cbdfeef77e11cc327869` | Appending, prepending or removing bars during a drag must not create an unintended kinetic fling. When data arrives during a scroll, the visible position is compensated; multiple batches accumulate compensation; left-edge clamping and `fixLeftEdge` alter the boundary case; active kinetic animation must shift without jumping; a stopped animation must remain stopped. | TS-007..009, IN-001, IN-008, PF-010..011 |
| `tests/unittests/time-scale-animation-append.spec.ts` (lines 29-82) | `c7d6107ba0b9ab367dbc951515e6aba2f24780a1` | Bars appended mid-animation must not make the view jump; the animation must still finish at its target. The test uses a deterministic clock to make frame timing reproducible. | TS-027, PF-010 |
| `tests/unittests/kinetic-animation.spec.ts` (lines 17-79) | `ad0e104098d44f6305c9b2b9e97f92cbbb28546c` | Kinetic motion finishes only after duration; late frames clamp to the end position; pre-start frames remain at the start; too-slow gestures stop immediately; movement follows gesture direction. | IN-001, IN-008 |
| `tests/e2e/graphics/test-cases/time-scale/conflation-line-series.js` | `5dd47150ccd21c047a0a264488e080652d4341c8` | A 40k-point line series enables conflation and precomputation at a dense bar spacing, validating the graphics path for large continuous series. | SR-032, PF-021, PF-024 |
| `tests/e2e/graphics/test-cases/time-scale/conflation-smoothing-factor.js` | `cbb8ccfa3a5acaac2f8b38583ab8af5324b7ea52` | A large line series applies a global conflation factor and a distinct per-series override, validating visual behavior for a reduced visible-bar target. | SR-033, PF-021 |
| `tests/e2e/coverage/test-cases/time-scale/conflation.js` | `ef9fbee0d1aebfb9709914d5ae4d421d8d7f6892` | Coverage case enables conflation/precompute, sets a global threshold factor and overrides one histogram series with a different factor. | SR-032..033, PF-021, PF-024 |
| `tests/e2e/coverage/test-cases/plugins/custom-series-conflation.js` | `4349d4207de8e8fb0b7ecf4fcd21f1d7e9c78f1d` | A custom whisker/box series supplies a reducer for exactly two contexts, aggregates domain-specific quartiles/outliers, uses a price-value builder and consumes conflation metadata when sizing rendered bars. | SR-035, EX-019, PF-023 |
| `tests/unittests/timed-data.spec.ts` (lines 26-44) | `f01ba0d9d648119633bd6a5cd0e7707db98258e6` | Visible timed values are calculated for both the exact range and an extended range. | TS-004, TS-025 |
| `tests/e2e/interactions/test-cases/scroll-while-appending/drag-append-keeps-position.js` | `75aa6db9eba2f9ef991c4ef0eecbf50b4241452c` | Regression case proves append compensation must persist through the next pointer move, not only the append itself; otherwise the view snaps by many bars. Synthetic pointer events and a manual animation clock make the sequence deterministic. | IN-001, TS-007..009, PF-010 |
| `tests/e2e/interactions/test-cases/scroll-while-appending/animated-scroll-append.js` | `35ca421918b4df1b876bdfce12f79ecf71f276d4` | Appending during animated scroll changes the target distance; remaining frames may accelerate, but the viewport must not jump and must continue toward the newest bar. | TS-027, PF-010 |

## 3. Price scale, price lines and option semantics

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/unittests/price-scale.spec.ts` (lines 16-129) | `69593ba5031c98a4050c32cefbd749406efb53e3` | Visible price ranges are checked in both normal and logarithmic modes. | PS-001..006 |
| `tests/unittests/price-scale-api-options.spec.ts` (lines 46-119) | `25f2a4c5ff300a267abdd816e0a794a962cb9f87` | `options()` reads existing/default scale options; reflects applied changes; a not-yet-created overlay scale exposes the options it will be created with; chart-level overlay defaults are reflected; returned options are a copy rather than a shared object; a missing pane returns overlay defaults instead of throwing. | PS-010, PS-014..016 |
| `tests/unittests/price-scale-degenerate-range.spec.ts` (lines 27-98) | `0703ee45c3c8c3d35b19fdd4930f482166eb115d` | Constant very large prices still convert to finite coordinates; logarithmic mode remains stable for constant values; ordinary values preserve the minimum-move span. | PS-001..004, PF-001 |
| `tests/unittests/price-line-options-validator.spec.ts` (lines 7-42) | `ac0da8a233140a9a4061e2be7c9f3d2b8aa5b450` | A finite price is valid; hit-test tolerance may be omitted or non-negative; negative, non-numeric, Infinity and NaN values are rejected. | SR-030..031, EX-006 |
| `tests/unittests/apply-options-null.spec.ts` (lines 39-150) | `4865c5492320c7724eac05928dc4a4ac20793e37` | `null` can reset selected formatter/autoscale-provider options to built-ins; `undefined` is not uniformly equivalent to `null` (custom price formatter can remain, while autoscale provider follows a released compatibility behavior); `null` remains a value for other custom-series options. | CH-002..003, SR-017, SR-029, PS-010, TS-017 |
| `tests/unittests/series-options.spec.ts` (lines 7-17) | `4b83241d6dc76dcc6b68e7aa277a2d1b06fbb5e9` | Price precision derived from minimum price movement has a focused contract test. | SR-015, FM-008 |
| `tests/e2e/interactions/test-cases/markers/hit-test-after-timescale-change.js` | `c1bad98827fd19e7695b97e4bd3ef97558679f5a` | A marker remains discoverable through crosshair hover after a time-scale scroll; hovered object identity is preserved even when a price line overlaps the marker's price. | EX-006, EX-016..017, CR-009 |

## 4. Input and interaction policy

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/e2e/interactions/test-cases/mouse-wheel/default-scroll-handler.js` | `c9a6892970471f43b69093f833d242e67cb7147d` | Default wheel behavior changes the visible logical range in both horizontal and vertical directions. | IN-008 |
| `tests/e2e/interactions/test-cases/mouse-wheel/enabled-scroll-handler.js` | `8acf550ab210928d6dbb9f31491c755080084bd8` | Explicitly enabling mouse-wheel scroll and scale handlers changes the visible range. | IN-006, IN-008 |
| `tests/e2e/interactions/test-cases/mouse-wheel/disabled-scroll-handler.js` | `24b03d20b5e171989850bcfbf3624962007472d1` | Disabling both wheel handlers leaves the visible logical range unchanged. | IN-006, IN-008 |
| `tests/e2e/interactions/test-cases/touch/dont-horz-page-scroll-when-handle-scroll-is-enabled.js` | `2bd995eaa2c4c16485668b036b661000b7c14529` | Enabling horizontal touch drag prevents the containing page from horizontally scrolling during the chart gesture. | IN-007 |
| `tests/e2e/interactions/test-cases/plugins/hit-test-top.js` | `6df32dee752470f4b7e1a5a8e9a447fc3f2e8538` | Primitive hit testing returns cursor/object metadata and honors z-order/background-layer participation. | EX-006, EX-010, EX-013 |
| `tests/e2e/interactions/interactions-test-cases.ts` (lines 49-158) | `42a1314d6b341e3949ca31b6442413222ec582e2` | Interaction cases are grouped and run through a shared deterministic harness; this is a test runner, not itself the full interaction specification. | IN-001..009 |

## 5. Type-level public contract tests

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/type-checks/chart-options.ts` (lines 7-40) | `322ba86d3d1e6dc5c30603761e1af947760c80e2` | Chart options compile-time examples include nested partial options and optional/undefined formatter values. | CH-002..003 |
| `tests/type-checks/series.ts` (lines 22-151) | `e9dda86de28ac62dee34b5b2ff2d1550b4bff05d` | Built-in series generic definitions, data shapes, options, `null` and `undefined` compatibility are compile-time checked; invalid cross-series options are rejected. | SR-001, SR-017, SR-026, SR-029 |
| `tests/type-checks/series-markers.ts` (lines 13-123) | `900de824d901f7402625a181470c2f9784d551ac` | Marker plugin creation and subsequent `setMarkers` calls are type-checked against the series type and marker options. | EX-016..017 |

## 5.5. Formatting, data projection and renderer primitives

| Upstream source | Blob SHA | Observed contract / edge cases | Candela scenarios |
|---|---|---|---|
| `tests/unittests/color.spec.ts` (lines 44-89) | `bff906a91f38d329f422d3a87eb2ab423864db1e` | Contrast-color selection and gradient interpolation are tested at 0%, 50% and 100%. | FM-012 |
| `tests/unittests/default-tick-mark-formatter.spec.ts` (lines 14-72) | `c35ec52b88e8a9a938055bc8a6848bb618524b95` | Default tick labels distinguish year, month, day-of-month, time and time-with-seconds; a local DST skipped hour has a dedicated formatting case. | TS-015, FM-009..011 |
| `tests/unittests/format-date.spec.ts` (lines 7-59) | `3b5bbf7885788cda13c12a1077ef83a72431d73a` | Date-format tokens include yyyy, yy, MMMM, MMM, MM and dd; unsupported token sequences are ignored. | FM-001..002 |
| `tests/unittests/formatters.spec.ts` (lines 12-107) | `28a782f360b49151088e0026d895cd44ae84eec9` | Date, date-time, percent, price, time and volume formatters have independent contracts; price formatting rounds to the nearest minimum move when minMove is at least one. | FM-001..010 |
| `tests/unittests/get-series-data-creator.spec.ts` (lines 83-202) | `f437cb92a418e29038d6190a616838b3d676cd36` | Public data rows are converted for Line, Area, Baseline, Histogram, Bar and Candlestick series separately. | SR-001, SR-026 |
| `tests/unittests/get-series-plot-row-creator.spec.ts` (lines 10-149) | `046654c8e7fb80c4a482131dfbe8fdcac5e5f9ff` | Each built-in series type maps its public row into plot values independently, including OHLC-specific values. | SR-026 |
| `tests/unittests/plot-list.spec.ts` (lines 20-210) | `c1e47e6843eefb62c5c70c6968525be61bbf43c6` | Indexed plot search supports multiple strategies; min/max range queries handle non-consecutive indices and gaps; OHLC high/open/low/close selectors return the appropriate values. | PS-003..004, SR-028, PF-013 |
| `tests/unittests/delegate.spec.ts` (lines 7-23) | `25b31b8fe826a70f68c0cd4facaf3a84f60f8b02` | Event delegate `unsubscribeAll` releases every subscriber. | CH-010..012, TS-020/022/024, EX-008 |
| `tests/unittests/helpers.spec.ts` (lines 7-208) | `c6640b8065299a73bea7dff45651664fe380fd6f` | Deep merge distinguishes undefined and null, handles arrays/multiple sources/cycles, and protects against prototype/constructor pollution; clone protects against shadowed hasOwnProperty. | CH-003, SR-017, PS-010, TS-017 |
| `tests/unittests/make-font.spec.ts` (lines 7-22) | `0a418a58a45dcb4059264a30b232b063b032d641` | Font construction preserves family/style and supplies a default family when omitted. | FM-013 |
| `tests/unittests/text-width-cache.spec.ts` (lines 30-138) | `f2a9330eef08156d442662db826c5d41ccc38b70` | Text measurement cache matches measureText, purges entries, does not cache zero width for nonempty strings and supports optimization regexes. | FM-004, FM-013, PF-018 |
| `tests/unittests/walk-line.spec.ts` (lines 33-116) | `85044354e8d921d8ab9ad2a1b883cbb105ca9c73` | Curve control points avoid overshoot, retain flat segments, keep horizontal tangents at local extremes, handle two points and duplicate x coordinates without NaN. | FM-012, PF-018 |
## 5.6. Additional public API coverage cases

These pinned coverage cases exercise API composition and lifecycle in the browser harness. They are not substitutes for assertion-level unit tests, but they expose real public call sequences and integration boundaries.

| Upstream source | Blob SHA | Observable API sequence / contract | Candela scenarios |
|---|---|---|---|
| `tests/e2e/coverage/test-cases/chart/options.js` (lines 6-28) | `227212784a086bcbf2293125ea48fab7236a1d4f` | Reads chart options, applies nested chart options and series options after initial data setup. | CH-002..003, SR-017 |
| `tests/e2e/coverage/test-cases/chart/horizontal-scale.js` (lines 27-100) | `a1efba3cd65e82c05822511a79fa170e4b08a6ec` | Creates a chart with custom `HorzScaleBehaviorPrice`, supplies price-like horizontal values, and exercises diagonal scroll-up/right and down/left gestures. | TS-013, IN-008 |
| `tests/e2e/coverage/test-cases/chart/handle-scale.js` (lines 11-38) | `f49eabce3c86aa68e974ae4f1f4682e9dfc4bcc4` | Applies handle-scale options and drives combined axis gestures. | IN-006, IN-008 |
| `tests/e2e/coverage/test-cases/chart/handle-scroll.js` (lines 11-31) | `65b97d96feb26553c2ab8d6747dc528b384b9133` | Disables handleScroll and verifies chart gestures do not change the viewport. | IN-006, IN-008 |
| `tests/e2e/coverage/test-cases/chart/screenshot.js` (lines 5-25) | `f19a34b9ad94102f64c57c3cd0272d9204e26d65` | Exercises default screenshot, top-layer inclusion and crosshair inclusion as independent flags. | CH-018, FM-015 |
| `tests/e2e/coverage/test-cases/chart/yield-curve.js` (lines 1-115) | `293c00d1becccbc19ac531612380457d3d465fc0` | Creates a specialized yield-curve chart, attaches multiple series, appends/replaces data and performs shorter full replacements. | TS-014, SR-003..008, PF-010 |
| `tests/e2e/coverage/test-cases/interactions/tracking-mode.js` (lines 1-33) | `3ceabbc69f74e41de928862c3ed6caa32c301dab` | Drives long-touch and diagonal-swipe gestures through tracking mode. | IN-007, IN-010 |
| `tests/e2e/coverage/test-cases/panes/pane-api.js` (lines 13-47) | `1eba4cef4e7605310dd6850a8b9970b3ec1beca6` | Adds panes/series, queries pane list/index/height/series, changes height/stretch factor, reorders panes and queries the host element. | PN-008..013, PN-015, SR-023, SR-025 |
| `tests/e2e/coverage/test-cases/plugins/custom-series.js` (lines 1-362) | `5efb8e4a45a934af1278180efc7a96c0731b8485` | Custom series renderer consumes visible-range data, price conversions, options, type, price scale and `dataByIndex` with each mismatch direction; chart click/crosshair subscriptions are exercised. | SR-016, SR-019, SR-028, EX-005, EX-014..015 |
| `tests/e2e/coverage/test-cases/plugins/up-down-markers.js` (lines 5-47) | `fa1a29c58395bb54361f6b2008b8c2ce49e092e0` | Creates the up/down marker plugin on a yield-curve series, sets initial data and incrementally adds positive, neutral and negative events. | EX-002 |
| `tests/e2e/coverage/test-cases/price-scale/options.js` (lines 12-71) | `bf163ac7c3299a44a722c8560c3dbbeebcd6e308` | Reads left/right scale widths, applies scale options, moves series between left/right scales and exercises price/coordinate conversions. | PS-010..017, SR-016, SR-018 |
| `tests/e2e/coverage/test-cases/series/markers.js` (lines 9-35) | `02d58573065716616dc640c154ef59c9e6b62221` | Creates marker primitive, applies marker options and clears all markers with an empty array. | EX-016..017 |
| `tests/e2e/coverage/test-cases/series/price-line.js` (lines 5-66) | `b1274f584073d601fa156a289622bb31671468f9` | Creates several price lines, reads options, removes one and updates another. | SR-030..031 |
| `tests/e2e/coverage/test-cases/series/update-data.js` (lines 11-114) | `282cf9b3dd947e7f9e119fd07a134bd3eb3a6d3f` | Uses setData for initial series, updates latest and historical points across multiple series/scales, changes options and returns to real time. | SR-003..008, SR-034, TS-016, PF-010..011 |
| `tests/e2e/coverage/test-cases/time-scale/general.js` (lines 5-101) | `44763c6a3c86d7ee1b500762f2860429db152530` | Exercises conversions, dimensions, visible time range, edge fixing, scroll position, immediate/animated scrolling, real-time scroll, reset and lock-visible-range-on-resize. | TS-001..007, TS-016..018, TS-025..029 |
| `tests/e2e/coverage/test-cases/time-scale/seconds.js` (lines 13-41) | `60e44a2feafde593d4485ba673a110474d0757f9` | Enables time and seconds visibility and exercises second-resolution time labels. | TS-015, TS-017, FM-009..011 |
## 6. Public examples and documentation

| Upstream source | Blob SHA | Observable behavior documented | Candela scenarios |
|---|---|---|---|
| `website/examples/data/realtime-updates.mdx` (lines 19-37) | `9e82468321350ab0c7c0f603cab2488966556014` | Initial history uses `setData`; live ticks use `update`; calling `setData` every tick redraws the full series and resets user scroll; `scrollToRealTime` returns to the newest bar after navigating away. | SR-003..008, TS-007, TS-016, PF-010 |
| `website/examples/data/infinite-history.mdx` (lines 19-29) | `ad50e22d8190b40d8d57d2f1d2d2cdbdb1814321` | Visible bar count is derived from time-scale width/bar spacing; history is fetched when scrolling backward; older data is merged with already-loaded data and supplied as a replacement. | SR-003..004, TS-018, TS-025, PF-009..010 |
| `website/examples/data/whitespace.mdx` (lines 19-28) | `09d2e24b6e9fa908440a023ab960fac4aaef0fff` | A time-only row reserves a time-scale point but draws nothing, leaving a visual gap for periods without data. | SR-026, SR-027, TS-011..012 |
| `website/examples/markers-and-lines/series-markers.mdx` (lines 20-38) | `b0ca30caee5d40a412622e44b0f42715d7ca4ae0` | Markers attach to a data point with position/shape/color/optional text; marker vertical placement comes from the data point rather than an explicit price; `setMarkers` replaces the collection and an empty array clears it. | EX-016..017 |
| `website/examples/time-scale/visible-range.mdx` (lines 25-41) | `61453faefe45d3f53b04db941cf5f3d435ef0b49` | Time-based visible ranges clamp to available data; to preserve blank space beyond the data edges, disable edge fixing and use logical ranges; `timeToIndex` can anchor a logical range around a date while preserving zoom. | TS-003..006, TS-025..026 |
| `website/examples/price-scales/price-scale-modes.mdx` (lines 25-47) | `2f1a60f8ca4b18fa1f1bfd073b1f4618d5530e27` | All series assigned to one price scale share its mode; a series requiring a different mode must be placed on another scale. | PS-013..016 |
| `website/docs/panes.md` (lines 5-24) | `29d9383d97ab2e4423953dc317903c3bb35cd9bb` | A chart starts with one pane; panes can be added, series moved, pane height adjusted and panes removed; separator and resize options are part of pane layout. | PN-001..015, SR-023, SR-025 |
| `website/docs/plugins/custom_series.md` (lines 7-142) | `ae6565acb722c7a296ecb30d6b8218cb4f558e23` | Custom series mirrors the built-in series API; the view supplies a renderer, receives current data/options, exposes visible-range data, builds price values for autoscale, marks whitespace and may implement hit testing. | EX-005, EX-014..015 |
| `website/docs/plugins/series-primitives.mdx` (lines 7-141) | `2b62b6b428e94428b48fa089b5f2756a3cedaa23` | Series primitives attach/detach from a series; primitive state, views and renderers have separate responsibilities; views are collected on redraw; z-order and draw/drawBackground affect rendering; axis and pane views are distinct. | EX-003, EX-006, EX-008..012 |
| `website/docs/plugins/pane-primitives.md` (lines 7-68) | `b4ba3742a009c2706c665df2b2a5ed78122ae9fc` | Pane primitives attach to a pane, not a series; only pane views are supplied; attached context contains chart/requestUpdate but no series; there is no autoscale contribution. | EX-004, EX-010, EX-012..013, PN-012 |

## 7. Time-zone and indicator product boundaries

| Upstream source | Blob SHA | Observed policy | Candela implication |
|---|---|---|---|
| `website/docs/time-zones.md` (lines 5-20, 39-127) | `c73387602b2ab75ac2f2ea729abec780bf57656f` | Lightweight Charts does not perform timezone conversion; it consumes UTC values exactly as supplied. Hosts must preprocess timestamps. DST can create repeated local times that violate ascending order; business-day dates usually should not be shifted. The documentation recommends reusing formatters and, for large datasets, using a binary-search starting offset followed by an offset-change scan. | Preserve UTC as the canonical time identity and never silently mutate input timestamps. Any native IANA display-zone support is an explicit Candela enhancement, not default LWC parity. Map to TS-028 and FM-010. |
| `website/tutorials/analysis-indicators.mdx` (lines 7-90, 100-178) | `cc57d5332e827f5f2c3a4f48f128fbabfa79d60f` | Indicators are examples, not a built-in library or package-manager API. A helper creates a derived series, calculates initial values, subscribes to source-series data changes through a primitive, recalculates and updates the derived series. A pure calculation function is the alternative for static data/manual scheduling. | Keep indicator registry/configuration and derived-series orchestration outside the chart model/renderer core. Existing isolated calculation types may remain modular or be extracted to a dedicated crate; the desktop app owns selection/configuration and derived-series lifecycle. Map to G-014. |

## 8. Architecture conclusions

1. **Data updates are not interchangeable.** Use full replacement for initial data/reconciliation, append/latest replacement for live updates, and a separately specified historical-correction path. Do not rebuild the entire series on every live tick.
2. **Shared time-domain ownership is chart-wide.** Series removal, historical corrections and whitespace changes can alter logical indexes and require coherent reconciliation across other series.
3. **Viewport compensation is part of data correctness.** Appends during drag or animated scroll must not move the view unexpectedly; compensation must persist through later pointer moves and animation frames.
4. **Time and logical ranges have different boundary semantics.** Time ranges clamp to actual data; logical ranges can represent blank space outside the data when edge fixing is disabled.
5. **Price scale mode is shared by all series assigned to that scale.** Independent modes require separate scale identities/assignments.
6. **Markers, price lines, custom series and primitives are lifecycle-managed extensions.** Hit testing, z-order, axis/pane views, invalidation and detach cleanup are observable behavior, not merely rendering details.
7. **Indicators are not chart-core features.** The chart library renders derived series; indicator math, configuration and incremental calculation belong to a separate module/crate.
8. **Drawing tools are application features.** The chart library supplies primitive and hit-test extension points; the toolbar, tool registry, editing model, persistence and undo policy belong above the chart engine.
9. **UTC is the compatibility baseline.** Optional timezone-aware display is a deliberate product extension and must not change canonical data ordering/identity.

## Remaining audit work

- Inspect the remaining public test files for any API family not represented above, especially markers/up-down markers, price lines, pane resizing, touch gestures and specialized horizontal behaviors.
- Convert each cited upstream observation into the exact local scenario/test assertion mapping required by G-002; upstream test names are evidence sources, not tests to copy.
- Record any deliberate behavior differences as explicit decisions in the [Phase 0 gap register](lightweight-charts-v5.3-phase-0-gap-register.md).