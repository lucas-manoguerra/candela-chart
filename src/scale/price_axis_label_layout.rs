use super::{PriceAxisLabel, PriceAxisLabelLayoutError, PriceCoordinate, PriceScale};

/// Reusable, renderer-independent layout for avoiding overlapping price-axis labels.
///
/// The layout receives only visible, non-fixed labels. It retains index buffers
/// and render-coordinate scratch space between calls, preserving the caller's
/// label order and original coordinates.
#[derive(Debug, Default)]
pub struct PriceAxisLabelLayout {
    top: Vec<usize>,
    bottom: Vec<usize>,
    render_coordinates: Vec<f64>,
}

impl PriceAxisLabelLayout {
    /// Creates an empty label layout with reusable scratch buffers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Aligns labels around the supplied center using their actual pixel heights.
    ///
    /// The center is typically the first source label's coordinate, or the
    /// vertical midpoint when no source label provides a center. When label
    /// alignment is disabled on the scale, previous render adjustments are reset.
    /// The operation is transactional: invalid geometry never partially updates
    /// the caller's labels.
    pub fn layout(
        &mut self,
        labels: &mut [PriceAxisLabel],
        scale: &PriceScale,
        center: PriceCoordinate,
    ) -> Result<(), PriceAxisLabelLayoutError> {
        self.top.clear();
        self.bottom.clear();
        self.render_coordinates.clear();
        self.render_coordinates
            .extend(labels.iter().map(|label| label.coordinate().get()));

        if !scale.align_labels() || labels.is_empty() {
            return self.commit(labels);
        }

        let center = center.get();
        for (index, label) in labels.iter().enumerate() {
            if label.coordinate().get() <= center {
                self.top.push(index);
            } else {
                self.bottom.push(index);
            }
        }

        self.top.sort_unstable_by(|left, right| {
            labels[*right]
                .coordinate()
                .get()
                .total_cmp(&labels[*left].coordinate().get())
                .then_with(|| left.cmp(right))
        });
        self.bottom.sort_unstable_by(|left, right| {
            labels[*left]
                .coordinate()
                .get()
                .total_cmp(&labels[*right].coordinate().get())
                .then_with(|| left.cmp(right))
        });

        if !self.top.is_empty() && !self.bottom.is_empty() {
            self.bottom.push(self.top[0]);
            self.bottom.sort_unstable_by(|left, right| {
                labels[*left]
                    .coordinate()
                    .get()
                    .total_cmp(&labels[*right].coordinate().get())
                    .then_with(|| left.cmp(right))
            });
        }

        self.clamp_edge_labels(labels, scale.height());
        recalculate_overlapping(
            labels,
            &self.top,
            &mut self.render_coordinates,
            1.0,
            scale.height(),
        );
        recalculate_overlapping(
            labels,
            &self.bottom,
            &mut self.render_coordinates,
            -1.0,
            scale.height(),
        );

        if self
            .render_coordinates
            .iter()
            .any(|coordinate| !coordinate.is_finite())
        {
            return Err(PriceAxisLabelLayoutError::NonFiniteRenderCoordinate);
        }

        self.commit(labels)
    }

    fn clamp_edge_labels(&mut self, labels: &[PriceAxisLabel], scale_height: f64) {
        for (index, label) in labels.iter().enumerate() {
            let half_height = (label.height() / 2.0).floor();
            let coordinate = label.coordinate().get();
            if coordinate > -half_height && coordinate < half_height {
                self.render_coordinates[index] = half_height;
            }
            if coordinate > scale_height - half_height && coordinate < scale_height + half_height {
                self.render_coordinates[index] = scale_height - half_height;
            }
        }
    }

    fn commit(&mut self, labels: &mut [PriceAxisLabel]) -> Result<(), PriceAxisLabelLayoutError> {
        for (label, coordinate) in labels
            .iter_mut()
            .zip(self.render_coordinates.iter().copied())
        {
            label.set_render_coordinate(PriceCoordinate::new(coordinate)?);
        }
        Ok(())
    }
}

fn recalculate_overlapping(
    labels: &[PriceAxisLabel],
    indices: &[usize],
    render_coordinates: &mut [f64],
    direction: f64,
    scale_height: f64,
) {
    let Some(first_index) = indices.first().copied() else {
        return;
    };

    let initial_height = labels[first_index].height_with_second_line();
    let mut current_group_start = 0;
    let mut space_before_current_group = if direction > 0.0 {
        scale_height / 2.0 - (render_coordinates[first_index] - initial_height / 2.0)
    } else {
        render_coordinates[first_index] - initial_height / 2.0 - scale_height / 2.0
    }
    .max(0.0);

    for index in 1..indices.len() {
        let current_index = indices[index];
        let previous_index = indices[index - 1];
        let previous_height = labels[previous_index].height();
        let coordinate = render_coordinates[current_index];
        let previous_coordinate = render_coordinates[previous_index];
        let overlaps = if direction > 0.0 {
            coordinate > previous_coordinate - previous_height
        } else {
            coordinate < previous_coordinate + previous_height
        };

        if overlaps {
            let render_coordinate = previous_coordinate - previous_height * direction;
            render_coordinates[current_index] = render_coordinate;
            let edge_point = render_coordinate - direction * previous_height / 2.0;
            let out_of_viewport = if direction > 0.0 {
                edge_point < 0.0
            } else {
                edge_point > scale_height
            };

            if out_of_viewport && space_before_current_group > 0.0 {
                let desired_shift = if direction > 0.0 {
                    -1.0 - edge_point
                } else {
                    edge_point - scale_height
                };
                let possible_shift = desired_shift.min(space_before_current_group);
                for group_index in &indices[current_group_start..] {
                    render_coordinates[*group_index] += direction * possible_shift;
                }
                space_before_current_group -= possible_shift;
            }
        } else {
            current_group_start = index;
            space_before_current_group = if direction > 0.0 {
                previous_coordinate - previous_height - coordinate
            } else {
                coordinate - (previous_coordinate + previous_height)
            };
        }
    }
}
