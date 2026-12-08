use super::price_tick_mark::MAX_PRICE_TICK_MARKS;
use super::{
    PriceCoordinate, PriceScale, PriceScaleError, PriceScaleMode, PriceTickMark,
    PriceTickMarkError, PriceTickSpanCalculator,
};

pub(super) fn apply_edge_marks(
    marks: &mut Vec<PriceTickMark>,
    scale: &PriceScale,
    padding: f64,
    min_move: f64,
    minimum_pixel_spacing: f64,
    minimum_logical_spacing: f64,
    coordinate_span: f64,
) -> Result<(), PriceTickMarkError> {
    let maximum_padding = padding * 4.0;
    if !maximum_padding.is_finite() || maximum_padding >= scale.height() - 1.0 {
        return Err(PriceTickMarkError::EdgeMarkPaddingExceedsScaleHeight);
    }

    let top_boundary = scale.coordinate_to_logical(PriceCoordinate::new(0.0)?)?;
    let bottom_boundary =
        scale.coordinate_to_logical(PriceCoordinate::new(scale.height() - 1.0)?)?;
    let lower_boundary = top_boundary.min(bottom_boundary);
    let upper_boundary = top_boundary.max(bottom_boundary);
    let range = scale.range();
    let tick_span = match scale.mode() {
        PriceScaleMode::Logarithmic => PriceTickSpanCalculator::calculate_logarithmic(
            range.span(),
            minimum_logical_spacing,
            min_move,
        )?,
        _ => PriceTickSpanCalculator::calculate(minimum_logical_spacing, min_move)?,
    };

    let lower_gap = range.min() - lower_boundary;
    let upper_gap = upper_boundary - range.max();
    if !lower_gap.is_finite() || !upper_gap.is_finite() {
        return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
    }
    if lower_gap >= tick_span || upper_gap >= tick_span {
        return Ok(());
    }

    let span_pixels = (tick_span / range.span()) * coordinate_span;
    if !span_pixels.is_finite() || span_pixels <= 0.0 {
        return Err(PriceTickMarkError::InvalidCoordinateSpan);
    }

    let top_mark = compute_boundary_mark(
        scale,
        0.0,
        padding,
        padding * 2.0,
        minimum_pixel_spacing,
        min_move,
    )?;
    let bottom_mark = compute_boundary_mark(
        scale,
        scale.height() - 1.0,
        -padding * 2.0,
        -padding,
        minimum_pixel_spacing,
        min_move,
    )?;
    let clearance = span_pixels / 2.0;
    marks.retain(|mark| {
        (mark.coordinate().get() - top_mark.coordinate().get()).abs() >= clearance
            && (mark.coordinate().get() - bottom_mark.coordinate().get()).abs() >= clearance
    });
    if marks.len() > MAX_PRICE_TICK_MARKS - 2 {
        return Err(PriceTickMarkError::TooManyMarks);
    }
    insert_or_replace_edge_mark(marks, top_mark);
    insert_or_replace_edge_mark(marks, bottom_mark);
    Ok(())
}

fn compute_boundary_mark(
    scale: &PriceScale,
    coordinate: f64,
    minimum_padding: f64,
    maximum_padding: f64,
    minimum_pixel_spacing: f64,
    min_move: f64,
) -> Result<PriceTickMark, PriceTickMarkError> {
    let first_value =
        scale.coordinate_to_logical(PriceCoordinate::new(coordinate + minimum_padding)?)?;
    let second_value =
        scale.coordinate_to_logical(PriceCoordinate::new(coordinate + maximum_padding)?)?;
    let value_span = (first_value - second_value).abs();
    if !value_span.is_finite() {
        return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
    }
    let minimum_spacing = value_span * (minimum_pixel_spacing / scale.height());
    if !minimum_spacing.is_finite() {
        return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
    }
    let minimum_spacing = minimum_spacing.max(min_move);
    let tick_span = PriceTickSpanCalculator::calculate(minimum_spacing, min_move)?;

    let average_padding = (minimum_padding + maximum_padding) / 2.0;
    let value = scale.coordinate_to_logical(PriceCoordinate::new(coordinate + average_padding)?)?;
    let logical = value - value % tick_span;
    if !logical.is_finite() {
        return Err(PriceTickMarkError::Scale(PriceScaleError::NonFiniteResult));
    }
    let coordinate = scale.logical_to_coordinate(logical)?;
    Ok(PriceTickMark::new(logical, coordinate))
}

fn insert_or_replace_edge_mark(marks: &mut Vec<PriceTickMark>, edge_mark: PriceTickMark) {
    match marks.binary_search_by(|mark| mark.logical().total_cmp(&edge_mark.logical())) {
        Ok(index) => marks[index] = edge_mark,
        Err(index) => marks.insert(index, edge_mark),
    }
}
