# Custom price-line annotation

## Purpose

PriceLine is a renderer-independent annotation attached by a future series or
pane API. It stores the raw source price and the visual/interaction options
needed to produce a fixed horizontal line and optional price-axis label.

## Domain and coordinate ownership

The price remains in the owning series' raw price domain. A frontend resolves
its plot coordinate with the owning series' PriceTransform and PriceScale.
The annotation itself does not cache pixels or depend on a particular scale. PriceLine::coordinate accepts the owning PriceScale and PriceTransform and delegates to the shared scale mapping.

The frontend can then build the fixed overlay with PriceAxisMarker. PriceLine
and PriceAxisMarker are intentionally separate: one is the domain contract,
the other is renderer-neutral scene input.

## Options

- Optional stable identifier.
- Required finite price.
- Stroke color, width, and pattern.
- Independent line and axis-label visibility.
- Optional pane title.
- Optional axis-label background and text colors.
- Non-negative pointer hit-test tolerance.

## Defaults

Defaults follow the custom price-line semantics of Lightweight Charts 5.3.0:
a red dashed 1px line, visible line and axis label, empty title, inherited
axis-label colors, and 7px hit-test tolerance. The price is required at
construction instead of silently defaulting to zero.

## Non-goals

Series ownership/lifecycle, API mutation notifications, price formatting,
coordinate conversion, rendering, and hit testing are separate integration
layers.


## Fixed marker integration

PriceLine::to_marker converts the resolved plot-local coordinate and renderer-
measured text geometry into a PriceAxisMarker. It reuses the existing
PriceAxisMarkerSceneBuilder rather than duplicating fixed marker rendering.

The price line's stroke overrides the theme line style. Optional axis-label
background and text colors override theme defaults independently. Line and
axis-label visibility are independent: either may be rendered without the
other, or both may be hidden. The fixed marker coordinate is never changed to
avoid collisions; only the label background is clamped to the axis bounds.


## Plot-line hit testing

PriceLine::hit_test compares the pointer's plot-local vertical coordinate with
the original, unadjusted line coordinate. The configured tolerance extends
symmetrically above and below the line. A hidden line is not hit-testable;
axis-label hit testing remains a separate frontend concern.


### Plot-bounded pointer hit testing

PriceLine::hit_test_in_plot accepts a chart-local pointer and its owning
LayoutRect. It rejects points outside the plot on either axis, translates the
pointer's y coordinate into plot-local space, then applies the configured
symmetric tolerance. The right and bottom plot edges are exclusive, preventing
the adjacent price/time axes from being treated as plot hits. The existing
vertical-only hit_test remains a lower-level helper when the caller has
already constrained the pointer to the plot.


## Collection and lifecycle

PriceLineCollection represents the ordered set of custom price lines owned by
one series or pane. It supports insertion, lookup by stable collection-local
handle or optional user ID, replacement, removal, iteration, and clearing.
Insertion order is retained for deterministic scene generation.

Collection handles are monotonically allocated and are not reused after
removal or clearing. Optional user IDs must be unique within a collection.
Duplicate IDs are rejected transactionally. The collection does not own the
series data, resolve coordinates, or emit rendering notifications; those
responsibilities remain with the series/frontend integration layer.


### Bulk coordinate resolution

PriceLineCollection::resolve maps all entries using one owning PriceScale and
PriceTransform, returning borrowed ResolvedPriceLine values in insertion
order. Each result carries the stable handle, source PriceLine reference, and
plot-local PriceCoordinate. Resolution is all-or-error: a transform/scale
mismatch does not expose a partial result. Coordinates are recomputed and never
persisted in annotation state.


## Interactive price updates

PriceLine::set_price updates only the raw price and preserves identity, style,
visibility, title, and hit-test options. PriceLineCollection::set_price exposes
that operation by stable handle and returns the previous value.

PriceLineCollection::set_price_from_coordinate converts a plot-local
PriceCoordinate back to the owning series' raw price through PriceScale and
PriceTransform before committing the update. A missing handle is a no-op; a
failed scale conversion or non-finite price leaves the stored line unchanged.
This is the domain update primitive for future drag interactions; pointer
capture, gesture lifecycle, and renderer invalidation remain frontend work.


## Drag interaction

PriceLineInputRouter owns one pointer capture at a time. The frontend performs
plot-bounded hit testing and sends the selected PriceLineHandle on pointer-down.
Matching pointer moves update the raw price through the owning PriceScale and
PriceTransform. Unrelated pointer IDs are ignored.

Pointer-up commits the current price. Pointer cancellation or an explicit
router cancel restores the initial raw price. Hidden or missing lines cannot
start a drag. Pointer capture, cancellation, and price updates are renderer-
independent; the frontend remains responsible for hit testing and invalidation.


## Collection hit testing

PriceLineCollection::hit_test_in_plot resolves candidate prices with the
owning series transform and returns the topmost visible line, using reverse
insertion order to match painter's order. Both the pointer and the original
line coordinate must lie inside the plot. Off-screen lines cannot be selected
merely because their hit tolerance overlaps the plot edge.


## Plot title rendering

PriceLine::to_title creates renderer-neutral title input from its optional
title string and frontend-measured text width/height. PriceLineTitleSceneBuilder
places the title at the left edge of the owning plot, vertically aligned to
the source price coordinate and clamped within pane bounds. Empty titles
produce no scene input. Font metrics and theme text color remain frontend
inputs; the builder does not measure fonts or alter price coordinates.

For axis-label colors, an unspecified background or text color inherits the
corresponding value from PriceAxisMarkerStyle. It is not implicitly derived
from the line stroke.


### Integrated pointer-down hit testing

PriceLineInputEvent::PointerDownAt lets the router perform collection hit testing
using the owning plot rectangle and chart-local pointer. It captures the
topmost visible line selected by PriceLineCollection::hit_test_in_plot. Pointer
positions in adjacent axes or empty plot space are ignored. The explicit
PointerDown-with-handle variant remains available when a frontend has already
performed equivalent hit testing.


## Fixed-axis label interaction

PriceAxisMarker::hit_test_label uses the same label rectangle as scene
generation, including vertical edge clamping. Hidden or off-pane labels have
no hit area. A frontend can pass the associated PriceLineHandle through
PointerDownOnAxisLabel; the router permits dragging when the axis label is
visible even if the horizontal plot line itself is hidden.
