//! Renderer-neutral chart grid line generation.

use thiserror::Error;

use crate::{
    layout::{ChartLayout, PaneId},
    scale::{PriceCoordinate, ScreenCoordinate},
};

use super::{Point, Primitive, RenderScene, SceneError, Stroke};

/// Tick positions used to generate the grid for one pane.
///
/// Price coordinates provide horizontal grid lines; time coordinates provide
/// vertical grid lines. Both are local to the pane's plot rectangle.
#[derive(Clone, Debug, PartialEq)]
pub struct PaneGridTicks {
    pane_id: PaneId,
    price_ticks: Vec<PriceCoordinate>,
    time_ticks: Vec<ScreenCoordinate>,
}

impl PaneGridTicks {
    /// Creates grid inputs for a pane.
    pub fn new(
        pane_id: PaneId,
        price_ticks: Vec<PriceCoordinate>,
        time_ticks: Vec<ScreenCoordinate>,
    ) -> Self {
        Self {
            pane_id,
            price_ticks,
            time_ticks,
        }
    }

    pub const fn pane_id(&self) -> PaneId {
        self.pane_id
    }

    pub fn price_ticks(&self) -> &[PriceCoordinate] {
        &self.price_ticks
    }

    pub fn time_ticks(&self) -> &[ScreenCoordinate] {
        &self.time_ticks
    }
}

/// Appends grid lines for the supplied panes to an existing render scene.
///
/// Grid geometry is clipped by omission to each pane's plot bounds. Axis
/// regions, pane gaps, and the shared time axis are never covered. The caller
/// owns tick selection, styling, and painter layer ordering.
pub struct GridBuilder;

impl GridBuilder {
    /// Appends horizontal price and vertical time grid lines.
    ///
    /// A tick exactly on a plot edge is retained. Ticks outside the plot are
    /// ignored, which allows callers to pass the full tick set without a
    /// separate clipping pass.
    pub fn append(
        scene: &mut RenderScene,
        layout: &ChartLayout,
        pane_ticks: &[PaneGridTicks],
        stroke: Stroke,
        layer: i32,
    ) -> Result<usize, GridError> {
        for (index, ticks) in pane_ticks.iter().enumerate() {
            if pane_ticks[..index]
                .iter()
                .any(|previous| previous.pane_id == ticks.pane_id)
            {
                return Err(GridError::DuplicatePaneTicks(ticks.pane_id));
            }
            if !layout.panes().iter().any(|pane| pane.id() == ticks.pane_id) {
                return Err(GridError::UnknownPane(ticks.pane_id));
            }
        }

        let mut appended = 0;
        for pane in layout.panes() {
            let Some(ticks) = pane_ticks.iter().find(|ticks| ticks.pane_id == pane.id()) else {
                continue;
            };
            let plot = pane.plot();
            let left = plot.x();
            let right = left + plot.width();
            let top = plot.y();
            let bottom = top + plot.height();

            for tick in &ticks.price_ticks {
                let local_y = tick.get();
                if (0.0..=plot.height()).contains(&local_y) {
                    let y = top + local_y;
                    scene.push(
                        layer,
                        Primitive::Line {
                            from: Point::new(left, y)?,
                            to: Point::new(right, y)?,
                            stroke,
                        },
                    )?;
                    appended += 1;
                }
            }

            for tick in &ticks.time_ticks {
                let local_x = tick.get();
                if (0.0..=plot.width()).contains(&local_x) {
                    let x = left + local_x;
                    scene.push(
                        layer,
                        Primitive::Line {
                            from: Point::new(x, top)?,
                            to: Point::new(x, bottom)?,
                            stroke,
                        },
                    )?;
                    appended += 1;
                }
            }
        }

        Ok(appended)
    }
}

/// Errors returned while appending chart grid geometry.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum GridError {
    #[error("pane {0:?} has more than one grid tick set")]
    DuplicatePaneTicks(PaneId),
    #[error("grid ticks reference unknown pane {0:?}")]
    UnknownPane(PaneId),
    #[error(transparent)]
    Scene(#[from] SceneError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        layout::{LayoutOptions, PaneSpec},
        render::{Color, Primitive},
    };

    fn layout() -> ChartLayout {
        ChartLayout::compute(
            400.0,
            240.0,
            &[PaneSpec::new(PaneId::new(1), 1.0, 0.0).unwrap()],
            LayoutOptions::new(40.0, 20.0, 0.0).unwrap(),
        )
        .unwrap()
    }

    fn stroke() -> Stroke {
        Stroke::new(Color::rgba(80, 90, 100, 255), 1.0).unwrap()
    }

    fn price_tick(y: f64) -> PriceCoordinate {
        PriceCoordinate::new(y).unwrap()
    }

    #[test]
    fn appends_horizontal_and_vertical_lines_inside_plot_bounds() {
        let mut scene = RenderScene::new();
        let ticks = PaneGridTicks::new(
            PaneId::new(1),
            vec![price_tick(10.0), price_tick(1000.0)],
            vec![
                ScreenCoordinate::new(20.0).unwrap(),
                ScreenCoordinate::new(500.0).unwrap(),
            ],
        );

        let count = GridBuilder::append(&mut scene, &layout(), &[ticks], stroke(), 3).unwrap();

        assert_eq!(count, 2);
        assert_eq!(scene.len(), 2);
        assert!(matches!(
            scene.commands()[0].primitive(),
            Primitive::Line { from, to, .. }
                if from.y() == 10.0 && to.y() == 10.0 && from.x() == 0.0 && to.x() == 360.0
        ));
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Line { from, to, .. }
                if from.x() == 20.0 && to.x() == 20.0 && from.y() == 0.0 && to.y() == 220.0
        ));
        assert_eq!(scene.commands()[0].layer(), 3);
    }

    #[test]
    fn supports_multiple_panes_without_crossing_axis_or_gap_regions() {
        let layout = ChartLayout::compute(
            400.0,
            300.0,
            &[
                PaneSpec::new(PaneId::new(1), 1.0, 80.0).unwrap(),
                PaneSpec::new(PaneId::new(2), 1.0, 80.0).unwrap(),
            ],
            LayoutOptions::new(40.0, 20.0, 4.0).unwrap(),
        )
        .unwrap();
        let mut scene = RenderScene::new();
        let ticks = [
            PaneGridTicks::new(PaneId::new(1), vec![price_tick(10.0)], vec![]),
            PaneGridTicks::new(
                PaneId::new(2),
                vec![price_tick(10.0)],
                vec![ScreenCoordinate::new(50.0).unwrap()],
            ),
        ];

        assert_eq!(
            GridBuilder::append(&mut scene, &layout, &ticks, stroke(), 0).unwrap(),
            3
        );
        let second_plot = layout.panes()[1].plot();
        assert!(matches!(
            scene.commands()[1].primitive(),
            Primitive::Line { from, to, .. }
                if from.y() == second_plot.y() + 10.0 && to.y() == second_plot.y() + 10.0
        ));
        assert!(matches!(
            scene.commands()[2].primitive(),
            Primitive::Line { from, to, .. }
                if from.x() == 50.0 && to.x() == 50.0
                    && from.y() == second_plot.y()
                    && to.y() == second_plot.y() + second_plot.height()
        ));
    }

    #[test]
    fn rejects_duplicate_and_unknown_pane_tick_sets_without_mutating_scene() {
        let mut scene = RenderScene::new();
        let duplicate = [
            PaneGridTicks::new(PaneId::new(1), vec![], vec![]),
            PaneGridTicks::new(PaneId::new(1), vec![], vec![]),
        ];
        assert_eq!(
            GridBuilder::append(&mut scene, &layout(), &duplicate, stroke(), 0),
            Err(GridError::DuplicatePaneTicks(PaneId::new(1)))
        );
        let unknown = [PaneGridTicks::new(PaneId::new(9), vec![], vec![])];
        assert_eq!(
            GridBuilder::append(&mut scene, &layout(), &unknown, stroke(), 0),
            Err(GridError::UnknownPane(PaneId::new(9)))
        );
        assert!(scene.is_empty());
    }

    #[test]
    fn retains_edge_ticks_and_ignores_out_of_bounds_ticks() {
        let mut scene = RenderScene::new();
        let ticks = PaneGridTicks::new(
            PaneId::new(1),
            vec![price_tick(0.0), price_tick(220.0), price_tick(221.0)],
            vec![
                ScreenCoordinate::new(0.0).unwrap(),
                ScreenCoordinate::new(360.0).unwrap(),
            ],
        );
        assert_eq!(
            GridBuilder::append(&mut scene, &layout(), &[ticks], stroke(), 0).unwrap(),
            4
        );
    }
}
