use thiserror::Error;

use crate::data::LogicalIndex;

use super::{ScaleError, ScreenCoordinate, TimeTickWeight};

const MAX_TIME_AXIS_LABELS: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeAxisLabel {
    index: LogicalIndex,
    coordinate: ScreenCoordinate,
    render_coordinate: ScreenCoordinate,
    width: f64,
    weight: TimeTickWeight,
    visible: bool,
}

impl TimeAxisLabel {
    pub fn new(
        index: LogicalIndex,
        coordinate: ScreenCoordinate,
        width: f64,
        weight: TimeTickWeight,
    ) -> Result<Self, TimeAxisLabelLayoutError> {
        if index.get() < 0 {
            return Err(TimeAxisLabelLayoutError::NegativeLogicalIndex);
        }
        if !width.is_finite() || width <= 0.0 {
            return Err(TimeAxisLabelLayoutError::InvalidLabelWidth);
        }
        Ok(Self {
            index,
            coordinate,
            render_coordinate: coordinate,
            width,
            weight,
            visible: false,
        })
    }

    pub const fn index(self) -> LogicalIndex {
        self.index
    }

    /// Returns the original tick coordinate.
    pub const fn coordinate(self) -> ScreenCoordinate {
        self.coordinate
    }

    /// Returns the text center after edge clamping.
    pub const fn render_coordinate(self) -> ScreenCoordinate {
        self.render_coordinate
    }

    /// Returns the measured text width in logical pixels.
    pub const fn width(self) -> f64 {
        self.width
    }

    pub const fn weight(self) -> TimeTickWeight {
        self.weight
    }

    pub const fn is_visible(self) -> bool {
        self.visible
    }
}

#[derive(Clone, Copy, Debug)]
struct LabelInterval {
    left: f64,
    right: f64,
}

/// Renderer-independent horizontal label collision layout.
///
/// The renderer measures each formatted label and supplies its width. This
/// component chooses a non-overlapping subset and clamps edge labels into the
/// plot; it does not measure fonts or alter the source tick coordinates.
#[derive(Debug, Default)]
pub struct TimeAxisLabelLayout {
    order: Vec<usize>,
    intervals: Vec<LabelInterval>,
    render_coordinates: Vec<ScreenCoordinate>,
    visibility: Vec<bool>,
}

impl TimeAxisLabelLayout {
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects labels that fit without horizontal overlap.
    ///
    /// Higher-priority tick weights win. Within a weight, labels nearest the
    /// plot center are considered first, then left-to-right. This distributes
    /// retained labels around the center instead of favoring one edge.
    ///
    /// Coordinates are plot-local logical pixels. The input slice must be
    /// strictly ordered by logical index and source coordinate. Labels wider
    /// than the plot are hidden rather than truncated.
    pub fn layout(
        &mut self,
        labels: &mut [TimeAxisLabel],
        plot_width: f64,
        minimum_gap: f64,
    ) -> Result<(), TimeAxisLabelLayoutError> {
        if !plot_width.is_finite() || plot_width <= 0.0 {
            return Err(TimeAxisLabelLayoutError::InvalidPlotWidth);
        }
        if !minimum_gap.is_finite() || minimum_gap < 0.0 {
            return Err(TimeAxisLabelLayoutError::InvalidMinimumGap);
        }
        if labels.len() > MAX_TIME_AXIS_LABELS {
            return Err(TimeAxisLabelLayoutError::TooManyLabels);
        }
        validate_labels(labels)?;

        self.order.clear();
        self.intervals.clear();
        self.render_coordinates.clear();
        self.visibility.clear();

        let plot_center = plot_width / 2.0;
        for (index, label) in labels.iter().enumerate() {
            self.visibility.push(false);
            if label.width > plot_width {
                self.render_coordinates.push(label.coordinate);
                continue;
            }

            let half_width = label.width / 2.0;
            let render_coordinate = label
                .coordinate
                .get()
                .clamp(half_width, plot_width - half_width);
            self.render_coordinates
                .push(ScreenCoordinate::new(render_coordinate)?);
            self.order.push(index);
        }

        let render_coordinates = &self.render_coordinates;
        self.order.sort_unstable_by(|left, right| {
            labels[*right]
                .weight
                .cmp(&labels[*left].weight)
                .then_with(|| {
                    (render_coordinates[*left].get() - plot_center)
                        .abs()
                        .total_cmp(&(render_coordinates[*right].get() - plot_center).abs())
                })
                .then_with(|| {
                    render_coordinates[*left]
                        .get()
                        .total_cmp(&render_coordinates[*right].get())
                })
                .then_with(|| labels[*left].index.cmp(&labels[*right].index))
        });

        for index in self.order.iter().copied() {
            let center = self.render_coordinates[index].get();
            let half_width = labels[index].width / 2.0;
            let left = center - half_width;
            let right = center + half_width;
            let insertion = self
                .intervals
                .partition_point(|interval| interval.left < left);
            let left_fits =
                insertion == 0 || left - self.intervals[insertion - 1].right >= minimum_gap;
            let right_fits = insertion == self.intervals.len()
                || self.intervals[insertion].left - right >= minimum_gap;

            if left_fits && right_fits {
                self.intervals
                    .insert(insertion, LabelInterval { left, right });
                self.visibility[index] = true;
            }
        }

        for ((label, visible), coordinate) in labels
            .iter_mut()
            .zip(self.visibility.iter().copied())
            .zip(self.render_coordinates.iter().copied())
        {
            label.visible = visible;
            label.render_coordinate = coordinate;
        }
        Ok(())
    }
}

fn validate_labels(labels: &[TimeAxisLabel]) -> Result<(), TimeAxisLabelLayoutError> {
    for pair in labels.windows(2) {
        if pair[0].index >= pair[1].index {
            return Err(TimeAxisLabelLayoutError::UnorderedLogicalIndices);
        }
        if pair[0].coordinate.get() >= pair[1].coordinate.get() {
            return Err(TimeAxisLabelLayoutError::UnorderedScreenCoordinates);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeAxisLabelLayoutError {
    #[error("time-axis label logical indices must not be negative")]
    NegativeLogicalIndex,
    #[error("time-axis label width must be finite and greater than zero")]
    InvalidLabelWidth,
    #[error("time-axis label logical indices must be strictly increasing")]
    UnorderedLogicalIndices,
    #[error("time-axis label coordinates must be strictly increasing")]
    UnorderedScreenCoordinates,
    #[error("time-axis plot width must be finite and greater than zero")]
    InvalidPlotWidth,
    #[error("time-axis label minimum gap must be finite and non-negative")]
    InvalidMinimumGap,
    #[error("time-axis label count exceeds the supported limit")]
    TooManyLabels,
    #[error(transparent)]
    Scale(#[from] ScaleError),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(value: f64) -> ScreenCoordinate {
        ScreenCoordinate::new(value).unwrap()
    }

    fn label(index: i64, x: f64, width: f64, weight: TimeTickWeight) -> TimeAxisLabel {
        TimeAxisLabel::new(LogicalIndex::new(index), pixel(x), width, weight).unwrap()
    }

    #[test]
    fn higher_priority_labels_win_overlapping_lower_priority_labels() {
        let mut labels = [
            label(0, 50.0, 40.0, TimeTickWeight::Day),
            label(1, 55.0, 40.0, TimeTickWeight::Year),
            label(2, 90.0, 20.0, TimeTickWeight::Minor),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        layout.layout(&mut labels, 120.0, 4.0).unwrap();

        assert!(!labels[0].is_visible());
        assert!(labels[1].is_visible());
        assert!(labels[2].is_visible());
    }

    #[test]
    fn same_priority_labels_are_selected_outward_from_the_plot_center() {
        let mut labels = [
            label(0, 10.0, 40.0, TimeTickWeight::Day),
            label(1, 50.0, 40.0, TimeTickWeight::Day),
            label(2, 90.0, 40.0, TimeTickWeight::Day),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        layout.layout(&mut labels, 100.0, 0.0).unwrap();

        assert!(!labels[0].is_visible());
        assert!(labels[1].is_visible());
        assert!(!labels[2].is_visible());
    }

    #[test]
    fn clamps_edge_labels_without_changing_source_coordinates() {
        let mut labels = [
            label(0, 2.0, 20.0, TimeTickWeight::Month),
            label(1, 98.0, 20.0, TimeTickWeight::Month),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        layout.layout(&mut labels, 100.0, 4.0).unwrap();

        assert!(labels.iter().all(|label| label.is_visible()));
        assert_eq!(labels[0].coordinate().get(), 2.0);
        assert_eq!(labels[0].render_coordinate().get(), 10.0);
        assert_eq!(labels[1].coordinate().get(), 98.0);
        assert_eq!(labels[1].render_coordinate().get(), 90.0);
    }

    #[test]
    fn hides_labels_wider_than_the_plot() {
        let mut labels = [
            label(0, 50.0, 120.0, TimeTickWeight::Year),
            label(1, 70.0, 20.0, TimeTickWeight::Day),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        layout.layout(&mut labels, 100.0, 0.0).unwrap();

        assert!(!labels[0].is_visible());
        assert!(labels[1].is_visible());
    }

    #[test]
    fn preserves_input_order_and_is_transactional_on_invalid_layout() {
        let mut labels = [
            label(0, 20.0, 20.0, TimeTickWeight::Day),
            label(1, 50.0, 20.0, TimeTickWeight::Month),
            label(2, 80.0, 20.0, TimeTickWeight::Year),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        layout.layout(&mut labels, 100.0, 2.0).unwrap();
        assert_eq!(
            labels
                .iter()
                .map(|label| label.index().get())
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        let previous = labels;
        assert_eq!(
            layout.layout(&mut labels, 100.0, f64::NAN),
            Err(TimeAxisLabelLayoutError::InvalidMinimumGap)
        );
        assert_eq!(labels, previous);
    }

    #[test]
    fn rejects_unordered_inputs() {
        let mut labels = [
            label(1, 20.0, 20.0, TimeTickWeight::Day),
            label(0, 40.0, 20.0, TimeTickWeight::Day),
        ];
        let mut layout = TimeAxisLabelLayout::new();
        assert_eq!(
            layout.layout(&mut labels, 100.0, 0.0),
            Err(TimeAxisLabelLayoutError::UnorderedLogicalIndices)
        );
    }
}
