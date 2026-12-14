# Time-axis label collision layout

## Responsibilities

TimeAxisLabelLayout selects a non-overlapping subset of formatted time-axis
labels using widths measured by the actual renderer. It is renderer-neutral:
the caller supplies logical indices, source tick coordinates, measured text
widths, and semantic tick weights. The layout does not measure fonts, render
text, or depend on GPUI.

TimeAxisLabel keeps the original tick coordinate separate from the render
coordinate. This allows the renderer to draw edge labels fully inside the plot
without changing tick positions, hit testing, or time-to-coordinate mapping.

## Selection policy

1. Validate that labels are strictly ordered by logical index and source pixel
   coordinate.
2. Clamp labels that fit the plot so their text bounds remain inside its edges.
3. Consider higher TimeTickWeight values before lower-priority labels.
4. Within one weight, consider labels nearest the plot center first, then
   left-to-right. This keeps the retained set balanced around the viewport.
5. Accept a label only when its measured interval does not overlap any
   previously accepted interval after applying the configured minimum gap.
6. Hide labels wider than the plot rather than truncating or overflowing them.

The layout preserves the caller's array order. It changes only each label's
visibility and render coordinate. A renderer should draw labels where
is_visible is true, at render_coordinate, and keep tick marks at coordinate.

## API and limits

- TimeAxisLabel::new validates non-negative logical indices and finite,
  positive measured widths.
- TimeAxisLabelLayout::layout receives plot width and a finite, non-negative
  minimum gap in logical pixels.
- The input is limited to 10,000 labels per layout.
- Layout is transactional: invalid arguments or unordered input do not
  partially mutate labels.
- Scratch buffers are retained and reused between calls.

## Relationship to price-axis layout

PriceAxisLabelLayout resolves vertical collisions by moving labels away from a
center anchor. TimeAxisLabelLayout instead resolves horizontal collisions by
selecting a priority-preserving subset; moving time labels independently would
make their text appear detached from the tick they describe. Both components
accept renderer-measured dimensions and preserve original semantic coordinates.

## Non-goals

- Font measurement or text shaping.
- Ellipsis, truncation, wrapping, or multi-line text.
- Locale selection and label formatting (handled by TimeAxisLabelFormatter).
- Automatic selection of TimeLabelGranularity.
- Tick generation or density selection (handled by TimeTickCandidateGenerator
  and TimeTickMarkBuilder).
