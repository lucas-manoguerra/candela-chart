# Lightweight Charts v5.3.0 â€” published API method signature crosswalk

- Reference: `tradingview/lightweight-charts@v5.3.0`, commit `0bad38a070220e6315aa779bb80483fe97cf6d1b`.
- Published artifact: `dist/typings.d.ts`, SHA-256 `1984f2ce777aa16da94ee9a2d66185d1d2f9c21a6d902a0959bd65c566cc879`.
- Exact signatures are taken from the published declaration artifact. `|` in union types is escaped for Markdown table rendering.
- This crosswalk covers 18 central public API interfaces and their 154 methods/function properties. It is not the complete 221-declaration inventory; the latter is in [the public API inventory](lightweight-charts-v5.3-public-api-inventory.md).
- Reconciled method/function-property signatures: **154** across **18** interfaces.
- Scenario IDs link each member to the behavior catalog. Disposition is the current Rust contract assessment, not a claim that a similarly named primitive provides API parity.

## IChartApiBase (26 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `remove` | `remove(): void` | CH-005..006 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `resize` | `resize(width: number, height: number, forceRepaint?: boolean): void` | CH-004; CH-015 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `addCustomSeries` | `addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>, paneIndex?: number): ISeriesApi<"Custom", HorzScaleItem, TData \| WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>` | EX-005; EX-014..015 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `addSeries` | `addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, HorzScaleItem>` | SR-001 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `removeSeries` | `removeSeries(seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void` | CH-009; SR-002 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `subscribeClick` | `subscribeClick(handler: MouseEventHandler<HorzScaleItem>): void` | CH-010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `unsubscribeClick` | `unsubscribeClick(handler: MouseEventHandler<HorzScaleItem>): void` | CH-010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `subscribeDblClick` | `subscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void` | CH-011 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `unsubscribeDblClick` | `unsubscribeDblClick(handler: MouseEventHandler<HorzScaleItem>): void` | CH-011 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `subscribeCrosshairMove` | `subscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void` | CH-012; CR-005..010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `unsubscribeCrosshairMove` | `unsubscribeCrosshairMove(handler: MouseEventHandler<HorzScaleItem>): void` | CH-012; CR-005..010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `priceScale` | `priceScale(priceScaleId: string, paneIndex?: number): IPriceScaleApi` | CH-013 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `timeScale` | `timeScale(): ITimeScaleApi<HorzScaleItem>` | CH-014 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `applyOptions` | `applyOptions(options: DeepPartial<ChartOptionsImpl<HorzScaleItem>>): void` | CH-002..003; IN-011 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `options` | `options(): Readonly<ChartOptionsImpl<HorzScaleItem>>` | CH-002..003 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `takeScreenshot` | `takeScreenshot(addTopLayer?: boolean, includeCrosshair?: boolean): HTMLCanvasElement` | CH-007; CH-018; FM-015 | **Missing** | Screenshot API is absent; native pixel encoding is a separate host contract. |
| `addPane` | `addPane(preserveEmptyPane?: boolean): IPaneApi<HorzScaleItem>` | PN-001..008; PN-016 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `panes` | `panes(): IPaneApi<HorzScaleItem>[]` | PN-001..010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `removePane` | `removePane(index: number): void` | PN-001..010 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `swapPanes` | `swapPanes(first: number, second: number): void` | PN-009..010; PN-017 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `autoSizeActive` | `autoSizeActive(): boolean` | CH-015 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `chartElement` | `chartElement(): HTMLDivElement` | CH-008 | **N/A â€” native host adaptation required** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `setCrosshairPosition` | `setCrosshairPosition(price: number, horizontalPosition: HorzScaleItem, seriesApi: ISeriesApi<SeriesType, HorzScaleItem>): void` | CR-007 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `clearCrosshairPosition` | `clearCrosshairPosition(): void` | CR-008 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `paneSize` | `paneSize(paneIndex?: number): PaneSize` | CH-016 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |
| `horzBehaviour` | `horzBehaviour(): IHorzScaleBehavior<HorzScaleItem>` | CH-017 | **Missing** | No chart owner/registry; no chart API wrapper. All 26 published base methods are Missing as public chart behavior. |

## IChartApi (1 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: DeepPartial<ChartOptions>): void` | CH-002..003 | **Missing** | No typed chart options API or chart instance owner. |

## ISeriesApi (25 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `priceFormatter` | `priceFormatter(): IPriceFormatter` | SR-015; FM-001 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `priceToCoordinate` | `priceToCoordinate(price: number): Coordinate \| null` | SR-016 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `coordinateToPrice` | `coordinateToPrice(coordinate: number): BarPrice \| null` | SR-016 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `barsInLogicalRange` | `barsInLogicalRange(range: IRange<number>): BarsInfo<HorzScaleItem> \| null` | SR-011 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `applyOptions` | `applyOptions(options: TPartialOptions): void` | SR-017; SR-029; SR-036 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `options` | `options(): Readonly<TOptions>` | SR-017; SR-029 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `priceScale` | `priceScale(): IPriceScaleApi` | SR-018 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `setData` | `setData(data: TData[]): void` | SR-003..004; SR-037 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `update` | `update(bar: TData, historicalUpdate?: boolean): void` | SR-005..008; IN-011 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `pop` | `pop(count: number): TData[]` | SR-009 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `dataByIndex` | `dataByIndex(logicalIndex: number, mismatchDirection?: MismatchDirection): TData \| null` | SR-010; SR-028 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `data` | `data(): readonly TData[]` | SR-011 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `subscribeDataChanged` | `subscribeDataChanged(handler: DataChangedHandler): void` | SR-012 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `unsubscribeDataChanged` | `unsubscribeDataChanged(handler: DataChangedHandler): void` | SR-012 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `createPriceLine` | `createPriceLine(options: CreatePriceLineOptions): IPriceLine` | SR-030 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `removePriceLine` | `removePriceLine(line: IPriceLine): void` | SR-030 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `priceLines` | `priceLines(): IPriceLine[]` | SR-030 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `seriesType` | `seriesType(): TSeriesType` | SR-019 | **Missing** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `lastValueData` | `lastValueData(globalLast: boolean): LastValueDataResult` | SR-020 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `attachPrimitive` | `attachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void` | SR-021; EX-003; EX-012 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `detachPrimitive` | `detachPrimitive(primitive: ISeriesPrimitive<HorzScaleItem>): void` | SR-022; EX-003; EX-012 | **Partial** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `moveToPane` | `moveToPane(paneIndex: number): void` | SR-023 | **Missing** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `seriesOrder` | `seriesOrder(): number` | SR-024 | **Missing** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `setSeriesOrder` | `setSeriesOrder(order: number): void` | SR-024 | **Missing** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |
| `getPane` | `getPane(): IPaneApi<HorzScaleItem>` | SR-025 | **Missing** | `SeriesBuffer`, `SharedTimeDomain`, `SeriesIndexMap`, price-line collections and renderer primitives exist; chart-owned series handles/options/events are incomplete. |

## ITimeScaleApi (24 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `scrollPosition` | `scrollPosition(): number` | TS-016 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `scrollToPosition` | `scrollToPosition(position: number, animated: boolean): void` | TS-007; IN-011 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `scrollToRealTime` | `scrollToRealTime(): void` | TS-007; IN-011 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `getVisibleRange` | `getVisibleRange(): IRange<HorzScaleItem> \| null` | TS-004 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `setVisibleRange` | `setVisibleRange(range: IRange<HorzScaleItem>): void` | TS-005; TS-025 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `getVisibleLogicalRange` | `getVisibleLogicalRange(): LogicalRange \| null` | TS-004 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `setVisibleLogicalRange` | `setVisibleLogicalRange(range: IRange<number>): void` | TS-005; TS-025 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `resetTimeScale` | `resetTimeScale(): void` | TS-006 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `fitContent` | `fitContent(): void` | TS-006 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `logicalToCoordinate` | `logicalToCoordinate(logical: Logical): Coordinate \| null` | TS-002 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `coordinateToLogical` | `coordinateToLogical(x: number): Logical \| null` | TS-002 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `timeToIndex` | `timeToIndex(time: HorzScaleItem, findNearest?: boolean): TimePointIndex \| null` | TS-003 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `timeToCoordinate` | `timeToCoordinate(time: HorzScaleItem): Coordinate \| null` | TS-001 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `coordinateToTime` | `coordinateToTime(x: number): HorzScaleItem \| null` | TS-001; TS-026 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `width` | `width(): number` | TS-018 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `height` | `height(): number` | TS-018 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `subscribeVisibleTimeRangeChange` | `subscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void` | TS-019 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `unsubscribeVisibleTimeRangeChange` | `unsubscribeVisibleTimeRangeChange(handler: TimeRangeChangeEventHandler<HorzScaleItem>): void` | TS-020 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `subscribeVisibleLogicalRangeChange` | `subscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void` | TS-021 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `unsubscribeVisibleLogicalRangeChange` | `unsubscribeVisibleLogicalRangeChange(handler: LogicalRangeChangeEventHandler): void` | TS-022 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `subscribeSizeChange` | `subscribeSizeChange(handler: SizeChangeEventHandler): void` | TS-023 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `unsubscribeSizeChange` | `unsubscribeSizeChange(handler: SizeChangeEventHandler): void` | TS-024 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `applyOptions` | `applyOptions(options: DeepPartial<HorzScaleOptions>): void` | TS-017 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |
| `options` | `options(): Readonly<HorzScaleOptions>` | TS-017 | **Partial** | `HorizontalViewport`, `TimeScale` and `HorizontalScaleTransform` provide lower-level behavior; chart-owned handle, animation and subscriptions are incomplete. |

## IPriceScaleApi (6 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: DeepPartial<PriceScaleOptions>): void` | PS-010 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |
| `options` | `options(): Readonly<PriceScaleOptions>` | PS-010 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |
| `width` | `width(): number` | PS-011 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |
| `setVisibleRange` | `setVisibleRange(range: IRange<number>): void` | PS-012 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |
| `getVisibleRange` | `getVisibleRange(): IRange<number> \| null` | PS-012 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |
| `setAutoScale` | `setAutoScale(on: boolean): void` | PS-013 | **Partial** | `PriceScale`, `PriceTransform` and `PriceScaleState` exist; pane-scoped registry and public scale handle are incomplete. |

## IPaneApi (15 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `getHeight` | `getHeight(): number` | PN-008 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `setHeight` | `setHeight(height: number): void` | PN-008 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `moveTo` | `moveTo(paneIndex: number): void` | PN-009 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `paneIndex` | `paneIndex(): number` | PN-010 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `getSeries` | `getSeries(): ISeriesApi<SeriesType, HorzScaleItem>[]` | PN-010 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `getHTMLElement` | `getHTMLElement(): HTMLElement \| null` | PN-011 | **N/A â€” native host handle** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `attachPrimitive` | `attachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void` | PN-012 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `detachPrimitive` | `detachPrimitive(primitive: IPanePrimitive<HorzScaleItem>): void` | PN-012 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `priceScale` | `priceScale(priceScaleId: string): IPriceScaleApi` | PN-013 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `setPreserveEmptyPane` | `setPreserveEmptyPane(preserve: boolean): void` | PN-014 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `preserveEmptyPane` | `preserveEmptyPane(): boolean` | PN-014 | **Missing** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `getStretchFactor` | `getStretchFactor(): number` | PN-015 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `setStretchFactor` | `setStretchFactor(stretchFactor: number): void` | PN-015 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `addCustomSeries` | `addCustomSeries<TData extends CustomData<HorzScaleItem>, TOptions extends CustomSeriesOptions, TPartialOptions extends SeriesPartialOptions<TOptions> = SeriesPartialOptions<TOptions>>(customPaneView: ICustomSeriesPaneView<HorzScaleItem, TData, TOptions>, customOptions?: SeriesPartialOptions<TOptions>): ISeriesApi<"Custom", HorzScaleItem, TData \| WhitespaceData<HorzScaleItem>, TOptions, TPartialOptions>` | EX-005; EX-014..015 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |
| `addSeries` | `addSeries<T extends SeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T]): ISeriesApi<T, HorzScaleItem>` | SR-001; PN-010 | **Partial** | `ChartLayout`/`PaneSpec` provide layout primitives; runtime pane owner and series/scale transfer are missing. |

## IPriceLine (2 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `applyOptions` | `applyOptions(options: Partial<PriceLineOptions>): void` | SR-031 | **Partial** | `src/annotations/price_line.rs` and `src/annotations/price_line_collection.rs` provide price-line model/collection primitives; no series-owned public API wrapper. |
| `options` | `options(): Readonly<PriceLineOptions>` | SR-031 | **Partial** | `src/annotations/price_line.rs` and `src/annotations/price_line_collection.rs` provide price-line model/collection primitives; no series-owned public API wrapper. |

## IHorzScaleBehavior (13 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `options` | `options(): ChartOptionsImpl<HorzScaleItem>` | TS-013..014 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `setOptions` | `setOptions(options: ChartOptionsImpl<HorzScaleItem>): void` | TS-013..014 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `preprocessData` | `preprocessData(data: DataItem<HorzScaleItem> \| DataItem<HorzScaleItem>[]): void` | TS-013 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `convertHorzItemToInternal` | `convertHorzItemToInternal(item: HorzScaleItem): InternalHorzScaleItem` | TS-013 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `createConverterToInternalObj` | `createConverterToInternalObj(data: SeriesDataItemTypeMap<HorzScaleItem>[SeriesType][]): HorzScaleItemConverterToInternalObj<HorzScaleItem>` | TS-013 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `key` | `key(internalItem: InternalHorzScaleItem \| HorzScaleItem): InternalHorzScaleItemKey` | TS-013 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `cacheKey` | `cacheKey(internalItem: InternalHorzScaleItem): number` | TS-013 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `updateFormatter` | `updateFormatter(options: LocalizationOptions<HorzScaleItem>): void` | TS-013; FM-002 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `formatHorzItem` | `formatHorzItem(item: InternalHorzScaleItem): string` | TS-013; FM-002 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `formatTickmark` | `formatTickmark(item: TickMark, localizationOptions: LocalizationOptions<HorzScaleItem>): string` | TS-015 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `maxTickMarkWeight` | `maxTickMarkWeight(marks: TimeMark[]): TickMarkWeightValue` | TS-015 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `fillWeightsForPoints` | `fillWeightsForPoints(sortedTimePoints: readonly Mutable<TimeScalePoint>[], startIndex: number): void` | TS-015 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |
| `shouldResetTickmarkLabels` | `shouldResetTickmarkLabels?(tickMarks: readonly TickMark[]): boolean` | TS-015 | **Missing** | No generic horizontal behavior trait or custom/yield/options chart integration. |

## ISeriesPrimitiveBase (10 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `updateAllViews` | `updateAllViews?(): void` | EX-003; EX-008 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `priceAxisViews` | `priceAxisViews?(): readonly ISeriesPrimitiveAxisView[]` | EX-009 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `timeAxisViews` | `timeAxisViews?(): readonly ISeriesPrimitiveAxisView[]` | EX-009 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `paneViews` | `paneViews?(): readonly IPrimitivePaneView[]` | EX-010 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `priceAxisPaneViews` | `priceAxisPaneViews?(): readonly IPrimitivePaneView[]` | EX-009..010 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `timeAxisPaneViews` | `timeAxisPaneViews?(): readonly IPrimitivePaneView[]` | EX-009..010 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `autoscaleInfo` | `autoscaleInfo?(startTimePoint: Logical, endTimePoint: Logical): AutoscaleInfo \| null` | EX-011 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `attached` | `attached?(param: TSeriesAttachedParameters): void` | EX-003; EX-012 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `detached` | `detached?(): void` | EX-003; EX-012 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |
| `hitTest` | `hitTest?(x: number, y: number): PrimitiveHoveredItem \| null` | EX-006 | **Partial** | Renderer-neutral primitive/scene primitives exist; chart-owned attach/detach, scheduling and teardown are incomplete. |

## IPanePrimitiveBase (5 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `updateAllViews` | `updateAllViews?(): void` | EX-004; EX-008 | **Partial** | Renderer-neutral pane scene primitives exist; pane-owned attach/detach and scheduling are incomplete. |
| `paneViews` | `paneViews?(): readonly IPanePrimitivePaneView[]` | EX-010; EX-013 | **Partial** | Renderer-neutral pane scene primitives exist; pane-owned attach/detach and scheduling are incomplete. |
| `attached` | `attached?(param: TPaneAttachedParameters): void` | EX-004; EX-012 | **Partial** | Renderer-neutral pane scene primitives exist; pane-owned attach/detach and scheduling are incomplete. |
| `detached` | `detached?(): void` | EX-004; EX-012 | **Partial** | Renderer-neutral pane scene primitives exist; pane-owned attach/detach and scheduling are incomplete. |
| `hitTest` | `hitTest?(x: number, y: number): PrimitiveHoveredItem \| null` | EX-006; EX-013 | **Partial** | Renderer-neutral pane scene primitives exist; pane-owned attach/detach and scheduling are incomplete. |

## ICustomSeriesPaneView (7 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `renderer` | `renderer(): ICustomSeriesPaneRenderer` | EX-005; EX-015 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `update` | `update(data: PaneRendererCustomData<HorzScaleItem, TData>, seriesOptions: TSeriesOptions): void` | EX-005; EX-015 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `priceValueBuilder` | `priceValueBuilder(plotRow: TData): CustomSeriesPricePlotValues` | EX-014 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `isWhitespace` | `isWhitespace(data: TData \| CustomSeriesWhitespaceData<HorzScaleItem>): data is CustomSeriesWhitespaceData<HorzScaleItem>` | EX-014 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `defaultOptions` | `defaultOptions(): TSeriesOptions` | EX-005 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `destroy` | `destroy?(): void` | EX-015 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |
| `conflationReducer` | `conflationReducer?(item1: CustomConflationContext<HorzScaleItem, TData>, item2: CustomConflationContext<HorzScaleItem, TData>): TData` | EX-015; PF-018 | **Partial** | Custom series specification and `tests/custom_series_extension.rs` exist; no chart-owned lifecycle. |

## ICustomSeriesPaneRenderer (2 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `draw` | `draw(target: CanvasRenderingTarget2D, priceConverter: PriceToCoordinateConverter, isHovered: boolean, hitTestData?: unknown): void` | EX-005; EX-015 | **Partial** | Custom series scene-builder boundary exists; no host renderer adapter contract. |
| `hitTest` | `hitTest?(x: Coordinate, y: Coordinate, priceConverter: PriceToCoordinateConverter): CustomSeriesHitTestResult \| null` | EX-006; EX-015 | **Partial** | Custom series scene-builder boundary exists; no host renderer adapter contract. |

## IPanePrimitiveWrapper (3 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `detach` | `detach: () => void` | EX-004; EX-012 | **Partial** | No equivalent pane primitive wrapper/owner. |
| `getPane` | `getPane: () => IPaneApi<T>` | EX-004; PN-012 | **Partial** | No equivalent pane primitive wrapper/owner. |
| `applyOptions` | `applyOptions?: (options: DeepPartial<Options>) => void` | EX-004; EX-013 | **Partial** | No equivalent pane primitive wrapper/owner. |

## ISeriesPrimitiveWrapper (3 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `detach` | `detach: () => void` | EX-003; EX-012; EX-017 | **Partial** | No equivalent series primitive wrapper/owner. |
| `getSeries` | `getSeries: () => ISeriesApi<SeriesType, T>` | EX-003; EX-017 | **Partial** | No equivalent series primitive wrapper/owner. |
| `applyOptions` | `applyOptions?: (options: DeepPartial<Options>) => void` | EX-003; EX-017 | **Partial** | No equivalent series primitive wrapper/owner. |

## IPriceFormatter (2 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `format` | `format(price: number): string` | SR-015; FM-001 | **Partial** | Price/volume/percentage formatter primitives exist; no series-owned formatter handle. |
| `formatTickmarks` | `formatTickmarks(prices: readonly number[]): string[]` | SR-015; FM-001 | **Partial** | Price/volume/percentage formatter primitives exist; no series-owned formatter handle. |

## ISeriesMarkersPluginApi (3 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `setMarkers` | `setMarkers: (markers: SeriesMarker<HorzScaleItem>[]) => void` | EX-016..017 | **Partial** | Marker scene primitives exist; no series-owned marker plugin wrapper/lifecycle. |
| `markers` | `markers: () => readonly SeriesMarker<HorzScaleItem>[]` | EX-017 | **Partial** | Marker scene primitives exist; no series-owned marker plugin wrapper/lifecycle. |
| `detach` | `detach: () => void` | EX-017 | **Partial** | Marker scene primitives exist; no series-owned marker plugin wrapper/lifecycle. |

## ISeriesUpDownMarkerPluginApi (6 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `applyOptions` | `applyOptions: (options: Partial<UpDownMarkersPluginOptions>) => void` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |
| `setData` | `setData: (data: TData[]) => void` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |
| `update` | `update: (data: TData, historicalUpdate?: boolean) => void` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |
| `markers` | `markers: () => readonly SeriesUpDownMarker<HorzScaleItem>[]` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |
| `setMarkers` | `setMarkers: (markers: SeriesUpDownMarker<HorzScaleItem>[]) => void` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |
| `clearMarkers` | `clearMarkers: () => void` | EX-018 | **Missing** | No up/down marker plugin or automatic update state machine. |

## IYieldCurveChartApi (1 members)

| Member | Published v5.3.0 signature | Scenario IDs | Candela disposition | Rust evidence / gap |
|---|---|---|---|---|
| `addSeries` | `addSeries<T extends YieldCurveSeriesType>(definition: SeriesDefinition<T>, options?: SeriesPartialOptionsMap[T], paneIndex?: number): ISeriesApi<T, number, WhitespaceData<number> \| LineData<number>>` | CH-017; TS-014 | **Missing** | No specialized yield-curve chart model or numeric horizontal behavior. |
