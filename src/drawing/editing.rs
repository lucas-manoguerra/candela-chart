use thiserror::Error;

use super::{Drawing, DrawingAnchor, DrawingId};

/// Immutable proposal emitted after an anchor drag; the caller applies it to
/// the model and records the corresponding undo/redo command.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingEditDraft {
    drawing_id: DrawingId,
    original_anchors: Vec<DrawingAnchor>,
    proposed_anchors: Vec<DrawingAnchor>,
    changed_anchor_index: usize,
}

impl DrawingEditDraft {
    pub const fn drawing_id(&self) -> DrawingId { self.drawing_id }
    pub fn original_anchors(&self) -> &[DrawingAnchor] { &self.original_anchors }
    pub fn proposed_anchors(&self) -> &[DrawingAnchor] { &self.proposed_anchors }
    pub const fn changed_anchor_index(&self) -> usize { self.changed_anchor_index }
}

/// Pointer-captured, framework-independent anchor editor.
#[derive(Debug, Default)]
pub struct DrawingEditController {
    gesture: Option<EditGesture>,
}

#[derive(Clone, Debug)]
struct EditGesture {
    pointer_id: u64,
    drawing_id: DrawingId,
    original_anchors: Vec<DrawingAnchor>,
    proposed_anchors: Vec<DrawingAnchor>,
    changed_anchor_index: usize,
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DrawingEditError {
    #[error("drawing is hidden or locked and cannot be edited")]
    NotEditable,
    #[error("anchor index {0} is out of range")]
    AnchorIndexOutOfRange(usize),
    #[error("another pointer already owns the edit gesture")]
    PointerAlreadyCaptured,
    #[error("there is no captured edit gesture")]
    NoPointerCapture,
    #[error("pointer {actual} does not own the gesture captured by pointer {expected}")]
    PointerMismatch { expected: u64, actual: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum DrawingEditUpdate {
    PointerCaptured,
    PointerMoved,
    Completed(DrawingEditDraft),
    Cancelled,
}

impl DrawingEditController {
    pub const fn new() -> Self {\n        Self { gesture: None }\n    }
    pub const fn is_pointer_captured(&self) -> bool {\n        self.gesture.is_some()\n    }
    pub const fn captured_pointer(&self) -> Option<u64> {
        match self.gesture { Some(ref gesture) => Some(gesture.pointer_id), None => None }
    }
    pub fn preview(&self) -> Option<&[DrawingAnchor]> {
        self.gesture\n            .as_ref()\n            .map(|gesture| gesture.proposed_anchors.as_slice())
    }

    /// Starts editing one existing anchor without mutating the drawing.
    pub fn begin(
        &mut self,
        pointer_id: u64,
        drawing: &Drawing,
        anchor_index: usize,
    ) -> Result<DrawingEditUpdate, DrawingEditError> {
        if self.gesture.is_some() {\n            return Err(DrawingEditError::PointerAlreadyCaptured);\n        }
        if !drawing.is_visible() || drawing.is_locked() {\n            return Err(DrawingEditError::NotEditable);\n        }
        if anchor_index >= drawing.anchors().len() {
            return Err(DrawingEditError::AnchorIndexOutOfRange(anchor_index));
        }
        let anchors = drawing.anchors().to_vec();
        self.gesture = Some(EditGesture {
            pointer_id,
            drawing_id: drawing.id(),
            original_anchors: anchors.clone(),
            proposed_anchors: anchors,
            changed_anchor_index: anchor_index,
        });
        Ok(DrawingEditUpdate::PointerCaptured)
    }

    pub fn pointer_move(
        &mut self,
        pointer_id: u64,
        anchor: DrawingAnchor,
    ) -> Result<DrawingEditUpdate, DrawingEditError> {
        let gesture = self\n            .gesture\n            .as_mut()\n            .ok_or(DrawingEditError::NoPointerCapture)?;
        Self::check_pointer(gesture, pointer_id)?;
        gesture.proposed_anchors[gesture.changed_anchor_index] = anchor;
        Ok(DrawingEditUpdate::PointerMoved)
    }

    /// Emits a complete edit proposal. Storage and undo/redo remain caller-owned.
    pub fn pointer_up(
        &mut self,
        pointer_id: u64,
        anchor: DrawingAnchor,
    ) -> Result<DrawingEditUpdate, DrawingEditError> {
        self.pointer_move(pointer_id, anchor)?;
        let gesture = self\n            .gesture\n            .take()\n            .ok_or(DrawingEditError::NoPointerCapture)?;
        Ok(DrawingEditUpdate::Completed(DrawingEditDraft {
            drawing_id: gesture.drawing_id,
            original_anchors: gesture.original_anchors,
            proposed_anchors: gesture.proposed_anchors,
            changed_anchor_index: gesture.changed_anchor_index,
        }))
    }

    pub fn cancel(&mut self, pointer_id: u64) -> Result<DrawingEditUpdate, DrawingEditError> {
        let gesture = self\n            .gesture\n            .as_ref()\n            .ok_or(DrawingEditError::NoPointerCapture)?;
        Self::check_pointer(gesture, pointer_id)?;
        self.gesture = None;
        Ok(DrawingEditUpdate::Cancelled)
    }

    /// Drops the preview on focus loss or host-side pointer cancellation.
    pub fn focus_lost(&mut self) {\n        self.gesture = None;\n    }

    fn check_pointer(gesture: &EditGesture, pointer_id: u64) -> Result<(), DrawingEditError> {
        if gesture.pointer_id == pointer_id { Ok(()) } else {
            Err(DrawingEditError::PointerMismatch { expected: gesture.pointer_id, actual: pointer_id })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{\n        drawing::{DrawingStyle, DrawingTool},\n        time::{CalendarDate, TimePoint},\n    };

    fn anchor(day: u8, price: f64) -> DrawingAnchor {
        DrawingAnchor::new(\n            TimePoint::CalendarDate(CalendarDate::new(2026, 1, day).unwrap()),\n            price,\n        )\n        .unwrap()
    }
    fn drawing(locked: bool, visible: bool) -> Drawing {
        let mut drawing = Drawing::new(DrawingId::new(42), "BTC-USD", DrawingTool::TrendLine,
            vec![anchor(1, 100.0), anchor(2, 110.0)], DrawingStyle::default()).unwrap();
        drawing.set_locked(locked);
        drawing.set_visible(visible);
        drawing
    }

    #[test]
    fn drag_emits_original_and_proposed_anchors_without_mutating_model() {
        let drawing = drawing(false, true);
        let mut editor = DrawingEditController::new();
        editor.begin(7, &drawing, 1).unwrap();
        let moved = anchor(3, 125.0);
        assert_eq!(\n            editor.pointer_move(7, moved).unwrap(),\n            DrawingEditUpdate::PointerMoved\n        );
        assert_eq!(editor.preview().unwrap()[1], moved);
        let DrawingEditUpdate::Completed(draft) = editor.pointer_up(7, moved).unwrap() else {\n            panic!("expected edit draft");\n        };
        assert_eq!(draft.drawing_id(), DrawingId::new(42));
        assert_eq!(draft.changed_anchor_index(), 1);
        assert_eq!(draft.original_anchors()[1], anchor(2, 110.0));
        assert_eq!(draft.proposed_anchors()[1], moved);
        assert_eq!(drawing.anchors()[1], anchor(2, 110.0));
        assert!(!editor.is_pointer_captured());
    }

    #[test]
    fn rejects_locked_hidden_invalid_and_wrong_pointer_edits() {
        let mut editor = DrawingEditController::new();
        assert_eq!(\n            editor.begin(1, &drawing(true, true), 0),\n            Err(DrawingEditError::NotEditable)\n        );
        assert_eq!(\n            editor.begin(1, &drawing(false, false), 0),\n            Err(DrawingEditError::NotEditable)\n        );
        assert_eq!(\n            editor.begin(1, &drawing(false, true), 2),\n            Err(DrawingEditError::AnchorIndexOutOfRange(2))\n        );
        let item = drawing(false, true);
        editor.begin(9, &item, 0).unwrap();
        assert_eq!(\n            editor.pointer_move(8, anchor(3, 120.0)),\n            Err(DrawingEditError::PointerMismatch {\n                expected: 9,\n                actual: 8\n            })\n        );
        assert_eq!(editor.captured_pointer(), Some(9));
    }

    #[test]
    fn cancel_and_focus_loss_discard_preview() {
        let item = drawing(false, true);
        let mut editor = DrawingEditController::new();
        editor.begin(3, &item, 0).unwrap();
        editor.pointer_move(3, anchor(4, 130.0)).unwrap();
        assert_eq!(editor.cancel(3).unwrap(), DrawingEditUpdate::Cancelled);
        assert!(editor.preview().is_none());
        editor.begin(4, &item, 1).unwrap();
        editor.focus_lost();
        assert!(!editor.is_pointer_captured());
    }
}
