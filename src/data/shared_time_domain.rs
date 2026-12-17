use crate::{
    data::DataError,
    time::{TimeDomain, TimePoint},
};

/// A zero-based position in the union of all series time coordinates.
///
/// Logical indices are positional coordinates, not stable identifiers. A
/// historical insertion can shift the indices of all later time points.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LogicalIndex(i64);

impl LogicalIndex {
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> i64 {
        self.0
    }
}

/// Result of inserting one coordinate into a shared time domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InsertTimeOutcome {
    Appended,
    InsertedHistorical,
    AlreadyPresent,
}

/// Sorted, deduplicated union of the time coordinates used by multiple series.
///
/// The initial implementation uses contiguous vector storage. Lookup is
/// O(log n); append storage is amortized O(1) after lookup; historical
/// insertion is O(n).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SharedTimeDomain {
    domain: Option<TimeDomain>,
    points: Vec<TimePoint>,
}

impl SharedTimeDomain {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds a sorted unique domain from coordinates supplied by any series.
    ///
    /// Returns MixedTimeDomains if the input contains dates and timestamps.
    pub fn from_time_points<I>(points: I) -> Result<Self, DataError>
    where
        I: IntoIterator<Item = TimePoint>,
    {
        let mut domain = None;
        let mut sorted = Vec::new();

        for point in points {
            validate_domain(&mut domain, point)?;
            sorted.push(point);
        }

        sorted.sort_unstable_by(|left, right| {
            left.cmp_same_domain(*right)
                .expect("all time points were validated to share a domain")
        });
        sorted.dedup();

        Ok(Self {
            domain: if sorted.is_empty() { None } else { domain },
            points: sorted,
        })
    }

    /// Replaces the entire domain transactionally.
    pub fn replace_all<I>(&mut self, points: I) -> Result<(), DataError>
    where
        I: IntoIterator<Item = TimePoint>,
    {
        let replacement = Self::from_time_points(points)?;
        *self = replacement;
        Ok(())
    }

    /// Rebuilds the domain from its current points plus a batch of new points.
    ///
    /// This is a batch operation, not the single-point hot path.
    pub fn extend<I>(&mut self, points: I) -> Result<(), DataError>
    where
        I: IntoIterator<Item = TimePoint>,
    {
        let mut merged = Vec::with_capacity(self.points.len());
        merged.extend(self.points.iter().copied());
        merged.extend(points);
        self.replace_all(merged)
    }

    /// Inserts one coordinate, maintaining sorted order and uniqueness.
    pub fn insert(&mut self, point: TimePoint) -> Result<InsertTimeOutcome, DataError> {
        self.validate_time_domain(point)?;

        match self.points.binary_search_by(|existing| {
            existing
                .cmp_same_domain(point)
                .expect("time domains were validated before searching")
        }) {
            Ok(_) => Ok(InsertTimeOutcome::AlreadyPresent),
            Err(index) if index == self.points.len() => {
                self.points.push(point);
                self.domain = Some(point.domain());
                Ok(InsertTimeOutcome::Appended)
            }
            Err(index) => {
                self.points.insert(index, point);
                self.domain = Some(point.domain());
                Ok(InsertTimeOutcome::InsertedHistorical)
            }
        }
    }

    /// Appends a prevalidated coordinate without another fallible lookup.
    ///
    /// The chart data coordinator calls this only after validating the complete
    /// batch, including time-domain compatibility and strict tail ordering.
    pub(crate) fn append_validated(&mut self, point: TimePoint) {
        debug_assert!(self.domain.is_none_or(|domain| domain == point.domain()));
        debug_assert!(self.points.last().is_none_or(|latest| {
            latest
                .cmp_same_domain(point)
                .is_some_and(|ordering| ordering.is_lt())
        }));
        self.points.push(point);
        self.domain = Some(point.domain());
    }

    /// Returns the logical index for an exact time coordinate.
    pub fn index_of(&self, point: TimePoint) -> Option<LogicalIndex> {
        if self.domain != Some(point.domain()) {
            return None;
        }

        self.points
            .binary_search_by(|existing| {
                existing
                    .cmp_same_domain(point)
                    .expect("the shared domain contains only one time domain")
            })
            .ok()
            .and_then(|index| i64::try_from(index).ok())
            .map(LogicalIndex)
    }

    /// Returns the last logical index, or None when the domain is empty.
    pub fn last_index(&self) -> Option<LogicalIndex> {
        self.points
            .len()
            .checked_sub(1)
            .and_then(|index| i64::try_from(index).ok())
            .map(LogicalIndex)
    }

    /// Returns the first index whose time coordinate is greater than or equal to point.
    ///
    /// This is a lower-bound lookup. It returns None for a different time
    /// domain or when point sorts after the latest coordinate.
    pub fn index_at_or_after(&self, point: TimePoint) -> Option<LogicalIndex> {
        if self.domain != Some(point.domain()) {
            return None;
        }

        let index = self.points.partition_point(|existing| {
            existing
                .cmp_same_domain(point)
                .expect("the shared domain contains only one time domain")
                .is_lt()
        });

        if index == self.points.len() {
            return None;
        }

        i64::try_from(index).ok().map(LogicalIndex)
    }
    /// Returns the time coordinate at a logical index.
    ///
    /// Negative indices and indices beyond the current domain return None.
    pub fn time_at(&self, index: LogicalIndex) -> Option<TimePoint> {
        usize::try_from(index.get())
            .ok()
            .and_then(|index| self.points.get(index).copied())
    }

    /// Iterates over all coordinates paired with their current logical index.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (LogicalIndex, TimePoint)> + '_ {
        self.points
            .iter()
            .copied()
            .enumerate()
            .map(|(index, point)| {
                (
                    LogicalIndex(i64::try_from(index).expect("vector index fits in i64")),
                    point,
                )
            })
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn domain(&self) -> Option<TimeDomain> {
        self.domain
    }

    pub fn clear(&mut self) {
        self.points.clear();
        self.domain = None;
    }

    fn validate_time_domain(&self, point: TimePoint) -> Result<(), DataError> {
        if self.domain.is_some_and(|domain| domain != point.domain()) {
            Err(DataError::MixedTimeDomains)
        } else {
            Ok(())
        }
    }
}

fn validate_domain(domain: &mut Option<TimeDomain>, point: TimePoint) -> Result<(), DataError> {
    match domain {
        Some(existing) if *existing != point.domain() => Err(DataError::MixedTimeDomains),
        Some(_) => Ok(()),
        None => {
            *domain = Some(point.domain());
            Ok(())
        }
    }
}
