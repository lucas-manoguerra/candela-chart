use crate::{data::LogicalIndex, time::TimePoint};

use super::{ScaleError, ScreenCoordinate};
use thiserror::Error;

const MAX_TIME_TICK_MARKS: usize = 10_000;

/// Semantic priority supplied by a calendar-aware candidate producer.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TimeTickWeight {
    Minor,
    Intraday,
    Day,
    Week,
    Month,
    Year,
}

/// Proposed time-axis mark before density filtering.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeTickCandidate {
    index: LogicalIndex,
    time: TimePoint,
    coordinate: ScreenCoordinate,
    weight: TimeTickWeight,
}

impl TimeTickCandidate {
    pub fn new(
        index: LogicalIndex,
        time: TimePoint,
        coordinate: ScreenCoordinate,
        weight: TimeTickWeight,
    ) -> Result<Self, TimeTickMarkError> {
        if index.get() < 0 {
            return Err(TimeTickMarkError::NegativeLogicalIndex);
        }
        Ok(Self {
            index,
            time,
            coordinate,
            weight,
        })
    }

    pub const fn index(self) -> LogicalIndex {
        self.index
    }
    pub const fn time(self) -> TimePoint {
        self.time
    }
    pub const fn coordinate(self) -> ScreenCoordinate {
        self.coordinate
    }
    pub const fn weight(self) -> TimeTickWeight {
        self.weight
    }
}

/// Accepted time-axis tick in shared-domain and plot-local coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeTickMark {
    index: LogicalIndex,
    time: TimePoint,
    coordinate: ScreenCoordinate,
    weight: TimeTickWeight,
}

impl TimeTickMark {
    const fn from_candidate(candidate: TimeTickCandidate) -> Self {
        Self {
            index: candidate.index,
            time: candidate.time,
            coordinate: candidate.coordinate,
            weight: candidate.weight,
        }
    }

    pub const fn index(self) -> LogicalIndex {
        self.index
    }
    pub const fn time(self) -> TimePoint {
        self.time
    }
    pub const fn coordinate(self) -> ScreenCoordinate {
        self.coordinate
    }
    pub const fn weight(self) -> TimeTickWeight {
        self.weight
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum TimeTickMarkError {
    #[error("time tick logical indices must not be negative")]
    NegativeLogicalIndex,
    #[error("time tick candidates must have strictly increasing logical indices")]
    UnorderedLogicalIndices,
    #[error("time tick candidates must have strictly increasing screen coordinates")]
    UnorderedScreenCoordinates,
    #[error("minimum time tick pixel spacing must be finite and positive")]
    InvalidMinimumPixelSpacing,
    #[error("time tick candidate count exceeds the supported limit")]
    TooManyCandidates,
    #[error(transparent)]
    Scale(#[from] ScaleError),
}

/// Reusable renderer-neutral density filter for time-axis tick candidates.
///
/// Calendar boundary generation and weight classification are caller-owned.
/// Higher-priority candidates are selected first; output is published in
/// logical-index order. Failed rebuilds preserve the previous output.
#[derive(Debug, Default)]
pub struct TimeTickMarkBuilder {
    marks: Vec<TimeTickMark>,
    scratch: Vec<TimeTickMark>,
    selected_coordinates: Vec<f64>,
    group_coordinates: Vec<f64>,
}

impl TimeTickMarkBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Selects marks separated by at least the requested horizontal pixel gap.
    ///
    /// With uniform distribution enabled, an entire weight group is accepted
    /// only if all its candidates fit. Otherwise candidates are considered
    /// independently. Candidates must be ordered by index and screen position.
    pub fn rebuild(
        &mut self,
        candidates: &[TimeTickCandidate],
        minimum_pixel_spacing: f64,
        uniform_distribution: bool,
    ) -> Result<&[TimeTickMark], TimeTickMarkError> {
        if !minimum_pixel_spacing.is_finite() || minimum_pixel_spacing <= 0.0 {
            return Err(TimeTickMarkError::InvalidMinimumPixelSpacing);
        }
        if candidates.len() > MAX_TIME_TICK_MARKS {
            return Err(TimeTickMarkError::TooManyCandidates);
        }
        validate_candidates(candidates)?;

        self.scratch.clear();
        self.selected_coordinates.clear();
        self.group_coordinates.clear();

        for weight in [
            TimeTickWeight::Year,
            TimeTickWeight::Month,
            TimeTickWeight::Week,
            TimeTickWeight::Day,
            TimeTickWeight::Intraday,
            TimeTickWeight::Minor,
        ] {
            self.group_coordinates.clear();
            let group_start = self.scratch.len();
            let mut group_fits = true;

            for candidate in candidates
                .iter()
                .copied()
                .filter(|item| item.weight == weight)
            {
                let coordinate = candidate.coordinate.get();
                if has_spacing(
                    &self.selected_coordinates,
                    coordinate,
                    minimum_pixel_spacing,
                ) && has_spacing(&self.group_coordinates, coordinate, minimum_pixel_spacing)
                {
                    let insertion = self
                        .group_coordinates
                        .partition_point(|item| *item < coordinate);
                    self.group_coordinates.insert(insertion, coordinate);
                    self.scratch.push(TimeTickMark::from_candidate(candidate));
                } else {
                    group_fits = false;
                    if !uniform_distribution {
                        continue;
                    }
                }
            }

            if uniform_distribution && !group_fits {
                self.scratch.truncate(group_start);
                continue;
            }

            for coordinate in self.group_coordinates.iter().copied() {
                let insertion = self
                    .selected_coordinates
                    .partition_point(|item| *item < coordinate);
                self.selected_coordinates.insert(insertion, coordinate);
            }
        }

        self.scratch.sort_unstable_by_key(|mark| mark.index);
        std::mem::swap(&mut self.marks, &mut self.scratch);
        self.scratch.clear();
        self.selected_coordinates.clear();
        self.group_coordinates.clear();
        Ok(&self.marks)
    }

    pub fn marks(&self) -> &[TimeTickMark] {
        &self.marks
    }

    /// Clears published marks while retaining allocated capacity.
    pub fn reset(&mut self) {
        self.marks.clear();
        self.scratch.clear();
        self.selected_coordinates.clear();
        self.group_coordinates.clear();
    }
}

fn validate_candidates(candidates: &[TimeTickCandidate]) -> Result<(), TimeTickMarkError> {
    for pair in candidates.windows(2) {
        if pair[0].index >= pair[1].index {
            return Err(TimeTickMarkError::UnorderedLogicalIndices);
        }
        if pair[0].coordinate.get() >= pair[1].coordinate.get() {
            return Err(TimeTickMarkError::UnorderedScreenCoordinates);
        }
    }
    Ok(())
}

fn has_spacing(selected: &[f64], candidate: f64, minimum_spacing: f64) -> bool {
    let insertion = selected.partition_point(|coordinate| *coordinate < candidate);
    let left_fits = insertion == 0 || candidate - selected[insertion - 1] >= minimum_spacing;
    let right_fits =
        insertion == selected.len() || selected[insertion] - candidate >= minimum_spacing;
    left_fits && right_fits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{CalendarDate, UtcTimestamp};

    fn candidate(index: i64, x: f64, weight: TimeTickWeight) -> TimeTickCandidate {
        let date = CalendarDate::new(2025, 1, index as u8 + 1).unwrap();
        TimeTickCandidate::new(
            LogicalIndex::new(index),
            TimePoint::CalendarDate(date),
            ScreenCoordinate::new(x).unwrap(),
            weight,
        )
        .unwrap()
    }

    #[test]
    fn keeps_higher_priority_marks_when_density_is_limited() {
        let input = [
            candidate(0, 0.0, TimeTickWeight::Minor),
            candidate(1, 10.0, TimeTickWeight::Day),
            candidate(2, 20.0, TimeTickWeight::Minor),
            candidate(3, 30.0, TimeTickWeight::Month),
        ];
        let mut builder = TimeTickMarkBuilder::new();
        let marks = builder.rebuild(&input, 15.0, false).unwrap();
        assert_eq!(
            marks.iter().map(|m| m.index().get()).collect::<Vec<_>>(),
            vec![1, 3]
        );
    }

    #[test]
    fn same_weight_candidates_obey_pixel_spacing() {
        let input = [
            candidate(0, 0.0, TimeTickWeight::Day),
            candidate(1, 10.0, TimeTickWeight::Day),
            candidate(2, 20.0, TimeTickWeight::Day),
        ];
        let mut builder = TimeTickMarkBuilder::new();
        let marks = builder.rebuild(&input, 15.0, false).unwrap();
        assert_eq!(
            marks.iter().map(|m| m.index().get()).collect::<Vec<_>>(),
            vec![0, 2]
        );
    }

    #[test]
    fn uniform_distribution_rejects_an_entire_weight_group_on_collision() {
        let input = [
            candidate(0, 0.0, TimeTickWeight::Month),
            candidate(1, 10.0, TimeTickWeight::Month),
            candidate(2, 20.0, TimeTickWeight::Year),
        ];
        let mut builder = TimeTickMarkBuilder::new();
        let marks = builder.rebuild(&input, 15.0, true).unwrap();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].weight(), TimeTickWeight::Year);
    }

    #[test]
    fn output_is_ordered_by_logical_index_not_priority() {
        let input = [
            candidate(0, 0.0, TimeTickWeight::Year),
            candidate(1, 20.0, TimeTickWeight::Minor),
            candidate(2, 40.0, TimeTickWeight::Month),
        ];
        let mut builder = TimeTickMarkBuilder::new();
        let marks = builder.rebuild(&input, 10.0, false).unwrap();
        assert_eq!(
            marks.iter().map(|m| m.index().get()).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn failed_rebuild_preserves_previous_marks() {
        let input = [candidate(0, 0.0, TimeTickWeight::Day)];
        let mut builder = TimeTickMarkBuilder::new();
        builder.rebuild(&input, 5.0, false).unwrap();
        let previous = builder.marks().to_vec();
        assert_eq!(
            builder.rebuild(&input, f64::NAN, false),
            Err(TimeTickMarkError::InvalidMinimumPixelSpacing)
        );
        assert_eq!(builder.marks(), previous);
    }

    #[test]
    fn rejects_non_monotonic_candidate_coordinates() {
        let input = [
            candidate(0, 10.0, TimeTickWeight::Day),
            candidate(1, 5.0, TimeTickWeight::Day),
        ];
        let mut builder = TimeTickMarkBuilder::new();
        assert_eq!(
            builder.rebuild(&input, 2.0, false),
            Err(TimeTickMarkError::UnorderedScreenCoordinates)
        );
    }

    #[test]
    fn preserves_timestamp_candidates_without_reinterpreting_the_instant() {
        let timestamp = UtcTimestamp::from_unix_milliseconds(1_735_689_600_000).unwrap();
        let candidate = TimeTickCandidate::new(
            LogicalIndex::new(0),
            TimePoint::UtcTimestamp(timestamp),
            ScreenCoordinate::new(12.0).unwrap(),
            TimeTickWeight::Day,
        )
        .unwrap();
        assert_eq!(candidate.time(), TimePoint::UtcTimestamp(timestamp));
    }
}
