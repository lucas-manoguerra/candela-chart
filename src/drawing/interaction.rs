use thiserror::Error;

use super::{DrawingAnchor, DrawingStyle, DrawingTool};

/// A completed drawing proposal. The caller assigns its stable ID and commits it
/// to the drawing store, keeping identity generation and undo/redo outside input handling.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawingDraft {
    asset_id: String,
    tool: DrawingTool,
    anchors: [DrawingAnchor; 2],
    style: DrawingStyle,
}

impl DrawingDraft {
    pub fn asset_id(&self) -> &str {
        &self.asset_id
    }

    pub const fn tool(&self) -> DrawingTool {
        self.tool
    }

    pub const fn anchors(&self) -> &[DrawingAnchor; 2] {
        &self.anchors
    }

    pub const fn style(&self) -> DrawingStyle {
        self.style
    }
}

/// Result of advancing a pointer-driven drawing gesture.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingInteractionUpdate {
    /// The first anchor has been committed; the next click chooses the second.
    AwaitingSecondAnchor,
    /// A pointer acquired the drawing gesture.
    PointerCaptured,
    /// The captured pointer moved; callers can read the updated preview.
    PointerMoved,
    /// A complete proposal is ready for the caller to commit.
    Completed(DrawingDraft),
    /// The pending drawing was cancelled; the active tool remains selected.
    Cancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum GesturePhase {
    FirstAnchor,
    SecondAnchor,
}

#[derive(Clone, Copy, Debug)]
struct PointerGesture {
    pointer_id: u64,
    phase: GesturePhase,
    current_anchor: DrawingAnchor,
}

#[derive(Clone, Debug)]
struct ActiveTool {
    tool: DrawingTool,
    asset_id: String,
    style: DrawingStyle,
}

/// Renderer- and UI-framework-independent state machine for drawing creation.
///
/// Pointer IDs model capture ownership: only the pointer that began a gesture
/// may move, finish, or cancel it. The controller emits drafts rather than
/// mutating the drawing store, so callers can integrate validation and undo/redo.
#[derive(Debug, Default)]
pub struct DrawingInteractionController {
    active_tool: Option<ActiveTool>,
    first_anchor: Option<DrawingAnchor>,
    gesture: Option<PointerGesture>,
}

impl DrawingInteractionController {
    pub const fn new() -> Self {
        Self {
            active_tool: None,
            first_anchor: None,
            gesture: None,
        }
    }

    /// Selects a tool and the chart asset to which its new drawings belong.
    pub fn activate_tool(
        &mut self,
        tool: DrawingTool,
        asset_id: impl Into<String>,
        style: DrawingStyle,
    ) -> Result<(), DrawingInteractionError> {
        if self.gesture.is_some() || self.first_anchor.is_some() {
            return Err(DrawingInteractionError::InteractionInProgress);
        }
        let asset_id = asset_id.into();
        if asset_id.trim().is_empty() {
            return Err(DrawingInteractionError::EmptyAssetId);
        }
        self.active_tool = Some(ActiveTool {
            tool,
            asset_id,
            style,
        });
        Ok(())
    }

    /// Deactivates the current tool and discards any incomplete interaction.
    pub fn deactivate_tool(&mut self) {
        self.active_tool = None;
        self.first_anchor = None;
        self.gesture = None;
    }

    pub const fn has_active_tool(&self) -> bool {
        self.active_tool.is_some()
    }

    pub const fn is_pointer_captured(&self) -> bool {
        self.gesture.is_some()
    }

    pub const fn captured_pointer(&self) -> Option<u64> {
        match self.gesture {
            Some(gesture) => Some(gesture.pointer_id),
            None => None,
        }
    }

    /// Returns the transient trend-line preview while choosing its second anchor.
    pub const fn preview(&self) -> Option<[DrawingAnchor; 2]> {
        match (self.first_anchor, self.gesture) {
            (Some(first), Some(gesture)) if matches!(gesture.phase, GesturePhase::SecondAnchor) => {
                Some([first, gesture.current_anchor])
            }
            _ => None,
        }
    }

    /// Begins a click gesture. The first click fixes anchor one; the second
    /// click starts the second-anchor gesture and exposes a live preview.
    pub fn pointer_down(
        &mut self,
        pointer_id: u64,
        anchor: DrawingAnchor,
    ) -> Result<DrawingInteractionUpdate, DrawingInteractionError> {
        if self.active_tool.is_none() {
            return Err(DrawingInteractionError::NoActiveTool);
        }
        if self.gesture.is_some() {
            return Err(DrawingInteractionError::PointerAlreadyCaptured);
        }
        let phase = if self.first_anchor.is_some() {
            GesturePhase::SecondAnchor
        } else {
            GesturePhase::FirstAnchor
        };
        self.gesture = Some(PointerGesture {
            pointer_id,
            phase,
            current_anchor: anchor,
        });
        Ok(DrawingInteractionUpdate::PointerCaptured)
    }

    /// Updates the in-progress anchor using chart-domain coordinates supplied
    /// by the frontend's coordinate adapter.
    pub fn pointer_move(
        &mut self,
        pointer_id: u64,
        anchor: DrawingAnchor,
    ) -> Result<DrawingInteractionUpdate, DrawingInteractionError> {
        let gesture = self
            .gesture
            .as_mut()
            .ok_or(DrawingInteractionError::NoPointerCapture)?;
        if gesture.pointer_id != pointer_id {
            return Err(DrawingInteractionError::PointerMismatch {
                expected: gesture.pointer_id,
                actual: pointer_id,
            });
        }
        gesture.current_anchor = anchor;
        Ok(DrawingInteractionUpdate::PreviewChanged)
    }

    /// Ends the current click. The first release arms the second anchor; the
    /// second release emits a complete draft without committing it to storage.
    pub fn pointer_up(
        &mut self,
        pointer_id: u64,
        anchor: DrawingAnchor,
    ) -> Result<DrawingInteractionUpdate, DrawingInteractionError> {
        let gesture = self
            .gesture
            .ok_or(DrawingInteractionError::NoPointerCapture)?;
        if gesture.pointer_id != pointer_id {
            return Err(DrawingInteractionError::PointerMismatch {
                expected: gesture.pointer_id,
                actual: pointer_id,
            });
        }
        self.gesture = None;

        match gesture.phase {
            GesturePhase::FirstAnchor => {
                self.first_anchor = Some(anchor);
                Ok(DrawingInteractionUpdate::AwaitingSecondAnchor)
            }
            GesturePhase::SecondAnchor => {
                let first = self
                    .first_anchor
                    .take()
                    .ok_or(DrawingInteractionError::MissingFirstAnchor)?;
                let active = self
                    .active_tool
                    .as_ref()
                    .ok_or(DrawingInteractionError::NoActiveTool)?;
                Ok(DrawingInteractionUpdate::Completed(DrawingDraft {
                    asset_id: active.asset_id.clone(),
                    tool: active.tool,
                    anchors: [first, anchor],
                    style: active.style,
                }))
            }
        }
    }

    /// Cancels the whole pending drawing. The selected tool remains active.
    pub fn cancel(
        &mut self,
        pointer_id: u64,
    ) -> Result<DrawingInteractionUpdate, DrawingInteractionError> {
        let gesture = self
            .gesture
            .ok_or(DrawingInteractionError::NoPointerCapture)?;
        if gesture.pointer_id != pointer_id {
            return Err(DrawingInteractionError::PointerMismatch {
                expected: gesture.pointer_id,
                actual: pointer_id,
            });
        }
        self.gesture = None;
        self.first_anchor = None;
        Ok(DrawingInteractionUpdate::Cancelled)
    }

    /// Clears incomplete pointer work after focus loss or host cancellation.
    pub fn focus_lost(&mut self) {
        self.gesture = None;
        self.first_anchor = None;
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum DrawingInteractionError {
    #[error("no drawing tool is active")]
    NoActiveTool,
    #[error("asset identifier must not be empty")]
    EmptyAssetId,
    #[error("a drawing interaction is already in progress")]
    InteractionInProgress,
    #[error("another pointer already owns the drawing gesture")]
    PointerAlreadyCaptured,
    #[error("there is no captured pointer gesture")]
    NoPointerCapture,
    #[error("pointer {actual} does not own the gesture captured by pointer {expected}")]
    PointerMismatch { expected: u64, actual: u64 },
    #[error("the second anchor phase has no first anchor")]
    MissingFirstAnchor,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::{CalendarDate, TimePoint};

    fn anchor(day: u8, price: f64) -> DrawingAnchor {
        DrawingAnchor::new(
            TimePoint::CalendarDate(CalendarDate::new(2026, 1, day).unwrap()),
            price,
        )
        .unwrap()
    }

    fn controller() -> DrawingInteractionController {
        let mut controller = DrawingInteractionController::new();
        controller
            .activate_tool(DrawingTool::TrendLine, "BTC-USD", DrawingStyle::default())
            .unwrap();
        controller
    }

    #[test]
    fn creates_a_trend_line_in_two_clicks_and_keeps_tool_active() {
        let mut controller = controller();
        let first = anchor(1, 100.0);
        let second = anchor(2, 110.0);

        assert_eq!(
            controller.pointer_down(7, first).unwrap(),
            DrawingInteractionUpdate::PreviewChanged
        );
        assert_eq!(controller.captured_pointer(), Some(7));
        assert_eq!(
            controller.pointer_up(7, first).unwrap(),
            DrawingInteractionUpdate::AwaitingSecondAnchor
        );
        assert!(!controller.is_pointer_captured());

        controller.pointer_down(8, second).unwrap();
        assert_eq!(controller.preview(), Some([first, second]));
        let update = controller.pointer_up(8, second).unwrap();
        let DrawingInteractionUpdate::Completed(draft) = update else {
            panic!("expected completed drawing draft");
        };

        assert_eq!(draft.asset_id(), "BTC-USD");
        assert_eq!(draft.tool(), DrawingTool::TrendLine);
        assert_eq!(draft.anchors(), &[first, second]);
        assert!(controller.has_active_tool());
        assert_eq!(controller.preview(), None);
    }

    #[test]
    fn pointer_capture_rejects_other_pointers_without_losing_capture() {
        let mut controller = controller();
        controller.pointer_down(11, anchor(1, 100.0)).unwrap();

        assert_eq!(
            controller.pointer_move(12, anchor(2, 110.0)),
            Err(DrawingInteractionError::PointerMismatch {
                expected: 11,
                actual: 12
            })
        );
        assert_eq!(controller.captured_pointer(), Some(11));
        assert!(matches!(
            controller.pointer_down(12, anchor(2, 110.0)),
            Err(DrawingInteractionError::PointerAlreadyCaptured)
        ));
    }

    #[test]
    fn cancellation_and_focus_loss_discard_incomplete_drafts() {
        let mut controller = controller();
        let first = anchor(1, 100.0);
        controller.pointer_down(3, first).unwrap();
        controller.pointer_up(3, first).unwrap();
        controller.pointer_down(4, anchor(2, 110.0)).unwrap();

        assert_eq!(
            controller.cancel(4).unwrap(),
            DrawingInteractionUpdate::Cancelled
        );
        assert_eq!(controller.preview(), None);

        controller.pointer_down(5, first).unwrap();
        controller.focus_lost();
        assert!(!controller.is_pointer_captured());
        assert_eq!(controller.preview(), None);
        assert!(controller.has_active_tool());
    }

    #[test]
    fn rejects_missing_tool_empty_asset_and_tool_switch_mid_creation() {
        let mut controller = DrawingInteractionController::new();
        assert_eq!(
            controller.pointer_down(1, anchor(1, 100.0)),
            Err(DrawingInteractionError::NoActiveTool)
        );
        assert_eq!(
            controller.activate_tool(DrawingTool::TrendLine, " ", DrawingStyle::default()),
            Err(DrawingInteractionError::EmptyAssetId)
        );

        controller
            .activate_tool(DrawingTool::TrendLine, "BTC-USD", DrawingStyle::default())
            .unwrap();
        controller.pointer_down(1, anchor(1, 100.0)).unwrap();
        controller.pointer_up(1, anchor(1, 100.0)).unwrap();
        assert_eq!(
            controller.activate_tool(DrawingTool::TrendLine, "ETH-USD", DrawingStyle::default()),
            Err(DrawingInteractionError::InteractionInProgress)
        );
    }

    #[test]
    fn cancel_rejects_non_owner_and_no_capture() {
        let mut controller = controller();
        assert_eq!(
            controller.cancel(1),
            Err(DrawingInteractionError::NoPointerCapture)
        );
        controller.pointer_down(9, anchor(1, 100.0)).unwrap();
        assert_eq!(
            controller.cancel(8),
            Err(DrawingInteractionError::PointerMismatch {
                expected: 9,
                actual: 8
            })
        );
        assert_eq!(controller.captured_pointer(), Some(9));
    }
}
