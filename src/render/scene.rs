//! Renderer-neutral drawing primitives and ordered scene commands.
//!
//! This module deliberately knows nothing about GPUI, windows, GPU resources,
//! fonts, or platform surfaces. Frontends translate a validated scene into
//! their native drawing API.

use thiserror::Error;

/// A finite point in chart-local logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    x: f64,
    y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Result<Self, SceneError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(SceneError::NonFiniteGeometry);
        }
        Ok(Self { x, y })
    }

    pub const fn x(self) -> f64 {
        self.x
    }
    pub const fn y(self) -> f64 {
        self.y
    }
}

/// A finite axis-aligned rectangle in chart-local logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    origin: Point,
    width: f64,
    height: f64,
}

impl Rect {
    pub fn new(origin: Point, width: f64, height: f64) -> Result<Self, SceneError> {
        if !width.is_finite() || !height.is_finite() {
            return Err(SceneError::NonFiniteGeometry);
        }
        if width < 0.0 || height < 0.0 {
            return Err(SceneError::NegativeExtent);
        }
        if !(origin.x + width).is_finite() || !(origin.y + height).is_finite() {
            return Err(SceneError::NonFiniteGeometry);
        }
        Ok(Self {
            origin,
            width,
            height,
        })
    }

    pub const fn origin(self) -> Point {
        self.origin
    }
    pub const fn width(self) -> f64 {
        self.width
    }
    pub const fn height(self) -> f64 {
        self.height
    }
}

/// An 8-bit sRGBA color. Alpha is not premultiplied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

impl Color {
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
    pub const fn red(self) -> u8 {
        self.red
    }
    pub const fn green(self) -> u8 {
        self.green
    }
    pub const fn blue(self) -> u8 {
        self.blue
    }
    pub const fn alpha(self) -> u8 {
        self.alpha
    }
}

/// A renderer-neutral line pattern.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StrokePattern {
    /// Continuous line with no gaps.
    #[default]
    Solid,
    /// Equal short dashes and gaps, each one stroke width long.
    Dotted,
    /// Equal dashes and gaps, each two stroke widths long.
    Dashed,
    /// Equal dashes and gaps, each six stroke widths long.
    LargeDashed,
    /// Short dots separated by wider gaps.
    SparseDotted,
}

/// A stroke in logical pixels with a renderer-neutral line pattern.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    color: Color,
    width: f64,
    pattern: StrokePattern,
}

impl Stroke {
    /// Creates a solid stroke.
    pub fn new(color: Color, width: f64) -> Result<Self, SceneError> {
        Self::with_pattern(color, width, StrokePattern::Solid)
    }

    /// Creates a stroke with an explicit dash pattern.
    pub fn with_pattern(
        color: Color,
        width: f64,
        pattern: StrokePattern,
    ) -> Result<Self, SceneError> {
        if !width.is_finite() {
            return Err(SceneError::NonFiniteStyle);
        }
        if width <= 0.0 {
            return Err(SceneError::NonPositiveStrokeWidth);
        }
        Ok(Self {
            color,
            width,
            pattern,
        })
    }

    pub const fn color(self) -> Color {
        self.color
    }

    pub const fn width(self) -> f64 {
        self.width
    }

    pub const fn pattern(self) -> StrokePattern {
        self.pattern
    }

    /// Returns the alternating dash and gap lengths in logical pixels.
    ///
    /// A solid stroke returns None; every patterned stroke returns one
    /// dash/gap pair. Frontends can pass this pair to their native path API.
    pub const fn dash_pattern(self) -> Option<[f64; 2]> {
        let width = self.width;
        match self.pattern {
            StrokePattern::Solid => None,
            StrokePattern::Dotted => Some([width, width]),
            StrokePattern::Dashed => Some([2.0 * width, 2.0 * width]),
            StrokePattern::LargeDashed => Some([6.0 * width, 6.0 * width]),
            StrokePattern::SparseDotted => Some([width, 4.0 * width]),
        }
    }
}

/// A renderer-independent primitive in painter's order.
#[derive(Clone, Debug, PartialEq)]
pub enum Primitive {
    Rectangle {
        bounds: Rect,
        fill: Option<Color>,
        stroke: Option<Stroke>,
    },
    Line {
        from: Point,
        to: Point,
        stroke: Stroke,
    },
    Polyline {
        points: Vec<Point>,
        stroke: Stroke,
    },
    /// A closed polygon with an optional fill and outline.
    Polygon {
        points: Vec<Point>,
        fill: Option<Color>,
        stroke: Option<Stroke>,
    },
    Circle {
        center: Point,
        radius: f64,
        fill: Option<Color>,
        stroke: Option<Stroke>,
    },
    Text {
        origin: Point,
        content: String,
        size: f64,
        color: Color,
    },
}

impl Primitive {
    fn validate(&self) -> Result<(), SceneError> {
        match self {
            Self::Rectangle { fill, stroke, .. } => {
                if fill.is_none() && stroke.is_none() {
                    return Err(SceneError::InvisiblePrimitive);
                }
            }
            Self::Line { stroke, .. } => validate_stroke(*stroke)?,
            Self::Polyline { points, stroke } => {
                validate_stroke(*stroke)?;
                if points.len() < 2 {
                    return Err(SceneError::InsufficientPolylinePoints);
                }
            }
            Self::Polygon {
                points,
                fill,
                stroke,
            } => {
                if points.len() < 3 {
                    return Err(SceneError::InsufficientPolygonPoints);
                }
                if fill.is_none() && stroke.is_none() {
                    return Err(SceneError::InvisiblePrimitive);
                }
                if let Some(stroke) = stroke {
                    validate_stroke(*stroke)?;
                }
            }
            Self::Circle {
                radius,
                fill,
                stroke,
                ..
            } => {
                if !radius.is_finite() {
                    return Err(SceneError::NonFiniteGeometry);
                }
                if *radius <= 0.0 {
                    return Err(SceneError::NonPositiveRadius);
                }
                if fill.is_none() && stroke.is_none() {
                    return Err(SceneError::InvisiblePrimitive);
                }
            }
            Self::Text { size, content, .. } => {
                if !size.is_finite() {
                    return Err(SceneError::NonFiniteStyle);
                }
                if *size <= 0.0 {
                    return Err(SceneError::NonPositiveTextSize);
                }
                if content.is_empty() {
                    return Err(SceneError::EmptyText);
                }
            }
        }
        Ok(())
    }
}

fn validate_stroke(stroke: Stroke) -> Result<(), SceneError> {
    if !stroke.width.is_finite() {
        return Err(SceneError::NonFiniteStyle);
    }
    if stroke.width <= 0.0 {
        return Err(SceneError::NonPositiveStrokeWidth);
    }
    Ok(())
}

/// One primitive tagged with a stable, caller-defined drawing layer.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneCommand {
    layer: i32,
    primitive: Primitive,
}

impl SceneCommand {
    pub const fn layer(&self) -> i32 {
        self.layer
    }
    pub const fn primitive(&self) -> &Primitive {
        &self.primitive
    }
}

/// A validated, renderer-neutral collection of drawing commands.
///
/// Commands retain insertion order until `sort_by_layer` is requested.
/// Sorting is stable, so commands within the same layer preserve painter's
/// order. The scene does not own GPU resources or perform text shaping.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderScene {
    commands: Vec<SceneCommand>,
}

impl RenderScene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, layer: i32, primitive: Primitive) -> Result<(), SceneError> {
        primitive.validate()?;
        self.commands.push(SceneCommand { layer, primitive });
        Ok(())
    }

    /// Moves commands from a fully validated scene while preserving their order.
    ///
    /// Builders use this only after all fallible geometry work has completed,
    /// keeping destination mutation transactional without cloning primitives.
    pub(crate) fn append_scene(&mut self, mut other: Self) {
        self.commands.append(&mut other.commands);
    }

    pub fn commands(&self) -> &[SceneCommand] {
        &self.commands
    }
    pub fn len(&self) -> usize {
        self.commands.len()
    }
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Stable-sort commands by ascending layer, preserving same-layer order.
    pub fn sort_by_layer(&mut self) {
        self.commands.sort_by_key(SceneCommand::layer);
    }

    /// Clears commands while retaining the scene's allocated capacity.
    pub fn clear(&mut self) {
        self.commands.clear();
    }
}

/// Errors produced when constructing or adding scene primitives.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum SceneError {
    #[error("geometry must contain only finite coordinates and extents")]
    NonFiniteGeometry,
    #[error("rectangle extents must not be negative")]
    NegativeExtent,
    #[error("style values must be finite")]
    NonFiniteStyle,
    #[error("stroke width must be greater than zero")]
    NonPositiveStrokeWidth,
    #[error("circle radius must be greater than zero")]
    NonPositiveRadius,
    #[error("text size must be greater than zero")]
    NonPositiveTextSize,
    #[error("text content must not be empty")]
    EmptyText,
    #[error("a polyline must contain at least two points")]
    InsufficientPolylinePoints,
    #[error("a polygon must contain at least three points")]
    InsufficientPolygonPoints,
    #[error("a primitive must have a fill or stroke")]
    InvisiblePrimitive,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn stroke() -> Stroke {
        Stroke::new(Color::rgba(10, 20, 30, 255), 1.0).unwrap()
    }

    #[test]
    fn rejects_non_finite_and_negative_geometry() {
        assert_eq!(
            Point::new(f64::NAN, 0.0),
            Err(SceneError::NonFiniteGeometry)
        );
        assert_eq!(
            Rect::new(point(0.0, 0.0), -1.0, 2.0),
            Err(SceneError::NegativeExtent)
        );
        assert_eq!(
            Rect::new(point(f64::MAX, 0.0), f64::MAX, 1.0),
            Err(SceneError::NonFiniteGeometry)
        );
    }

    #[test]
    fn rejects_invalid_primitive_styles_and_shapes() {
        assert_eq!(
            Stroke::new(Color::rgba(0, 0, 0, 255), 0.0),
            Err(SceneError::NonPositiveStrokeWidth)
        );
        assert_eq!(
            Stroke::new(Color::rgba(0, 0, 0, 255), f64::INFINITY),
            Err(SceneError::NonFiniteStyle)
        );
        let mut scene = RenderScene::new();
        assert_eq!(
            scene.push(
                0,
                Primitive::Polyline {
                    points: vec![point(0.0, 0.0)],
                    stroke: stroke()
                }
            ),
            Err(SceneError::InsufficientPolylinePoints)
        );
        assert_eq!(
            scene.push(
                0,
                Primitive::Polygon {
                    points: vec![point(0.0, 0.0), point(1.0, 0.0)],
                    fill: Some(Color::rgba(0, 0, 0, 255)),
                    stroke: None,
                }
            ),
            Err(SceneError::InsufficientPolygonPoints)
        );
        assert_eq!(
            scene.push(
                0,
                Primitive::Circle {
                    center: point(0.0, 0.0),
                    radius: 0.0,
                    fill: Some(Color::rgba(0, 0, 0, 255)),
                    stroke: None
                }
            ),
            Err(SceneError::NonPositiveRadius)
        );
    }

    #[test]
    fn append_scene_moves_validated_commands_in_order() {
        let color = Color::rgba(1, 2, 3, 255);
        let mut destination = RenderScene::new();
        destination
            .push(
                7,
                Primitive::Rectangle {
                    bounds: Rect::new(point(0.0, 0.0), 2.0, 2.0).unwrap(),
                    fill: Some(color),
                    stroke: None,
                },
            )
            .unwrap();

        let points = vec![point(1.0, 1.0), point(2.0, 2.0)];
        let points_ptr = points.as_ptr();
        let mut pending = RenderScene::new();
        pending
            .push(
                -2,
                Primitive::Polyline {
                    points,
                    stroke: stroke(),
                },
            )
            .unwrap();
        pending
            .push(
                4,
                Primitive::Text {
                    origin: point(3.0, 3.0),
                    content: "moved".into(),
                    size: 10.0,
                    color,
                },
            )
            .unwrap();

        destination.append_scene(pending);

        assert_eq!(destination.len(), 3);
        assert_eq!(
            destination
                .commands()
                .iter()
                .map(SceneCommand::layer)
                .collect::<Vec<_>>(),
            [7, -2, 4]
        );
        assert!(matches!(
            destination.commands()[1].primitive(),
            Primitive::Polyline { points, .. } if points.as_ptr() == points_ptr
        ));
        assert!(matches!(
            destination.commands()[2].primitive(),
            Primitive::Text { content, .. } if content == "moved"
        ));
    }

    #[test]
    fn stable_layer_sort_preserves_order_within_each_layer() {
        let mut scene = RenderScene::new();
        let color_a = Color::rgba(1, 0, 0, 255);
        let color_b = Color::rgba(2, 0, 0, 255);
        scene
            .push(
                2,
                Primitive::Text {
                    origin: point(0.0, 0.0),
                    content: "top".into(),
                    size: 12.0,
                    color: color_a,
                },
            )
            .unwrap();
        scene
            .push(
                1,
                Primitive::Rectangle {
                    bounds: Rect::new(point(0.0, 0.0), 10.0, 10.0).unwrap(),
                    fill: Some(color_a),
                    stroke: None,
                },
            )
            .unwrap();
        scene
            .push(
                2,
                Primitive::Text {
                    origin: point(1.0, 1.0),
                    content: "also top".into(),
                    size: 12.0,
                    color: color_b,
                },
            )
            .unwrap();

        scene.sort_by_layer();

        assert_eq!(
            scene
                .commands()
                .iter()
                .map(SceneCommand::layer)
                .collect::<Vec<_>>(),
            [1, 2, 2]
        );
        assert!(
            matches!(scene.commands()[1].primitive(), Primitive::Text { content, .. } if content == "top")
        );
        assert!(
            matches!(scene.commands()[2].primitive(), Primitive::Text { content, .. } if content == "also top")
        );
    }

    #[test]
    fn stroke_patterns_expose_renderer_neutral_dash_and_gap_lengths() {
        let color = Color::rgba(1, 2, 3, 255);
        assert_eq!(Stroke::new(color, 2.0).unwrap().dash_pattern(), None);
        assert_eq!(
            Stroke::with_pattern(color, 2.0, StrokePattern::Dotted)
                .unwrap()
                .dash_pattern(),
            Some([2.0, 2.0])
        );
        assert_eq!(
            Stroke::with_pattern(color, 2.0, StrokePattern::Dashed)
                .unwrap()
                .dash_pattern(),
            Some([4.0, 4.0])
        );
        assert_eq!(
            Stroke::with_pattern(color, 2.0, StrokePattern::LargeDashed)
                .unwrap()
                .dash_pattern(),
            Some([12.0, 12.0])
        );
        assert_eq!(
            Stroke::with_pattern(color, 2.0, StrokePattern::SparseDotted)
                .unwrap()
                .dash_pattern(),
            Some([2.0, 8.0])
        );
    }

    #[test]
    fn patterned_strokes_preserve_color_width_and_pattern() {
        let color = Color::rgba(9, 8, 7, 255);
        let stroke = Stroke::with_pattern(color, 3.0, StrokePattern::Dashed).unwrap();
        assert_eq!(stroke.color(), color);
        assert_eq!(stroke.width(), 3.0);
        assert_eq!(stroke.pattern(), StrokePattern::Dashed);
    }

    #[test]
    fn clear_retains_a_valid_empty_scene() {
        let mut scene = RenderScene::new();
        scene
            .push(
                0,
                Primitive::Line {
                    from: point(0.0, 0.0),
                    to: point(1.0, 1.0),
                    stroke: stroke(),
                },
            )
            .unwrap();
        scene.clear();
        assert!(scene.is_empty());
        assert_eq!(scene.len(), 0);
    }
}
