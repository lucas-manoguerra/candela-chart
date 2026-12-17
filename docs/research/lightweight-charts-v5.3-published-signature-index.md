# Lightweight Charts v5.3.0 â€” complete published declaration signature index

- Source artifact: `lightweight-charts@5.3.0/dist/typings.d.ts`; SHA-256 `1984f2ce777aa16da94ee9a2d66185d1d2f9c21a6d902a0959bd65c566cc879`.
- Reference repository: `tradingview/lightweight-charts@v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- All JSDoc/comments are omitted; declaration syntax, generic bounds, overloads, optional markers, unions, callbacks and property types are retained from the published artifact.
- This is a signature reference, not upstream implementation code. The 221-symbol disposition and scenario mapping are in [the public API inventory](lightweight-charts-v5.3-public-api-inventory.md); central method-level Rust mapping is in [the method crosswalk](lightweight-charts-v5.3-method-signature-crosswalk.md).

## AreaSeries

- Kind: const; published bundle line: 5.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const areaSeries: SeriesDefinition<"Area">;
```

## BarSeries

- Kind: const; published bundle line: 6.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const barSeries: SeriesDefinition<"Bar">;
```

## BaselineSeries

- Kind: const; published bundle line: 7.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const baselineSeries: SeriesDefinition<"Baseline">;
```

## CandlestickSeries

- Kind: const; published bundle line: 8.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const candlestickSeries: SeriesDefinition<"Candlestick">;
```

## HistogramSeries

- Kind: const; published bundle line: 9.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const histogramSeries: SeriesDefinition<"Histogram">;
```

## LineSeries

- Kind: const; published bundle line: 10.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
declare const lineSeries: SeriesDefinition<"Line">;
```

## customSeriesDefaultOptions

- Kind: const; published bundle line: 11.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export declare const customSeriesDefaultOptions: CustomSeriesOptions;
```

## MarkerSign

- Kind: const enum; published bundle line: 15.
- API family: Package metadata / marker constants; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export declare const enum MarkerSign {
	Negative = -1,
	Neutral = 0,
	Positive = 1
}
```

## ColorType

- Kind: enum; published bundle line: 26.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export declare enum ColorType {
	Solid = "solid",
	VerticalGradient = "gradient"
}
```

## CrosshairMode

- Kind: enum; published bundle line: 35.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export declare enum CrosshairMode {
	Normal = 0,
	Magnet = 1,
	Hidden = 2,
	MagnetOHLC = 3
}
```

## LastPriceAnimationMode

- Kind: enum; published bundle line: 56.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export declare enum LastPriceAnimationMode {
	Disabled = 0,
	Continuous = 1,
	OnDataUpdate = 2
}
```

## LineStyle

- Kind: enum; published bundle line: 73.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export declare enum LineStyle {
	Solid = 0,
	Dotted = 1,
	Dashed = 2,
	LargeDashed = 3,
	SparseDotted = 4
}
```

## LineType

- Kind: enum; published bundle line: 98.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export declare enum LineType {
	Simple = 0,
	WithSteps = 1,
	Curved = 2
}
```

## MismatchDirection

- Kind: enum; published bundle line: 115.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export declare enum MismatchDirection {
	NearestLeft = -1,
	None = 0,
	NearestRight = 1
}
```

## PriceLineSource

- Kind: enum; published bundle line: 132.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export declare enum PriceLineSource {
	LastBar = 0,
	LastVisible = 1
}
```

## PriceScaleMode

- Kind: enum; published bundle line: 145.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export declare enum PriceScaleMode {
	Normal = 0,
	Logarithmic = 1,
	Percentage = 2,
	IndexedTo100 = 3
}
```

## TickMarkType

- Kind: enum; published bundle line: 167.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export declare enum TickMarkType {
	Year = 0,
	Month = 1,
	DayOfMonth = 2,
	Time = 3,
	TimeWithSeconds = 4
}
```

## TrackingModeExitMode

- Kind: enum; published bundle line: 195.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export declare enum TrackingModeExitMode {
	OnTouchEnd = 0,
	OnNextTap = 1
}
```

## createChart

- Kind: function; published bundle line: 212.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export declare function createChart(container: string | HTMLElement, options?: DeepPartial<ChartOptions>): IChartApi;
```

## createChartEx

- Kind: function; published bundle line: 225.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export declare function createChartEx<HorzScaleItem, THorzScaleBehavior extends IHorzScaleBehavior<HorzScaleItem>>(container: string | HTMLElement, horzScaleBehavior: THorzScaleBehavior, options?: DeepPartial<ReturnType<THorzScaleBehavior["options"]>>): IChartApiBase<HorzScaleItem>;
```

## createImageWatermark

- Kind: function; published bundle line: 250.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export declare function createImageWatermark<T>(pane: IPaneApi<T>, imageUrl: string, options: DeepPartial<ImageWatermarkOptions>): IImageWatermarkPluginApi<T>;
```

## createOptionsChart

- Kind: function; published bundle line: 262.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export declare function createOptionsChart(container: string | HTMLElement, options?: DeepPartial<PriceChartOptions>): IChartApiBase<number>;
```

## createSeriesMarkers

- Kind: function; published bundle line: 294.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export declare function createSeriesMarkers<HorzScaleItem>(series: ISeriesApi<SeriesType, HorzScaleItem>, markers?: SeriesMarker<HorzScaleItem>[], options?: DeepPartial<SeriesMarkersOptions>): ISeriesMarkersPluginApi<HorzScaleItem>;
```

## createTextWatermark

- Kind: function; published bundle line: 333.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export declare function createTextWatermark<T>(pane: IPaneApi<T>, options: DeepPartial<TextWatermarkOptions>): ITextWatermarkPluginApi<T>;
```

## createUpDownMarkers

- Kind: function; published bundle line: 366.
- API family: Series API, data, options and markers; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export declare function createUpDownMarkers<T>(series: ISeriesApi<SeriesType, T>, options?: Partial<UpDownMarkersPluginOptions>): ISeriesUpDownMarkerPluginApi<T>;
```

## createYieldCurveChart

- Kind: function; published bundle line: 380.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export declare function createYieldCurveChart(container: string | HTMLElement, options?: DeepPartial<YieldCurveChartOptions>): IYieldCurveChartApi;
```

## defaultHorzScaleBehavior

- Kind: function; published bundle line: 389.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export declare function defaultHorzScaleBehavior(): new () => IHorzScaleBehavior<Time>;
```

## isBusinessDay

- Kind: function; published bundle line: 396.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export declare function isBusinessDay(time: Time): time is BusinessDay;
```

## isUTCTimestamp

- Kind: function; published bundle line: 403.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export declare function isUTCTimestamp(time: Time): time is UTCTimestamp;
```

## version

- Kind: function; published bundle line: 407.
- API family: Package metadata / marker constants; Candela disposition: **Missing**.
- Conformance scenarios: N/A — package metadata.

```ts
export declare function version(): string;
```

## AreaData

- Kind: interface; published bundle line: 411.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface AreaData<HorzScaleItem = Time> extends SingleValueData<HorzScaleItem> {
	lineColor?: string;
	topColor?: string;
	bottomColor?: string;
}
```

## AreaStyleOptions

- Kind: interface; published bundle line: 428.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface AreaStyleOptions {
	topColor: string;
	bottomColor: string;
	relativeGradient: boolean;
	invertFilledArea: boolean;
	lineColor: string;
	lineStyle: LineStyle;
	lineWidth: LineWidth;
	lineType: LineType;
	lineVisible: boolean;
	pointMarkersVisible: boolean;
	pointMarkersRadius?: number;
	crosshairMarkerVisible: boolean;
	crosshairMarkerRadius: number;
	crosshairMarkerBorderColor: string;
	crosshairMarkerBackgroundColor: string;
	crosshairMarkerBorderWidth: number;
	lastPriceAnimation: LastPriceAnimationMode;
}
```

## AutoScaleMargins

- Kind: interface; published bundle line: 536.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017.

```ts
export interface AutoScaleMargins {
	below: number;
	above: number;
}
```

## AutoscaleInfo

- Kind: interface; published bundle line: 545.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017.

```ts
export interface AutoscaleInfo {
	priceRange: PriceRange | null;
	margins?: AutoScaleMargins;
}
```

## AxisDoubleClickOptions

- Kind: interface; published bundle line: 558.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface AxisDoubleClickOptions {
	time: boolean;
	price: boolean;
}
```

## AxisPressedMouseMoveOptions

- Kind: interface; published bundle line: 575.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface AxisPressedMouseMoveOptions {
	time: boolean;
	price: boolean;
}
```

## BarData

- Kind: interface; published bundle line: 592.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface BarData<HorzScaleItem = Time> extends OhlcData<HorzScaleItem> {
	color?: string;
}
```

## BarStyleOptions

- Kind: interface; published bundle line: 601.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface BarStyleOptions {
	upColor: string;
	downColor: string;
	openVisible: boolean;
	thinBars: boolean;
}
```

## BarsInfo

- Kind: interface; published bundle line: 630.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface BarsInfo<HorzScaleItem> extends Partial<IRange<HorzScaleItem>> {
	barsBefore: number;
	barsAfter: number;
}
```

## BaseValuePrice

- Kind: interface; published bundle line: 647.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface BaseValuePrice {
	type: "price";
	price: number;
}
```

## BaselineData

- Kind: interface; published bundle line: 660.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface BaselineData<HorzScaleItem = Time> extends SingleValueData<HorzScaleItem> {
	topFillColor1?: string;
	topFillColor2?: string;
	topLineColor?: string;
	bottomFillColor1?: string;
	bottomFillColor2?: string;
	bottomLineColor?: string;
}
```

## BaselineStyleOptions

- Kind: interface; published bundle line: 689.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface BaselineStyleOptions {
	baseValue: BaseValueType;
	relativeGradient: boolean;
	topFillColor1: string;
	topFillColor2: string;
	topLineColor: string;
	bottomFillColor1: string;
	bottomFillColor2: string;
	bottomLineColor: string;
	lineWidth: LineWidth;
	lineStyle: LineStyle;
	lineType: LineType;
	lineVisible: boolean;
	pointMarkersVisible: boolean;
	pointMarkersRadius?: number;
	crosshairMarkerVisible: boolean;
	crosshairMarkerRadius: number;
	crosshairMarkerBorderColor: string;
	crosshairMarkerBackgroundColor: string;
	crosshairMarkerBorderWidth: number;
	lastPriceAnimation: LastPriceAnimationMode;
}
```

## BusinessDay

- Kind: interface; published bundle line: 820.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface BusinessDay {
	year: number;
	month: number;
	day: number;
}
```

## CandlestickData

- Kind: interface; published bundle line: 837.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface CandlestickData<HorzScaleItem = Time> extends OhlcData<HorzScaleItem> {
	color?: string;
	borderColor?: string;
	wickColor?: string;
}
```

## CandlestickStyleOptions

- Kind: interface; published bundle line: 854.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface CandlestickStyleOptions {
	upColor: string;
	downColor: string;
	wickVisible: boolean;
	borderVisible: boolean;
	borderColor: string;
	borderUpColor: string;
	borderDownColor: string;
	wickColor: string;
	wickUpColor: string;
	wickDownColor: string;
}
```

## ChartOptionsBase

- Kind: interface; published bundle line: 919.
- API family: Chart constructors and chart model; Candela disposition: **Partial**.
- Conformance scenarios: CH-002..004.

```ts
export interface ChartOptionsBase {
	width: number;
	height: number;
	autoSize: boolean;
	layout: LayoutOptions;
	leftPriceScale: VisiblePriceScaleOptions;
	rightPriceScale: VisiblePriceScaleOptions;
	defaultVisiblePriceScaleId: "left" | "right";
	overlayPriceScales: OverlayPriceScaleOptions;
	timeScale: HorzScaleOptions;
	crosshair: CrosshairOptions;
	grid: GridOptions;
	handleScroll: HandleScrollOptions | boolean;
	handleScale: HandleScaleOptions | boolean;
	kineticScroll: KineticScrollOptions;
	trackingMode: TrackingModeOptions;
	localization: LocalizationOptionsBase;
	addDefaultPane: boolean;
	hoveredSeriesOnTop: boolean;
}
```

## ChartOptionsImpl

- Kind: interface; published bundle line: 1028.
- API family: Chart constructors and chart model; Candela disposition: **Partial**.
- Conformance scenarios: CH-002..004.

```ts
export interface ChartOptionsImpl<HorzScaleItem> extends ChartOptionsBase {
	localization: LocalizationOptions<HorzScaleItem>;
}
```

## CrosshairLineOptions

- Kind: interface; published bundle line: 1035.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface CrosshairLineOptions {
	color: string;
	width: LineWidth;
	style: LineStyle;
	visible: boolean;
	labelVisible: boolean;
	labelBackgroundColor: string;
}
```

## CrosshairOptions

- Kind: interface; published bundle line: 1080.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface CrosshairOptions {
	mode: CrosshairMode;
	vertLine: CrosshairLineOptions;
	horzLine: CrosshairLineOptions;
	doNotSnapToHiddenSeriesIndices: boolean;
}
```

## CustomBarItemData

- Kind: interface; published bundle line: 1105.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface CustomBarItemData<HorzScaleItem, TData extends CustomData<HorzScaleItem> = CustomData<HorzScaleItem>> {
	x: number;
	time: number;
	originalData: TData;
	barColor: string;
}
```

## CustomConflationContext

- Kind: interface; published bundle line: 1127.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: EX-019; SR-035; PF-023.

```ts
export interface CustomConflationContext<HorzScaleItem = Time, TData extends CustomData<HorzScaleItem> = CustomData<HorzScaleItem>> {
	readonly data: TData;
	readonly index: number;
	readonly originalTime: HorzScaleItem;
	readonly time: unknown;
	readonly priceValues: CustomSeriesPricePlotValues;
}
```

## CustomData

- Kind: interface; published bundle line: 1157.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface CustomData<HorzScaleItem = Time> extends CustomSeriesWhitespaceData<HorzScaleItem> {
	color?: string;
}
```

## CustomSeriesHitTestResult

- Kind: interface; published bundle line: 1167.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface CustomSeriesHitTestResult {
	distance: number;
	objectId?: string;
	type?: "point" | "line" | "range" | "custom";
	cursorStyle?: string;
	hitTestData?: unknown;
}
```

## CustomSeriesWhitespaceData

- Kind: interface; published bundle line: 1197.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface CustomSeriesWhitespaceData<HorzScaleItem> {
	time: HorzScaleItem;
	customValues?: Record<string, unknown>;
}
```

## CustomStyleOptions

- Kind: interface; published bundle line: 1211.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface CustomStyleOptions {
	color: string;
}
```

## DrawingUtils

- Kind: interface; published bundle line: 1220.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface DrawingUtils {
	readonly setLineStyle: (ctx: CanvasRenderingContext2D, lineStyle: LineStyle) => void;
}
```

## GridLineOptions

- Kind: interface; published bundle line: 1230.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface GridLineOptions {
	color: string;
	style: LineStyle;
	visible: boolean;
}
```

## GridOptions

- Kind: interface; published bundle line: 1251.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface GridOptions {
	vertLines: GridLineOptions;
	horzLines: GridLineOptions;
}
```

## HandleScaleOptions

- Kind: interface; published bundle line: 1264.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface HandleScaleOptions {
	mouseWheel: boolean;
	pinch: boolean;
	axisPressedMouseMove: AxisPressedMouseMoveOptions | boolean;
	axisDoubleClickReset: AxisDoubleClickOptions | boolean;
}
```

## HandleScrollOptions

- Kind: interface; published bundle line: 1289.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface HandleScrollOptions {
	mouseWheel: boolean;
	pressedMouseMove: boolean;
	horzTouchDrag: boolean;
	vertTouchDrag: boolean;
}
```

## HistogramData

- Kind: interface; published bundle line: 1322.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface HistogramData<HorzScaleItem = Time> extends SingleValueData<HorzScaleItem> {
	color?: string;
}
```

## HistogramStyleOptions

- Kind: interface; published bundle line: 1331.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface HistogramStyleOptions {
	color: string;
	base: number;
}
```

## HorzScaleOptions

- Kind: interface; published bundle line: 1348.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010; SR-032; PF-021..024.

```ts
export interface HorzScaleOptions {
	rightOffset: number;
	rightOffsetPixels?: number;
	barSpacing: number;
	minBarSpacing: number;
	maxBarSpacing: number;
	fixLeftEdge: boolean;
	fixRightEdge: boolean;
	lockVisibleTimeRangeOnResize: boolean;
	rightBarStaysOnScroll: boolean;
	borderVisible: boolean;
	borderColor: string;
	visible: boolean;
	timeVisible: boolean;
	secondsVisible: boolean;
	shiftVisibleRangeOnNewBar: boolean;
	allowShiftVisibleRangeOnWhitespaceReplacement: boolean;
	ticksVisible: boolean;
	tickMarkMaxCharacterLength?: number;
	uniformDistribution: boolean;
	minimumHeight: number;
	allowBoldLabels: boolean;
	ignoreWhitespaceIndices: boolean;
	enableConflation: boolean;
	conflationThresholdFactor?: number;
	precomputeConflationOnInit: boolean;
	precomputeConflationPriority: "background" | "user-visible" | "user-blocking";
}
```

## HoveredInfo

- Kind: interface; published bundle line: 1557.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export interface HoveredInfo<HorzScaleItem = Time> {
	type: HoveredItemType;
	sourceKind: "series" | "series-primitive" | "pane-primitive";
	objectKind: "series" | "custom-object" | "custom-price-line" | "series-marker" | "primitive";
	series?: ISeriesApi<SeriesType, HorzScaleItem>;
	objectId?: unknown;
	paneIndex?: number;
}
```

## IChartApi

- Kind: interface; published bundle line: 1590.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface IChartApi extends IChartApiBase<Time> {
	applyOptions(options: DeepPartial<ChartOptions>): void;
}
```

## IChartApiBase

- Kind: interface; published bundle line: 1601.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface IChartApiBase<HorzScaleItem = Time> {
	remove(): void;
	resize(width: number, height: number, forceRepaint?: boolean): void;
	addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>, paneIndex?: number): ISeriesApi<"Custom", HorzScaleItem, TData | WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>;
	addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, HorzScaleItem>;
	removeSeries(seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void;
	subscribeClick(handler: MouseEventHandler<HorzScaleItem>): void;
	unsubscribeClick(handler: MouseEventHandler<HorzScaleItem>): void;
	subscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void;
	unsubscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void;
	subscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void;
	unsubscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void;
	priceScale(priceScaleId: string, paneIndex?: number): IPriceScaleApi;
	timeScale(): ITimeScaleApi<HorzScaleItem>;
	applyOptions(options: DeepPartial<ChartOptionsImpl<HorzScaleItem>>): void;
	options(): Readonly<ChartOptionsImpl<HorzScaleItem>>;
	takeScreenshot(addTopLayer?: boolean, includeCrosshair?: boolean): HTMLCanvasElement;
	addPane(preserveEmptyPane?: boolean): IPaneApi<HorzScaleItem>;
	panes(): IPaneApi<HorzScaleItem>[];
	removePane(index: number): void;
	swapPanes(first: number, second: number): void;
	autoSizeActive(): boolean;
	chartElement(): HTMLDivElement;
	setCrosshairPosition(price: number, horizontalPosition: HorzScaleItem, seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void;
	clearCrosshairPosition(): void;
	paneSize(paneIndex?: number): PaneSize;
	horzBehaviour(): IHorzScaleBehavior<HorzScaleItem>;
}
```

## ICustomSeriesPaneRenderer

- Kind: interface; published bundle line: 1839.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface ICustomSeriesPaneRenderer {
	draw(target: CanvasRenderingTarget2D, priceConverter: PriceToCoordinateConverter, isHovered: boolean, hitTestData?: unknown): void;
	hitTest?(x: Coordinate, y: Coordinate, priceConverter: PriceToCoordinateConverter): CustomSeriesHitTestResult | null;
}
```

## ICustomSeriesPaneView

- Kind: interface; published bundle line: 1862.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..019; DR-001..009; SR-035; PF-023.

```ts
export interface ICustomSeriesPaneView<HorzScaleItem = Time, TData extends CustomData<HorzScaleItem> = CustomData<HorzScaleItem>, TSeriesOptions extends CustomSeriesOptions = CustomSeriesOptions> {
	renderer(): ICustomSeriesPaneRenderer;
	update(data: PaneRendererCustomData<HorzScaleItem, TData>, seriesOptions: TSeriesOptions): void;
	priceValueBuilder(plotRow: TData): CustomSeriesPricePlotValues;
	isWhitespace(data: TData | CustomSeriesWhitespaceData<HorzScaleItem>): data is CustomSeriesWhitespaceData<HorzScaleItem>;
	defaultOptions(): TSeriesOptions;
	destroy?(): void;
	conflationReducer?(item1: CustomConflationContext<HorzScaleItem, TData>, item2: CustomConflationContext<HorzScaleItem, TData>): TData;
}
```

## IHorzScaleBehavior

- Kind: interface; published bundle line: 1913.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface IHorzScaleBehavior<HorzScaleItem> {
	options(): ChartOptionsImpl<HorzScaleItem>;
	setOptions(options: ChartOptionsImpl<HorzScaleItem>): void;
	preprocessData(data: DataItem<HorzScaleItem> | DataItem<HorzScaleItem>[]): void;
	convertHorzItemToInternal(item: HorzScaleItem): InternalHorzScaleItem;
	createConverterToInternalObj(data: SeriesDataItemTypeMap<HorzScaleItem>[SeriesType][]): HorzScaleItemConverterToInternalObj<HorzScaleItem>;
	key(internalItem: InternalHorzScaleItem | HorzScaleItem): InternalHorzScaleItemKey;
	cacheKey(internalItem: InternalHorzScaleItem): number;
	updateFormatter(options: LocalizationOptions<HorzScaleItem>): void;
	formatHorzItem(item: InternalHorzScaleItem): string;
	formatTickmark(item: TickMark, localizationOptions: LocalizationOptions<HorzScaleItem>): string;
	maxTickMarkWeight(marks: TimeMark[]): TickMarkWeightValue;
	fillWeightsForPoints(sortedTimePoints: readonly Mutable<TimeScalePoint>[], startIndex: number): void;
	shouldResetTickmarkLabels?(tickMarks: readonly TickMark[]): boolean;
}
```

## IPaneApi

- Kind: interface; published bundle line: 2013.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPaneApi<HorzScaleItem> {
	getHeight(): number;
	setHeight(height: number): void;
	moveTo(paneIndex: number): void;
	paneIndex(): number;
	getSeries(): ISeriesApi<SeriesType, HorzScaleItem>[];
	getHTMLElement(): HTMLElement | null;
	attachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void;
	detachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void;
	priceScale(priceScaleId: string): IPriceScaleApi;
	setPreserveEmptyPane(preserve: boolean): void;
	preserveEmptyPane(): boolean;
	getStretchFactor(): number;
	setStretchFactor(stretchFactor: number): void;
	addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>): ISeriesApi<"Custom", HorzScaleItem, TData | WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>;
	addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T]): ISeriesApi<T, HorzScaleItem>;
}
```

## IPanePrimitiveBase

- Kind: interface; published bundle line: 2135.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPanePrimitiveBase<TPaneAttachedParameters = unknown> {
	updateAllViews?(): void;
	paneViews?(): readonly IPanePrimitivePaneView[];
	attached?(param: TPaneAttachedParameters): void;
	detached?(): void;
	hitTest?(x: number, y: number): PrimitiveHoveredItem | null;
}
```

## IPanePrimitivePaneView

- Kind: interface; published bundle line: 2178.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPanePrimitivePaneView {
	zOrder?(): PrimitivePaneViewZOrder;
	renderer(): IPrimitivePaneRenderer | null;
}
```

## IPanePrimitiveWrapper

- Kind: interface; published bundle line: 2195.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPanePrimitiveWrapper<T, Options> {
	detach: () => void;
	getPane: () => IPaneApi<T>;
	applyOptions?: (options: DeepPartial<Options>) => void;
}
```

## IPriceFormatter

- Kind: interface; published bundle line: 2211.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface IPriceFormatter {
	format(price: number): string;
	formatTickmarks(prices: readonly number[]): string[];
}
```

## IPriceLine

- Kind: interface; published bundle line: 2229.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface IPriceLine {
	applyOptions(options: Partial<PriceLineOptions>): void;
	options(): Readonly<PriceLineOptions>;
}
```

## IPriceScaleApi

- Kind: interface; published bundle line: 2253.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface IPriceScaleApi {
	applyOptions(options: DeepPartial<PriceScaleOptions>): void;
	options(): Readonly<PriceScaleOptions>;
	width(): number;
	setVisibleRange(range: IRange<number>): void;
	getVisibleRange(): IRange<number> | null;
	setAutoScale(on: boolean): void;
}
```

## IPrimitivePaneRenderer

- Kind: interface; published bundle line: 2294.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPrimitivePaneRenderer {
	draw(target: CanvasRenderingTarget2D, utils?: DrawingUtils): void;
	drawBackground?(target: CanvasRenderingTarget2D, utils?: DrawingUtils): void;
}
```

## IPrimitivePaneView

- Kind: interface; published bundle line: 2316.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface IPrimitivePaneView {
	zOrder?(): PrimitivePaneViewZOrder;
	renderer(): IPrimitivePaneRenderer | null;
}
```

## IRange

- Kind: interface; published bundle line: 2333.
- API family: Shared values, formatting and options; Candela disposition: **Partial**.
- Conformance scenarios: FM-001..015; SR-016; TS-015.

```ts
export interface IRange<T> {
	from: T;
	to: T;
}
```

## ISeriesApi

- Kind: interface; published bundle line: 2346.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface ISeriesApi<TSeriesType extends SeriesType, HorzScaleItem = Time, TData = SeriesDataItemTypeMap<HorzScaleItem>[TSeriesType], TOptions = SeriesOptionsMap[TSeriesType], TPartialOptions = SeriesPartialOptionsMap[TSeriesType]> {
	priceFormatter(): IPriceFormatter;
	priceToCoordinate(price: number): Coordinate | null;
	coordinateToPrice(coordinate: number): BarPrice | null;
	barsInLogicalRange(range: IRange<number>): BarsInfo<HorzScaleItem> | null;
	applyOptions(options: TPartialOptions): void;
	options(): Readonly<TOptions>;
	priceScale(): IPriceScaleApi;
	setData(data: TData[]): void;
	update(bar: TData, historicalUpdate?: boolean): void;
	pop(count: number): TData[];
	dataByIndex(logicalIndex: number, mismatchDirection?: MismatchDirection): TData | null;
	data(): readonly TData[];
	subscribeDataChanged(handler: DataChangedHandler): void;
	unsubscribeDataChanged(handler: DataChangedHandler): void;
	createPriceLine(options: CreatePriceLineOptions): IPriceLine;
	removePriceLine(line: IPriceLine): void;
	priceLines(): IPriceLine[];
	seriesType(): TSeriesType;
	lastValueData(globalLast: boolean): LastValueDataResult;
	attachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void;
	detachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void;
	moveToPane(paneIndex: number): void;
	seriesOrder(): number;
	setSeriesOrder(order: number): void;
	getPane(): IPaneApi<HorzScaleItem>;
}
```

## ISeriesMarkersPluginApi

- Kind: interface; published bundle line: 2644.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface ISeriesMarkersPluginApi<HorzScaleItem> extends ISeriesPrimitiveWrapper<HorzScaleItem> {
	setMarkers: (markers: SeriesMarker<HorzScaleItem>[]) => void;
	markers: () => readonly SeriesMarker<HorzScaleItem>[];
	detach: () => void;
}
```

## ISeriesPrimitiveAxisView

- Kind: interface; published bundle line: 2662.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface ISeriesPrimitiveAxisView {
	coordinate(): number;
	fixedCoordinate?(): number | undefined;
	text(): string;
	textColor(): string;
	backColor(): string;
	visible?(): boolean;
	tickVisible?(): boolean;
}
```

## ISeriesPrimitiveBase

- Kind: interface; published bundle line: 2703.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface ISeriesPrimitiveBase<TSeriesAttachedParameters = unknown> {
	updateAllViews?(): void;
	priceAxisViews?(): readonly ISeriesPrimitiveAxisView[];
	timeAxisViews?(): readonly ISeriesPrimitiveAxisView[];
	paneViews?(): readonly IPrimitivePaneView[];
	priceAxisPaneViews?(): readonly IPrimitivePaneView[];
	timeAxisPaneViews?(): readonly IPrimitivePaneView[];
	autoscaleInfo?(startTimePoint: Logical, endTimePoint: Logical): AutoscaleInfo | null;
	attached?(param: TSeriesAttachedParameters): void;
	detached?(): void;
	hitTest?(x: number, y: number): PrimitiveHoveredItem | null;
}
```

## ISeriesPrimitiveWrapper

- Kind: interface; published bundle line: 2795.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface ISeriesPrimitiveWrapper<T, Options = unknown> {
	detach: () => void;
	getSeries: () => ISeriesApi<SeriesType, T>;
	applyOptions?: (options: DeepPartial<Options>) => void;
}
```

## ISeriesUpDownMarkerPluginApi

- Kind: interface; published bundle line: 2829.
- API family: Series API, data, options and markers; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export interface ISeriesUpDownMarkerPluginApi<HorzScaleItem, TData extends SeriesDataItemTypeMap<HorzScaleItem>[UpDownMarkersSupportedSeriesTypes] = SeriesDataItemTypeMap<HorzScaleItem>["Line"]> extends ISeriesPrimitiveWrapper<HorzScaleItem> {
	applyOptions: (options: Partial<UpDownMarkersPluginOptions>) => void;
	setData: (data: TData[]) => void;
	update: (data: TData, historicalUpdate?: boolean) => void;
	markers: () => readonly SeriesUpDownMarker<HorzScaleItem>[];
	setMarkers: (markers: SeriesUpDownMarker<HorzScaleItem>[]) => void;
	clearMarkers: () => void;
}
```

## ITimeScaleApi

- Kind: interface; published bundle line: 2862.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface ITimeScaleApi<HorzScaleItem> {
	scrollPosition(): number;
	scrollToPosition(position: number, animated: boolean): void;
	scrollToRealTime(): void;
	getVisibleRange(): IRange<HorzScaleItem> | null;
	setVisibleRange(range: IRange<HorzScaleItem>): void;
	getVisibleLogicalRange(): LogicalRange | null;
	setVisibleLogicalRange(range: IRange<number>): void;
	resetTimeScale(): void;
	fitContent(): void;
	logicalToCoordinate(logical: Logical): Coordinate | null;
	coordinateToLogical(x: number): Logical | null;
	timeToIndex(time: HorzScaleItem, findNearest?: boolean): TimePointIndex | null;
	timeToCoordinate(time: HorzScaleItem): Coordinate | null;
	coordinateToTime(x: number): HorzScaleItem | null;
	width(): number;
	height(): number;
	subscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void;
	unsubscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void;
	subscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void;
	unsubscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void;
	subscribeSizeChange(handler: SizeChangeEventHandler): void;
	unsubscribeSizeChange(handler: SizeChangeEventHandler): void;
	applyOptions(options: DeepPartial<HorzScaleOptions>): void;
	options(): Readonly<HorzScaleOptions>;
}
```

## IYieldCurveChartApi

- Kind: interface; published bundle line: 3060.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface IYieldCurveChartApi extends Omit<IChartApiBase<number>, "addSeries"> {
	addSeries<T extends YieldCurveSeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, number, WhitespaceData<number> | LineData<number>>;
}
```

## ImageWatermarkOptions

- Kind: interface; published bundle line: 3075.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export interface ImageWatermarkOptions {
	maxWidth?: number;
	maxHeight?: number;
	padding: number;
	alpha: number;
}
```

## KineticScrollOptions

- Kind: interface; published bundle line: 3106.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface KineticScrollOptions {
	touch: boolean;
	mouse: boolean;
}
```

## LastValueDataResultWithData

- Kind: interface; published bundle line: 3121.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface LastValueDataResultWithData {
	noData: false;
	price: number;
	color: string;
}
```

## LastValueDataResultWithoutData

- Kind: interface; published bundle line: 3136.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface LastValueDataResultWithoutData {
	noData: true;
}
```

## LayoutOptions

- Kind: interface; published bundle line: 3143.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface LayoutOptions {
	background: Background;
	textColor: string;
	fontSize: number;
	fontFamily: string;
	panes: LayoutPanesOptions;
	attributionLogo: boolean;
	colorSpace: ColorSpace;
	colorParsers: CustomColorParser[];
}
```

## LayoutPanesOptions

- Kind: interface; published bundle line: 3232.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface LayoutPanesOptions {
	enableResize: boolean;
	separatorColor: string;
	separatorHoverColor: string;
}
```

## LineData

- Kind: interface; published bundle line: 3255.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface LineData<HorzScaleItem = Time> extends SingleValueData<HorzScaleItem> {
	color?: string;
}
```

## LineStyleOptions

- Kind: interface; published bundle line: 3264.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export interface LineStyleOptions {
	color: string;
	lineStyle: LineStyle;
	lineWidth: LineWidth;
	lineType: LineType;
	lineVisible: boolean;
	pointMarkersVisible: boolean;
	pointMarkersRadius?: number;
	crosshairMarkerVisible: boolean;
	crosshairMarkerRadius: number;
	crosshairMarkerBorderColor: string;
	crosshairMarkerBackgroundColor: string;
	crosshairMarkerBorderWidth: number;
	lastPriceAnimation: LastPriceAnimationMode;
}
```

## LocalizationOptions

- Kind: interface; published bundle line: 3347.
- API family: Shared values, formatting and options; Candela disposition: **Partial**.
- Conformance scenarios: FM-001..015.

```ts
export interface LocalizationOptions<HorzScaleItem> extends LocalizationOptionsBase {
	timeFormatter?: TimeFormatterFn<HorzScaleItem> | null;
	dateFormat: string;
}
```

## LocalizationOptionsBase

- Kind: interface; published bundle line: 3370.
- API family: Shared values, formatting and options; Candela disposition: **Partial**.
- Conformance scenarios: FM-001..015.

```ts
export interface LocalizationOptionsBase {
	locale: string;
	priceFormatter?: PriceFormatterFn | null;
	tickmarksPriceFormatter?: TickmarksPriceFormatterFn | null;
	percentageFormatter?: PercentageFormatterFn | null;
	tickmarksPercentageFormatter?: TickmarksPercentageFormatterFn | null;
}
```

## MouseEventParams

- Kind: interface; published bundle line: 3412.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export interface MouseEventParams<HorzScaleItem = Time> {
	time?: HorzScaleItem;
	logical?: Logical;
	point?: Point;
	paneIndex?: number;
	seriesData: Map<ISeriesApi<SeriesType, HorzScaleItem>, BarData<HorzScaleItem> | LineData<HorzScaleItem> | HistogramData<HorzScaleItem> | CustomData<HorzScaleItem>>;
	hoveredInfo?: HoveredInfo<HorzScaleItem>;
	hoveredSeries?: ISeriesApi<SeriesType, HorzScaleItem>;
	hoveredObjectId?: unknown;
	sourceEvent?: TouchMouseEventData;
}
```

## OhlcData

- Kind: interface; published bundle line: 3464.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface OhlcData<HorzScaleItem = Time> extends WhitespaceData<HorzScaleItem> {
	time: HorzScaleItem;
	open: number;
	high: number;
	low: number;
	close: number;
}
```

## PaneAttachedParameter

- Kind: interface; published bundle line: 3490.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface PaneAttachedParameter<HorzScaleItem = Time> {
	chart: IChartApiBase<HorzScaleItem>;
	requestUpdate: () => void;
}
```

## PaneRendererCustomData

- Kind: interface; published bundle line: 3504.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-012; EX-003..019; PF-023.

```ts
export interface PaneRendererCustomData<HorzScaleItem, TData extends CustomData<HorzScaleItem>> {
	bars: readonly CustomBarItemData<HorzScaleItem, TData>[];
	barSpacing: number;
	visibleRange: IRange<number> | null;
	conflationFactor: number;
}
```

## PaneSize

- Kind: interface; published bundle line: 3530.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface PaneSize {
	height: number;
	width: number;
}
```

## Point

- Kind: interface; published bundle line: 3539.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface Point {
	readonly x: Coordinate;
	readonly y: Coordinate;
}
```

## PriceChartLocalizationOptions

- Kind: interface; published bundle line: 3553.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface PriceChartLocalizationOptions extends LocalizationOptions<HorzScalePriceItem> {
	precision: number;
}
```

## PriceChartOptions

- Kind: interface; published bundle line: 3563.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface PriceChartOptions extends ChartOptionsImpl<number> {
	localization: PriceChartLocalizationOptions;
}
```

## PriceFormatBuiltIn

- Kind: interface; published bundle line: 3580.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface PriceFormatBuiltIn {
	type: "price" | "volume" | "percent";
	precision: number;
	minMove: number;
	base?: number;
}
```

## PriceFormatCustom

- Kind: interface; published bundle line: 3611.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface PriceFormatCustom {
	type: "custom";
	formatter: PriceFormatterFn;
	tickmarksFormatter?: TickmarksPriceFormatterFn;
	minMove: number;
	base?: number;
}
```

## PriceLineOptions

- Kind: interface; published bundle line: 3640.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface PriceLineOptions {
	id?: string;
	price: number;
	color: string;
	lineWidth: LineWidth;
	lineStyle: LineStyle;
	lineVisible: boolean;
	axisLabelVisible: boolean;
	title: string;
	axisLabelColor: string;
	axisLabelTextColor: string;
	hitTestTolerance: number;
}
```

## PriceRange

- Kind: interface; published bundle line: 3714.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface PriceRange {
	minValue: number;
	maxValue: number;
}
```

## PriceScaleMargins

- Kind: interface; published bundle line: 3725.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017.

```ts
export interface PriceScaleMargins {
	top: number;
	bottom: number;
}
```

## PriceScaleOptions

- Kind: interface; published bundle line: 3736.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export interface PriceScaleOptions {
	autoScale: boolean;
	mode: PriceScaleMode;
	invertScale: boolean;
	alignLabels: boolean;
	scaleMargins: PriceScaleMargins;
	borderVisible: boolean;
	borderColor: string;
	textColor?: string;
	entireTextOnly: boolean;
	visible: boolean;
	ticksVisible: boolean;
	minimumWidth: number;
	ensureEdgeTickMarksVisible: boolean;
	tickMarkDensity: number;
}
```

## PrimitiveHoveredItem

- Kind: interface; published bundle line: 3849.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface PrimitiveHoveredItem {
	distance?: number;
	hitTestPriority?: number;
	cursorStyle?: string;
	externalId: string;
	zOrder: PrimitivePaneViewZOrder;
	isBackground?: boolean;
	itemType?: Extract<HoveredItemType, "marker" | "primitive">;
}
```

## SeriesAttachedParameter

- Kind: interface; published bundle line: 3898.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export interface SeriesAttachedParameter<HorzScaleItem = Time, TSeriesType extends SeriesType = keyof SeriesOptionsMap> {
	chart: IChartApiBase<HorzScaleItem>;
	series: ISeriesApi<TSeriesType, HorzScaleItem>;
	requestUpdate: () => void;
	horzScaleBehavior: IHorzScaleBehavior<HorzScaleItem>;
}
```

## SeriesDataItemTypeMap

- Kind: interface; published bundle line: 3921.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesDataItemTypeMap<HorzScaleItem = Time> {
	Bar: BarData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Candlestick: CandlestickData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Area: AreaData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Baseline: BaselineData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Line: LineData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Histogram: HistogramData<HorzScaleItem> | WhitespaceData<HorzScaleItem>;
	Custom: CustomData<HorzScaleItem> | CustomSeriesWhitespaceData<HorzScaleItem>;
}
```

## SeriesDefinition

- Kind: interface; published bundle line: 3954.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesDefinition<T extends SeriesType> {
	readonly type: T;
	readonly isBuiltIn: boolean;
	readonly defaultOptions: SeriesStyleOptionsMap[T];
}
```

## SeriesMarkerBar

- Kind: interface; published bundle line: 3968.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesMarkerBar<TimeType> extends SeriesMarkerBase<TimeType> {
	position: SeriesMarkerBarPosition;
}
```

## SeriesMarkerBase

- Kind: interface; published bundle line: 3977.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesMarkerBase<TimeType> {
	time: TimeType;
	position: SeriesMarkerPosition;
	shape: SeriesMarkerShape;
	color: string;
	id?: string;
	text?: string;
	size?: number;
	price?: number;
}
```

## SeriesMarkerPrice

- Kind: interface; published bundle line: 4015.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesMarkerPrice<TimeType> extends SeriesMarkerBase<TimeType> {
	position: SeriesMarkerPricePosition;
	price: number;
}
```

## SeriesMarkersOptions

- Kind: interface; published bundle line: 4031.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesMarkersOptions {
	autoScale: boolean;
	zOrder: SeriesMarkerZOrder;
}
```

## SeriesOptionsCommon

- Kind: interface; published bundle line: 4056.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..035; EX-001..019; PF-009..012; PF-021.

```ts
export interface SeriesOptionsCommon {
	lastValueVisible: boolean;
	title: string;
	priceScaleId?: string;
	visible: boolean;
	hitTestTolerance: number;
	priceLineVisible: boolean;
	priceLineSource: PriceLineSource;
	priceLineWidth: LineWidth;
	priceLineColor: string;
	priceLineStyle: LineStyle;
	priceFormat: PriceFormat;
	baseLineVisible: boolean;
	baseLineColor: string;
	baseLineWidth: LineWidth;
	baseLineStyle: LineStyle;
	autoscaleInfoProvider?: AutoscaleInfoProvider | null;
	conflationThresholdFactor?: number;
}
```

## SeriesOptionsMap

- Kind: interface; published bundle line: 4220.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesOptionsMap {
	Bar: BarSeriesOptions;
	Candlestick: CandlestickSeriesOptions;
	Area: AreaSeriesOptions;
	Baseline: BaselineSeriesOptions;
	Line: LineSeriesOptions;
	Histogram: HistogramSeriesOptions;
	Custom: CustomSeriesOptions;
}
```

## SeriesPartialOptionsMap

- Kind: interface; published bundle line: 4255.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesPartialOptionsMap {
	Bar: BarSeriesPartialOptions;
	Candlestick: CandlestickSeriesPartialOptions;
	Area: AreaSeriesPartialOptions;
	Baseline: BaselineSeriesPartialOptions;
	Line: LineSeriesPartialOptions;
	Histogram: HistogramSeriesPartialOptions;
	Custom: CustomSeriesPartialOptions;
}
```

## SeriesStyleOptionsMap

- Kind: interface; published bundle line: 4290.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SeriesStyleOptionsMap {
	Bar: BarStyleOptions;
	Candlestick: CandlestickStyleOptions;
	Area: AreaStyleOptions;
	Baseline: BaselineStyleOptions;
	Line: LineStyleOptions;
	Histogram: HistogramStyleOptions;
	Custom: CustomStyleOptions;
}
```

## SeriesUpDownMarker

- Kind: interface; published bundle line: 4324.
- API family: Series API, data, options and markers; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export interface SeriesUpDownMarker<T = Time> {
	time: T;
	value: number;
	sign: MarkerSign;
}
```

## SingleValueData

- Kind: interface; published bundle line: 4341.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface SingleValueData<HorzScaleItem = Time> extends WhitespaceData<HorzScaleItem> {
	time: HorzScaleItem;
	value: number;
}
```

## SolidColor

- Kind: interface; published bundle line: 4354.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface SolidColor {
	type: ColorType.Solid;
	color: string;
}
```

## TextWatermarkLineOptions

- Kind: interface; published bundle line: 4364.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export interface TextWatermarkLineOptions {
	color: string;
	text: string;
	fontSize: number;
	lineHeight?: number;
	fontFamily: string;
	fontStyle: string;
}
```

## TextWatermarkOptions

- Kind: interface; published bundle line: 4402.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export interface TextWatermarkOptions {
	visible: boolean;
	horzAlign: HorzAlign;
	vertAlign: VertAlign;
	lines: TextWatermarkLineOptions[];
}
```

## TickMark

- Kind: interface; published bundle line: 4432.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface TickMark {
	index: TimePointIndex;
	time: InternalHorzScaleItem;
	weight: TickMarkWeightValue;
	originalTime: unknown;
}
```

## TimeChartOptions

- Kind: interface; published bundle line: 4445.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface TimeChartOptions extends ChartOptionsImpl<Time> {
	timeScale: TimeScaleOptions;
}
```

## TimeMark

- Kind: interface; published bundle line: 4454.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface TimeMark {
	needAlignCoordinate: boolean;
	coord: number;
	label: string;
	weight: TickMarkWeightValue;
}
```

## TimeScaleOptions

- Kind: interface; published bundle line: 4467.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface TimeScaleOptions extends HorzScaleOptions {
	tickMarkFormatter?: TickMarkFormatter;
}
```

## TimeScalePoint

- Kind: interface; published bundle line: 4478.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export interface TimeScalePoint {
	readonly timeWeight: TickMarkWeightValue;
	readonly time: InternalHorzScaleItem;
	readonly originalTime: unknown;
}
```

## TouchMouseEventData

- Kind: interface; published bundle line: 4491.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export interface TouchMouseEventData {
	readonly clientX: Coordinate;
	readonly clientY: Coordinate;
	readonly pageX: Coordinate;
	readonly pageY: Coordinate;
	readonly screenX: Coordinate;
	readonly screenY: Coordinate;
	readonly localX: Coordinate;
	readonly localY: Coordinate;
	readonly ctrlKey: boolean;
	readonly altKey: boolean;
	readonly shiftKey: boolean;
	readonly metaKey: boolean;
}
```

## TrackingModeOptions

- Kind: interface; published bundle line: 4550.
- API family: Events and interaction payloads; Candela disposition: **Partial**.
- Conformance scenarios: CR-001..010; IN-001..009.

```ts
export interface TrackingModeOptions {
	exitMode: TrackingModeExitMode;
}
```

## UpDownMarkersPluginOptions

- Kind: interface; published bundle line: 4560.
- API family: Series API, data, options and markers; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export interface UpDownMarkersPluginOptions {
	positiveColor: string;
	negativeColor: string;
	updateVisibilityDuration: number;
}
```

## VerticalGradientColor

- Kind: interface; published bundle line: 4581.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export interface VerticalGradientColor {
	type: ColorType.VerticalGradient;
	topColor: string;
	bottomColor: string;
}
```

## WhitespaceData

- Kind: interface; published bundle line: 4611.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export interface WhitespaceData<HorzScaleItem = Time> {
	time: HorzScaleItem;
	customValues?: Record<string, unknown>;
}
```

## YieldCurveChartOptions

- Kind: interface; published bundle line: 4626.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface YieldCurveChartOptions extends ChartOptionsImpl<number> {
	yieldCurve: YieldCurveOptions;
}
```

## YieldCurveOptions

- Kind: interface; published bundle line: 4636.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export interface YieldCurveOptions {
	baseResolution: number;
	minimumTimeRange: number;
	startTimeRange: number;
	formatTime?: (months: number) => string;
}
```

## AlphaComponent

- Kind: type; published bundle line: 4667.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type AlphaComponent = Nominal<number, "AlphaComponent">;
```

## AreaSeriesOptions

- Kind: type; published bundle line: 4671.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type AreaSeriesOptions = SeriesOptions<AreaStyleOptions>;
```

## AreaSeriesPartialOptions

- Kind: type; published bundle line: 4675.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type AreaSeriesPartialOptions = SeriesPartialOptions<AreaStyleOptions>;
```

## AutoscaleInfoProvider

- Kind: type; published bundle line: 4681.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017.

```ts
export type AutoscaleInfoProvider = (baseImplementation: () => AutoscaleInfo | null) => AutoscaleInfo | null;
```

## Background

- Kind: type; published bundle line: 4685.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export type Background = SolidColor | VerticalGradientColor;
```

## BarPrice

- Kind: type; published bundle line: 4689.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type BarPrice = Nominal<number, "BarPrice">;
```

## BarSeriesOptions

- Kind: type; published bundle line: 4693.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type BarSeriesOptions = SeriesOptions<BarStyleOptions>;
```

## BarSeriesPartialOptions

- Kind: type; published bundle line: 4697.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type BarSeriesPartialOptions = SeriesPartialOptions<BarStyleOptions>;
```

## BaseValueType

- Kind: type; published bundle line: 4701.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type BaseValueType = BaseValuePrice;
```

## BaselineSeriesOptions

- Kind: type; published bundle line: 4705.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type BaselineSeriesOptions = SeriesOptions<BaselineStyleOptions>;
```

## BaselineSeriesPartialOptions

- Kind: type; published bundle line: 4709.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type BaselineSeriesPartialOptions = SeriesPartialOptions<BaselineStyleOptions>;
```

## BlueComponent

- Kind: type; published bundle line: 4714.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type BlueComponent = Nominal<number, "BlueComponent">;
```

## CandlestickSeriesOptions

- Kind: type; published bundle line: 4718.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type CandlestickSeriesOptions = SeriesOptions<CandlestickStyleOptions>;
```

## CandlestickSeriesPartialOptions

- Kind: type; published bundle line: 4722.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type CandlestickSeriesPartialOptions = SeriesPartialOptions<CandlestickStyleOptions>;
```

## ChartOptions

- Kind: type; published bundle line: 4726.
- API family: Chart constructors and chart model; Candela disposition: **Partial**.
- Conformance scenarios: CH-002..004.

```ts
export type ChartOptions = TimeChartOptions;
```

## ColorSpace

- Kind: type; published bundle line: 4727.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type ColorSpace = "display-p3" | "srgb";
```

## Coordinate

- Kind: type; published bundle line: 4731.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type Coordinate = Nominal<number, "Coordinate">;
```

## CreatePriceLineOptions

- Kind: type; published bundle line: 4737.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type CreatePriceLineOptions = Partial<PriceLineOptions> & Pick<PriceLineOptions, "price">;
```

## CustomColorParser

- Kind: type; published bundle line: 4738.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type CustomColorParser = (color: string) => Rgba | null;
```

## CustomSeriesOptions

- Kind: type; published bundle line: 4742.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type CustomSeriesOptions = SeriesOptions<CustomStyleOptions>;
```

## CustomSeriesPartialOptions

- Kind: type; published bundle line: 4746.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type CustomSeriesPartialOptions = SeriesPartialOptions<CustomStyleOptions>;
```

## CustomSeriesPricePlotValues

- Kind: type; published bundle line: 4756.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type CustomSeriesPricePlotValues = number[];
```

## DataChangedHandler

- Kind: type; published bundle line: 4760.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export type DataChangedHandler = (scope: DataChangedScope) => void;
```

## DataChangedScope

- Kind: type; published bundle line: 4764.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export type DataChangedScope = "full" | "update";
```

## DataItem

- Kind: type; published bundle line: 4768.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type DataItem<HorzScaleItem> = SeriesDataItemTypeMap<HorzScaleItem>[SeriesType];
```

## DeepPartial

- Kind: type; published bundle line: 4772.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type DeepPartial<T> = {
	[P in keyof T]?: T[P] extends (infer U)[] ? DeepPartial<U>[] : T[P] extends readonly (infer X)[] ? readonly DeepPartial<X>[] : DeepPartial<T[P]>;
};
```

## GreenComponent

- Kind: type; published bundle line: 4779.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type GreenComponent = Nominal<number, "GreenComponent">;
```

## HistogramSeriesOptions

- Kind: type; published bundle line: 4783.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type HistogramSeriesOptions = SeriesOptions<HistogramStyleOptions>;
```

## HistogramSeriesPartialOptions

- Kind: type; published bundle line: 4787.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type HistogramSeriesPartialOptions = SeriesPartialOptions<HistogramStyleOptions>;
```

## HorzAlign

- Kind: type; published bundle line: 4791.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export type HorzAlign = "left" | "center" | "right";
```

## HorzScaleItemConverterToInternalObj

- Kind: type; published bundle line: 4795.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type HorzScaleItemConverterToInternalObj<HorzScaleItem> = (time: HorzScaleItem) => InternalHorzScaleItem;
```

## HorzScalePriceItem

- Kind: type; published bundle line: 4796.
- API family: Shared values, formatting and options; Candela disposition: **Partial**.
- Conformance scenarios: FM-001..015; SR-016; TS-015.

```ts
export type HorzScalePriceItem = number;
```

## HoveredItemType

- Kind: type; published bundle line: 4797.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export type HoveredItemType = "series-point" | "series-line" | "series-range" | "marker" | "price-line" | "primitive" | "custom";
```

## IImageWatermarkPluginApi

- Kind: type; published bundle line: 4798.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export type IImageWatermarkPluginApi<T> = PrimitiveHasApplyOptions<IPanePrimitiveWrapper<T, ImageWatermarkOptions>>;
```

## IPanePrimitive

- Kind: type; published bundle line: 4802.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export type IPanePrimitive<HorzScaleItem = Time> = IPanePrimitiveBase<PaneAttachedParameter<HorzScaleItem>>;
```

## ISeriesPrimitive

- Kind: type; published bundle line: 4806.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export type ISeriesPrimitive<HorzScaleItem = Time> = ISeriesPrimitiveBase<SeriesAttachedParameter<HorzScaleItem, SeriesType>>;
```

## ITextWatermarkPluginApi

- Kind: type; published bundle line: 4807.
- API family: Watermark plugins; Candela disposition: **Missing**.
- Conformance scenarios: FM-014..015.

```ts
export type ITextWatermarkPluginApi<T> = PrimitiveHasApplyOptions<IPanePrimitiveWrapper<T, TextWatermarkOptions>>;
```

## InternalHorzScaleItem

- Kind: type; published bundle line: 4811.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type InternalHorzScaleItem = Nominal<unknown, "InternalHorzScaleItem">;
```

## InternalHorzScaleItemKey

- Kind: type; published bundle line: 4815.
- API family: Horizontal scale and time; Candela disposition: **Missing**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type InternalHorzScaleItemKey = Nominal<number, "InternalHorzScaleItemKey">;
```

## LastValueDataResult

- Kind: type; published bundle line: 4817.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type LastValueDataResult = LastValueDataResultWithData | LastValueDataResultWithoutData;
```

## LineSeriesOptions

- Kind: type; published bundle line: 4821.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type LineSeriesOptions = SeriesOptions<LineStyleOptions>;
```

## LineSeriesPartialOptions

- Kind: type; published bundle line: 4825.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type LineSeriesPartialOptions = SeriesPartialOptions<LineStyleOptions>;
```

## LineWidth

- Kind: type; published bundle line: 4829.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018.

```ts
export type LineWidth = 1 | 2 | 3 | 4;
```

## Logical

- Kind: type; published bundle line: 4833.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type Logical = Nominal<number, "Logical">;
```

## LogicalRange

- Kind: type; published bundle line: 4846.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type LogicalRange = IRange<Logical>;
```

## LogicalRangeChangeEventHandler

- Kind: type; published bundle line: 4850.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type LogicalRangeChangeEventHandler = (logicalRange: LogicalRange | null) => void;
```

## MouseEventHandler

- Kind: type; published bundle line: 4854.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export type MouseEventHandler<HorzScaleItem> = (param: MouseEventParams<HorzScaleItem>) => void;
```

## Mutable

- Kind: type; published bundle line: 4858.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type Mutable<T> = {
	-readonly [P in keyof T]: T[P];
};
```

## Nominal

- Kind: type; published bundle line: 4877.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type Nominal<T, Name extends string> = T & {
	[Symbol.species]: Name;
};
```

## OverlayPriceScaleOptions

- Kind: type; published bundle line: 4884.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type OverlayPriceScaleOptions = Omit<PriceScaleOptions, "visible" | "autoScale">;
```

## PercentageFormatterFn

- Kind: type; published bundle line: 4888.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type PercentageFormatterFn = (percentageValue: number) => string;
```

## PriceFormat

- Kind: type; published bundle line: 4892.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type PriceFormat = PriceFormatBuiltIn | PriceFormatCustom;
```

## PriceFormatterFn

- Kind: type; published bundle line: 4896.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type PriceFormatterFn = (priceValue: BarPrice) => string;
```

## PriceToCoordinateConverter

- Kind: type; published bundle line: 4904.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type PriceToCoordinateConverter = (price: number) => Coordinate | null;
```

## PrimitiveHasApplyOptions

- Kind: type; published bundle line: 4908.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-012; EX-003..015.

```ts
export type PrimitiveHasApplyOptions<T extends {
	applyOptions?: unknown;
}> = T & Required<Pick<T, "applyOptions">>;
```

## PrimitivePaneViewZOrder

- Kind: type; published bundle line: 4921.
- API family: Panes, primitives and custom series; Candela disposition: **Partial**.
- Conformance scenarios: PN-001..015; EX-003..015; DR-001..009.

```ts
export type PrimitivePaneViewZOrder = "bottom" | "normal" | "top";
```

## RedComponent

- Kind: type; published bundle line: 4926.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type RedComponent = Nominal<number, "RedComponent">;
```

## Rgba

- Kind: type; published bundle line: 4927.
- API family: TypeScript utility / renderer boundary; Candela disposition: **N/A by language boundary**.
- Conformance scenarios: N/A — type-level/host contract; see consuming API family.

```ts
export type Rgba = [
	RedComponent,
	GreenComponent,
	BlueComponent,
	AlphaComponent
];
```

## SeriesMarker

- Kind: type; published bundle line: 4936.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarker<TimeType> = SeriesMarkerBar<TimeType> | SeriesMarkerPrice<TimeType>;
```

## SeriesMarkerBarPosition

- Kind: type; published bundle line: 4940.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarkerBarPosition = "aboveBar" | "belowBar" | "inBar";
```

## SeriesMarkerPosition

- Kind: type; published bundle line: 4944.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarkerPosition = SeriesMarkerBarPosition | SeriesMarkerPricePosition;
```

## SeriesMarkerPricePosition

- Kind: type; published bundle line: 4950.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarkerPricePosition = "atPriceTop" | "atPriceBottom" | "atPriceMiddle";
```

## SeriesMarkerShape

- Kind: type; published bundle line: 4954.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarkerShape = "circle" | "square" | "arrowUp" | "arrowDown";
```

## SeriesMarkerZOrder

- Kind: type; published bundle line: 4962.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesMarkerZOrder = "top" | "aboveSeries" | "normal";
```

## SeriesOptions

- Kind: type; published bundle line: 4968.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesOptions<T> = T & SeriesOptionsCommon;
```

## SeriesPartialOptions

- Kind: type; published bundle line: 4972.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesPartialOptions<T> = DeepPartial<T & SeriesOptionsCommon>;
```

## SeriesType

- Kind: type; published bundle line: 4978.
- API family: Series API, data, options and markers; Candela disposition: **Partial**.
- Conformance scenarios: SR-001..031; EX-001..018; PF-009..012.

```ts
export type SeriesType = keyof SeriesOptionsMap;
```

## SizeChangeEventHandler

- Kind: type; published bundle line: 4982.
- API family: Events and interaction payloads; Candela disposition: **Missing**.
- Conformance scenarios: CR-001..010; IN-001..009; TS-019..024; SR-012.

```ts
export type SizeChangeEventHandler = (width: number, height: number) => void;
```

## TickMarkFormatter

- Kind: type; published bundle line: 5000.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type TickMarkFormatter = (time: Time, tickMarkType: TickMarkType, locale: string) => string | null;
```

## TickMarkWeightValue

- Kind: type; published bundle line: 5004.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type TickMarkWeightValue = Nominal<number, "TickMarkWeightValue">;
```

## TickmarksPercentageFormatterFn

- Kind: type; published bundle line: 5005.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type TickmarksPercentageFormatterFn = (percentageValue: number[]) => string[];
```

## TickmarksPriceFormatterFn

- Kind: type; published bundle line: 5006.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type TickmarksPriceFormatterFn = (priceValue: BarPrice[]) => string[];
```

## Time

- Kind: type; published bundle line: 5023.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type Time = UTCTimestamp | BusinessDay | string;
```

## TimeFormatterFn

- Kind: type; published bundle line: 5027.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type TimeFormatterFn<HorzScaleItem = Time> = (time: HorzScaleItem) => string;
```

## TimePointIndex

- Kind: type; published bundle line: 5031.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type TimePointIndex = Nominal<number, "TimePointIndex">;
```

## TimeRangeChangeEventHandler

- Kind: type; published bundle line: 5035.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type TimeRangeChangeEventHandler<HorzScaleItem> = (timeRange: IRange<HorzScaleItem> | null) => void;
```

## UTCTimestamp

- Kind: type; published bundle line: 5051.
- API family: Horizontal scale and time; Candela disposition: **Partial**.
- Conformance scenarios: TS-001..028; IN-008; PF-010.

```ts
export type UTCTimestamp = Nominal<number, "UTCTimestamp">;
```

## UpDownMarkersSupportedSeriesTypes

- Kind: type; published bundle line: 5055.
- API family: Series API, data, options and markers; Candela disposition: **Missing**.
- Conformance scenarios: EX-002; EX-018.

```ts
export type UpDownMarkersSupportedSeriesTypes = "Line" | "Area";
```

## VertAlign

- Kind: type; published bundle line: 5059.
- API family: Chart layout and visual options; Candela disposition: **Partial**.
- Conformance scenarios: CH-004; PN-001..015; FM-003..013.

```ts
export type VertAlign = "top" | "center" | "bottom";
```

## VisiblePriceScaleOptions

- Kind: type; published bundle line: 5065.
- API family: Price scale and price formatting; Candela disposition: **Partial**.
- Conformance scenarios: PS-001..017; SR-016; SR-030..031; FM-008..010.

```ts
export type VisiblePriceScaleOptions = PriceScaleOptions;
```

## YieldCurveSeriesType

- Kind: type; published bundle line: 5066.
- API family: Chart constructors and chart model; Candela disposition: **Missing**.
- Conformance scenarios: CH-001..018; IN-001..009; CR-005..010.

```ts
export type YieldCurveSeriesType = "Area" | "Line";
```

## Built-in series export aliases

The six built-in series declarations are declared as internal constants in the bundle and exported under their public capitalized names:

```ts
export {
	areaSeries as AreaSeries,
	barSeries as BarSeries,
	baselineSeries as BaselineSeries,
	candlestickSeries as CandlestickSeries,
	histogramSeries as HistogramSeries,
	lineSeries as LineSeries,
};
export {};
```

Parsed top-level declarations: **221**; emitted public declarations: **221**; declarations without inventory metadata: **0**.
