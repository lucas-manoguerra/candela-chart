use thiserror::Error;

use super::{Drawing, DrawingId};

/// Owns drawings and ephemeral selection/hover state for one chart pane.
///
/// Persistent drawing properties stay on Drawing. Selection and hover are
/// deliberately kept here so they are never serialized with the model.
#[derive(Debug, Default)]
pub struct DrawingStateManager {
    drawings: Vec<Drawing>,
    selected: Option<DrawingId>,
    hovered: Option<DrawingId>,
}

impl DrawingStateManager {
    pub const fn new() -> Self {
        Self {
            drawings: Vec::new(),
            selected: None,
            hovered: None,
        }
    }

    pub fn drawings(&self) -> &[Drawing] {
        &self.drawings
    }

    pub fn get(&self, id: DrawingId) -> Option<&Drawing> {
        self.drawings.iter().find(|drawing| drawing.id() == id)
    }

    /// Updates a drawing and then reconciles selection/hover with its new state.
    ///
    /// This prevents callers from hiding or locking a drawing while leaving
    /// stale transient references in the manager.
    pub fn update<R>(
        &mut self,
        id: DrawingId,
        update: impl FnOnce(&mut Drawing) -> R,
    ) -> Option<R> {
        let drawing = self
            .drawings
            .iter_mut()
            .find(|drawing| drawing.id() == id)?;
        let result = update(drawing);

        if let Some(selected) = self.selected {
            if self
                .get(selected)
                .is_some_and(|drawing| !drawing.is_visible() || drawing.is_locked())
            {
                self.selected = None;
            }
        }
        if let Some(hovered) = self.hovered {
            if self
                .get(hovered)
                .is_some_and(|drawing| !drawing.is_visible())
            {
                self.hovered = None;
            }
        }

        Some(result)
    }

    /// Finds the topmost visible drawing under a chart-local screen point.
    ///
    /// The projection callback converts each drawing's domain anchors into
    /// chart-local logical pixels using the caller's current scale snapshots.
    /// Returning None skips drawings whose anchors cannot currently be projected.
    /// Higher z-index wins; equal z-index is resolved by insertion order, with
    /// the most recently inserted drawing treated as topmost. Locked drawings
    /// remain hit-testable so the caller can provide hover/lock feedback.
    pub fn hit_test_topmost(
        &self,
        point: (f64, f64),
        options: super::HitTestOptions,
        mut project: impl FnMut(&Drawing) -> Option<((f64, f64), (f64, f64))>,
    ) -> Option<DrawingId> {
        let mut topmost: Option<(i32, usize, DrawingId)> = None;

        for (index, drawing) in self.drawings.iter().enumerate() {
            if !drawing.is_visible() {
                continue;
            }
            let Some((start, end)) = project(drawing) else {
                continue;
            };
            if !super::hit_test_segment(point, start, end, options) {
                continue;
            }

            let candidate = (drawing.z_index(), index, drawing.id());
            if topmost.is_none_or(|current| (candidate.0, candidate.1) > (current.0, current.1)) {
                topmost = Some(candidate);
            }
        }

        topmost.map(|(_, _, id)| id)
    }

    /// Finds the topmost editable anchor handle under a chart-local pointer.
    /// The projection callback returns one screen-space point per domain anchor.
    /// Locked and hidden drawings are excluded; ties within a drawing prefer the
    /// closest handle, while overlapping drawings use z-index and insertion order.
    pub fn hit_test_anchor_topmost(
        &self,
        point: (f64, f64),
        options: super::HitTestOptions,
        mut project: impl FnMut(&Drawing) -> Option<Vec<(f64, f64)>>,
    ) -> Option<(DrawingId, usize)> {
        let mut topmost: Option<(i32, usize, DrawingId, usize, f64)> = None;
        for (drawing_index, drawing) in self.drawings.iter().enumerate() {
            if !drawing.is_visible() || drawing.is_locked() {
                continue;
            }
            let Some(handles) = project(drawing) else {
                continue;
            };
            for (anchor_index, center) in handles.into_iter().enumerate() {
                if !super::hit_test_point(point, center, options) {
                    continue;
                }
                let dx = point.0 - center.0;
                let dy = point.1 - center.1;
                let distance = dx.mul_add(dx, dy * dy);
                let candidate = (
                    drawing.z_index(),
                    drawing_index,
                    drawing.id(),
                    anchor_index,
                    distance,
                );
                let replace = match topmost {
                    None => true,
                    Some(current) => {
                        (candidate.0, candidate.1) > (current.0, current.1)
                            || ((candidate.0, candidate.1) == (current.0, current.1)
                                && candidate.4 < current.4)
                    },
                };
                if replace {
                    topmost = Some(candidate);
                }
            }
        }
        topmost.map(|(_, _, id, anchor_index, _)| (id, anchor_index))
    }

    pub const fn selected(&self) -> Option<DrawingId> {
        self.selected
    }

    pub const fn hovered(&self) -> Option<DrawingId> {
        self.hovered
    }

    /// Inserts a drawing while preserving stable insertion order.
    pub fn insert(&mut self, drawing: Drawing) -> Result<(), DrawingStateError> {
        if self.get(drawing.id()).is_some() {
            return Err(DrawingStateError::DuplicateId(drawing.id()));
        }
        self.drawings.push(drawing);
        Ok(())
    }

    /// Removes a drawing and clears transient references to it.
    pub fn remove(&mut self, id: DrawingId) -> Option<Drawing> {
        let index = self
            .drawings
            .iter()
            .position(|drawing| drawing.id() == id)?;
        if self.selected == Some(id) {
            self.selected = None;
        }
        if self.hovered == Some(id) {
            self.hovered = None;
        }
        Some(self.drawings.remove(index))
    }

    /// Selects an existing, visible, unlocked drawing. Passing None clears selection.
    pub fn select(&mut self, id: Option<DrawingId>) -> Result<(), DrawingStateError> {
        if let Some(id) = id {
            let Some(drawing) = self.get(id) else {
                return Err(DrawingStateError::UnknownId(id));
            };
            if !drawing.is_visible() || drawing.is_locked() {
                return Err(DrawingStateError::NotSelectable(id));
            }
        }
        self.selected = id;
        Ok(())
    }

    /// Sets hover only for an existing visible drawing. Locked drawings may be hovered.
    pub fn set_hovered(&mut self, id: Option<DrawingId>) -> Result<(), DrawingStateError> {
        if let Some(id) = id {
            let Some(drawing) = self.get(id) else {
                return Err(DrawingStateError::UnknownId(id));
            };
            if !drawing.is_visible() {
                return Err(DrawingStateError::NotVisible(id));
            }
        }
        self.hovered = id;
        Ok(())
    }

    /// Clears transient pointer state, for example after pointer cancellation or focus loss.
    pub fn clear_transient_state(&mut self) {
        self.selected = None;
        self.hovered = None;
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DrawingStateError {
    #[error("drawing identifier {0:?} already exists")]
    DuplicateId(DrawingId),
    #[error("drawing identifier {0:?} does not exist")]
    UnknownId(DrawingId),
    #[error("drawing identifier {0:?} is hidden")]
    NotVisible(DrawingId),
    #[error("drawing identifier {0:?} is hidden or locked and cannot be selected")]
    NotSelectable(DrawingId),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        drawing::{DrawingAnchor, DrawingStyle, DrawingTool},
        time::{CalendarDate, TimePoint},
    };

    fn drawing(id: u128) -> Drawing {
        let first = DrawingAnchor::new(
            TimePoint::CalendarDate(CalendarDate::new(2026, 1, 1).unwrap()),
            100.0,
        )
        .unwrap();
        let second = DrawingAnchor::new(
            TimePoint::CalendarDate(CalendarDate::new(2026, 1, 2).unwrap()),
            110.0,
        )
        .unwrap();
        Drawing::new(
            DrawingId::new(id),
            "BTC-USD",
            DrawingTool::TrendLine,
            vec![first, second],
            DrawingStyle::default(),
        )
        .unwrap()
    }

    #[test]
    fn anchor_hit_testing_prefers_topmost_drawing_and_nearest_handle() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.insert(drawing(2)).unwrap();
        state.update(DrawingId::new(2), |item| item.set_z_index(3));

        let hit = state.hit_test_anchor_topmost(
            (1.0, 0.0),
            super::super::HitTestOptions::new(3.0).unwrap(),
            |item| {
                if item.id() == DrawingId::new(1) {
                    Some(vec![(0.0, 0.0), (2.0, 0.0)])
                } else {
                    Some(vec![(1.0, 0.0), (20.0, 0.0)])
                }
            },
        );
        assert_eq!(hit, Some((DrawingId::new(2), 0)));

        state.update(DrawingId::new(2), |item| item.set_locked(true));
        let hit = state.hit_test_anchor_topmost(
            (1.0, 0.0),
            super::super::HitTestOptions::new(3.0).unwrap(),
            |item| {
                if item.id() == DrawingId::new(1) {
                    Some(vec![(0.0, 0.0), (2.0, 0.0)])
                } else {
                    Some(vec![(1.0, 0.0), (20.0, 0.0)])
                }
            },
        );
        assert_eq!(hit, Some((DrawingId::new(1), 0)));
    }

    #[test]
    fn anchor_hit_testing_skips_hidden_and_unprojectable_drawings() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.insert(drawing(2)).unwrap();
        state.update(DrawingId::new(1), |item| item.set_visible(false));
        assert_eq!(
            state.hit_test_anchor_topmost(
                (1.0, 0.0),
                super::super::HitTestOptions::new(2.0).unwrap(),
                |_| None,
            ),
            None
        );
    }

    #[test]
    fn inserts_rejects_duplicates_and_preserves_order() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.insert(drawing(2)).unwrap();

        assert!(matches!(
            state.insert(drawing(1)),
            Err(DrawingStateError::DuplicateId(id)) if id == DrawingId::new(1)
        ));
        assert_eq!(
            state.drawings().iter().map(Drawing::id).collect::<Vec<_>>(),
            vec![DrawingId::new(1), DrawingId::new(2)]
        );
    }

    #[test]
    fn selection_and_hover_follow_visibility_and_lock_rules() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();

        state.select(Some(DrawingId::new(1))).unwrap();
        state.set_hovered(Some(DrawingId::new(1))).unwrap();
        assert_eq!(state.selected(), Some(DrawingId::new(1)));
        assert_eq!(state.hovered(), Some(DrawingId::new(1)));

        state
            .update(DrawingId::new(1), |drawing| drawing.set_locked(true))
            .unwrap();
        assert_eq!(state.selected(), None);
        assert!(matches!(
            state.select(Some(DrawingId::new(1))),
            Err(DrawingStateError::NotSelectable(id)) if id == DrawingId::new(1)
        ));
        assert!(state.set_hovered(Some(DrawingId::new(1))).is_ok());

        state
            .update(DrawingId::new(1), |drawing| drawing.set_visible(false))
            .unwrap();
        assert_eq!(state.hovered(), None);
        assert!(matches!(
            state.set_hovered(Some(DrawingId::new(1))),
            Err(DrawingStateError::NotVisible(id)) if id == DrawingId::new(1)
        ));
    }

    #[test]
    fn removing_drawings_clears_transient_references() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.select(Some(DrawingId::new(1))).unwrap();
        state.set_hovered(Some(DrawingId::new(1))).unwrap();

        assert!(state.remove(DrawingId::new(1)).is_some());
        assert_eq!(state.selected(), None);
        assert_eq!(state.hovered(), None);
        assert!(state.remove(DrawingId::new(1)).is_none());
    }

    #[test]
    fn hit_testing_chooses_highest_z_index_and_latest_insertion_on_ties() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.insert(drawing(2)).unwrap();
        state.insert(drawing(3)).unwrap();
        state.update(DrawingId::new(1), |item| item.set_z_index(4));
        state.update(DrawingId::new(2), |item| item.set_z_index(8));
        state.update(DrawingId::new(3), |item| item.set_z_index(8));

        let hit = state.hit_test_topmost(
            (5.0, 1.0),
            super::super::HitTestOptions::new(2.0).unwrap(),
            |_| Some(((0.0, 0.0), (10.0, 0.0))),
        );
        assert_eq!(hit, Some(DrawingId::new(3)));
    }

    #[test]
    fn hit_testing_skips_hidden_and_unprojectable_drawings_but_includes_locked() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        state.insert(drawing(2)).unwrap();
        state.insert(drawing(3)).unwrap();
        state.update(DrawingId::new(1), |item| item.set_visible(false));
        state.update(DrawingId::new(2), |item| item.set_locked(true));
        state.update(DrawingId::new(2), |item| item.set_z_index(5));
        state.update(DrawingId::new(3), |item| item.set_z_index(10));

        let hit = state.hit_test_topmost(
            (5.0, 0.0),
            super::super::HitTestOptions::new(1.0).unwrap(),
            |item| {
                if item.id() == DrawingId::new(3) {
                    None
                } else {
                    Some(((0.0, 0.0), (10.0, 0.0)))
                }
            },
        );
        assert_eq!(hit, Some(DrawingId::new(2)));
    }

    #[test]
    fn hit_testing_returns_none_outside_tolerance_or_for_invalid_pointer_coordinates() {
        let mut state = DrawingStateManager::new();
        state.insert(drawing(1)).unwrap();
        let options = super::super::HitTestOptions::new(2.0).unwrap();

        assert_eq!(
            state.hit_test_topmost((5.0, 3.0), options, |_| Some(((0.0, 0.0), (10.0, 0.0)))),
            None
        );
        assert_eq!(
            state.hit_test_topmost((f64::NAN, 0.0), options, |_| {
                Some(((0.0, 0.0), (10.0, 0.0)))
            }),
            None
        );
    }
}
