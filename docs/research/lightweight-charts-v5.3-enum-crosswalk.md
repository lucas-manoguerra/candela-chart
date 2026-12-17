# Lightweight Charts v5.3.0 - enum variant crosswalk

- Source: published `lightweight-charts@5.3.0/dist/typings.d.ts` (SHA-256 `1984f2ce777aa16da94ee9a2d66185d1d2f9c21a6d902a0959bd65c566cc879`).
- All public enum/const-enum variants and their exact published values are listed below.
- Rust mapping is conservative: same names or similar primitives do not imply full option/API integration.

| Upstream enum | Variant | Published value | Rust equivalent | Disposition | Mapping / gap | Scenario IDs |
|---|---|---|---|---|---|---|
| `MarkerSign` | `Negative` | `-1` | No direct Rust type | **Missing** | No up/down marker domain model or marker plugin. | EX-002; EX-018 |
| `MarkerSign` | `Neutral` | `0` | No direct Rust type | **Missing** | No up/down marker domain model or marker plugin. | EX-002; EX-018 |
| `MarkerSign` | `Positive` | `1` | No direct Rust type | **Missing** | No up/down marker domain model or marker plugin. | EX-002; EX-018 |
| `ColorType` | `Solid` | `"solid"` | `Color` / renderer primitives | **Partial** | Solid RGBA colors exist; no public solid-vs-vertical-gradient color type or gradient background contract. | CH-004; PN-001..015; FM-003..013 |
| `ColorType` | `VerticalGradient` | `"gradient"` | `Color` / renderer primitives | **Partial** | Solid RGBA colors exist; no public solid-vs-vertical-gradient color type or gradient background contract. | CH-004; PN-001..015; FM-003..013 |
| `CrosshairMode` | `Normal` | `0` | `src/interaction/crosshair_mode.rs::CrosshairMode` | **Partial** | All semantic variants exist; `MagnetOHLC` maps to Rust `MagnetOhlc`. Chart-owned option/event integration is incomplete. | CR-001..010; IN-001..009 |
| `CrosshairMode` | `Magnet` | `1` | `src/interaction/crosshair_mode.rs::CrosshairMode` | **Partial** | All semantic variants exist; `MagnetOHLC` maps to Rust `MagnetOhlc`. Chart-owned option/event integration is incomplete. | CR-001..010; IN-001..009 |
| `CrosshairMode` | `Hidden` | `2` | `src/interaction/crosshair_mode.rs::CrosshairMode` | **Partial** | All semantic variants exist; `MagnetOHLC` maps to Rust `MagnetOhlc`. Chart-owned option/event integration is incomplete. | CR-001..010; IN-001..009 |
| `CrosshairMode` | `MagnetOHLC` | `3` | `src/interaction/crosshair_mode.rs::CrosshairMode` | **Partial** | All semantic variants exist; `MagnetOHLC` maps to Rust `MagnetOhlc`. Chart-owned option/event integration is incomplete. | CR-001..010; IN-001..009 |
| `LastPriceAnimationMode` | `Disabled` | `0` | No direct Rust type | **Missing** | No last-price animation state machine or frame scheduler. | SR-001..031; EX-001..018 |
| `LastPriceAnimationMode` | `Continuous` | `1` | No direct Rust type | **Missing** | No last-price animation state machine or frame scheduler. | SR-001..031; EX-001..018 |
| `LastPriceAnimationMode` | `OnDataUpdate` | `2` | No direct Rust type | **Missing** | No last-price animation state machine or frame scheduler. | SR-001..031; EX-001..018 |
| `LineStyle` | `Solid` | `0` | `src/render/scene.rs::StrokePattern` | **Partial** | All five pattern variants map one-to-one; series option composition and renderer host integration remain incomplete. | SR-001..031; EX-001..018 |
| `LineStyle` | `Dotted` | `1` | `src/render/scene.rs::StrokePattern` | **Partial** | All five pattern variants map one-to-one; series option composition and renderer host integration remain incomplete. | SR-001..031; EX-001..018 |
| `LineStyle` | `Dashed` | `2` | `src/render/scene.rs::StrokePattern` | **Partial** | All five pattern variants map one-to-one; series option composition and renderer host integration remain incomplete. | SR-001..031; EX-001..018 |
| `LineStyle` | `LargeDashed` | `3` | `src/render/scene.rs::StrokePattern` | **Partial** | All five pattern variants map one-to-one; series option composition and renderer host integration remain incomplete. | SR-001..031; EX-001..018 |
| `LineStyle` | `SparseDotted` | `4` | `src/render/scene.rs::StrokePattern` | **Partial** | All five pattern variants map one-to-one; series option composition and renderer host integration remain incomplete. | SR-001..031; EX-001..018 |
| `LineType` | `Simple` | `0` | `src/render/line_scene.rs::LineInterpolation` | **Partial** | `Simple` maps to `Straight`, `WithSteps` to `StepAfter`; `Curved` has no equivalent interpolation. | SR-001..031; EX-001..018 |
| `LineType` | `WithSteps` | `1` | `src/render/line_scene.rs::LineInterpolation` | **Partial** | `Simple` maps to `Straight`, `WithSteps` to `StepAfter`; `Curved` has no equivalent interpolation. | SR-001..031; EX-001..018 |
| `LineType` | `Curved` | `2` | `src/render/line_scene.rs::LineInterpolation` | **Partial** | `Simple` maps to `Straight`, `WithSteps` to `StepAfter`; `Curved` has no equivalent interpolation. | SR-001..031; EX-001..018 |
| `MismatchDirection` | `NearestLeft` | `-1` | `src/data/series_index_map.rs::SeriesIndexMap` | **Partial** | Sparse left/right lookup primitives exist; no public mismatch-direction enum or series dataByIndex API. | SR-001..031; EX-001..018 |
| `MismatchDirection` | `None` | `0` | `src/data/series_index_map.rs::SeriesIndexMap` | **Partial** | Sparse left/right lookup primitives exist; no public mismatch-direction enum or series dataByIndex API. | SR-001..031; EX-001..018 |
| `MismatchDirection` | `NearestRight` | `1` | `src/data/series_index_map.rs::SeriesIndexMap` | **Partial** | Sparse left/right lookup primitives exist; no public mismatch-direction enum or series dataByIndex API. | SR-001..031; EX-001..018 |
| `PriceLineSource` | `LastBar` | `0` | No direct Rust type | **Missing** | No last-bar vs last-visible price-line source policy. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `PriceLineSource` | `LastVisible` | `1` | No direct Rust type | **Missing** | No last-bar vs last-visible price-line source policy. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `PriceScaleMode` | `Normal` | `0` | `src/scale/price_scale_mode.rs::PriceScaleMode` | **Partial** | All four variants map one-to-one; chart/pane scale registry and series ownership are incomplete. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `PriceScaleMode` | `Logarithmic` | `1` | `src/scale/price_scale_mode.rs::PriceScaleMode` | **Partial** | All four variants map one-to-one; chart/pane scale registry and series ownership are incomplete. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `PriceScaleMode` | `Percentage` | `2` | `src/scale/price_scale_mode.rs::PriceScaleMode` | **Partial** | All four variants map one-to-one; chart/pane scale registry and series ownership are incomplete. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `PriceScaleMode` | `IndexedTo100` | `3` | `src/scale/price_scale_mode.rs::PriceScaleMode` | **Partial** | All four variants map one-to-one; chart/pane scale registry and series ownership are incomplete. | PS-001..017; SR-016; SR-030..031; FM-008..010 |
| `TickMarkType` | `Year` | `0` | `src/scale/time_tick_mark.rs::TimeTickWeight` | **Partial** | Tick weight/density primitives exist, but Year/Month/DayOfMonth/Time/TimeWithSeconds are not a one-to-one type mapping. | TS-001..028; IN-008; PF-010 |
| `TickMarkType` | `Month` | `1` | `src/scale/time_tick_mark.rs::TimeTickWeight` | **Partial** | Tick weight/density primitives exist, but Year/Month/DayOfMonth/Time/TimeWithSeconds are not a one-to-one type mapping. | TS-001..028; IN-008; PF-010 |
| `TickMarkType` | `DayOfMonth` | `2` | `src/scale/time_tick_mark.rs::TimeTickWeight` | **Partial** | Tick weight/density primitives exist, but Year/Month/DayOfMonth/Time/TimeWithSeconds are not a one-to-one type mapping. | TS-001..028; IN-008; PF-010 |
| `TickMarkType` | `Time` | `3` | `src/scale/time_tick_mark.rs::TimeTickWeight` | **Partial** | Tick weight/density primitives exist, but Year/Month/DayOfMonth/Time/TimeWithSeconds are not a one-to-one type mapping. | TS-001..028; IN-008; PF-010 |
| `TickMarkType` | `TimeWithSeconds` | `4` | `src/scale/time_tick_mark.rs::TimeTickWeight` | **Partial** | Tick weight/density primitives exist, but Year/Month/DayOfMonth/Time/TimeWithSeconds are not a one-to-one type mapping. | TS-001..028; IN-008; PF-010 |
| `TrackingModeExitMode` | `OnTouchEnd` | `0` | No direct Rust type | **Missing** | No touch tracking mode or exit-policy state machine. | CR-001..010; IN-001..009 |
| `TrackingModeExitMode` | `OnNextTap` | `1` | No direct Rust type | **Missing** | No touch tracking mode or exit-policy state machine. | CR-001..010; IN-001..009 |

Summary: **11 enums** and **36 variants**. `CrosshairMode`, `PriceScaleMode` and `LineStyle` have direct Rust enum/primitive mappings (with integration gaps); other enums are partial or missing as stated.
