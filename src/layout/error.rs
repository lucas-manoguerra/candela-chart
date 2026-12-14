use thiserror::Error;

/// Errors returned when computing chart and pane geometry.
#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum LayoutError {
    #[error("chart width and height must be finite and greater than zero")]
    InvalidChartSize,
    #[error("price-axis width must be finite, non-negative, and smaller than chart width")]
    InvalidPriceAxisWidth,
    #[error("time-axis height must be finite and between zero and chart height")]
    InvalidTimeAxisHeight,
    #[error("pane gap must be finite and non-negative")]
    InvalidPaneGap,
    #[error("at least one pane is required")]
    NoPanes,
    #[error("pane identifiers must be unique")]
    DuplicatePaneId,
    #[error("pane weight must be finite and greater than zero")]
    InvalidPaneWeight,
    #[error("pane minimum height must be finite and non-negative")]
    InvalidPaneMinimumHeight,
    #[error("pane minimum heights exceed the available plot height")]
    PaneMinimumsExceedAvailableHeight,
    #[error("pane allocation produced non-finite geometry")]
    NonFiniteGeometry,
}
