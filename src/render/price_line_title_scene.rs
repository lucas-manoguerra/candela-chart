//! Renderer-neutral title labels for custom horizontal price lines.

use thiserror::Error;

use crate::{layout::PaneLayout, scale::PriceCoordinate};

use super::{Color, Point, Primitive, RenderScene, SceneError};

/// Renderer-measured title geometry anchored to a custom price-line coordinate.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceLineTitle {
    coordinate: PriceCoordinate,
    text: String,
    text_width: f64,
    height: f64,
}

impl PriceLineTitle {
    pub fn new(
        coordinate: PriceCoordinate,
        text: impl Into<String>,
        text_width: f64,
        height: f64,
    ) -> Result<Self, PriceLineTitleError> {
        let text = text.into();
        if text.is_empty() {
            return Err(PriceLineTitleError::EmptyText);
        }
        if !text_width.is_finite() || text_width <= 0.0 {
            return Err(PriceLineTitleError::InvalidTextWidth);
        }
        if !height.is_finite() || height <= 0.0 {
            return Err(PriceLineTitleError::InvalidHeight);
        }
        Ok(Self {
            coordinate,
            text,
            text_width,
            height,
        })
    }
}

/// Theme styling for custom price-line titles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PriceLineTitleStyle {
    text_color: Color,
    font_size: f64,
    horizontal_padding: f64,
}

impl PriceLineTitleStyle {
    pub fn new(
        text_color: Color,
        font_size: f64,
        horizontal_padding: f64,
    ) -> Result<Self, PriceLineTitleError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(PriceLineTitleError::InvalidFontSize);
        }
        if !horizontal_padding.is_finite() || horizontal_padding < 0.0 {
            return Err(PriceLineTitleError::InvalidPadding);
        }
        Ok(Self {
            text_color,
            font_size,
            horizontal_padding,
        })
    }
}

/// Appends custom price-line titles at the left edge of their owning plot.
///
/// Titles retain their source price coordinates and input order. Their text
/// origin is clamped vertically so labels remain visible near pane edges.
pub struct PriceLineTitleSceneBuilder;

impl PriceLineTitleSceneBuilder {
    pub fn append(
        scene: &mut RenderScene,
        pane: &PaneLayout,
        titles: &[PriceLineTitle],
        style: PriceLineTitleStyle,
        layer: i32,
    ) -> Result<usize, PriceLineTitleError> {
        let plot = pane.plot();

        for title in titles {
            let coordinate = title.coordinate.get();
            if !(0.0..=plot.height()).contains(&coordinate) {
                continue;
            }
            if title.height < style.font_size {
                return Err(PriceLineTitleError::InvalidHeight);
            }
            if title.height > plot.height() {
                return Err(PriceLineTitleError::TitleTooTall);
            }
            if title.text_width > plot.width() - style.horizontal_padding {
                return Err(PriceLineTitleError::TitleTooWide);
            }
        }

        let mut pending = RenderScene::new();
        for title in titles {
            let coordinate = title.coordinate.get();
            if !(0.0..=plot.height()).contains(&coordinate) {
                continue;
            }

            let y = (plot.y() + coordinate - title.height / 2.0)
                .clamp(plot.y(), plot.y() + plot.height() - title.height);
            pending.push(
                layer,
                Primitive::Text {
                    origin: Point::new(plot.x() + style.horizontal_padding, y)?,
                    content: title.text.clone(),
                    size: style.font_size,
                    color: style.text_color,
                },
            )?;
        }

        let appended = pending.len();
        for command in pending.commands() {
            scene.push(layer, command.primitive().clone())?;
        }
        Ok(appended)
    }
}

#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum PriceLineTitleError {
    #[error("price-line title text must not be empty")]
    EmptyText,
    #[error("price-line title width must be finite and greater than zero")]
    InvalidTextWidth,
    #[error("price-line title height must be finite and greater than zero")]
    InvalidHeight,
    #[error("price-line title font size must be finite and greater than zero")]
    InvalidFontSize,
    #[error("price-line title horizontal padding must be finite and non-negative")]
    InvalidPadding,
    #[error("price-line title is wider than the available plot area")]
    TitleTooWide,
    #[error("price-line title is taller than its plot area")]
    TitleTooTall,
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        layout::{ChartLayout, LayoutOptions, PaneId, PaneSpec},
        scale::PriceCoordinate,
    };

    fn pane() -> PaneLayout {
        ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 32.0, 0.0).unwrap(),
        )
        .unwrap()
        .panes()[0]
    }

    fn style() -> PriceLineTitleStyle {
        PriceLineTitleStyle::new(Color::rgba(220, 220, 220, 255), 12.0, 6.0).unwrap()
    }

    fn title(coordinate: f64, text: &str) -> PriceLineTitle {
        PriceLineTitle::new(
            PriceCoordinate::new(coordinate).unwrap(),
            text,
            48.0,
            18.0,
        )
        .unwrap()
    }

    #[test]
    fn appends_title_at_the_left_edge_of_the_plot() {
        let mut scene = RenderScene::new();
        let count = PriceLineTitleSceneBuilder::append(
            &mut scene,
            &pane(),
            &[title(80.0, "Stop loss")],
            style(),
            7,
        )
        .unwrap();

        assert_eq!(count, 1);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Text { origin, content, size, .. }
                if origin.x() == 6.0 && origin.y() == 71.0
                    && content == "Stop loss" && *size == 12.0
        ));
        assert_eq!(scene.commands()[0].layer(), 7);
    }

    #[test]
    fn clamps_title_text_to_plot_edges_without_moving_source_coordinate() {
        let mut scene = RenderScene::new();
        let titles = [title(0.0, "top"), title(208.0, "bottom")];

        PriceLineTitleSceneBuilder::append(&mut scene, &pane(), &titles, style(), 0).unwrap();

        let origins = scene
            .commands()
            .iter()
            .filter_map(|command| match command.primitive() {
                Primitive::Text { origin, content, .. } => Some((origin.y(), content.as_str())),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(origins, [(0.0, "top"), (190.0, "bottom")]);
        assert_eq!(titles[0].coordinate.get(), 0.0);
        assert_eq!(titles[1].coordinate.get(), 208.0);
    }

    #[test]
    fn rejects_invalid_visible_title_geometry_transactionally() {
        let mut scene = RenderScene::new();
        scene
            .push(
                0,
                Primitive::Text {
                    origin: Point::new(1.0, 1.0).unwrap(),
                    content: "existing".to_owned(),
                    size: 10.0,
                    color: Color::rgba(255, 255, 255, 255),
                },
            )
            .unwrap();
        let too_wide = PriceLineTitle::new(
            PriceCoordinate::new(80.0).unwrap(),
            "too wide",
            360.0,
            18.0,
        )
        .unwrap();

        assert_eq!(
            PriceLineTitleSceneBuilder::append(&mut scene, &pane(), &[too_wide], style(), 1),
            Err(PriceLineTitleError::TitleTooWide)
        );
        assert_eq!(scene.len(), 1);
    }

    #[test]
    fn skips_titles_outside_the_pane() {
        let mut scene = RenderScene::new();
        let count = PriceLineTitleSceneBuilder::append(
            &mut scene,
            &pane(),
            &[title(-1.0, "offscreen")],
            style(),
            0,
        )
        .unwrap();

        assert_eq!(count, 0);
        assert!(scene.is_empty());
    }
}
