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
}
