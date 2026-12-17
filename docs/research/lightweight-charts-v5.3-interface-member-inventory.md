# Lightweight Charts v5.3.0 â€” interface member disposition inventory

- Source: published `lightweight-charts@5.3.0/dist/typings.d.ts` (SHA-256 `1984f2ce777aa16da94ee9a2d66185d1d2f9c21a6d902a0959bd65c566cc879`).
- Enumerates every top-level member of every published interface. Signatures are taken verbatim from the declaration bundle with comments omitted.
- For the 154 central methods/function properties, disposition and scenario IDs are member-specific from the [method crosswalk](lightweight-charts-v5.3-method-signature-crosswalk.md). Other fields inherit the parent interface disposition and scenario family; that inheritance is a scope marker, not field-level conformance evidence.
- Full declaration blocks remain available in the [complete signature index](lightweight-charts-v5.3-published-signature-index.md).

## AreaData (3 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `lineColor` | `lineColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topColor` | `topColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomColor` | `bottomColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## AreaStyleOptions (17 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `topColor` | `topColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomColor` | `bottomColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `relativeGradient` | `relativeGradient: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `invertFilledArea` | `invertFilledArea: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineColor` | `lineColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineStyle` | `lineStyle: LineStyle` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineWidth` | `lineWidth: LineWidth` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineType` | `lineType: LineType` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineVisible` | `lineVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersVisible` | `pointMarkersVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersRadius` | `pointMarkersRadius?: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerVisible` | `crosshairMarkerVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerRadius` | `crosshairMarkerRadius: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderColor` | `crosshairMarkerBorderColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBackgroundColor` | `crosshairMarkerBackgroundColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderWidth` | `crosshairMarkerBorderWidth: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lastPriceAnimation` | `lastPriceAnimation: LastPriceAnimationMode` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## AutoScaleMargins (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `below` | `below: number` | **Partial** | PS-001..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `above` | `above: number` | **Partial** | PS-001..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## AutoscaleInfo (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-036.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `priceRange` | `priceRange: PriceRange \| null` | **Partial** | PS-001..017; SR-036 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `margins` | `margins?: AutoScaleMargins` | **Partial** | PS-001..017; SR-036 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## AxisDoubleClickOptions (2 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## AxisPressedMouseMoveOptions (2 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BarData (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BarStyleOptions (4 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `upColor` | `upColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `downColor` | `downColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `openVisible` | `openVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `thinBars` | `thinBars: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BarsInfo (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `barsBefore` | `barsBefore: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `barsAfter` | `barsAfter: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BaseValuePrice (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: "price"` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BaselineData (6 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `topFillColor1` | `topFillColor1?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topFillColor2` | `topFillColor2?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topLineColor` | `topLineColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomFillColor1` | `bottomFillColor1?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomFillColor2` | `bottomFillColor2?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomLineColor` | `bottomLineColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BaselineStyleOptions (20 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `baseValue` | `baseValue: BaseValueType` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `relativeGradient` | `relativeGradient: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topFillColor1` | `topFillColor1: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topFillColor2` | `topFillColor2: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topLineColor` | `topLineColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomFillColor1` | `bottomFillColor1: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomFillColor2` | `bottomFillColor2: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomLineColor` | `bottomLineColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineWidth` | `lineWidth: LineWidth` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineStyle` | `lineStyle: LineStyle` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineType` | `lineType: LineType` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineVisible` | `lineVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersVisible` | `pointMarkersVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersRadius` | `pointMarkersRadius?: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerVisible` | `crosshairMarkerVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerRadius` | `crosshairMarkerRadius: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderColor` | `crosshairMarkerBorderColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBackgroundColor` | `crosshairMarkerBackgroundColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderWidth` | `crosshairMarkerBorderWidth: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lastPriceAnimation` | `lastPriceAnimation: LastPriceAnimationMode` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## BusinessDay (3 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `year` | `year: number` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `month` | `month: number` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `day` | `day: number` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CandlestickData (3 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderColor` | `borderColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `wickColor` | `wickColor?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CandlestickStyleOptions (10 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `upColor` | `upColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `downColor` | `downColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `wickVisible` | `wickVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderVisible` | `borderVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderColor` | `borderColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderUpColor` | `borderUpColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderDownColor` | `borderDownColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `wickColor` | `wickColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `wickUpColor` | `wickUpColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `wickDownColor` | `wickDownColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## ChartOptionsBase (18 members)

- API family: Chart constructors and chart model; parent disposition: **Partial**; scenarios: CH-001..018; IN-010..011; PN-016; PS-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `width` | `width: number` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `height` | `height: number` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `autoSize` | `autoSize: boolean` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `layout` | `layout: LayoutOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `leftPriceScale` | `leftPriceScale: VisiblePriceScaleOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `rightPriceScale` | `rightPriceScale: VisiblePriceScaleOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `defaultVisiblePriceScaleId` | `defaultVisiblePriceScaleId: "left" \| "right"` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `overlayPriceScales` | `overlayPriceScales: OverlayPriceScaleOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `timeScale` | `timeScale: HorzScaleOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshair` | `crosshair: CrosshairOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `grid` | `grid: GridOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `handleScroll` | `handleScroll: HandleScrollOptions \| boolean` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `handleScale` | `handleScale: HandleScaleOptions \| boolean` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `kineticScroll` | `kineticScroll: KineticScrollOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `trackingMode` | `trackingMode: TrackingModeOptions` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `localization` | `localization: LocalizationOptionsBase` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `addDefaultPane` | `addDefaultPane: boolean` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hoveredSeriesOnTop` | `hoveredSeriesOnTop: boolean` | **Partial** | CH-001..018; IN-010..011; PN-016; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## ChartOptionsImpl (1 members)

- API family: Chart constructors and chart model; parent disposition: **Partial**; scenarios: CH-002..004.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `localization` | `localization: LocalizationOptions<HorzScaleItem>` | **Partial** | CH-002..004 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CrosshairLineOptions (6 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `width` | `width: LineWidth` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `style` | `style: LineStyle` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `labelVisible` | `labelVisible: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `labelBackgroundColor` | `labelBackgroundColor: string` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CrosshairOptions (4 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `mode` | `mode: CrosshairMode` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `vertLine` | `vertLine: CrosshairLineOptions` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `horzLine` | `horzLine: CrosshairLineOptions` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `doNotSnapToHiddenSeriesIndices` | `doNotSnapToHiddenSeriesIndices: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomBarItemData (4 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `x` | `x: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `time` | `time: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `originalData` | `originalData: TData` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `barColor` | `barColor: string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomConflationContext (5 members)

- API family: Panes, primitives and custom series; parent disposition: **Missing**; scenarios: EX-019; SR-035; PF-023.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `data` | `readonly data: TData` | **Missing** | EX-019; SR-035; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `index` | `readonly index: number` | **Missing** | EX-019; SR-035; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `originalTime` | `readonly originalTime: HorzScaleItem` | **Missing** | EX-019; SR-035; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `time` | `readonly time: unknown` | **Missing** | EX-019; SR-035; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceValues` | `readonly priceValues: CustomSeriesPricePlotValues` | **Missing** | EX-019; SR-035; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomData (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomSeriesHitTestResult (5 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `distance` | `distance: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `objectId` | `objectId?: string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `type` | `type?: "point" \| "line" \| "range" \| "custom"` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `cursorStyle` | `cursorStyle?: string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hitTestData` | `hitTestData?: unknown` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomSeriesWhitespaceData (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: HorzScaleItem` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `customValues` | `customValues?: Record<string, unknown>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## CustomStyleOptions (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## DrawingUtils (1 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `setLineStyle` | `readonly setLineStyle: (ctx: CanvasRenderingContext2D, lineStyle: LineStyle) => void` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## GridLineOptions (3 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `style` | `style: LineStyle` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible: boolean` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## GridOptions (2 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `vertLines` | `vertLines: GridLineOptions` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `horzLines` | `horzLines: GridLineOptions` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HandleScaleOptions (4 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `mouseWheel` | `mouseWheel: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pinch` | `pinch: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `axisPressedMouseMove` | `axisPressedMouseMove: AxisPressedMouseMoveOptions \| boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `axisDoubleClickReset` | `axisDoubleClickReset: AxisDoubleClickOptions \| boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HandleScrollOptions (4 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `mouseWheel` | `mouseWheel: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pressedMouseMove` | `pressedMouseMove: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `horzTouchDrag` | `horzTouchDrag: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `vertTouchDrag` | `vertTouchDrag: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HistogramData (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HistogramStyleOptions (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `base` | `base: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HorzScaleOptions (26 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `rightOffset` | `rightOffset: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `rightOffsetPixels` | `rightOffsetPixels?: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `barSpacing` | `barSpacing: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minBarSpacing` | `minBarSpacing: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `maxBarSpacing` | `maxBarSpacing: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fixLeftEdge` | `fixLeftEdge: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fixRightEdge` | `fixRightEdge: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lockVisibleTimeRangeOnResize` | `lockVisibleTimeRangeOnResize: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `rightBarStaysOnScroll` | `rightBarStaysOnScroll: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderVisible` | `borderVisible: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderColor` | `borderColor: string` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `timeVisible` | `timeVisible: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `secondsVisible` | `secondsVisible: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `shiftVisibleRangeOnNewBar` | `shiftVisibleRangeOnNewBar: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `allowShiftVisibleRangeOnWhitespaceReplacement` | `allowShiftVisibleRangeOnWhitespaceReplacement: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `ticksVisible` | `ticksVisible: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickMarkMaxCharacterLength` | `tickMarkMaxCharacterLength?: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `uniformDistribution` | `uniformDistribution: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minimumHeight` | `minimumHeight: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `allowBoldLabels` | `allowBoldLabels: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `ignoreWhitespaceIndices` | `ignoreWhitespaceIndices: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `enableConflation` | `enableConflation: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `conflationThresholdFactor` | `conflationThresholdFactor?: number` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `precomputeConflationOnInit` | `precomputeConflationOnInit: boolean` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `precomputeConflationPriority` | `precomputeConflationPriority: "background" \| "user-visible" \| "user-blocking"` | **Partial** | TS-001..029; IN-008; IN-011; PF-010; SR-032; PF-021..024 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## HoveredInfo (6 members)

- API family: Events and interaction payloads; parent disposition: **Missing**; scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: HoveredItemType` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `sourceKind` | `sourceKind: "series" \| "series-primitive" \| "pane-primitive"` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `objectKind` | `objectKind: "series" \| "custom-object" \| "custom-price-line" \| "series-marker" \| "primitive"` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `series` | `series?: ISeriesApi<SeriesType, HorzScaleItem>` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `objectId` | `objectId?: unknown` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `paneIndex` | `paneIndex?: number` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## IChartApi (1 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: DeepPartial<ChartOptions>): void` | **Missing** | CH-002..003 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IChartApiBase (26 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..011; CR-005..010; PN-001..017.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `remove` | `remove(): void` | **Missing** | CH-005..006 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `resize` | `resize(width: number, height: number, forceRepaint?: boolean): void` | **Missing** | CH-004; CH-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `addCustomSeries` | `addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>, paneIndex?: number): ISeriesApi<"Custom", HorzScaleItem, TData \| WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>` | **Missing** | EX-005; EX-014..015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `addSeries` | `addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, HorzScaleItem>` | **Missing** | SR-001 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `removeSeries` | `removeSeries(seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void` | **Missing** | CH-009; SR-002 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeClick` | `subscribeClick(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeClick` | `unsubscribeClick(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeDblClick` | `subscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeDblClick` | `unsubscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeCrosshairMove` | `subscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-012; CR-005..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeCrosshairMove` | `unsubscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void` | **Missing** | CH-012; CR-005..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceScale` | `priceScale(priceScaleId: string, paneIndex?: number): IPriceScaleApi` | **Missing** | CH-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `timeScale` | `timeScale(): ITimeScaleApi<HorzScaleItem>` | **Missing** | CH-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `applyOptions` | `applyOptions(options: DeepPartial<ChartOptionsImpl<HorzScaleItem>>): void` | **Missing** | CH-002..003; IN-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `options` | `options(): Readonly<ChartOptionsImpl<HorzScaleItem>>` | **Missing** | CH-002..003 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `takeScreenshot` | `takeScreenshot(addTopLayer?: boolean, includeCrosshair?: boolean): HTMLCanvasElement` | **Missing** | CH-007; CH-018; FM-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `addPane` | `addPane(preserveEmptyPane?: boolean): IPaneApi<HorzScaleItem>` | **Missing** | PN-001..008; PN-016 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `panes` | `panes(): IPaneApi<HorzScaleItem>[]` | **Missing** | PN-001..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `removePane` | `removePane(index: number): void` | **Missing** | PN-001..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `swapPanes` | `swapPanes(first: number, second: number): void` | **Missing** | PN-009..010; PN-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `autoSizeActive` | `autoSizeActive(): boolean` | **Missing** | CH-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `chartElement` | `chartElement(): HTMLDivElement` | **N/A Ã¢â‚¬â€ native host adaptation required** | CH-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setCrosshairPosition` | `setCrosshairPosition(price: number, horizontalPosition: HorzScaleItem, seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void` | **Missing** | CR-007 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `clearCrosshairPosition` | `clearCrosshairPosition(): void` | **Missing** | CR-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `paneSize` | `paneSize(paneIndex?: number): PaneSize` | **Missing** | CH-016 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `horzBehaviour` | `horzBehaviour(): IHorzScaleBehavior<HorzScaleItem>` | **Missing** | CH-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ICustomSeriesPaneRenderer (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `draw` | `draw(target: CanvasRenderingTarget2D, priceConverter: PriceToCoordinateConverter, isHovered: boolean, hitTestData?: unknown): void` | **Partial** | EX-005; EX-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `hitTest` | `hitTest?(x: Coordinate, y: Coordinate, priceConverter: PriceToCoordinateConverter): CustomSeriesHitTestResult \| null` | **Partial** | EX-006; EX-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ICustomSeriesPaneView (7 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..019; DR-001..009; SR-035; PF-023.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `renderer` | `renderer(): ICustomSeriesPaneRenderer` | **Partial** | EX-005; EX-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `update` | `update(data: PaneRendererCustomData<HorzScaleItem, TData>, seriesOptions: TSeriesOptions): void` | **Partial** | EX-005; EX-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceValueBuilder` | `priceValueBuilder(plotRow: TData): CustomSeriesPricePlotValues` | **Partial** | EX-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `isWhitespace` | `isWhitespace(data: TData \| CustomSeriesWhitespaceData<HorzScaleItem>): data is CustomSeriesWhitespaceData<HorzScaleItem>` | **Partial** | EX-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `defaultOptions` | `defaultOptions(): TSeriesOptions` | **Partial** | EX-005 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `destroy` | `destroy?(): void` | **Partial** | EX-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `conflationReducer` | `conflationReducer?(item1: CustomConflationContext<HorzScaleItem, TData>, item2: CustomConflationContext<HorzScaleItem, TData>): TData` | **Partial** | EX-015; PF-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IHorzScaleBehavior (13 members)

- API family: Horizontal scale and time; parent disposition: **Missing**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `options` | `options(): ChartOptionsImpl<HorzScaleItem>` | **Missing** | TS-013..014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setOptions` | `setOptions(options: ChartOptionsImpl<HorzScaleItem>): void` | **Missing** | TS-013..014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `preprocessData` | `preprocessData(data: DataItem<HorzScaleItem> \| DataItem<HorzScaleItem>[]): void` | **Missing** | TS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `convertHorzItemToInternal` | `convertHorzItemToInternal(item: HorzScaleItem): InternalHorzScaleItem` | **Missing** | TS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `createConverterToInternalObj` | `createConverterToInternalObj(data: SeriesDataItemTypeMap<HorzScaleItem>[SeriesType][]): HorzScaleItemConverterToInternalObj<HorzScaleItem>` | **Missing** | TS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `key` | `key(internalItem: InternalHorzScaleItem \| HorzScaleItem): InternalHorzScaleItemKey` | **Missing** | TS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `cacheKey` | `cacheKey(internalItem: InternalHorzScaleItem): number` | **Missing** | TS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `updateFormatter` | `updateFormatter(options: LocalizationOptions<HorzScaleItem>): void` | **Missing** | TS-013; FM-002 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `formatHorzItem` | `formatHorzItem(item: InternalHorzScaleItem): string` | **Missing** | TS-013; FM-002 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `formatTickmark` | `formatTickmark(item: TickMark, localizationOptions: LocalizationOptions<HorzScaleItem>): string` | **Missing** | TS-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `maxTickMarkWeight` | `maxTickMarkWeight(marks: TimeMark[]): TickMarkWeightValue` | **Missing** | TS-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `fillWeightsForPoints` | `fillWeightsForPoints(sortedTimePoints: readonly Mutable<TimeScalePoint>[], startIndex: number): void` | **Missing** | TS-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `shouldResetTickmarkLabels` | `shouldResetTickmarkLabels?(tickMarks: readonly TickMark[]): boolean` | **Missing** | TS-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPaneApi (15 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `getHeight` | `getHeight(): number` | **Partial** | PN-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setHeight` | `setHeight(height: number): void` | **Partial** | PN-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `moveTo` | `moveTo(paneIndex: number): void` | **Missing** | PN-009 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `paneIndex` | `paneIndex(): number` | **Missing** | PN-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getSeries` | `getSeries(): ISeriesApi<SeriesType, HorzScaleItem>[]` | **Missing** | PN-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getHTMLElement` | `getHTMLElement(): HTMLElement \| null` | **N/A Ã¢â‚¬â€ native host handle** | PN-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `attachPrimitive` | `attachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void` | **Partial** | PN-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `detachPrimitive` | `detachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void` | **Partial** | PN-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceScale` | `priceScale(priceScaleId: string): IPriceScaleApi` | **Missing** | PN-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setPreserveEmptyPane` | `setPreserveEmptyPane(preserve: boolean): void` | **Missing** | PN-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `preserveEmptyPane` | `preserveEmptyPane(): boolean` | **Missing** | PN-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getStretchFactor` | `getStretchFactor(): number` | **Partial** | PN-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setStretchFactor` | `setStretchFactor(stretchFactor: number): void` | **Partial** | PN-015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `addCustomSeries` | `addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>): ISeriesApi<"Custom", HorzScaleItem, TData \| WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>` | **Partial** | EX-005; EX-014..015 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `addSeries` | `addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T]): ISeriesApi<T, HorzScaleItem>` | **Partial** | SR-001; PN-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPanePrimitiveBase (5 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `updateAllViews` | `updateAllViews?(): void` | **Partial** | EX-004; EX-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `paneViews` | `paneViews?(): readonly IPanePrimitivePaneView[]` | **Partial** | EX-010; EX-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `attached` | `attached?(param: TPaneAttachedParameters): void` | **Partial** | EX-004; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `detached` | `detached?(): void` | **Partial** | EX-004; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `hitTest` | `hitTest?(x: number, y: number): PrimitiveHoveredItem \| null` | **Partial** | EX-006; EX-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPanePrimitivePaneView (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `zOrder` | `zOrder?(): PrimitivePaneViewZOrder` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `renderer` | `renderer(): IPrimitivePaneRenderer \| null` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## IPanePrimitiveWrapper (3 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `detach` | `detach: () => void` | **Partial** | EX-004; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getPane` | `getPane: () => IPaneApi<T>` | **Partial** | EX-004; PN-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `applyOptions` | `applyOptions?: (options: DeepPartial<Options>) => void` | **Partial** | EX-004; EX-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPriceFormatter (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `format` | `format(price: number): string` | **Partial** | SR-015; FM-001 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `formatTickmarks` | `formatTickmarks(prices: readonly number[]): string[]` | **Partial** | SR-015; FM-001 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPriceLine (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: Partial<PriceLineOptions>): void` | **Partial** | SR-031 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `options` | `options(): Readonly<PriceLineOptions>` | **Partial** | SR-031 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPriceScaleApi (6 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: DeepPartial<PriceScaleOptions>): void` | **Partial** | PS-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `options` | `options(): Readonly<PriceScaleOptions>` | **Partial** | PS-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `width` | `width(): number` | **Partial** | PS-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setVisibleRange` | `setVisibleRange(range: IRange<number>): void` | **Partial** | PS-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getVisibleRange` | `getVisibleRange(): IRange<number> \| null` | **Partial** | PS-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setAutoScale` | `setAutoScale(on: boolean): void` | **Partial** | PS-013 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IPrimitivePaneRenderer (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `draw` | `draw(target: CanvasRenderingTarget2D, utils?: DrawingUtils): void` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `drawBackground` | `drawBackground?(target: CanvasRenderingTarget2D, utils?: DrawingUtils): void` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## IPrimitivePaneView (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `zOrder` | `zOrder?(): PrimitivePaneViewZOrder` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `renderer` | `renderer(): IPrimitivePaneRenderer \| null` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## IRange (2 members)

- API family: Shared values, formatting and options; parent disposition: **Partial**; scenarios: FM-001..015; SR-016; TS-015.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `from` | `from: T` | **Partial** | FM-001..015; SR-016; TS-015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `to` | `to: T` | **Partial** | FM-001..015; SR-016; TS-015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## ISeriesApi (25 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..037; EX-001..019; PF-009..012; PS-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `priceFormatter` | `priceFormatter(): IPriceFormatter` | **Partial** | SR-015; FM-001 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceToCoordinate` | `priceToCoordinate(price: number): Coordinate \| null` | **Partial** | SR-016 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `coordinateToPrice` | `coordinateToPrice(coordinate: number): BarPrice \| null` | **Partial** | SR-016 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `barsInLogicalRange` | `barsInLogicalRange(range: IRange<number>): BarsInfo<HorzScaleItem> \| null` | **Partial** | SR-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `applyOptions` | `applyOptions(options: TPartialOptions): void` | **Partial** | SR-017; SR-029; SR-036 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `options` | `options(): Readonly<TOptions>` | **Partial** | SR-017; SR-029 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceScale` | `priceScale(): IPriceScaleApi` | **Partial** | SR-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setData` | `setData(data: TData[]): void` | **Partial** | SR-003..004; SR-037 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `update` | `update(bar: TData, historicalUpdate?: boolean): void` | **Partial** | SR-005..008; IN-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `pop` | `pop(count: number): TData[]` | **Partial** | SR-009 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `dataByIndex` | `dataByIndex(logicalIndex: number, mismatchDirection?: MismatchDirection): TData \| null` | **Partial** | SR-010; SR-028 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `data` | `data(): readonly TData[]` | **Partial** | SR-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeDataChanged` | `subscribeDataChanged(handler: DataChangedHandler): void` | **Partial** | SR-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeDataChanged` | `unsubscribeDataChanged(handler: DataChangedHandler): void` | **Partial** | SR-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `createPriceLine` | `createPriceLine(options: CreatePriceLineOptions): IPriceLine` | **Partial** | SR-030 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `removePriceLine` | `removePriceLine(line: IPriceLine): void` | **Partial** | SR-030 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceLines` | `priceLines(): IPriceLine[]` | **Partial** | SR-030 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `seriesType` | `seriesType(): TSeriesType` | **Missing** | SR-019 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `lastValueData` | `lastValueData(globalLast: boolean): LastValueDataResult` | **Partial** | SR-020 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `attachPrimitive` | `attachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void` | **Partial** | SR-021; EX-003; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `detachPrimitive` | `detachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void` | **Partial** | SR-022; EX-003; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `moveToPane` | `moveToPane(paneIndex: number): void` | **Missing** | SR-023 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `seriesOrder` | `seriesOrder(): number` | **Missing** | SR-024 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setSeriesOrder` | `setSeriesOrder(order: number): void` | **Missing** | SR-024 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getPane` | `getPane(): IPaneApi<HorzScaleItem>` | **Missing** | SR-025 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ISeriesMarkersPluginApi (3 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `setMarkers` | `setMarkers: (markers: SeriesMarker<HorzScaleItem>[]) => void` | **Partial** | EX-016..017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `markers` | `markers: () => readonly SeriesMarker<HorzScaleItem>[]` | **Partial** | EX-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `detach` | `detach: () => void` | **Partial** | EX-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ISeriesPrimitiveAxisView (7 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `coordinate` | `coordinate(): number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fixedCoordinate` | `fixedCoordinate?(): number \| undefined` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `text` | `text(): string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `textColor` | `textColor(): string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `backColor` | `backColor(): string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible?(): boolean` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickVisible` | `tickVisible?(): boolean` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## ISeriesPrimitiveBase (10 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `updateAllViews` | `updateAllViews?(): void` | **Partial** | EX-003; EX-008 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceAxisViews` | `priceAxisViews?(): readonly ISeriesPrimitiveAxisView[]` | **Partial** | EX-009 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `timeAxisViews` | `timeAxisViews?(): readonly ISeriesPrimitiveAxisView[]` | **Partial** | EX-009 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `paneViews` | `paneViews?(): readonly IPrimitivePaneView[]` | **Partial** | EX-010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `priceAxisPaneViews` | `priceAxisPaneViews?(): readonly IPrimitivePaneView[]` | **Partial** | EX-009..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `timeAxisPaneViews` | `timeAxisPaneViews?(): readonly IPrimitivePaneView[]` | **Partial** | EX-009..010 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `autoscaleInfo` | `autoscaleInfo?(startTimePoint: Logical, endTimePoint: Logical): AutoscaleInfo \| null` | **Partial** | EX-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `attached` | `attached?(param: TSeriesAttachedParameters): void` | **Partial** | EX-003; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `detached` | `detached?(): void` | **Partial** | EX-003; EX-012 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `hitTest` | `hitTest?(x: number, y: number): PrimitiveHoveredItem \| null` | **Partial** | EX-006 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ISeriesPrimitiveWrapper (3 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `detach` | `detach: () => void` | **Partial** | EX-003; EX-012; EX-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getSeries` | `getSeries: () => ISeriesApi<SeriesType, T>` | **Partial** | EX-003; EX-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `applyOptions` | `applyOptions?: (options: DeepPartial<Options>) => void` | **Partial** | EX-003; EX-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ISeriesUpDownMarkerPluginApi (6 members)

- API family: Series API, data, options and markers; parent disposition: **Missing**; scenarios: EX-002; EX-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `applyOptions` | `applyOptions: (options: Partial<UpDownMarkersPluginOptions>) => void` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setData` | `setData: (data: TData[]) => void` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `update` | `update: (data: TData, historicalUpdate?: boolean) => void` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `markers` | `markers: () => readonly SeriesUpDownMarker<HorzScaleItem>[]` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setMarkers` | `setMarkers: (markers: SeriesUpDownMarker<HorzScaleItem>[]) => void` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `clearMarkers` | `clearMarkers: () => void` | **Missing** | EX-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ITimeScaleApi (24 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..029.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `scrollPosition` | `scrollPosition(): number` | **Partial** | TS-016 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `scrollToPosition` | `scrollToPosition(position: number, animated: boolean): void` | **Partial** | TS-007; IN-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `scrollToRealTime` | `scrollToRealTime(): void` | **Partial** | TS-007; IN-011 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getVisibleRange` | `getVisibleRange(): IRange<HorzScaleItem> \| null` | **Partial** | TS-004 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setVisibleRange` | `setVisibleRange(range: IRange<HorzScaleItem>): void` | **Partial** | TS-005; TS-025 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `getVisibleLogicalRange` | `getVisibleLogicalRange(): LogicalRange \| null` | **Partial** | TS-004 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `setVisibleLogicalRange` | `setVisibleLogicalRange(range: IRange<number>): void` | **Partial** | TS-005; TS-025 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `resetTimeScale` | `resetTimeScale(): void` | **Partial** | TS-006 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `fitContent` | `fitContent(): void` | **Partial** | TS-006 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `logicalToCoordinate` | `logicalToCoordinate(logical: Logical): Coordinate \| null` | **Partial** | TS-002 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `coordinateToLogical` | `coordinateToLogical(x: number): Logical \| null` | **Partial** | TS-002 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `timeToIndex` | `timeToIndex(time: HorzScaleItem, findNearest?: boolean): TimePointIndex \| null` | **Partial** | TS-003 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `timeToCoordinate` | `timeToCoordinate(time: HorzScaleItem): Coordinate \| null` | **Partial** | TS-001 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `coordinateToTime` | `coordinateToTime(x: number): HorzScaleItem \| null` | **Partial** | TS-001; TS-026 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `width` | `width(): number` | **Partial** | TS-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `height` | `height(): number` | **Partial** | TS-018 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeVisibleTimeRangeChange` | `subscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void` | **Partial** | TS-019 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeVisibleTimeRangeChange` | `unsubscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void` | **Partial** | TS-020 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeVisibleLogicalRangeChange` | `subscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void` | **Partial** | TS-021 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeVisibleLogicalRangeChange` | `unsubscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void` | **Partial** | TS-022 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `subscribeSizeChange` | `subscribeSizeChange(handler: SizeChangeEventHandler): void` | **Partial** | TS-023 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `unsubscribeSizeChange` | `unsubscribeSizeChange(handler: SizeChangeEventHandler): void` | **Partial** | TS-024 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `applyOptions` | `applyOptions(options: DeepPartial<HorzScaleOptions>): void` | **Partial** | TS-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |
| `options` | `options(): Readonly<HorzScaleOptions>` | **Partial** | TS-017 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## IYieldCurveChartApi (1 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `addSeries` | `addSeries<T extends YieldCurveSeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, number, WhitespaceData<number> \| LineData<number>>` | **Missing** | CH-017; TS-014 | Member-specific status/scenario mapping in the 154-member method crosswalk. |

## ImageWatermarkOptions (4 members)

- API family: Watermark plugins; parent disposition: **Missing**; scenarios: FM-014..017.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `maxWidth` | `maxWidth?: number` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `maxHeight` | `maxHeight?: number` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `padding` | `padding: number` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `alpha` | `alpha: number` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## KineticScrollOptions (2 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: CR-001..010; IN-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `touch` | `touch: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `mouse` | `mouse: boolean` | **Partial** | CR-001..010; IN-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LastValueDataResultWithData (3 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `noData` | `noData: false` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `color` | `color: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LastValueDataResultWithoutData (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `noData` | `noData: true` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LayoutOptions (8 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; PN-018; FM-003..013; FM-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `background` | `background: Background` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `textColor` | `textColor: string` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fontSize` | `fontSize: number` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fontFamily` | `fontFamily: string` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `panes` | `panes: LayoutPanesOptions` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `attributionLogo` | `attributionLogo: boolean` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `colorSpace` | `colorSpace: ColorSpace` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `colorParsers` | `colorParsers: CustomColorParser[]` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013; FM-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LayoutPanesOptions (3 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; PN-018; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `enableResize` | `enableResize: boolean` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `separatorColor` | `separatorColor: string` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `separatorHoverColor` | `separatorHoverColor: string` | **Partial** | CH-004; PN-001..015; PN-018; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LineData (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LineStyleOptions (13 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineStyle` | `lineStyle: LineStyle` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineWidth` | `lineWidth: LineWidth` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineType` | `lineType: LineType` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineVisible` | `lineVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersVisible` | `pointMarkersVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pointMarkersRadius` | `pointMarkersRadius?: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerVisible` | `crosshairMarkerVisible: boolean` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerRadius` | `crosshairMarkerRadius: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderColor` | `crosshairMarkerBorderColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBackgroundColor` | `crosshairMarkerBackgroundColor: string` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `crosshairMarkerBorderWidth` | `crosshairMarkerBorderWidth: number` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lastPriceAnimation` | `lastPriceAnimation: LastPriceAnimationMode` | **Partial** | SR-001..031; EX-001..018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LocalizationOptions (2 members)

- API family: Shared values, formatting and options; parent disposition: **Partial**; scenarios: FM-001..015.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `timeFormatter` | `timeFormatter?: TimeFormatterFn<HorzScaleItem> \| null` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `dateFormat` | `dateFormat: string` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## LocalizationOptionsBase (5 members)

- API family: Shared values, formatting and options; parent disposition: **Partial**; scenarios: FM-001..015.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `locale` | `locale: string` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceFormatter` | `priceFormatter?: PriceFormatterFn \| null` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickmarksPriceFormatter` | `tickmarksPriceFormatter?: TickmarksPriceFormatterFn \| null` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `percentageFormatter` | `percentageFormatter?: PercentageFormatterFn \| null` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickmarksPercentageFormatter` | `tickmarksPercentageFormatter?: TickmarksPercentageFormatterFn \| null` | **Partial** | FM-001..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## MouseEventParams (9 members)

- API family: Events and interaction payloads; parent disposition: **Missing**; scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time?: HorzScaleItem` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `logical` | `logical?: Logical` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `point` | `point?: Point` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `paneIndex` | `paneIndex?: number` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `seriesData` | `seriesData: Map<ISeriesApi<SeriesType, HorzScaleItem>, BarData<HorzScaleItem> \| LineData<HorzScaleItem> \| HistogramData<HorzScaleItem> \| CustomData<HorzScaleItem>>` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hoveredInfo` | `hoveredInfo?: HoveredInfo<HorzScaleItem>` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hoveredSeries` | `hoveredSeries?: ISeriesApi<SeriesType, HorzScaleItem>` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hoveredObjectId` | `hoveredObjectId?: unknown` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `sourceEvent` | `sourceEvent?: TouchMouseEventData` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## OhlcData (5 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: HorzScaleItem` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `open` | `open: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `high` | `high: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `low` | `low: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `close` | `close: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PaneAttachedParameter (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `chart` | `chart: IChartApiBase<HorzScaleItem>` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `requestUpdate` | `requestUpdate: () => void` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PaneRendererCustomData (4 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-012; EX-003..019; PF-023.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `bars` | `bars: readonly CustomBarItemData<HorzScaleItem, TData>[]` | **Partial** | PN-012; EX-003..019; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `barSpacing` | `barSpacing: number` | **Partial** | PN-012; EX-003..019; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visibleRange` | `visibleRange: IRange<number> \| null` | **Partial** | PN-012; EX-003..019; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `conflationFactor` | `conflationFactor: number` | **Partial** | PN-012; EX-003..019; PF-023 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PaneSize (2 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `height` | `height: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `width` | `width: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## Point (2 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `x` | `readonly x: Coordinate` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `y` | `readonly y: Coordinate` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceChartLocalizationOptions (1 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `precision` | `precision: number` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceChartOptions (1 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `localization` | `localization: PriceChartLocalizationOptions` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceFormatBuiltIn (4 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: "price" \| "volume" \| "percent"` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `precision` | `precision: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minMove` | `minMove: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `base` | `base?: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceFormatCustom (5 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: "custom"` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `formatter` | `formatter: PriceFormatterFn` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickmarksFormatter` | `tickmarksFormatter?: TickmarksPriceFormatterFn` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minMove` | `minMove: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `base` | `base?: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceLineOptions (11 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `id` | `id?: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `color` | `color: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineWidth` | `lineWidth: LineWidth` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineStyle` | `lineStyle: LineStyle` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineVisible` | `lineVisible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `axisLabelVisible` | `axisLabelVisible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `title` | `title: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `axisLabelColor` | `axisLabelColor: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `axisLabelTextColor` | `axisLabelTextColor: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hitTestTolerance` | `hitTestTolerance: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceRange (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `minValue` | `minValue: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `maxValue` | `maxValue: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceScaleMargins (2 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `top` | `top: number` | **Partial** | PS-001..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottom` | `bottom: number` | **Partial** | PS-001..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PriceScaleOptions (14 members)

- API family: Price scale and price formatting; parent disposition: **Partial**; scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `autoScale` | `autoScale: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `mode` | `mode: PriceScaleMode` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `invertScale` | `invertScale: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `alignLabels` | `alignLabels: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `scaleMargins` | `scaleMargins: PriceScaleMargins` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderVisible` | `borderVisible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `borderColor` | `borderColor: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `textColor` | `textColor?: string` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `entireTextOnly` | `entireTextOnly: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `ticksVisible` | `ticksVisible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minimumWidth` | `minimumWidth: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `ensureEdgeTickMarksVisible` | `ensureEdgeTickMarksVisible: boolean` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `tickMarkDensity` | `tickMarkDensity: number` | **Partial** | PS-001..017; SR-016; SR-030..031; FM-008..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## PrimitiveHoveredItem (7 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `distance` | `distance?: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hitTestPriority` | `hitTestPriority?: number` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `cursorStyle` | `cursorStyle?: string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `externalId` | `externalId: string` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `zOrder` | `zOrder: PrimitivePaneViewZOrder` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `isBackground` | `isBackground?: boolean` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `itemType` | `itemType?: Extract<HoveredItemType, "marker" \| "primitive">` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesAttachedParameter (4 members)

- API family: Panes, primitives and custom series; parent disposition: **Partial**; scenarios: PN-001..015; EX-003..015; DR-001..009.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `chart` | `chart: IChartApiBase<HorzScaleItem>` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `series` | `series: ISeriesApi<TSeriesType, HorzScaleItem>` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `requestUpdate` | `requestUpdate: () => void` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `horzScaleBehavior` | `horzScaleBehavior: IHorzScaleBehavior<HorzScaleItem>` | **Partial** | PN-001..015; EX-003..015; DR-001..009 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesDataItemTypeMap (7 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `Bar` | `Bar: BarData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Candlestick` | `Candlestick: CandlestickData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Area` | `Area: AreaData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Baseline` | `Baseline: BaselineData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Line` | `Line: LineData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Histogram` | `Histogram: HistogramData<HorzScaleItem> \| WhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Custom` | `Custom: CustomData<HorzScaleItem> \| CustomSeriesWhitespaceData<HorzScaleItem>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesDefinition (3 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `readonly type: T` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `isBuiltIn` | `readonly isBuiltIn: boolean` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `defaultOptions` | `readonly defaultOptions: SeriesStyleOptionsMap[T]` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesMarkerBar (1 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `position` | `position: SeriesMarkerBarPosition` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesMarkerBase (8 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: TimeType` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `position` | `position: SeriesMarkerPosition` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `shape` | `shape: SeriesMarkerShape` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `color` | `color: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `id` | `id?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `text` | `text?: string` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `size` | `size?: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price?: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesMarkerPrice (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `position` | `position: SeriesMarkerPricePosition` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `price` | `price: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesMarkersOptions (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `autoScale` | `autoScale: boolean` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `zOrder` | `zOrder: SeriesMarkerZOrder` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesOptionsCommon (17 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `lastValueVisible` | `lastValueVisible: boolean` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `title` | `title: string` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceScaleId` | `priceScaleId?: string` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `visible` | `visible: boolean` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `hitTestTolerance` | `hitTestTolerance: number` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceLineVisible` | `priceLineVisible: boolean` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceLineSource` | `priceLineSource: PriceLineSource` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceLineWidth` | `priceLineWidth: LineWidth` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceLineColor` | `priceLineColor: string` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceLineStyle` | `priceLineStyle: LineStyle` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `priceFormat` | `priceFormat: PriceFormat` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `baseLineVisible` | `baseLineVisible: boolean` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `baseLineColor` | `baseLineColor: string` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `baseLineWidth` | `baseLineWidth: LineWidth` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `baseLineStyle` | `baseLineStyle: LineStyle` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `autoscaleInfoProvider` | `autoscaleInfoProvider?: AutoscaleInfoProvider \| null` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `conflationThresholdFactor` | `conflationThresholdFactor?: number` | **Partial** | SR-001..037; EX-001..019; PF-009..012; PF-021; PS-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesOptionsMap (7 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `Bar` | `Bar: BarSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Candlestick` | `Candlestick: CandlestickSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Area` | `Area: AreaSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Baseline` | `Baseline: BaselineSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Line` | `Line: LineSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Histogram` | `Histogram: HistogramSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Custom` | `Custom: CustomSeriesOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesPartialOptionsMap (7 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `Bar` | `Bar: BarSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Candlestick` | `Candlestick: CandlestickSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Area` | `Area: AreaSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Baseline` | `Baseline: BaselineSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Line` | `Line: LineSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Histogram` | `Histogram: HistogramSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Custom` | `Custom: CustomSeriesPartialOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesStyleOptionsMap (7 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `Bar` | `Bar: BarStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Candlestick` | `Candlestick: CandlestickStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Area` | `Area: AreaStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Baseline` | `Baseline: BaselineStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Line` | `Line: LineStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Histogram` | `Histogram: HistogramStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `Custom` | `Custom: CustomStyleOptions` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SeriesUpDownMarker (3 members)

- API family: Series API, data, options and markers; parent disposition: **Missing**; scenarios: EX-002; EX-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: T` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `value` | `value: number` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `sign` | `sign: MarkerSign` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SingleValueData (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: HorzScaleItem` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `value` | `value: number` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## SolidColor (2 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: ColorType.Solid` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `color` | `color: string` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TextWatermarkLineOptions (6 members)

- API family: Watermark plugins; parent disposition: **Missing**; scenarios: FM-014..015.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `color` | `color: string` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `text` | `text: string` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fontSize` | `fontSize: number` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lineHeight` | `lineHeight?: number` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fontFamily` | `fontFamily: string` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `fontStyle` | `fontStyle: string` | **Missing** | FM-014..015 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TextWatermarkOptions (4 members)

- API family: Watermark plugins; parent disposition: **Missing**; scenarios: FM-014..017.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `visible` | `visible: boolean` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `horzAlign` | `horzAlign: HorzAlign` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `vertAlign` | `vertAlign: VertAlign` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `lines` | `lines: TextWatermarkLineOptions[]` | **Missing** | FM-014..017 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TickMark (4 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `index` | `index: TimePointIndex` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `time` | `time: InternalHorzScaleItem` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `weight` | `weight: TickMarkWeightValue` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `originalTime` | `originalTime: unknown` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TimeChartOptions (1 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `timeScale` | `timeScale: TimeScaleOptions` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TimeMark (4 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `needAlignCoordinate` | `needAlignCoordinate: boolean` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `coord` | `coord: number` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `label` | `label: string` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `weight` | `weight: TickMarkWeightValue` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TimeScaleOptions (1 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `tickMarkFormatter` | `tickMarkFormatter?: TickMarkFormatter` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TimeScalePoint (3 members)

- API family: Horizontal scale and time; parent disposition: **Partial**; scenarios: TS-001..028; IN-008; PF-010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `timeWeight` | `readonly timeWeight: TickMarkWeightValue` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `time` | `readonly time: InternalHorzScaleItem` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `originalTime` | `readonly originalTime: unknown` | **Partial** | TS-001..028; IN-008; PF-010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TouchMouseEventData (12 members)

- API family: Events and interaction payloads; parent disposition: **Missing**; scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `clientX` | `readonly clientX: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `clientY` | `readonly clientY: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pageX` | `readonly pageX: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `pageY` | `readonly pageY: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `screenX` | `readonly screenX: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `screenY` | `readonly screenY: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `localX` | `readonly localX: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `localY` | `readonly localY: Coordinate` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `ctrlKey` | `readonly ctrlKey: boolean` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `altKey` | `readonly altKey: boolean` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `shiftKey` | `readonly shiftKey: boolean` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `metaKey` | `readonly metaKey: boolean` | **Missing** | CR-001..010; IN-001..009; TS-019..024; SR-012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## TrackingModeOptions (1 members)

- API family: Events and interaction payloads; parent disposition: **Partial**; scenarios: IN-001..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `exitMode` | `exitMode: TrackingModeExitMode` | **Partial** | IN-001..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## UpDownMarkersPluginOptions (3 members)

- API family: Series API, data, options and markers; parent disposition: **Missing**; scenarios: EX-002; EX-018.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `positiveColor` | `positiveColor: string` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `negativeColor` | `negativeColor: string` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `updateVisibilityDuration` | `updateVisibilityDuration: number` | **Missing** | EX-002; EX-018 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## VerticalGradientColor (3 members)

- API family: Chart layout and visual options; parent disposition: **Partial**; scenarios: CH-004; PN-001..015; FM-003..013.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `type` | `type: ColorType.VerticalGradient` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `topColor` | `topColor: string` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `bottomColor` | `bottomColor: string` | **Partial** | CH-004; PN-001..015; FM-003..013 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## WhitespaceData (2 members)

- API family: Series API, data, options and markers; parent disposition: **Partial**; scenarios: SR-001..031; EX-001..018; PF-009..012.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `time` | `time: HorzScaleItem` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `customValues` | `customValues?: Record<string, unknown>` | **Partial** | SR-001..031; EX-001..018; PF-009..012 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## YieldCurveChartOptions (1 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `yieldCurve` | `yieldCurve: YieldCurveOptions` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

## YieldCurveOptions (4 members)

- API family: Chart constructors and chart model; parent disposition: **Missing**; scenarios: CH-001..018; IN-001..009; CR-005..010.

| Member | Published member signature | Candela disposition | Scenario IDs | Evidence boundary |
|---|---|---|---|---|
| `baseResolution` | `baseResolution: number` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `minimumTimeRange` | `minimumTimeRange: number` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `startTimeRange` | `startTimeRange: number` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |
| `formatTime` | `formatTime?: (months: number) => string` | **Missing** | CH-001..018; IN-001..009; CR-005..010 | Inherited from parent interface disposition; member-level Rust semantic comparison remains open. |

Summary: **110 interfaces**, **578 top-level interface members**; **154** have member-specific scenario/status mapping via the core method crosswalk; remaining members inherit their parent declaration disposition pending semantic review.
