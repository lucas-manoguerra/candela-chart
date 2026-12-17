/// Failures produced by pane ownership and series-placement operations.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PaneRegistryError {
    #[error("pane identifiers must be unique within a chart")]
    DuplicatePane,
    #[error("the primary pane cannot be removed")]
    PrimaryPaneRemoval,
    #[error("a pane containing series cannot be removed")]
    PaneNotEmpty,
    #[error("pane does not exist in this chart")]
    UnknownPane,
    #[error("series handle belongs to a different chart")]
    ForeignSeriesHandle,
    #[error("series is already registered with this chart")]
    DuplicateSeries,
    #[error("series is not registered with this chart")]
    UnknownSeries,
    #[error("pane order must contain every pane exactly once")]
    InvalidPaneOrder,
}
