use euclid::{Point2D, Rect, Size2D};

use super::{LayoutError, PaneId, PaneSpec};

#[derive(Clone, Copy, Debug, PartialEq)]
struct ChartSpace;
type ChartPoint = Point2D<f64, ChartSpace>;
type ChartSize = Size2D<f64, ChartSpace>;
type ChartRect = Rect<f64, ChartSpace>;

/// An axis-aligned rectangle in chart-local logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl LayoutRect {
    fn from_euclid(rect: ChartRect) -> Result<Self, LayoutError> {
        let origin = rect.origin;
        let size = rect.size;
        if !origin.x.is_finite()
            || !origin.y.is_finite()
            || !size.width.is_finite()
            || !size.height.is_finite()
            || !(origin.x + size.width).is_finite()
            || !(origin.y + size.height).is_finite()
        {
            return Err(LayoutError::NonFiniteGeometry);
        }

        Ok(Self {
            x: origin.x,
            y: origin.y,
            width: size.width,
            height: size.height,
        })
    }

    pub const fn x(self) -> f64 {
        self.x
    }

    pub const fn y(self) -> f64 {
        self.y
    }

    pub const fn width(self) -> f64 {
        self.width
    }

    pub const fn height(self) -> f64 {
        self.height
    }
}

/// Reserved axis dimensions and spacing between adjacent panes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutOptions {
    price_axis_width: f64,
    time_axis_height: f64,
    pane_gap: f64,
    price_axis_visible: bool,
    time_axis_visible: bool,
}

impl LayoutOptions {
    /// Creates layout options in chart-local logical pixels.
    pub fn new(
        price_axis_width: f64,
        time_axis_height: f64,
        pane_gap: f64,
    ) -> Result<Self, LayoutError> {
        if !price_axis_width.is_finite() || price_axis_width < 0.0 {
            return Err(LayoutError::InvalidPriceAxisWidth);
        }
        if !time_axis_height.is_finite() || time_axis_height < 0.0 {
            return Err(LayoutError::InvalidTimeAxisHeight);
        }
        if !pane_gap.is_finite() || pane_gap < 0.0 {
            return Err(LayoutError::InvalidPaneGap);
        }

        Ok(Self {
            price_axis_width,
            time_axis_height,
            pane_gap,
            price_axis_visible: true,
            time_axis_visible: true,
        })
    }

    pub const fn price_axis_width(self) -> f64 {
        self.price_axis_width
    }

    pub const fn time_axis_height(self) -> f64 {
        self.time_axis_height
    }

    pub const fn pane_gap(self) -> f64 {
        self.pane_gap
    }

    /// Controls whether panes reserve a right-side price-axis column.
    pub const fn with_price_axis_visible(mut self, visible: bool) -> Self {
        self.price_axis_visible = visible;
        self
    }

    /// Controls whether the chart reserves a bottom time-axis row.
    pub const fn with_time_axis_visible(mut self, visible: bool) -> Self {
        self.time_axis_visible = visible;
        self
    }

    pub const fn price_axis_visible(self) -> bool {
        self.price_axis_visible
    }

    pub const fn time_axis_visible(self) -> bool {
        self.time_axis_visible
    }
}

/// Geometry for one pane, expressed in chart-local logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneLayout {
    id: PaneId,
    bounds: LayoutRect,
    plot: LayoutRect,
    price_axis: LayoutRect,
}

impl PaneLayout {
    pub const fn id(self) -> PaneId {
        self.id
    }

    /// Full pane bounds, including its price axis.
    pub const fn bounds(self) -> LayoutRect {
        self.bounds
    }

    /// Main plot area, excluding the price axis.
    pub const fn plot(self) -> LayoutRect {
        self.plot
    }

    /// Right-side price-axis area for this pane.
    pub const fn price_axis(self) -> LayoutRect {
        self.price_axis
    }
}

/// Complete geometry for a chart with vertically stacked panes.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartLayout {
    bounds: LayoutRect,
    panes: Vec<PaneLayout>,
    time_axis: LayoutRect,
    price_axis_corner: LayoutRect,
}

impl ChartLayout {
    /// Computes pane, plot, and axis rectangles from weighted pane specifications.
    ///
    /// All returned rectangles use chart-local logical pixels. The time axis is
    /// reserved below the panes; each pane has a plot area and a right-side
    /// price-axis area. The bottom-right axis intersection is returned separately.
    pub fn compute(
        width: f64,
        height: f64,
        panes: &[PaneSpec],
        options: LayoutOptions,
    ) -> Result<Self, LayoutError> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(LayoutError::InvalidChartSize);
        }
        let price_axis_width = if options.price_axis_visible {
            options.price_axis_width
        } else {
            0.0
        };
        let time_axis_height = if options.time_axis_visible {
            options.time_axis_height
        } else {
            0.0
        };
        if price_axis_width >= width {
            return Err(LayoutError::InvalidPriceAxisWidth);
        }
        if time_axis_height > height {
            return Err(LayoutError::InvalidTimeAxisHeight);
        }
        if panes.is_empty() {
            return Err(LayoutError::NoPanes);
        }
        for (index, pane) in panes.iter().enumerate() {
            if panes[..index]
                .iter()
                .any(|previous| previous.id() == pane.id())
            {
                return Err(LayoutError::DuplicatePaneId);
            }
        }

        let pane_gaps = options.pane_gap * panes.len().saturating_sub(1) as f64;
        let available_height = height - time_axis_height - pane_gaps;
        let plot_width = width - price_axis_width;
        if !pane_gaps.is_finite()
            || !available_height.is_finite()
            || !plot_width.is_finite()
            || available_height < 0.0
            || plot_width <= 0.0
        {
            return Err(LayoutError::NonFiniteGeometry);
        }

        let minimum_total = panes.iter().map(|pane| pane.min_height()).sum::<f64>();
        let total_weight = panes.iter().map(|pane| pane.weight()).sum::<f64>();
        if !minimum_total.is_finite() || !total_weight.is_finite() || total_weight <= 0.0 {
            return Err(LayoutError::NonFiniteGeometry);
        }
        if minimum_total > available_height {
            return Err(LayoutError::PaneMinimumsExceedAvailableHeight);
        }

        let distributable = available_height - minimum_total;
        let chart_bounds = LayoutRect::from_euclid(ChartRect::new(
            ChartPoint::new(0.0, 0.0),
            ChartSize::new(width, height),
        ))?;
        let mut layouts = Vec::with_capacity(panes.len());
        let mut y = 0.0;
        let mut allocated_height = 0.0;

        for (index, pane) in panes.iter().enumerate() {
            let pane_height = if index + 1 == panes.len() {
                available_height - allocated_height
            } else {
                pane.min_height() + distributable * (pane.weight() / total_weight)
            };
            if !pane_height.is_finite() || pane_height < pane.min_height() {
                return Err(LayoutError::NonFiniteGeometry);
            }

            let bounds =
                ChartRect::new(ChartPoint::new(0.0, y), ChartSize::new(width, pane_height));
            let plot = ChartRect::new(
                ChartPoint::new(0.0, y),
                ChartSize::new(plot_width, pane_height),
            );
            let price_axis = ChartRect::new(
                ChartPoint::new(plot_width, y),
                ChartSize::new(price_axis_width, pane_height),
            );

            layouts.push(PaneLayout {
                id: pane.id(),
                bounds: LayoutRect::from_euclid(bounds)?,
                plot: LayoutRect::from_euclid(plot)?,
                price_axis: LayoutRect::from_euclid(price_axis)?,
            });
            if index + 1 < panes.len() {
                y += pane_height + options.pane_gap;
                allocated_height += pane_height;
            }
        }

        let time_axis_y = height - time_axis_height;
        let time_axis = LayoutRect::from_euclid(ChartRect::new(
            ChartPoint::new(0.0, time_axis_y),
            ChartSize::new(plot_width, time_axis_height),
        ))?;
        let price_axis_corner = LayoutRect::from_euclid(ChartRect::new(
            ChartPoint::new(plot_width, time_axis_y),
            ChartSize::new(price_axis_width, time_axis_height),
        ))?;

        Ok(Self {
            bounds: chart_bounds,
            panes: layouts,
            time_axis,
            price_axis_corner,
        })
    }

    pub const fn bounds(&self) -> LayoutRect {
        self.bounds
    }

    pub fn panes(&self) -> &[PaneLayout] {
        &self.panes
    }

    pub const fn time_axis(&self) -> LayoutRect {
        self.time_axis
    }

    /// Empty corner below the price axes and beside the time axis.
    pub const fn price_axis_corner(&self) -> LayoutRect {
        self.price_axis_corner
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> LayoutOptions {
        LayoutOptions::new(64.0, 24.0, 4.0).unwrap()
    }

    fn pane(id: u64, weight: f64, min_height: f64) -> PaneSpec {
        PaneSpec::new(PaneId::new(id), weight, min_height).unwrap()
    }

    #[test]
    fn distributes_remaining_height_by_weight_and_reserves_axes() {
        let layout = ChartLayout::compute(
            800.0,
            600.0,
            &[pane(1, 1.0, 100.0), pane(2, 3.0, 100.0)],
            options(),
        )
        .unwrap();

        assert_eq!(
            layout.bounds(),
            LayoutRect {
                x: 0.0,
                y: 0.0,
                width: 800.0,
                height: 600.0
            }
        );
        assert_eq!(layout.panes().len(), 2);
        assert_eq!(layout.panes()[0].bounds().height(), 193.0);
        assert_eq!(layout.panes()[1].bounds().height(), 379.0);
        assert_eq!(layout.panes()[0].plot().width(), 736.0);
        assert_eq!(layout.panes()[0].price_axis().x(), 736.0);
        assert_eq!(layout.panes()[0].price_axis().height(), 193.0);
        assert_eq!(layout.time_axis().y(), 576.0);
        assert_eq!(layout.time_axis().width(), 736.0);
        assert_eq!(layout.price_axis_corner().x(), 736.0);
        assert_eq!(layout.price_axis_corner().y(), 576.0);
    }

    #[test]
    fn supports_single_pane_and_zero_sized_axes() {
        let options = LayoutOptions::new(0.0, 0.0, 0.0).unwrap();
        let layout = ChartLayout::compute(400.0, 200.0, &[pane(7, 1.0, 0.0)], options).unwrap();

        assert_eq!(layout.panes()[0].bounds().height(), 200.0);
        assert_eq!(layout.time_axis().height(), 0.0);
        assert_eq!(layout.price_axis_corner().width(), 0.0);
    }

    #[test]
    fn rejects_invalid_pane_sets_and_dimensions() {
        assert_eq!(
            ChartLayout::compute(800.0, 600.0, &[], options()).unwrap_err(),
            LayoutError::NoPanes
        );
        assert_eq!(
            ChartLayout::compute(
                800.0,
                600.0,
                &[pane(1, 1.0, 200.0), pane(1, 1.0, 0.0)],
                options()
            )
            .unwrap_err(),
            LayoutError::DuplicatePaneId
        );
        assert_eq!(
            ChartLayout::compute(800.0, 600.0, &[pane(1, 1.0, 600.0)], options()).unwrap_err(),
            LayoutError::PaneMinimumsExceedAvailableHeight
        );
        assert_eq!(
            ChartLayout::compute(0.0, 600.0, &[pane(1, 1.0, 0.0)], options()).unwrap_err(),
            LayoutError::InvalidChartSize
        );
    }

    #[test]
    fn pane_minimums_are_preserved_and_gaps_are_not_allocated_to_panes() {
        let layout = ChartLayout::compute(
            300.0,
            300.0,
            &[pane(1, 1.0, 80.0), pane(2, 1.0, 120.0)],
            options(),
        )
        .unwrap();

        assert!(layout.panes()[0].bounds().height() >= 80.0);
        assert!(layout.panes()[1].bounds().height() >= 120.0);
        assert_eq!(
            layout.panes()[1].bounds().y()
                - (layout.panes()[0].bounds().y() + layout.panes()[0].bounds().height()),
            4.0
        );
        assert_eq!(
            layout.panes()[1].bounds().y() + layout.panes()[1].bounds().height(),
            layout.time_axis().y()
        );
    }
    #[test]
    fn hidden_axes_do_not_reserve_layout_space_or_leave_gaps() {
        let options = options()
            .with_price_axis_visible(false)
            .with_time_axis_visible(false);
        let layout = ChartLayout::compute(
            800.0,
            600.0,
            &[pane(1, 3.0, 100.0), pane(2, 1.0, 100.0)],
            options,
        )
        .unwrap();

        assert_eq!(layout.panes()[0].plot().width(), 800.0);
        assert_eq!(layout.panes()[0].price_axis().width(), 0.0);
        assert_eq!(layout.panes()[1].price_axis().width(), 0.0);
        assert_eq!(layout.time_axis().height(), 0.0);
        assert_eq!(layout.price_axis_corner().width(), 0.0);
        assert_eq!(layout.price_axis_corner().height(), 0.0);
        assert_eq!(
            layout.panes()[1].bounds().y() + layout.panes()[1].bounds().height(),
            600.0
        );
    }

    #[test]
    fn axis_visibility_can_be_changed_independently() {
        let price_hidden = options().with_price_axis_visible(false);
        let layout = ChartLayout::compute(
            800.0,
            600.0,
            &[pane(1, 1.0, 100.0)],
            price_hidden,
        )
        .unwrap();
        assert_eq!(layout.panes()[0].plot().width(), 800.0);
        assert_eq!(layout.time_axis().height(), 24.0);

        let time_hidden = options().with_time_axis_visible(false);
        let layout = ChartLayout::compute(
            800.0,
            600.0,
            &[pane(1, 1.0, 100.0)],
            time_hidden,
        )
        .unwrap();
        assert_eq!(layout.panes()[0].plot().width(), 736.0);
        assert_eq!(layout.time_axis().height(), 0.0);
    }


}