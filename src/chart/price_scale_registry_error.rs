/// Failures produced by pane-scoped price-scale ownership operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PanePriceScaleRegistryError {
    #[error("price-scale identity space is exhausted")]
    ScaleIdExhausted,
    #[error("pane already has a registered price-scale set")]
    DuplicatePane,
    #[error("pane does not exist in the chart")]
    UnknownPane,
    #[error("price scale does not exist in the chart")]
    UnknownScale,
    #[error("series handle belongs to a different chart")]
    ForeignSeriesHandle,
    #[error("series is not registered with the price-scale registry")]
    UnknownSeries,
    #[error("series is already registered with the price-scale registry")]
    DuplicateSeries,
    #[error("a price scale containing series cannot be removed")]
    ScaleNotEmpty,
    #[error("the last price scale attached to a pane cannot be removed")]
    LastPaneScale,
    #[error("a series can only use a price scale attached to its current pane")]
    ScalePaneMismatch,
}
