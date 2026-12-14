use thiserror::Error;

use crate::{
    render::{Color, SceneError, Stroke, StrokePattern},
    time::TimePoint,
};

/// Stable caller-assigned identifier. The core does not generate random IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DrawingId(u128);

impl DrawingId {
    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u128 {
        self.0
    }
}

/// Domain anchor shared by every time/price drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingAnchor {
    time: TimePoint,
    price: f64,
}

impl DrawingAnchor {
    pub fn new(time: TimePoint, price: f64) -> Result<Self, DrawingError> {
        if !price.is_finite() {
            return Err(DrawingError::NonFinitePrice);
        }
        Ok(Self { time, price })
    }

    pub const fn time(self) -> TimePoint {
        self.time
    }

    pub const fn price(self) -> f64 {
        self.price
    }
}

/// Initial native tool set. New tools are added without changing Drawing's
/// identity, style, visibility, locking, grouping, or ordering contract.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DrawingTool {
    TrendLine,
}

impl DrawingTool {
    pub const fn required_anchors(self) -> usize {
        match self {
            Self::TrendLine => 2,
        }
    }
}

/// Common appearance shared by drawing tools.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawingStyle {
    stroke: Stroke,
}

impl DrawingStyle {
    pub fn new(
        color: Color,
        width: f64,
        pattern: StrokePattern,
    ) -> Result<Self, DrawingError> {
        Ok(Self {
            stroke: Stroke::with_pattern(color, width, pattern)?,
        })
    }

    pub const fn stroke(self) -> Stroke {
        self.stroke
    }
}

impl Default for DrawingStyle {
    fn default() -> Self {
        Self {
            stroke: Stroke::new(Color::rgba(41, 121, 255, 255), 1.5)
                .expect("valid default stroke"),
        }
    }
}

/// Persistable drawing domain object. Selection and hover are deliberately
/// transient interaction state and are not stored here.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    id: DrawingId,
    asset_id: String,
    tool: DrawingTool,
    anchors: Vec<DrawingAnchor>,
    style: DrawingStyle,
    z_index: i32,
    visible: bool,
    locked: bool,
    group_id: Option<u128>,
}

impl Drawing {
    pub fn new(
        id: DrawingId,
        asset_id: impl Into<String>,
        tool: DrawingTool,
        anchors: Vec<DrawingAnchor>,
        style: DrawingStyle,
    ) -> Result<Self, DrawingError> {
        let asset_id = asset_id.into();
        if asset_id.trim().is_empty() {
            return Err(DrawingError::EmptyAssetId);
        }
        if anchors.len() != tool.required_anchors() {
            return Err(DrawingError::InvalidAnchorCount {
                expected: tool.required_anchors(),
                actual: anchors.len(),
            });
        }

        Ok(Self {
            id,
            asset_id,
            tool,
            anchors,
            style,
            z_index: 0,
            visible: true,
            locked: false,
            group_id: None,
        })
    }

    pub const fn id(&self) -> DrawingId {
        self.id
    }

    pub fn asset_id(&self) -> &str {
        &self.asset_id
    }

    pub const fn tool(&self) -> DrawingTool {
        self.tool
    }

    pub fn anchors(&self) -> &[DrawingAnchor] {
        &self.anchors
    }

    pub const fn style(&self) -> DrawingStyle {
        self.style
    }

    pub const fn z_index(&self) -> i32 {
        self.z_index
    }

    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub const fn is_locked(&self) -> bool {
        self.locked
    }

    pub const fn group_id(&self) -> Option<u128> {
        self.group_id
    }

    pub fn set_style(&mut self, style: DrawingStyle) {
        self.style = style;
    }

    pub fn set_z_index(&mut self, z_index: i32) {
        self.z_index = z_index;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked;
    }

    pub fn set_group_id(&mut self, group_id: Option<u128>) {
        self.group_id = group_id;
    }

    pub fn set_anchor(
        &mut self,
        index: usize,
        anchor: DrawingAnchor,
    ) -> Result<(), DrawingError> {
        let Some(target) = self.anchors.get_mut(index) else {
            return Err(DrawingError::AnchorIndexOutOfRange(index));
        };
        *target = anchor;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum DrawingError {
    #[error("drawing price must be finite")]
    NonFinitePrice,
    #[error("asset identifier must not be empty")]
    EmptyAssetId,
    #[error("tool requires {expected} anchors, received {actual}")]
    InvalidAnchorCount { expected: usize, actual: usize },
    #[error("anchor index {0} is out of range")]
    AnchorIndexOutOfRange(usize),
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::CalendarDate;

    fn anchor(day: u8, price: f64) -> DrawingAnchor {
        DrawingAnchor::new(
            TimePoint::CalendarDate(CalendarDate::new(2026, 1, day).unwrap()),
            price,
        )
        .unwrap()
    }

    #[test]
    fn constructs_domain_anchored_trend_line_with_safe_defaults() {
        let drawing = Drawing::new(
            DrawingId::new(42),
            "BTC-USD",
            DrawingTool::TrendLine,
            vec![anchor(1, 100.0), anchor(2, 110.0)],
            DrawingStyle::default(),
        )
        .unwrap();

        assert_eq!(drawing.id().get(), 42);
        assert_eq!(drawing.asset_id(), "BTC-USD");
        assert!(drawing.is_visible());
        assert!(!drawing.is_locked());
        assert_eq!(drawing.z_index(), 0);
        assert_eq!(drawing.anchors().len(), 2);
    }

    #[test]
    fn rejects_invalid_asset_anchor_count_and_anchor_values() {
        assert!(matches!(
            DrawingAnchor::new(
                TimePoint::CalendarDate(CalendarDate::new(2026, 1, 1).unwrap()),
                f64::NAN
            ),
            Err(DrawingError::NonFinitePrice)
        ));

        assert!(matches!(
            Drawing::new(
                DrawingId::new(1),
                "BTC-USD",
                DrawingTool::TrendLine,
                vec![anchor(1, 100.0)],
                DrawingStyle::default()
            ),
            Err(DrawingError::InvalidAnchorCount { expected: 2, actual: 1 })
        ));

        assert!(matches!(
            Drawing::new(
                DrawingId::new(1),
                " ",
                DrawingTool::TrendLine,
                vec![anchor(1, 100.0), anchor(2, 101.0)],
                DrawingStyle::default()
            ),
            Err(DrawingError::EmptyAssetId)
        ));
    }

    #[test]
    fn updates_anchor_and_management_state_without_changing_identity() {
        let mut drawing = Drawing::new(
            DrawingId::new(7),
            "ETH-USD",
            DrawingTool::TrendLine,
            vec![anchor(1, 100.0), anchor(2, 110.0)],
            DrawingStyle::default(),
        )
        .unwrap();

        drawing.set_anchor(1, anchor(3, 120.0)).unwrap();
        drawing.set_visible(false);
        drawing.set_locked(true);
        drawing.set_group_id(Some(9));
        drawing.set_z_index(4);

        assert_eq!(drawing.id(), DrawingId::new(7));
        assert_eq!(drawing.anchors()[1].price(), 120.0);
        assert!(!drawing.is_visible());
        assert!(drawing.is_locked());
        assert_eq!(drawing.group_id(), Some(9));
        assert_eq!(drawing.z_index(), 4);
        assert!(matches!(
            drawing.set_anchor(2, anchor(2, 1.0)),
            Err(DrawingError::AnchorIndexOutOfRange(2))
        ));
    }
}
