use core::num::NonZeroU64;

use crate::scale::{PriceCoordinate, PriceScale, PriceTransform};

use super::{PriceLine, PriceLineError};

/// Stable identity for one entry in a price-line collection.
///
/// Handles are monotonically allocated and are not reused after removal or
/// clearing, so stale interaction references cannot target a later line.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PriceLineHandle(NonZeroU64);

impl PriceLineHandle {
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// Ordered collection of custom price lines owned by one series or pane.
///
/// Insertion order is preserved for deterministic scene generation. Optional
/// user-facing string IDs must be unique within this collection. The collection
/// does not own series data or perform coordinate conversion.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceLineCollection {
    lines: Vec<(PriceLineHandle, PriceLine)>,
    next_handle: Option<NonZeroU64>,
}

impl Default for PriceLineCollection {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            next_handle: NonZeroU64::new(1),
        }
    }
}

impl PriceLineCollection {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// Inserts a line and returns its stable collection-local handle.
    ///
    /// A duplicate optional user ID is rejected without consuming a handle.
    pub fn insert(&mut self, line: PriceLine) -> Result<PriceLineHandle, PriceLineCollectionError> {
        if let Some(id) = line.id() {
            if self
                .lines
                .iter()
                .any(|(_, existing)| existing.id() == Some(id))
            {
                return Err(PriceLineCollectionError::DuplicateId(id.to_owned()));
            }
        }

        let handle = self
            .next_handle
            .ok_or(PriceLineCollectionError::HandleExhausted)?;
        self.next_handle = handle.get().checked_add(1).and_then(NonZeroU64::new);

        let handle = PriceLineHandle(handle);
        self.lines.push((handle, line));
        Ok(handle)
    }

    pub fn get(&self, handle: PriceLineHandle) -> Option<&PriceLine> {
        self.lines
            .iter()
            .find_map(|(candidate, line)| (*candidate == handle).then_some(line))
    }

    pub fn get_by_id(&self, id: &str) -> Option<(PriceLineHandle, &PriceLine)> {
        self.lines
            .iter()
            .find(|(_, line)| line.id() == Some(id))
            .map(|(handle, line)| (*handle, line))
    }

    /// Replaces an existing line without changing its stable handle or order.
    ///
    /// Returns None when the handle is not present. Duplicate user IDs are
    /// rejected transactionally and leave the existing entry unchanged.
    pub fn replace(
        &mut self,
        handle: PriceLineHandle,
        line: PriceLine,
    ) -> Result<Option<PriceLine>, PriceLineCollectionError> {
        let Some(index) = self
            .lines
            .iter()
            .position(|(candidate, _)| *candidate == handle)
        else {
            return Ok(None);
        };

        if let Some(id) = line.id() {
            if self
                .lines
                .iter()
                .enumerate()
                .any(|(other, (_, existing))| other != index && existing.id() == Some(id))
            {
                return Err(PriceLineCollectionError::DuplicateId(id.to_owned()));
            }
        }

        Ok(Some(core::mem::replace(&mut self.lines[index].1, line)))
    }

    pub fn remove(&mut self, handle: PriceLineHandle) -> Option<PriceLine> {
        let index = self
            .lines
            .iter()
            .position(|(candidate, _)| *candidate == handle)?;
        Some(self.lines.remove(index).1)
    }

    /// Removes all lines while keeping the handle sequence monotonic.
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    /// Resolves every line through the owning series transform and shared scale.
    ///
    /// Results preserve collection order and stable handles. If any line cannot
    /// be mapped, the method returns the scale error without exposing a partial
    /// result. Coordinates are plot-local and are not cached in the collection.
    pub fn resolve(
        &self,
        scale: &PriceScale,
        transform: &PriceTransform,
    ) -> Result<Vec<ResolvedPriceLine<'_>>, PriceLineError> {
        self.lines
            .iter()
            .map(|(handle, line)| {
                Ok(ResolvedPriceLine {
                    handle: *handle,
                    line,
                    coordinate: line.coordinate(scale, transform)?,
                })
            })
            .collect()
    }

    /// Iterates in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (PriceLineHandle, &PriceLine)> + '_ {
        self.lines.iter().map(|(handle, line)| (*handle, line))
    }
}

/// A collection entry with its current plot-local coordinate.
///
/// The line remains borrowed from its collection, so callers can associate
/// renderer output and pointer hits with the stable collection handle without
/// copying or mutating annotation state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedPriceLine<'a> {
    handle: PriceLineHandle,
    line: &'a PriceLine,
    coordinate: PriceCoordinate,
}

impl<'a> ResolvedPriceLine<'a> {
    pub const fn handle(self) -> PriceLineHandle {
        self.handle
    }

    pub const fn line(self) -> &'a PriceLine {
        self.line
    }

    pub const fn coordinate(self) -> PriceCoordinate {
        self.coordinate
    }
}

/// Errors returned when maintaining a custom price-line collection.
#[derive(Clone, Debug, Eq, thiserror::Error, PartialEq)]
pub enum PriceLineCollectionError {
    #[error("price-line user ID is already present in this collection: {0}")]
    DuplicateId(String),
    #[error("price-line collection exhausted its stable handle space")]
    HandleExhausted,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(price: f64, id: &str) -> PriceLine {
        PriceLine::new(price).unwrap().with_id(id)
    }

    #[test]
    fn inserts_in_stable_order_and_never_reuses_removed_handles() {
        let mut collection = PriceLineCollection::new();
        let first = collection.insert(line(10.0, "entry")).unwrap();
        let second = collection.insert(line(20.0, "stop")).unwrap();

        assert_eq!(first.get(), 1);
        assert_eq!(second.get(), 2);
        assert_eq!(
            collection
                .iter()
                .map(|(handle, line)| (handle, line.price()))
                .collect::<Vec<_>>(),
            vec![(first, 10.0), (second, 20.0)]
        );

        assert_eq!(collection.remove(first).unwrap().price(), 10.0);
        let third = collection.insert(line(30.0, "target")).unwrap();
        assert_eq!(third.get(), 3);
        assert!(collection.get(first).is_none());
        assert_eq!(collection.get(second).unwrap().price(), 20.0);
    }

    #[test]
    fn rejects_duplicate_user_ids_without_consuming_handles() {
        let mut collection = PriceLineCollection::new();
        let first = collection.insert(line(10.0, "shared")).unwrap();

        assert_eq!(
            collection.insert(line(20.0, "shared")),
            Err(PriceLineCollectionError::DuplicateId("shared".to_owned()))
        );

        let next = collection.insert(line(30.0, "unique")).unwrap();
        assert_eq!(next.get(), first.get() + 1);
        assert_eq!(collection.get_by_id("shared").unwrap().0, first);
    }

    #[test]
    fn replacement_preserves_identity_order_and_unique_ids() {
        let mut collection = PriceLineCollection::new();
        let first = collection.insert(line(10.0, "entry")).unwrap();
        let second = collection.insert(line(20.0, "stop")).unwrap();

        let previous = collection
            .replace(first, line(11.0, "entry"))
            .unwrap()
            .unwrap();
        assert_eq!(previous.price(), 10.0);
        assert_eq!(collection.get(first).unwrap().price(), 11.0);

        assert_eq!(
            collection.replace(first, line(12.0, "stop")),
            Err(PriceLineCollectionError::DuplicateId("stop".to_owned()))
        );
        assert_eq!(collection.get(first).unwrap().price(), 11.0);
        assert_eq!(collection.get(second).unwrap().price(), 20.0);
        let stale = collection.insert(line(30.0, "temporary")).unwrap();
        collection.remove(stale).unwrap();
        assert_eq!(
            collection.replace(stale, line(1.0, "missing")).unwrap(),
            None
        );
    }

    #[test]
    fn resolves_all_lines_in_collection_order_through_the_series_transform() {
        use crate::scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange};

        let mut collection = PriceLineCollection::new();
        let first = collection.insert(line(110.0, "first")).unwrap();
        let second = collection.insert(line(120.0, "second")).unwrap();
        let scale = PriceScale::new(
            200.0,
            PriceScaleRange::new(-100.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Percentage),
        )
        .unwrap();
        let transform = PriceTransform::percentage(100.0).unwrap();

        let resolved = collection.resolve(&scale, &transform).unwrap();
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].handle(), first);
        assert_eq!(resolved[0].line().price(), 110.0);
        assert_eq!(
            resolved[0].coordinate(),
            scale.price_to_coordinate(110.0, &transform).unwrap()
        );
        assert_eq!(resolved[1].handle(), second);
        assert_eq!(resolved[1].line().price(), 120.0);
        assert_eq!(
            resolved[1].coordinate(),
            scale.price_to_coordinate(120.0, &transform).unwrap()
        );
    }

    #[test]
    fn collection_resolution_rejects_a_transform_that_does_not_match_the_scale() {
        use crate::scale::{PriceScaleMode, PriceScaleOptions, PriceScaleRange};

        let mut collection = PriceLineCollection::new();
        collection.insert(line(110.0, "first")).unwrap();
        let scale = PriceScale::new(
            200.0,
            PriceScaleRange::new(0.0, 100.0).unwrap(),
            PriceScaleOptions::new(PriceScaleMode::Normal),
        )
        .unwrap();
        let transform = PriceTransform::percentage(100.0).unwrap();

        assert_eq!(
            collection.resolve(&scale, &transform),
            Err(PriceLineError::PriceScale(
                crate::scale::PriceScaleError::TransformModeMismatch
            ))
        );
    }

    #[test]
    fn clear_preserves_monotonic_handle_allocation() {
        let mut collection = PriceLineCollection::new();
        let first = collection.insert(line(10.0, "first")).unwrap();
        collection.clear();
        assert!(collection.is_empty());

        let second = collection.insert(line(20.0, "second")).unwrap();
        assert!(second > first);
        assert_eq!(collection.len(), 1);
    }
}
